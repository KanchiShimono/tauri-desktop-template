use app::assignee::list_active::ActiveAssigneeListQuery;
use app::pagination::AssigneeCursor;
use app::pagination::Page;
use app::port::PortError;
use app::port::assignee::NameSearchKey;
use app::port::assignee::Query;
use app::port::assignee::Repository;
use domain::assignee::Active;
use domain::assignee::Assignee;
use domain::assignee::AssigneeByLifecycle;
use domain::assignee::AssigneeId;
use domain::assignee::AssigneeNameError;
use domain::assignee::Lifecycle;
use sqlx::FromRow;
use thiserror::Error;
use uuid::Uuid;
use uuid::fmt::Hyphenated;

use crate::error;
use crate::store::Store;
use crate::timestamp::SqliteTimestamp;
use crate::unit_of_work::UnitOfWork;

#[derive(FromRow)]
struct AssigneeRow {
    id: Hyphenated,
    name: String,
    created_at: SqliteTimestamp,
    deleted_at: Option<SqliteTimestamp>,
}

impl From<&Assignee> for AssigneeRow {
    fn from(assignee: &Assignee) -> Self {
        Self {
            id: Uuid::from(assignee.id()).hyphenated(),
            name: assignee.name().as_ref().into(),
            created_at: assignee.created_at().into(),
            deleted_at: match assignee.lifecycle() {
                Lifecycle::Active(_) => None,
                Lifecycle::Deleted(deleted) => Some(deleted.deleted_at().into()),
            },
        }
    }
}

impl TryFrom<AssigneeRow> for Assignee {
    type Error = AssigneeRowError;

    fn try_from(row: AssigneeRow) -> Result<Self, Self::Error> {
        let assignee = Assignee::new(
            row.id.into_uuid().into(),
            row.name.parse()?,
            row.created_at.into(),
        );
        Ok(match row.deleted_at {
            None => assignee.into_any(),
            Some(deleted_at) => assignee.delete(deleted_at.into()).into_any(),
        })
    }
}

impl TryFrom<AssigneeRow> for Assignee<Active> {
    type Error = AssigneeRowError;

    fn try_from(row: AssigneeRow) -> Result<Self, Self::Error> {
        let assignee = Assignee::try_from(row)?;
        match AssigneeByLifecycle::from(assignee) {
            AssigneeByLifecycle::Active(assignee) => Ok(assignee),
            AssigneeByLifecycle::Deleted(_) => Err(AssigneeRowError::UnexpectedLifecycle),
        }
    }
}

#[derive(Debug, Error)]
enum AssigneeRowError {
    #[error("invalid assignee name")]
    InvalidName(#[from] AssigneeNameError),
    #[error("lifecycle does not match the query")]
    UnexpectedLifecycle,
}

impl From<AssigneeRowError> for PortError {
    fn from(source: AssigneeRowError) -> Self {
        Self::Backend(Box::new(source))
    }
}

const LIST_ACTIVE_FIRST: &str = "SELECT id, name, created_at, deleted_at FROM assignees
    WHERE deleted_at IS NULL
    ORDER BY created_at ASC, id ASC LIMIT ?1";

const LIST_ACTIVE_AFTER: &str = "SELECT id, name, created_at, deleted_at FROM assignees
    WHERE deleted_at IS NULL AND (created_at, id) > (?1, ?2)
    ORDER BY created_at ASC, id ASC LIMIT ?3";

const LIST_ACTIVE_MATCHING_FIRST: &str = "SELECT id, name, created_at, deleted_at FROM assignees
    WHERE deleted_at IS NULL AND instr(name_search_key, ?1) > 0
    ORDER BY created_at ASC, id ASC LIMIT ?2";

const LIST_ACTIVE_MATCHING_AFTER: &str = "SELECT id, name, created_at, deleted_at FROM assignees
    WHERE deleted_at IS NULL AND instr(name_search_key, ?1) > 0
      AND (created_at, id) > (?2, ?3)
    ORDER BY created_at ASC, id ASC LIMIT ?4";

impl Query for Store {
    async fn find(&self, id: AssigneeId) -> Result<Option<Assignee>, PortError> {
        let row = sqlx::query_as::<_, AssigneeRow>(
            "SELECT id, name, created_at, deleted_at FROM assignees WHERE id = ?",
        )
        .bind(Uuid::from(id).hyphenated())
        .fetch_optional(self.pool())
        .await
        .map_err(error::into_port_error)?;
        Ok(row.map(Assignee::try_from).transpose()?)
    }

    async fn list_active(
        &self,
        query: ActiveAssigneeListQuery,
    ) -> Result<Page<Assignee<Active>, AssigneeCursor>, PortError> {
        let page = query.pagination();
        let statement = match (query.search_query(), page.cursor()) {
            (None, None) => sqlx::query_as(LIST_ACTIVE_FIRST),
            (None, Some(cursor)) => sqlx::query_as(LIST_ACTIVE_AFTER)
                .bind(SqliteTimestamp::from(cursor.created_at()))
                .bind(Uuid::from(cursor.id()).hyphenated()),
            (Some(key), None) => sqlx::query_as(LIST_ACTIVE_MATCHING_FIRST).bind(key.as_ref()),
            (Some(key), Some(cursor)) => sqlx::query_as(LIST_ACTIVE_MATCHING_AFTER)
                .bind(key.as_ref())
                .bind(SqliteTimestamp::from(cursor.created_at()))
                .bind(Uuid::from(cursor.id()).hyphenated()),
        };
        let rows: Vec<AssigneeRow> = statement
            .bind(i64::from(page.limit().get_with_lookahead()))
            .fetch_all(self.pool())
            .await
            .map_err(error::into_port_error)?;
        let assignees = rows
            .into_iter()
            .map(Assignee::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page::from_lookahead(page.limit(), assignees))
    }
}

impl Repository for UnitOfWork {
    async fn load_active(&mut self, id: AssigneeId) -> Result<Option<Assignee<Active>>, PortError> {
        let row = sqlx::query_as::<_, AssigneeRow>(
            "SELECT id, name, created_at, deleted_at FROM assignees WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(Uuid::from(id).hyphenated())
        .fetch_optional(self.connection())
        .await
        .map_err(error::into_port_error)?;
        Ok(row.map(Assignee::try_from).transpose()?)
    }

    async fn save(&mut self, assignee: &Assignee) -> Result<Assignee, PortError> {
        let row = AssigneeRow::from(assignee);
        let key = NameSearchKey::from(assignee.name());
        let stored = sqlx::query_as::<_, AssigneeRow>(
            "INSERT INTO assignees (id, name, created_at, deleted_at, name_search_key)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 name = excluded.name,
                 name_search_key = excluded.name_search_key,
                 created_at = excluded.created_at,
                 deleted_at = excluded.deleted_at
             RETURNING id, name, created_at, deleted_at",
        )
        .bind(row.id)
        .bind(row.name)
        .bind(row.created_at)
        .bind(row.deleted_at)
        .bind(key.as_ref())
        .fetch_one(self.connection())
        .await
        .map_err(error::into_port_error)?;
        Ok(stored.try_into()?)
    }
}

#[cfg(test)]
#[path = "assignee_tests.rs"]
mod tests;
