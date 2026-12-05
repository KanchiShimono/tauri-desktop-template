use std::iter;

use app::app::App;
use app::assignee::list_active::UnvalidatedActiveAssigneeListQuery;
use app::pagination::UnvalidatedListQuery;
use domain::assignee::AssigneeNameError;
use domain::todo::TodoRank;
use jiff::Timestamp;
use sqlx::Connection;
use sqlx::Error;
use sqlx::SqliteConnection;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::sqlite::SqliteJournalMode;
use sqlx::sqlite::SqlitePoolOptions;
use uuid::Uuid;
use uuid::fmt::Hyphenated;

use crate::store;
use crate::store::AssigneeNameSearchKeyBackfillError;
use crate::store::MIGRATOR;
use crate::store::OpenError;
use crate::store::Store;
use crate::test_db;
use crate::timestamp::SqliteTimestamp;

const KEYSET: i64 = 20261202094420;

#[sqlx::test]
async fn todo_rank_migration_backfills_every_lifecycle_and_restores_the_legacy_schema() {
    const PREVIOUS: i64 = 20261203084421;
    const TODO_RANK: i64 = 20261205084925;

    async fn schema(db: &mut SqliteConnection) -> Vec<(String, Option<String>)> {
        sqlx::query_as("SELECT name, sql FROM sqlite_schema WHERE tbl_name = 'todos' ORDER BY name")
            .fetch_all(db)
            .await
            .expect("table constraints and indexes")
    }

    async fn assert_rows_preserved(db: &mut SqliteConnection) {
        let preserved: bool = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM todos) = 3907 AND NOT EXISTS (
                 SELECT * FROM original EXCEPT
                 SELECT id, title, description, assignee_id, due_at, created_at,
                        started_at, completed_at, archived_at, deleted_at FROM todos
             )",
        )
        .fetch_one(db)
        .await
        .expect("compare every legacy column");
        assert!(preserved);
    }

    let mut db = test_db::open().await;
    MIGRATOR
        .run_to(PREVIOUS, &mut db)
        .await
        .expect("legacy schema");
    let original_schema = schema(&mut db).await;
    let early = SqliteTimestamp::from(Timestamp::UNIX_EPOCH);
    let late = SqliteTimestamp::from(Timestamp::from_second(1).expect("later time"));
    let assignee = Uuid::nil().hyphenated();
    insert_legacy_assignee(&mut db, assignee, "Ada", None).await;
    sqlx::query(
        "WITH RECURSIVE rows(n) AS (VALUES(3906) UNION ALL SELECT n-1 FROM rows WHERE n > 0)
         INSERT INTO todos (id, title, description, assignee_id, due_at, created_at,
                            started_at, completed_at, archived_at, deleted_at)
         SELECT printf('00000000-0000-0000-0000-%012x', n), 'Card ' || n, 'Notes',
                CASE WHEN n % 2 = 0 THEN ?1 END, ?3, CASE WHEN n % 2 = 1 THEN ?2 ELSE ?3 END,
                CASE WHEN n % 3 != 0 THEN ?2 END, CASE WHEN n % 3 = 2 THEN ?3 END,
                CASE WHEN n % 7 = 0 THEN ?3 END, CASE WHEN n % 11 = 0 THEN ?3 END
         FROM rows ORDER BY n DESC",
    )
    .bind(assignee)
    .bind(early)
    .bind(late)
    .execute(&mut db)
    .await
    .expect("seed legacy todos");
    sqlx::query("CREATE TEMP TABLE original AS SELECT * FROM todos")
        .execute(&mut db)
        .await
        .expect("snapshot legacy rows");

    MIGRATOR
        .run_to(TODO_RANK, &mut db)
        .await
        .expect("apply todo_rank");
    assert_rows_preserved(&mut db).await;
    let keys: Vec<String> = sqlx::query_scalar("SELECT rank FROM todos ORDER BY created_at, id")
        .fetch_all(&mut db)
        .await
        .expect("ranks in legacy board order");
    assert_eq!(
        [0, 61, 62, 3905, 3906].map(|index: usize| keys[index].as_str()),
        ["a0", "az", "b00", "bzz", "c000"]
    );
    let expected = iter::successors(
        Some(TodoRank::between(None, None).expect("initial rank")),
        |previous| Some(TodoRank::between(Some(previous), None).expect("next integer key")),
    );
    assert!(
        keys.iter()
            .zip(expected)
            .all(|(key, rank)| key.parse() == Ok(rank))
    );
    MIGRATOR
        .undo(&mut db, PREVIOUS)
        .await
        .expect("revert todo_rank");
    assert_rows_preserved(&mut db).await;
    assert_eq!(schema(&mut db).await, original_schema);
}

#[sqlx::test]
async fn migration_enforces_timestamp_storage_and_is_reversible() {
    let mut db = test_db::migrated().await;
    let epoch = SqliteTimestamp::from(Timestamp::UNIX_EPOCH);
    let assignee = Uuid::nil().hyphenated();
    sqlx::query("INSERT INTO assignees (id, name, created_at) VALUES (?, 'Ada', ?)")
        .bind(assignee)
        .bind(epoch)
        .execute(&mut db)
        .await
        .expect("insert assignee");
    sqlx::query("INSERT INTO todos (id, title, assignee_id, created_at, rank) VALUES (?, 'Task', ?, ?, 'a0')")
        .bind(Uuid::max().hyphenated())
        .bind(assignee)
        .bind(epoch)
        .execute(&mut db)
        .await
        .expect("insert assigned todo");

    for (update, nullable) in [
        ("UPDATE assignees SET created_at = ?", false),
        ("UPDATE assignees SET deleted_at = ?", true),
        ("UPDATE todos SET created_at = ?", false),
        ("UPDATE todos SET due_at = ?", true),
        ("UPDATE todos SET started_at = ?, completed_at = NULL", true),
        (
            "UPDATE todos SET completed_at = ?, started_at = created_at",
            true,
        ),
        ("UPDATE todos SET archived_at = ?", true),
        ("UPDATE todos SET deleted_at = ?", true),
    ] {
        let null = sqlx::query(update)
            .bind(None::<SqliteTimestamp>)
            .execute(&mut db)
            .await;
        assert_eq!(null.is_ok(), nullable, "{update} with NULL: {null:?}");
        sqlx::query(update)
            .bind(epoch)
            .execute(&mut db)
            .await
            .expect(update);

        for (case, query) in [
            ("15-byte BLOB", sqlx::query(update).bind([0_u8; 15])),
            ("17-byte BLOB", sqlx::query(update).bind([0_u8; 17])),
            ("16-byte TEXT", sqlx::query(update).bind("0123456789abcdef")),
        ] {
            let result = query.execute(&mut db).await;
            assert!(
                matches!(result, Err(Error::Database(_))),
                "{update} with {case}: {result:?}"
            );
        }
    }

    MIGRATOR
        .undo(&mut db, 0)
        .await
        .expect("revert populated schema");
    let remaining: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE name IN ('assignees', 'todos')",
    )
    .fetch_one(&mut db)
    .await
    .expect("inspect reverted schema");
    assert_eq!(remaining, 0);
    MIGRATOR.run(&mut db).await.expect("reapply migrations");
}

#[sqlx::test]
async fn the_keyset_migration_preserves_existing_rows_and_restores_the_old_index() {
    const INITIAL: i64 = 20261123013613;
    let mut db = test_db::open().await;
    MIGRATOR
        .run_to(INITIAL, &mut db)
        .await
        .expect("initial schema");
    let created_at = SqliteTimestamp::from(Timestamp::from_nanosecond(-1).expect("valid time"));
    let archived_at = SqliteTimestamp::from(Timestamp::from_nanosecond(1).expect("valid time"));
    sqlx::query("INSERT INTO assignees (id, name, created_at) VALUES (?, 'Ada', ?)")
        .bind(Uuid::nil().hyphenated())
        .bind(created_at)
        .execute(&mut db)
        .await
        .expect("insert assignee");
    sqlx::query(
        "INSERT INTO todos (id, title, assignee_id, created_at, archived_at)
         VALUES (?, 'Task', ?, ?, ?)",
    )
    .bind(Uuid::max().hyphenated())
    .bind(Uuid::nil().hyphenated())
    .bind(created_at)
    .bind(archived_at)
    .execute(&mut db)
    .await
    .expect("insert archived todo");

    for upgraded in [true, false, true] {
        if upgraded {
            MIGRATOR
                .run_to(KEYSET, &mut db)
                .await
                .expect("apply keyset migration");
        } else {
            MIGRATOR
                .undo(&mut db, INITIAL)
                .await
                .expect("revert keyset migration");
        }
        for (index, present, keys) in [
            (
                "idx_assignees_active_created_id",
                upgraded,
                &["created_at ASC", "id ASC"][..],
            ),
            (
                "idx_todos_undeleted_archived_id",
                upgraded,
                &["archived_at DESC", "id DESC"][..],
            ),
            (
                "idx_todos_undeleted_archived_at",
                !upgraded,
                &["archived_at ASC"][..],
            ),
        ] {
            let columns: Vec<String> = sqlx::query_scalar(
                r#"SELECT name || CASE "desc" WHEN 1 THEN ' DESC' ELSE ' ASC' END
                   FROM pragma_index_xinfo(?) WHERE "key" = 1 ORDER BY seqno"#,
            )
            .bind(index)
            .fetch_all(&mut db)
            .await
            .expect("inspect index keys");
            let expected = if present { keys } else { &[] };
            assert_eq!(columns, expected, "{index}, upgraded={upgraded}");
        }
        let rows: Vec<(String, String, SqliteTimestamp, SqliteTimestamp)> = sqlx::query_as(
            "SELECT t.title, a.name, a.created_at, t.archived_at FROM todos t
             LEFT JOIN assignees a ON a.id = t.assignee_id AND a.deleted_at IS NULL
             WHERE t.deleted_at IS NULL AND t.archived_at IS NOT NULL",
        )
        .fetch_all(&mut db)
        .await
        .expect("read joined legacy rows");
        assert_eq!(
            rows,
            [("Task".into(), "Ada".into(), created_at, archived_at)]
        );
    }
}

async fn insert_legacy_assignee(
    db: &mut SqliteConnection,
    id: Hyphenated,
    name: &str,
    deleted_at: Option<SqliteTimestamp>,
) {
    sqlx::query("INSERT INTO assignees (id, name, created_at, deleted_at) VALUES (?, ?, ?, ?)")
        .bind(id)
        .bind(name)
        .bind(SqliteTimestamp::from(Timestamp::UNIX_EPOCH))
        .bind(deleted_at)
        .execute(db)
        .await
        .expect("insert legacy assignee");
}

async fn assert_keyset_schema(db: &mut SqliteConnection) {
    let version: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(&mut *db)
        .await
        .expect("current migration");
    assert_eq!(version, KEYSET);
    let columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('assignees') ORDER BY cid")
            .fetch_all(&mut *db)
            .await
            .expect("assignee columns");
    assert_eq!(columns, ["id", "name", "created_at", "deleted_at"]);
    let index: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE name = 'idx_assignees_missing_name_search_key'",
    )
    .fetch_one(&mut *db)
    .await
    .expect("search index");
    assert_eq!(index, 0);
}

async fn open_legacy_database(options: &SqliteConnectOptions) -> SqliteConnection {
    let mut db = SqliteConnection::connect_with(options)
        .await
        .expect("open legacy database");
    MIGRATOR
        .run_to(KEYSET, &mut db)
        .await
        .expect("apply keyset schema");
    db
}

async fn assert_legacy_assignee_is_searchable(store: &Store, id: Hyphenated) {
    let app = App::new(store.clone(), (), ());
    let page = app
        .list_active_assignees(UnvalidatedActiveAssigneeListQuery {
            search_query: Some("山田太郎".into()),
            pagination: UnvalidatedListQuery {
                limit: 10,
                cursor: None,
            },
        })
        .await
        .expect("search upgraded data");
    let identities: Vec<_> = page
        .items()
        .iter()
        .map(|person| (person.id(), person.name()))
        .collect();
    assert_eq!(identities, [(id.into_uuid(), "山田　太郎")]);
    assert_eq!(page.next_cursor(), None);
}

#[sqlx::test(migrations = false)]
async fn opening_a_legacy_database_backfills_names_and_preserves_todo_assignments(
    _pool_options: SqlitePoolOptions,
    options: SqliteConnectOptions,
) {
    let mut db = open_legacy_database(&options).await;
    let active = Uuid::from_u128(1).hyphenated();
    let deleted = Uuid::from_u128(2).hyphenated();
    let epoch = Timestamp::UNIX_EPOCH.into();
    insert_legacy_assignee(&mut db, active, "山田　太郎", None).await;
    insert_legacy_assignee(&mut db, deleted, "山田 太郎", Some(epoch)).await;
    sqlx::query("INSERT INTO todos (id, title, assignee_id, created_at) VALUES (?, 'Task', ?, ?)")
        .bind(Uuid::max().hyphenated())
        .bind(active)
        .bind(epoch)
        .execute(&mut db)
        .await
        .expect("insert assigned todo");

    // Initial upgrade, normal reopen, and a fresh upgrade after reverting just this migration.
    for revert_first in [false, false, true] {
        if revert_first {
            MIGRATOR
                .undo(&mut db, KEYSET)
                .await
                .expect("revert name search");
            assert_keyset_schema(&mut db).await;
        }
        let store = Store::open(options.get_filename())
            .await
            .expect("open application store");
        let keys: Vec<(Hyphenated, String, String)> =
            sqlx::query_as("SELECT id, name, name_search_key FROM assignees ORDER BY id")
                .fetch_all(store.pool())
                .await
                .expect("all keys");
        assert_eq!(
            keys,
            [
                (active, "山田　太郎".into(), "山田太郎".into()),
                (deleted, "山田 太郎".into(), "山田太郎".into()),
            ]
        );
        let assignment: (Hyphenated, String) = sqlx::query_as(
            "SELECT t.assignee_id, a.name FROM todos t
             JOIN assignees a ON a.id = t.assignee_id WHERE t.id = ?",
        )
        .bind(Uuid::max().hyphenated())
        .fetch_one(store.pool())
        .await
        .expect("todo assignment");
        assert_eq!(assignment, (active, "山田　太郎".into()));

        assert_legacy_assignee_is_searchable(&store, active).await;
        store.pool().close().await;
    }
}

#[sqlx::test(migrations = false)]
async fn two_stores_initializing_the_same_legacy_database_can_both_search_it(
    pool_options: SqlitePoolOptions,
    options: SqliteConnectOptions,
) {
    let options = options.journal_mode(SqliteJournalMode::Wal);
    let mut db = open_legacy_database(&options).await;
    let id = Uuid::from_u128(1).hyphenated();
    insert_legacy_assignee(&mut db, id, "山田　太郎", None).await;

    let pool_options = pool_options.max_connections(1).test_before_acquire(false);
    let connect = async || {
        pool_options
            .clone()
            .connect_with(options.clone())
            .await
            .expect("connect to legacy database")
    };
    let first = connect().await;
    let second = connect().await;
    let lock = db
        .begin_with("BEGIN IMMEDIATE")
        .await
        .expect("hold write lock");
    // Poll both initializers on connected pools before releasing the setup connection's lock.
    let (first, second, released) = tokio::join!(
        biased;
        Store::from_pool(first),
        Store::from_pool(second),
        lock.commit(),
    );
    released.expect("release write lock");

    for opened in [first, second] {
        let store = opened.expect("initialize store");
        assert_legacy_assignee_is_searchable(&store, id).await;
        store.pool().close().await;
    }
}

#[sqlx::test]
async fn a_bad_legacy_name_rolls_back_the_schema_history_and_earlier_batches() {
    let mut db = test_db::open().await;
    MIGRATOR
        .run_to(KEYSET, &mut db)
        .await
        .expect("apply keyset schema");
    for id in 1..=256 {
        insert_legacy_assignee(&mut db, Uuid::from_u128(id).hyphenated(), "José", None).await;
    }
    let invalid = Uuid::from_u128(257).hyphenated();
    insert_legacy_assignee(&mut db, invalid, "　", None).await;

    let result = store::initialize(&mut db).await;
    assert!(matches!(
        result,
        Err(OpenError::Backfill(AssigneeNameSearchKeyBackfillError::InvalidName {
            id,
            source: AssigneeNameError::Blank,
        })) if id == invalid
    ));
    assert_keyset_schema(&mut db).await;
    let counts: (i64, i64) = sqlx::query_as("SELECT count(*), sum(name = 'José') FROM assignees")
        .fetch_one(&mut db)
        .await
        .expect("original rows");
    assert_eq!(counts, (257, 256));

    sqlx::query("UPDATE assignees SET name = 'Renée' WHERE id = ?")
        .bind(invalid)
        .execute(&mut db)
        .await
        .expect("repair legacy name");
    store::initialize(&mut db)
        .await
        .expect("retry the complete upgrade");
    let counts: (i64, i64) = sqlx::query_as(
        "SELECT sum(name_search_key = 'jose'), sum(name_search_key = 'renee') FROM assignees",
    )
    .fetch_one(&mut db)
    .await
    .expect("all rebuilt keys");
    assert_eq!(counts, (256, 1));
}
