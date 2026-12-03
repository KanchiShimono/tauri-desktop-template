use domain::assignee::AssigneeNameError;
use jiff::Timestamp;
use sqlx::Error;
use sqlx::SqliteConnection;
use uuid::Uuid;
use uuid::fmt::Hyphenated;

use crate::store;
use crate::store::AssigneeNameSearchKeyBackfillError;
use crate::store::MIGRATOR;
use crate::store::OpenError;
use crate::test_db;
use crate::timestamp::SqliteTimestamp;

const KEYSET: i64 = 20261202094420;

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
    sqlx::query("INSERT INTO todos (id, title, assignee_id, created_at) VALUES (?, 'Task', ?, ?)")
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
