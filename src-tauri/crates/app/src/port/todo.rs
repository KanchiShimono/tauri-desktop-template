use domain::assignee::AssigneeId;
use domain::todo::Status;
use domain::todo::StatusKind;
use domain::todo::Todo;
use domain::todo::TodoId;
use domain::todo::TodoRank;
use domain::todo::Undeleted;

use crate::pagination::ArchivedTodoCursor;
use crate::pagination::ListQuery;
use crate::pagination::Page;
use crate::port::PortError;
use crate::port::UnitOfWork;
use crate::todo::view::ActiveLifecycleView;
use crate::todo::view::ArchivedLifecycleView;
use crate::todo::view::TodoReadView;

pub trait Query: Send + Sync {
    /// A Todo in any lifecycle, including deleted Todos.
    fn find(
        &self,
        id: TodoId,
    ) -> impl Future<Output = Result<Option<TodoReadView>, PortError>> + Send;

    /// All active Todos in ascending global rank order.
    fn list_active(
        &self,
    ) -> impl Future<Output = Result<Vec<TodoReadView<ActiveLifecycleView>>, PortError>> + Send;

    /// One page of undeleted, archived Todos ordered by archive time and ID, both descending.
    fn list_archived(
        &self,
        query: ListQuery<ArchivedTodoCursor>,
    ) -> impl Future<
        Output = Result<Page<TodoReadView<ArchivedLifecycleView>, ArchivedTodoCursor>, PortError>,
    > + Send;
}

pub trait Repository: UnitOfWork {
    /// Global rank boundaries include archived and deleted Todos.
    fn min_rank(&mut self) -> impl Future<Output = Result<Option<TodoRank>, PortError>> + Send;

    fn global_rank_before(
        &mut self,
        before: &TodoRank,
        excluding: TodoId,
    ) -> impl Future<Output = Result<Option<TodoRank>, PortError>> + Send;

    fn global_rank_after(
        &mut self,
        after: &TodoRank,
        excluding: TodoId,
    ) -> impl Future<Output = Result<Option<TodoRank>, PortError>> + Send;

    fn next_active_id_in_status(
        &mut self,
        status: StatusKind,
        after: &TodoRank,
    ) -> impl Future<Output = Result<Option<TodoId>, PortError>> + Send;

    fn last_active_rank_in_status(
        &mut self,
        status: StatusKind,
    ) -> impl Future<Output = Result<Option<TodoRank>, PortError>> + Send;

    fn load_undeleted(
        &mut self,
        id: TodoId,
    ) -> impl Future<Output = Result<Option<Todo<Undeleted, Status>>, PortError>> + Send;

    /// Every Todo assigned to the assignee, in any lifecycle.
    fn load_all_for(
        &mut self,
        assignee_id: AssigneeId,
    ) -> impl Future<Output = Result<Vec<Todo>, PortError>> + Send;

    fn save(&mut self, todo: &Todo) -> impl Future<Output = Result<Todo, PortError>> + Send;

    fn has_undeleted_for(
        &mut self,
        assignee_id: AssigneeId,
    ) -> impl Future<Output = Result<bool, PortError>> + Send;
}
