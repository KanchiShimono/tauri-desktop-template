use app::pagination::ArchivedTodoCursor;
use app::pagination::ListQuery;
use app::pagination::Page;
use app::port::PortError;
use app::port::todo::Query;
use app::port::todo::Repository;
use app::todo::view::ActiveLifecycleView;
use app::todo::view::ArchivedLifecycleView;
use app::todo::view::TodoReadView;
use domain::assignee::AssigneeId;
use domain::assignee::AssigneeName;
use domain::todo::Active;
use domain::todo::Archived;
use domain::todo::Lifecycle;
use domain::todo::Status;
use domain::todo::StatusKind;
use domain::todo::StatusState;
use domain::todo::Todo;
use domain::todo::TodoByLifecycle;
use domain::todo::TodoDescription;
use domain::todo::TodoDescriptionError;
use domain::todo::TodoId;
use domain::todo::TodoRank;
use domain::todo::TodoRankError;
use domain::todo::TodoTitleError;
use domain::todo::Undeleted;
use jiff::Timestamp;
use sqlx::FromRow;
use thiserror::Error;
use uuid::Uuid;
use uuid::fmt::Hyphenated;

use crate::error;
use crate::store::Store;
use crate::timestamp::SqliteTimestamp;
use crate::unit_of_work::UnitOfWork;

#[derive(FromRow)]
struct TodoRow {
    id: Hyphenated,
    rank: String,
    title: String,
    description: Option<String>,
    assignee_id: Option<Hyphenated>,
    due_at: Option<SqliteTimestamp>,
    created_at: SqliteTimestamp,
    started_at: Option<SqliteTimestamp>,
    completed_at: Option<SqliteTimestamp>,
    archived_at: Option<SqliteTimestamp>,
    deleted_at: Option<SqliteTimestamp>,
}

impl From<&Todo> for TodoRow {
    fn from(todo: &Todo) -> Self {
        let (started_at, completed_at) = match todo.status() {
            Status::NotStarted(_) => (None, None),
            Status::InProgress(progress) => (Some(progress.started_at()), None),
            Status::Done(done) => (Some(done.started_at()), Some(done.completed_at())),
        };
        let (undeleted, deleted_at) = match todo.lifecycle() {
            Lifecycle::Active(active) => (active.into(), None),
            Lifecycle::Archived(archived) => (archived.into(), None),
            Lifecycle::Deleted(deleted) => (deleted.previous(), Some(deleted.deleted_at())),
        };
        let archived_at = match undeleted {
            Undeleted::Active(_) => None,
            Undeleted::Archived(archived) => Some(archived.archived_at()),
        };

        Self {
            id: Uuid::from(todo.id()).hyphenated(),
            rank: todo.rank().as_ref().into(),
            title: todo.title().as_ref().into(),
            description: todo
                .description()
                .map(|description| description.as_ref().into()),
            assignee_id: todo.assignee_id().map(Into::into).map(Uuid::hyphenated),
            due_at: todo.due_at().map(Timestamp::from).map(Into::into),
            created_at: todo.created_at().into(),
            started_at: started_at.map(Timestamp::from).map(Into::into),
            completed_at: completed_at.map(Timestamp::from).map(Into::into),
            archived_at: archived_at.map(Into::into),
            deleted_at: deleted_at.map(Into::into),
        }
    }
}

impl TryFrom<TodoRow> for Todo {
    type Error = TodoRowError;

    fn try_from(row: TodoRow) -> Result<Self, Self::Error> {
        let todo = Todo::new(
            row.id.into_uuid().into(),
            row.title.parse()?,
            TodoDescription::try_from_optional(row.description.as_deref())?,
            row.assignee_id.map(|id| id.into_uuid().into()),
            row.due_at.map(Timestamp::from).map(Into::into),
            row.created_at.into(),
            row.rank.parse()?,
        );
        match (
            row.started_at.map(Timestamp::from).map(Into::into),
            row.completed_at.map(Timestamp::from).map(Into::into),
        ) {
            (None, None) => Ok(row.apply_lifecycle(todo)),
            (Some(started_at), None) => Ok(row.apply_lifecycle(todo.start(started_at))),
            (Some(started_at), Some(completed_at)) => {
                Ok(row.apply_lifecycle(todo.start(started_at).complete(completed_at)))
            }
            (None, Some(_)) => Err(TodoRowError::CompletedWithoutStart),
        }
    }
}

impl TodoRow {
    fn apply_lifecycle<S: StatusState>(&self, todo: Todo<Active, S>) -> Todo {
        match (
            self.archived_at.map(Into::into),
            self.deleted_at.map(Into::into),
        ) {
            (None, None) => todo.into_any(),
            (Some(archived_at), None) => todo.archive(archived_at).into_any(),
            (None, Some(deleted_at)) => todo.delete(deleted_at).into_any(),
            (Some(archived_at), Some(deleted_at)) => {
                todo.archive(archived_at).delete(deleted_at).into_any()
            }
        }
    }
}

impl TryFrom<TodoRow> for Todo<Active, Status> {
    type Error = TodoRowError;

    fn try_from(row: TodoRow) -> Result<Self, Self::Error> {
        let todo = Todo::try_from(row)?;
        match TodoByLifecycle::from(todo) {
            TodoByLifecycle::Active(todo) => Ok(todo),
            TodoByLifecycle::Archived(_) | TodoByLifecycle::Deleted(_) => {
                Err(TodoRowError::UnexpectedLifecycle)
            }
        }
    }
}

impl TryFrom<TodoRow> for Todo<Archived, Status> {
    type Error = TodoRowError;

    fn try_from(row: TodoRow) -> Result<Self, Self::Error> {
        let todo = Todo::try_from(row)?;
        match TodoByLifecycle::from(todo) {
            TodoByLifecycle::Archived(todo) => Ok(todo),
            TodoByLifecycle::Active(_) | TodoByLifecycle::Deleted(_) => {
                Err(TodoRowError::UnexpectedLifecycle)
            }
        }
    }
}

impl TryFrom<TodoRow> for Todo<Undeleted, Status> {
    type Error = TodoRowError;

    fn try_from(row: TodoRow) -> Result<Self, Self::Error> {
        let todo = Todo::try_from(row)?;
        match TodoByLifecycle::from(todo) {
            TodoByLifecycle::Active(todo) => Ok(todo.into()),
            TodoByLifecycle::Archived(todo) => Ok(todo.into()),
            TodoByLifecycle::Deleted(_) => Err(TodoRowError::UnexpectedLifecycle),
        }
    }
}

#[derive(Debug, Error)]
enum TodoRowError {
    #[error("invalid todo rank")]
    InvalidRank(#[from] TodoRankError),
    #[error("invalid todo title")]
    InvalidTitle(#[from] TodoTitleError),
    #[error("invalid todo description")]
    InvalidDescription(#[from] TodoDescriptionError),
    #[error("completed_at requires started_at")]
    CompletedWithoutStart,
    #[error("lifecycle does not match the query")]
    UnexpectedLifecycle,
}

impl From<TodoRowError> for PortError {
    fn from(source: TodoRowError) -> Self {
        Self::Backend(Box::new(source))
    }
}

#[derive(FromRow)]
struct TodoReadRow {
    #[sqlx(flatten)]
    todo: TodoRow,
    assignee_name: Option<String>,
}

fn parse_assignee_name(name: Option<&str>) -> Result<Option<AssigneeName>, PortError> {
    name.map(str::parse::<AssigneeName>)
        .transpose()
        .map_err(|error| PortError::Backend(Box::new(error)))
}

impl TryFrom<TodoReadRow> for TodoReadView {
    type Error = PortError;

    fn try_from(row: TodoReadRow) -> Result<Self, Self::Error> {
        let todo = Todo::try_from(row.todo)?;
        let name = parse_assignee_name(row.assignee_name.as_deref())?;
        Self::new(&todo, name.as_ref())
    }
}

impl TryFrom<TodoReadRow> for TodoReadView<ActiveLifecycleView> {
    type Error = PortError;

    fn try_from(row: TodoReadRow) -> Result<Self, Self::Error> {
        let todo = Todo::<Active, Status>::try_from(row.todo)?;
        let name = parse_assignee_name(row.assignee_name.as_deref())?;
        Self::new(&todo, name.as_ref())
    }
}

impl TryFrom<TodoReadRow> for TodoReadView<ArchivedLifecycleView> {
    type Error = PortError;

    fn try_from(row: TodoReadRow) -> Result<Self, Self::Error> {
        let todo = Todo::<Archived, Status>::try_from(row.todo)?;
        let name = parse_assignee_name(row.assignee_name.as_deref())?;
        Self::new(&todo, name.as_ref())
    }
}

const LIST_ARCHIVED_FIRST: &str = "SELECT t.*, a.name AS assignee_name FROM todos AS t
    LEFT JOIN assignees AS a ON a.id = t.assignee_id AND a.deleted_at IS NULL
    WHERE t.archived_at IS NOT NULL AND t.deleted_at IS NULL
    ORDER BY t.archived_at DESC, t.id DESC LIMIT ?1";

const LIST_ARCHIVED_AFTER: &str = "SELECT t.*, a.name AS assignee_name FROM todos AS t
    LEFT JOIN assignees AS a ON a.id = t.assignee_id AND a.deleted_at IS NULL
    WHERE t.archived_at IS NOT NULL AND t.deleted_at IS NULL
      AND (t.archived_at, t.id) < (?1, ?2)
    ORDER BY t.archived_at DESC, t.id DESC LIMIT ?3";

impl Query for Store {
    async fn find(&self, id: TodoId) -> Result<Option<TodoReadView>, PortError> {
        let row = sqlx::query_as::<_, TodoReadRow>(
            "SELECT t.*, a.name AS assignee_name FROM todos AS t
             LEFT JOIN assignees AS a ON a.id = t.assignee_id AND a.deleted_at IS NULL
             WHERE t.id = ?",
        )
        .bind(Uuid::from(id).hyphenated())
        .fetch_optional(self.pool())
        .await
        .map_err(error::into_port_error)?;
        row.map(TodoReadView::try_from).transpose()
    }

    async fn list_active(&self) -> Result<Vec<TodoReadView<ActiveLifecycleView>>, PortError> {
        let rows = sqlx::query_as::<_, TodoReadRow>(
            "SELECT t.*, a.name AS assignee_name FROM todos AS t
             LEFT JOIN assignees AS a ON a.id = t.assignee_id AND a.deleted_at IS NULL
             WHERE t.archived_at IS NULL AND t.deleted_at IS NULL
             ORDER BY t.rank",
        )
        .fetch_all(self.pool())
        .await
        .map_err(error::into_port_error)?;
        rows.into_iter().map(TodoReadView::try_from).collect()
    }

    async fn list_archived(
        &self,
        query: ListQuery<ArchivedTodoCursor>,
    ) -> Result<Page<TodoReadView<ArchivedLifecycleView>, ArchivedTodoCursor>, PortError> {
        let statement = match query.cursor() {
            None => sqlx::query_as::<_, TodoReadRow>(LIST_ARCHIVED_FIRST),
            Some(cursor) => sqlx::query_as::<_, TodoReadRow>(LIST_ARCHIVED_AFTER)
                .bind(SqliteTimestamp::from(cursor.archived_at()))
                .bind(Uuid::from(cursor.id()).hyphenated()),
        };
        let rows = statement
            .bind(i64::from(query.limit().get_with_lookahead()))
            .fetch_all(self.pool())
            .await
            .map_err(error::into_port_error)?;
        let todos = rows
            .into_iter()
            .map(TodoReadView::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page::from_lookahead(query.limit(), todos))
    }
}

fn parse_rank(rank: Option<String>) -> Result<Option<TodoRank>, PortError> {
    Ok(rank
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(TodoRowError::from)?)
}

impl Repository for UnitOfWork {
    async fn min_rank(&mut self) -> Result<Option<TodoRank>, PortError> {
        let rank = sqlx::query_scalar("SELECT rank FROM todos ORDER BY rank LIMIT 1")
            .fetch_optional(self.connection())
            .await
            .map_err(error::into_port_error)?;
        parse_rank(rank)
    }

    async fn global_rank_before(
        &mut self,
        before: &TodoRank,
        excluding: TodoId,
    ) -> Result<Option<TodoRank>, PortError> {
        let rank = sqlx::query_scalar(
            "SELECT rank FROM todos WHERE rank < ? AND id != ? ORDER BY rank DESC LIMIT 1",
        )
        .bind(before.as_ref())
        .bind(Uuid::from(excluding).hyphenated())
        .fetch_optional(self.connection())
        .await
        .map_err(error::into_port_error)?;
        parse_rank(rank)
    }

    async fn global_rank_after(
        &mut self,
        after: &TodoRank,
        excluding: TodoId,
    ) -> Result<Option<TodoRank>, PortError> {
        let rank = sqlx::query_scalar(
            "SELECT rank FROM todos WHERE rank > ? AND id != ? ORDER BY rank LIMIT 1",
        )
        .bind(after.as_ref())
        .bind(Uuid::from(excluding).hyphenated())
        .fetch_optional(self.connection())
        .await
        .map_err(error::into_port_error)?;
        parse_rank(rank)
    }

    async fn next_active_id_in_status(
        &mut self,
        status: StatusKind,
        after: &TodoRank,
    ) -> Result<Option<TodoId>, PortError> {
        let id: Option<Hyphenated> = sqlx::query_scalar(
            "SELECT id FROM todos WHERE archived_at IS NULL AND deleted_at IS NULL
             AND (started_at IS NOT NULL) = ? AND (completed_at IS NOT NULL) = ?
             AND rank > ? ORDER BY rank LIMIT 1",
        )
        .bind(status != StatusKind::NotStarted)
        .bind(status == StatusKind::Done)
        .bind(after.as_ref())
        .fetch_optional(self.connection())
        .await
        .map_err(error::into_port_error)?;
        Ok(id.map(|id| id.into_uuid().into()))
    }

    async fn last_active_rank_in_status(
        &mut self,
        status: StatusKind,
    ) -> Result<Option<TodoRank>, PortError> {
        let rank = sqlx::query_scalar(
            "SELECT rank FROM todos WHERE archived_at IS NULL AND deleted_at IS NULL
             AND (started_at IS NOT NULL) = ? AND (completed_at IS NOT NULL) = ?
             ORDER BY rank DESC LIMIT 1",
        )
        .bind(status != StatusKind::NotStarted)
        .bind(status == StatusKind::Done)
        .fetch_optional(self.connection())
        .await
        .map_err(error::into_port_error)?;
        parse_rank(rank)
    }

    async fn load_undeleted(
        &mut self,
        id: TodoId,
    ) -> Result<Option<Todo<Undeleted, Status>>, PortError> {
        let row =
            sqlx::query_as::<_, TodoRow>("SELECT * FROM todos WHERE id = ? AND deleted_at IS NULL")
                .bind(Uuid::from(id).hyphenated())
                .fetch_optional(self.connection())
                .await
                .map_err(error::into_port_error)?;
        Ok(row.map(Todo::try_from).transpose()?)
    }

    async fn load_all_for(&mut self, assignee_id: AssigneeId) -> Result<Vec<Todo>, PortError> {
        let rows = sqlx::query_as::<_, TodoRow>(
            "SELECT * FROM todos WHERE assignee_id = ? ORDER BY created_at, id",
        )
        .bind(Uuid::from(assignee_id).hyphenated())
        .fetch_all(self.connection())
        .await
        .map_err(error::into_port_error)?;
        Ok(rows
            .into_iter()
            .map(Todo::try_from)
            .collect::<Result<_, _>>()?)
    }

    async fn save(&mut self, todo: &Todo) -> Result<Todo, PortError> {
        let row = TodoRow::from(todo);
        let stored = sqlx::query_as::<_, TodoRow>(
            "INSERT INTO todos (
                 id, title, description, assignee_id, due_at,
                 created_at, started_at, completed_at, archived_at, deleted_at, rank
             )
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 title = excluded.title,
                 description = excluded.description,
                 assignee_id = excluded.assignee_id,
                 due_at = excluded.due_at,
                 created_at = excluded.created_at,
                 started_at = excluded.started_at,
                 completed_at = excluded.completed_at,
                 archived_at = excluded.archived_at,
                 deleted_at = excluded.deleted_at,
                 rank = excluded.rank
             RETURNING *",
        )
        .bind(row.id)
        .bind(row.title)
        .bind(row.description)
        .bind(row.assignee_id)
        .bind(row.due_at)
        .bind(row.created_at)
        .bind(row.started_at)
        .bind(row.completed_at)
        .bind(row.archived_at)
        .bind(row.deleted_at)
        .bind(row.rank)
        .fetch_one(self.connection())
        .await
        .map_err(error::into_port_error)?;
        Ok(stored.try_into()?)
    }

    async fn has_undeleted_for(&mut self, assignee_id: AssigneeId) -> Result<bool, PortError> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM todos WHERE assignee_id = ? AND deleted_at IS NULL)",
        )
        .bind(Uuid::from(assignee_id).hyphenated())
        .fetch_one(self.connection())
        .await
        .map_err(error::into_port_error)
    }
}

#[cfg(test)]
#[path = "todo_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "todo_ordering_tests.rs"]
mod ordering_tests;
