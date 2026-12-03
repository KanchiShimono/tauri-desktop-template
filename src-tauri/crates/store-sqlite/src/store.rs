use std::io;
use std::path::Path;

use sqlx::Connection;
use sqlx::SqliteConnection;
use sqlx::SqlitePool;
use sqlx::migrate;
use sqlx::migrate::MigrateError;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::sqlite::SqliteJournalMode;
use sqlx::sqlite::SqlitePoolOptions;
use thiserror::Error;
use tokio::fs;

use crate::assignee_search_migration;
pub use crate::assignee_search_migration::AssigneeNameSearchKeyBackfillError;

pub(crate) static MIGRATOR: Migrator = migrate!();

#[derive(Clone, Debug)]
pub struct Store(SqlitePool);

#[derive(Debug, Error)]
pub enum OpenError {
    #[error("failed to create the database directory")]
    CreateDir(#[source] io::Error),
    #[error("failed to open the database")]
    Connect(#[source] sqlx::Error),
    #[error("failed to initialize the database")]
    Initialize(#[source] sqlx::Error),
    #[error("failed to migrate the database")]
    Migrate(#[source] MigrateError),
    #[error("failed to initialize assignee search keys")]
    Backfill(#[source] AssigneeNameSearchKeyBackfillError),
}

pub(crate) async fn initialize(conn: &mut SqliteConnection) -> Result<(), OpenError> {
    let mut tx = conn
        .begin_with("BEGIN IMMEDIATE")
        .await
        .map_err(OpenError::Initialize)?;
    MIGRATOR.run(&mut *tx).await.map_err(OpenError::Migrate)?;
    assignee_search_migration::backfill(&mut tx)
        .await
        .map_err(OpenError::Backfill)?;
    tx.commit().await.map_err(OpenError::Initialize)
}

impl Store {
    pub async fn open(path: &Path) -> Result<Self, OpenError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)
                .await
                .map_err(OpenError::CreateDir)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal);
        let pool = SqlitePoolOptions::new()
            .connect_with(options)
            .await
            .map_err(OpenError::Connect)?;
        Self::from_pool(pool).await
    }

    pub(crate) async fn from_pool(pool: SqlitePool) -> Result<Self, OpenError> {
        let mut conn = pool.acquire().await.map_err(OpenError::Connect)?;
        initialize(&mut conn).await?;
        Ok(Self(pool))
    }

    pub(crate) const fn pool(&self) -> &SqlitePool {
        &self.0
    }
}
