use app::port::assignee::NameSearchKey;
use domain::assignee::AssigneeName;
use domain::assignee::AssigneeNameError;
use sqlx::SqliteConnection;
use thiserror::Error;
use uuid::fmt::Hyphenated;

#[derive(Debug, Error)]
pub enum AssigneeNameSearchKeyBackfillError {
    #[error("failed to read or update assignee search keys")]
    Sql(#[from] sqlx::Error),
    #[error("invalid name for assignee {id}")]
    InvalidName {
        id: Hyphenated,
        #[source]
        source: AssigneeNameError,
    },
}

fn key_for_row(
    (id, name): (Hyphenated, String),
) -> Result<(Hyphenated, NameSearchKey), AssigneeNameSearchKeyBackfillError> {
    let name: AssigneeName = name
        .parse()
        .map_err(|source| AssigneeNameSearchKeyBackfillError::InvalidName { id, source })?;
    Ok((id, (&name).into()))
}

pub(crate) async fn backfill(
    conn: &mut SqliteConnection,
) -> Result<(), AssigneeNameSearchKeyBackfillError> {
    loop {
        let rows = sqlx::query_as(
            "SELECT id, name FROM assignees WHERE name_search_key IS NULL ORDER BY id LIMIT 256",
        )
        .fetch_all(&mut *conn)
        .await?;
        if rows.is_empty() {
            return Ok(());
        }
        for row in rows {
            let (id, key) = key_for_row(row)?;
            // Require one updated row so a failed update cannot repeat the same batch forever.
            sqlx::query(
                "UPDATE assignees SET name_search_key = ?1
                 WHERE id = ?2 AND name_search_key IS NULL RETURNING id",
            )
            .bind(key.as_ref())
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
        }
    }
}
