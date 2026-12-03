#[cfg(test)]
use sqlx::Connection;
#[cfg(test)]
use sqlx::SqliteConnection;
use sqlx::sqlite::SqlitePoolOptions;

#[cfg(test)]
use crate::store;
use crate::store::Store;

#[cfg(test)]
pub(crate) async fn open() -> SqliteConnection {
    SqliteConnection::connect("sqlite::memory:")
        .await
        .expect("open in-memory SQLite database")
}

#[cfg(test)]
pub(crate) async fn migrated() -> SqliteConnection {
    let mut db = open().await;
    store::initialize(&mut db)
        .await
        .expect("initialize database");
    db
}

/// Creates a migrated in-memory store for tests.
///
/// # Panics
/// Panics if the database cannot be opened or migrated.
#[expect(
    clippy::expect_used,
    reason = "Database setup failures must fail the calling test."
)]
pub async fn store() -> Store {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory SQLite pool");
    Store::from_pool(pool).await.expect("initialize test store")
}

#[cfg(test)]
#[path = "test_db_tests.rs"]
mod tests;
