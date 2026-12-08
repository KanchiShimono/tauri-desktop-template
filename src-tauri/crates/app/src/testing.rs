//! In-memory ports for use-case tests.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering as AtomicOrdering;

use domain::assignee;
use domain::assignee::Assignee;
use domain::assignee::AssigneeByLifecycle;
use domain::assignee::AssigneeId;
use domain::assignee::AssigneeName;
use domain::todo;
use domain::todo::Status;
use domain::todo::StatusKind;
use domain::todo::Todo;
use domain::todo::TodoByLifecycle;
use domain::todo::TodoId;
use domain::todo::TodoRank;
use domain::todo::Undeleted;
use jiff::Timestamp;
use uuid::Uuid;

use crate::app::App;
use crate::assignee::list_active::ActiveAssigneeListQuery;
use crate::pagination::ArchivedTodoCursor;
use crate::pagination::AssigneeCursor;
use crate::pagination::ListQuery;
use crate::pagination::Page;
use crate::port;
use crate::port::Clock;
use crate::port::IdGenerator;
use crate::port::PortError;
use crate::port::UnitOfWork;
use crate::port::UnitOfWorkFactory;
use crate::port::assignee::NameSearchKey;
use crate::todo::view::ActiveLifecycleView;
use crate::todo::view::ArchivedLifecycleView;
use crate::todo::view::TodoReadView;

pub(crate) type TestApp = App<MemoryStore, ManualClock, SequentialIds>;

pub(crate) fn app() -> TestApp {
    App::new(
        MemoryStore::default(),
        ManualClock::default(),
        SequentialIds::default(),
    )
}

impl TestApp {
    pub(crate) fn set_time(&self, now: Timestamp) {
        *self.clock.0.lock().expect("clock lock") = now;
    }
}

#[derive(Debug)]
pub(crate) struct ManualClock(Mutex<Timestamp>);

impl Default for ManualClock {
    fn default() -> Self {
        Self(Mutex::new(Timestamp::UNIX_EPOCH))
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Timestamp {
        *self.0.lock().expect("clock lock")
    }
}

/// Generates 1, 2, 3, ... so tests can name the identifiers they expect.
#[derive(Debug, Default)]
pub(crate) struct SequentialIds(AtomicU64);

impl<Id: From<Uuid>> IdGenerator<Id> for SequentialIds {
    fn generate(&self) -> Id {
        let next = self.0.fetch_add(1, AtomicOrdering::Relaxed) + 1;
        Id::from(Uuid::from_u128(next.into()))
    }
}

#[derive(Clone, Debug, Default)]
struct State {
    assignees: BTreeMap<AssigneeId, Assignee>,
    todos: BTreeMap<TodoId, Todo>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MemoryStore {
    state: Arc<Mutex<State>>,
    todo_saves: Arc<AtomicUsize>,
}

impl MemoryStore {
    pub(crate) fn seed_todos(&self, todos: impl IntoIterator<Item = Todo>) {
        self.state
            .lock()
            .expect("store lock")
            .todos
            .extend(todos.into_iter().map(|todo| (todo.id(), todo)));
    }

    fn snapshot(&self) -> State {
        self.state.lock().expect("store lock").clone()
    }

    pub(crate) fn todo_save_count(&self) -> usize {
        self.todo_saves.load(AtomicOrdering::Relaxed)
    }
}

/// Works on a private copy that replaces the shared state only on commit.
#[derive(Debug)]
pub(crate) struct MemoryUnitOfWork {
    store: MemoryStore,
    state: State,
}

impl UnitOfWorkFactory for MemoryStore {
    type UnitOfWork = MemoryUnitOfWork;

    async fn begin(&self) -> Result<Self::UnitOfWork, PortError> {
        Ok(MemoryUnitOfWork {
            store: self.clone(),
            state: self.snapshot(),
        })
    }
}

impl UnitOfWork for MemoryUnitOfWork {
    async fn commit(self) -> Result<(), PortError> {
        *self.store.state.lock().expect("store lock") = self.state;
        Ok(())
    }

    async fn rollback(self) -> Result<(), PortError> {
        Ok(())
    }
}

impl port::assignee::Query for MemoryStore {
    async fn find(&self, id: AssigneeId) -> Result<Option<Assignee>, PortError> {
        Ok(self.snapshot().assignees.remove(&id))
    }

    async fn list_active(
        &self,
        query: ActiveAssigneeListQuery,
    ) -> Result<Page<Assignee<assignee::Active>, AssigneeCursor>, PortError> {
        let page = query.pagination();
        let mut rows: Vec<_> = self
            .snapshot()
            .assignees
            .into_values()
            .filter_map(|assignee| match AssigneeByLifecycle::from(assignee) {
                AssigneeByLifecycle::Active(assignee) => Some(assignee),
                AssigneeByLifecycle::Deleted(_) => None,
            })
            .filter(|assignee| {
                page.cursor().is_none_or(|cursor| {
                    (assignee.created_at(), assignee.id()) > (cursor.created_at(), cursor.id())
                })
            })
            .filter(|assignee| {
                query.search_query().is_none_or(|term| {
                    NameSearchKey::from(assignee.name())
                        .as_ref()
                        .contains(term.as_ref())
                })
            })
            .collect();
        rows.sort_unstable_by_key(|assignee| (assignee.created_at(), assignee.id()));
        let rows = rows
            .into_iter()
            .take(page.limit().get_with_lookahead().into())
            .collect();
        Ok(Page::from_lookahead(page.limit(), rows))
    }
}

impl port::assignee::Repository for MemoryUnitOfWork {
    async fn load_active(
        &mut self,
        id: AssigneeId,
    ) -> Result<Option<Assignee<assignee::Active>>, PortError> {
        let assignee = self.state.assignees.get(&id).cloned();
        Ok(
            assignee.and_then(|assignee| match AssigneeByLifecycle::from(assignee) {
                AssigneeByLifecycle::Active(assignee) => Some(assignee),
                AssigneeByLifecycle::Deleted(_) => None,
            }),
        )
    }

    async fn save(&mut self, assignee: &Assignee) -> Result<Assignee, PortError> {
        self.state.assignees.insert(assignee.id(), assignee.clone());
        Ok(assignee.clone())
    }
}

fn undeleted(todo: Todo) -> Option<Todo<Undeleted, Status>> {
    match TodoByLifecycle::from(todo) {
        TodoByLifecycle::Active(todo) => Some(todo.into()),
        TodoByLifecycle::Archived(todo) => Some(todo.into()),
        TodoByLifecycle::Deleted(_) => None,
    }
}

fn active_assignee_name(
    assignees: &BTreeMap<AssigneeId, Assignee>,
    id: Option<AssigneeId>,
) -> Option<&AssigneeName> {
    let assignee = assignees.get(&id?)?;
    match assignee.lifecycle() {
        assignee::Lifecycle::Active(_) => Some(assignee.name()),
        assignee::Lifecycle::Deleted(_) => None,
    }
}

impl port::todo::Query for MemoryStore {
    async fn find(&self, id: TodoId) -> Result<Option<TodoReadView>, PortError> {
        let state = self.snapshot();
        let Some(todo) = state.todos.get(&id) else {
            return Ok(None);
        };
        let name = active_assignee_name(&state.assignees, todo.assignee_id());
        <TodoReadView>::new(todo, name).map(Some)
    }

    async fn list_active(&self) -> Result<Vec<TodoReadView<ActiveLifecycleView>>, PortError> {
        let State { todos, assignees } = self.snapshot();
        let mut active: Vec<_> = todos
            .into_values()
            .filter_map(|todo| match TodoByLifecycle::from(todo) {
                TodoByLifecycle::Active(todo) => Some(todo),
                TodoByLifecycle::Archived(_) | TodoByLifecycle::Deleted(_) => None,
            })
            .collect();
        active.sort_unstable_by(|a, b| a.rank().cmp(b.rank()));
        active
            .into_iter()
            .map(|todo| {
                TodoReadView::<ActiveLifecycleView>::new(
                    &todo,
                    active_assignee_name(&assignees, todo.assignee_id()),
                )
            })
            .collect()
    }

    async fn list_archived(
        &self,
        query: ListQuery<ArchivedTodoCursor>,
    ) -> Result<Page<TodoReadView<ArchivedLifecycleView>, ArchivedTodoCursor>, PortError> {
        let State { todos, assignees } = self.snapshot();
        let mut archived: Vec<_> = todos
            .into_values()
            .filter_map(|todo| match TodoByLifecycle::from(todo) {
                TodoByLifecycle::Archived(todo) => Some(todo),
                TodoByLifecycle::Active(_) | TodoByLifecycle::Deleted(_) => None,
            })
            .filter(|todo| {
                query.cursor().is_none_or(|cursor| {
                    (todo.lifecycle().archived_at(), todo.id())
                        < (cursor.archived_at(), cursor.id())
                })
            })
            .collect();
        archived.sort_unstable_by_key(|todo| Reverse((todo.lifecycle().archived_at(), todo.id())));
        let views = archived
            .into_iter()
            .take(query.limit().get_with_lookahead().into())
            .map(|todo| {
                TodoReadView::<ArchivedLifecycleView>::new(
                    &todo,
                    active_assignee_name(&assignees, todo.assignee_id()),
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(Page::from_lookahead(query.limit(), views))
    }
}

impl MemoryUnitOfWork {
    fn active_in_status(&self, status: StatusKind) -> impl Iterator<Item = &Todo> {
        self.state.todos.values().filter(move |todo| {
            matches!(todo.lifecycle(), todo::Lifecycle::Active(_)) && status == todo.status().into()
        })
    }
}

impl port::todo::Repository for MemoryUnitOfWork {
    async fn min_rank(&mut self) -> Result<Option<TodoRank>, PortError> {
        Ok(self.state.todos.values().map(Todo::rank).min().cloned())
    }

    async fn global_rank_before(
        &mut self,
        before: &TodoRank,
        excluding: TodoId,
    ) -> Result<Option<TodoRank>, PortError> {
        Ok(self
            .state
            .todos
            .values()
            .filter(|todo| todo.id() != excluding && todo.rank() < before)
            .map(Todo::rank)
            .max()
            .cloned())
    }

    async fn global_rank_after(
        &mut self,
        after: &TodoRank,
        excluding: TodoId,
    ) -> Result<Option<TodoRank>, PortError> {
        Ok(self
            .state
            .todos
            .values()
            .filter(|todo| todo.id() != excluding && todo.rank() > after)
            .map(Todo::rank)
            .min()
            .cloned())
    }

    async fn next_active_id_in_status(
        &mut self,
        status: StatusKind,
        after: &TodoRank,
    ) -> Result<Option<TodoId>, PortError> {
        Ok(self
            .active_in_status(status)
            .filter(|todo| todo.rank() > after)
            .min_by_key(|todo| todo.rank())
            .map(Todo::id))
    }

    async fn last_active_rank_in_status(
        &mut self,
        status: StatusKind,
    ) -> Result<Option<TodoRank>, PortError> {
        Ok(self.active_in_status(status).map(Todo::rank).max().cloned())
    }

    async fn load_undeleted(
        &mut self,
        id: TodoId,
    ) -> Result<Option<Todo<Undeleted, Status>>, PortError> {
        Ok(self.state.todos.get(&id).cloned().and_then(undeleted))
    }

    async fn load_all_for(&mut self, assignee_id: AssigneeId) -> Result<Vec<Todo>, PortError> {
        let todos = self.state.todos.values();
        Ok(todos
            .filter(|todo| todo.assignee_id() == Some(assignee_id))
            .cloned()
            .collect())
    }

    async fn save(&mut self, todo: &Todo) -> Result<Todo, PortError> {
        self.store.todo_saves.fetch_add(1, AtomicOrdering::Relaxed);
        let occupied = self
            .state
            .todos
            .values()
            .any(|other| other.id() != todo.id() && other.rank() == todo.rank());
        match occupied {
            true => Err(PortError::Backend("duplicate Todo rank".into())),
            false => {
                self.state.todos.insert(todo.id(), todo.clone());
                Ok(todo.clone())
            }
        }
    }

    async fn has_undeleted_for(&mut self, assignee_id: AssigneeId) -> Result<bool, PortError> {
        Ok(self
            .state
            .todos
            .values()
            .filter(|todo| todo.assignee_id() == Some(assignee_id))
            .any(|todo| undeleted(todo.clone()).is_some()))
    }
}
