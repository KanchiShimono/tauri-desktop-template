use app::app::App;
use app::assignee::delete::AssignedTodoPolicy;
use app::assignee::delete::UnvalidatedDeleteAssigneeInput;
use app::assignee::rename::UnvalidatedRenameAssigneeInput;
use app::clock::SystemClock;
use app::id::UuidV7Generator;
use app::pagination::ArchivedTodoCursor;
use app::pagination::ListQuery;
use app::pagination::PageLimit;
use app::port;
use app::port::PortError;
use app::port::UnitOfWork;
use app::port::UnitOfWorkFactory;
use app::port::todo::Query;
use app::port::todo::Repository;
use app::todo::view::TodoReadLifecycle;
use app::todo::view::TodoReadView;
use domain::assignee;
use domain::assignee::Assignee;
use domain::todo;
use domain::todo::NotStarted;
use domain::todo::Status;
use domain::todo::StatusState;
use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::store::Store;
use crate::test_db;
use crate::timestamp::SqliteTimestamp;
use crate::todo::TodoRow;
use crate::todo::TodoRowError;

fn at(second: i64) -> Timestamp {
    Timestamp::new(second, 123_456_789).expect("valid timestamp")
}

fn new_todo() -> Todo<todo::Active, NotStarted> {
    Todo::new(
        Uuid::max().into(),
        "Review invoice".parse().expect("valid title"),
        None,
        None,
        None,
        at(0).into(),
        "a1".parse().expect("valid rank"),
    )
}

fn assert_lifecycle_round_trips<S: StatusState>(
    active: Todo<todo::Active, S>,
    started_at: Option<Timestamp>,
    completed_at: Option<Timestamp>,
) {
    let archived_at = at(3).into();
    let deleted_at = at(4);
    let archived = active.clone().archive(archived_at);
    for (todo, archived_at, deleted_at) in [
        (active.clone().into_any(), None, None),
        (archived.clone().into_any(), Some(archived_at), None),
        (active.delete(deleted_at).into_any(), None, Some(deleted_at)),
        (
            archived.delete(deleted_at).into_any(),
            Some(archived_at),
            Some(deleted_at),
        ),
    ] {
        let row = TodoRow::from(&todo);
        assert_eq!(row.started_at, started_at.map(Into::into));
        assert_eq!(row.completed_at, completed_at.map(Into::into));
        assert_eq!(row.archived_at, archived_at.map(Into::into));
        assert_eq!(row.deleted_at, deleted_at.map(Into::into));
        let restored: Todo = row.try_into().expect("valid todo row");
        assert_eq!(restored, todo);
    }
}

#[test]
fn each_status_round_trips_through_each_lifecycle() {
    let todo = new_todo();
    assert_lifecycle_round_trips(todo.clone(), None, None);

    // The domain preserves recorded timestamps even if the clock moved backwards.
    let started_at = at(2);
    let completed_at = at(1);
    let assignee = Assignee::new(
        Uuid::nil().into(),
        "Ada".parse().expect("valid name"),
        at(0).into(),
    );
    let in_progress = todo
        .change_description(Some("  Check totals\n".parse().expect("valid description")))
        .reassign(&assignee)
        .change_due_at(Some(at(5).into()))
        .start(started_at.into());
    assert_lifecycle_round_trips(in_progress.clone(), Some(started_at), None);
    assert_lifecycle_round_trips(
        in_progress.complete(completed_at.into()),
        Some(started_at),
        Some(completed_at),
    );
}

#[sqlx::test]
async fn stored_timestamps_sort_and_filter_chronologically() {
    let mut db = test_db::migrated().await;
    let start = Timestamp::from_second(13).expect("13 seconds");
    let middle = Timestamp::new(13, 100_000_000).expect("13.1 seconds");
    let end = Timestamp::new(13, 120_000_000).expect("13.12 seconds");
    let times = [
        Timestamp::MIN,
        Timestamp::from_nanosecond(-1).expect("one nanosecond before the epoch"),
        Timestamp::UNIX_EPOCH,
        start,
        middle,
        end,
        Timestamp::MAX,
    ]
    .map(SqliteTimestamp::from);
    for (index, time) in times.into_iter().enumerate().rev() {
        sqlx::query(
            "INSERT INTO todos (id, title, created_at, archived_at, rank) VALUES (?1, 'Test', ?2, ?2, ?3)",
        )
        .bind(Uuid::from_u128(index as u128).hyphenated())
        .bind(time)
        .bind(format!("a{index}"))
        .execute(&mut db)
        .await
        .expect("insert timestamp");
    }

    let ordered: Vec<SqliteTimestamp> =
        sqlx::query_scalar("SELECT created_at FROM todos ORDER BY created_at")
            .fetch_all(&mut db)
            .await
            .expect("sort stored timestamps");
    assert_eq!(ordered, times);

    let selected: Vec<SqliteTimestamp> = sqlx::query_scalar(
        "SELECT archived_at FROM todos
         WHERE deleted_at IS NULL AND archived_at >= ? AND archived_at < ?
         ORDER BY archived_at",
    )
    .bind(SqliteTimestamp::from(start))
    .bind(SqliteTimestamp::from(end))
    .fetch_all(&mut db)
    .await
    .expect("select half-open range");
    assert_eq!(selected, [start, middle].map(SqliteTimestamp::from));
}

#[test]
fn blank_stored_description_round_trips_as_null() {
    let mut row = TodoRow::from(&new_todo().into_any());
    row.description = Some(" \t\n".into());
    let restored: Todo = row.try_into().expect("blank description is optional");
    assert!(restored.description().is_none());
    let stored = TodoRow::from(&restored);
    assert_eq!(stored.description, None);
}

#[test]
fn completion_requires_a_start_time() {
    let mut row = TodoRow::from(&new_todo().into_any());
    row.completed_at = Some(at(2).into());
    let result: Result<Todo, _> = row.try_into();
    assert!(matches!(result, Err(TodoRowError::CompletedWithoutStart)));
}

#[test]
fn a_row_outside_the_queried_lifecycle_is_a_backend_failure() {
    let deleted = new_todo().delete(at(1)).into_any();
    let result = Todo::<todo::Active, Status>::try_from(TodoRow::from(&deleted));
    let error = result.expect_err("a deleted row is not active");
    assert!(matches!(error, TodoRowError::UnexpectedLifecycle));
    assert!(matches!(PortError::from(error), PortError::Backend(_)));
}

fn new_assignee(id: u128) -> Assignee<assignee::Active> {
    Assignee::new(
        Uuid::from_u128(id).into(),
        "Ada".parse().expect("valid name"),
        at(0).into(),
    )
}

fn todo_created_at(id: u128, created_at: Timestamp) -> Todo<todo::Active, NotStarted> {
    Todo::new(
        Uuid::from_u128(id).into(),
        "Review invoice".parse().expect("valid title"),
        None,
        None,
        None,
        created_at.into(),
        format!("b{id:02}").parse().expect("valid rank"),
    )
}

async fn save_assignee(store: &Store, assignee: &Assignee<assignee::Active>) {
    let mut uow = store.begin().await.expect("begin");
    port::assignee::Repository::save(&mut uow, &assignee.clone().into_any())
        .await
        .expect("save assignee");
    uow.commit().await.expect("commit");
}

async fn save(store: &Store, todo: &Todo) -> Todo {
    let mut uow = store.begin().await.expect("begin");
    let saved = uow.save(todo).await.expect("save");
    uow.commit().await.expect("commit");
    saved
}

fn todo_ids(todos: &[TodoReadView<impl TodoReadLifecycle>]) -> Vec<u128> {
    todos.iter().map(|todo| todo.id().as_u128()).collect()
}

#[sqlx::test]
async fn a_saved_todo_is_found_by_its_id_and_saving_again_replaces_every_column() {
    let store = test_db::store().await;
    let ada = new_assignee(100);
    save_assignee(&store, &ada).await;
    let saves = [
        todo_created_at(1, at(6))
            .rename("Approve invoice".parse().expect("valid title"))
            .change_description(Some("Check totals".parse().expect("valid description")))
            .reassign(&ada)
            .change_due_at(Some(at(5).into()))
            .start(at(1).into())
            .complete(at(2).into())
            .archive(at(3).into())
            .delete(at(4))
            .into_any(),
        todo_created_at(1, at(0)).into_any(),
    ];

    for todo in saves {
        assert_eq!(save(&store, &todo).await, todo);
        let expected = <TodoReadView>::new(&todo, todo.assignee_id().map(|_| ada.name()))
            .expect("consistent assignment");
        assert_eq!(store.find(todo.id()).await.expect("query"), Some(expected));
    }
    let other = Uuid::from_u128(2).into();
    assert_eq!(store.find(other).await.expect("query"), None);
}

#[sqlx::test]
async fn only_an_undeleted_todo_is_loaded() {
    let store = test_db::store().await;
    let active = todo_created_at(1, at(0)).into_any();
    let archived = todo_created_at(2, at(0)).archive(at(1).into()).into_any();
    let deleted = todo_created_at(3, at(0)).delete(at(1)).into_any();
    for todo in [&active, &archived, &deleted] {
        save(&store, todo).await;
    }

    let mut uow = store.begin().await.expect("begin");
    for todo in [active, archived] {
        let loaded = uow.load_undeleted(todo.id()).await.expect("load");
        assert_eq!(loaded.map(Todo::into_any), Some(todo));
    }
    assert_eq!(uow.load_undeleted(deleted.id()).await.expect("load"), None);
}

#[sqlx::test]
async fn the_active_board_lists_only_active_todos_across_columns_in_rank_order() {
    let store = test_db::store().await;
    let mut uow = store.begin().await.expect("begin");
    for todo in [
        todo_created_at(3, at(1))
            .reorder("a1".parse().expect("rank"))
            .start(at(2).into())
            .into_any(),
        todo_created_at(1, at(2)).into_any(),
        todo_created_at(2, at(1)).into_any(),
        todo_created_at(4, at(0)).archive(at(1).into()).into_any(),
        todo_created_at(5, at(0)).delete(at(1)).into_any(),
    ] {
        uow.save(&todo).await.expect("save todo");
    }
    uow.commit().await.expect("commit");

    let todos = store.list_active().await.expect("query active todos");
    assert_eq!(todo_ids(&todos), [3, 1, 2]);
}

#[sqlx::test]
async fn archived_todos_are_paged_from_the_latest_archive_with_the_id_as_tie_breaker() {
    let store = test_db::store().await;
    let [newest, boundary, next, oldest] = [(1, 2), (5, 1), (2, 1), (8, 0)]
        .map(|(id, second)| todo_created_at(id, at(0)).archive(at(second).into()));
    for todo in [&oldest, &next, &boundary, &newest] {
        save(&store, &todo.clone().into_any()).await;
    }
    save(&store, &todo_created_at(4, at(0)).into_any()).await;
    let deleted = todo_created_at(6, at(0))
        .archive(at(3).into())
        .delete(at(4));
    save(&store, &deleted.into_any()).await;

    let first = store
        .list_archived(ListQuery::new(PageLimit::try_from(2).expect("limit"), None))
        .await
        .expect("first page");
    assert_eq!(todo_ids(first.items()), [1, 5]);
    let first_cursor = first.next_cursor().copied();
    assert_eq!(
        first_cursor,
        Some(ArchivedTodoCursor::from(&first.items()[1]))
    );

    let restored = boundary.unarchive();
    save(&store, &restored.clone().into_any()).await;
    let one = PageLimit::try_from(1).expect("limit");
    let second_query = ListQuery::new(one, first_cursor);
    let second = store
        .list_archived(second_query)
        .await
        .expect("continue after restore");
    assert_eq!(todo_ids(second.items()), [2]);
    let second_cursor = second.next_cursor().copied();
    assert_eq!(
        second_cursor,
        Some(ArchivedTodoCursor::from(&second.items()[0]))
    );

    save(&store, &restored.archive(at(4).into()).into_any()).await;
    assert_eq!(
        store
            .list_archived(second_query)
            .await
            .expect("continue after rearchive"),
        second
    );
    let refreshed = store
        .list_archived(ListQuery::new(PageLimit::default(), None))
        .await
        .expect("refresh");
    assert_eq!(refreshed.items()[0].id(), Uuid::from_u128(5));

    let last_query = ListQuery::new(one, second_cursor);
    let last = store.list_archived(last_query).await.expect("third page");
    assert_eq!(todo_ids(last.items()), [8]);
    assert_eq!(last.next_cursor(), None);

    save(&store, &oldest.delete(at(5)).into_any()).await;
    let empty = store
        .list_archived(last_query)
        .await
        .expect("continue after deletion");
    assert!(empty.items().is_empty());
    assert_eq!(empty.next_cursor(), None);
}

#[sqlx::test]
async fn todo_queries_show_renamed_assignees_and_cleared_assignments() {
    fn assignment(view: &TodoReadView<impl TodoReadLifecycle>) -> (u128, Option<(u128, &str)>) {
        let assignee = view
            .assignee()
            .map(|summary| (summary.id().as_u128(), summary.name()));
        (view.id().as_u128(), assignee)
    }

    let store = test_db::store().await;
    let [ada, grace, lin] = [(100, "Ada"), (101, "Grace"), (102, "Lin")].map(|(id, name)| {
        Assignee::new(
            Uuid::from_u128(id).into(),
            name.parse().expect("valid name"),
            at(0).into(),
        )
    });
    for (active_id, archived_id, assignee) in [(1, 4, &ada), (2, 5, &grace), (3, 6, &lin)] {
        save_assignee(&store, assignee).await;
        let active = todo_created_at(active_id, at(0)).reassign(assignee);
        let archived = todo_created_at(archived_id, at(0))
            .reassign(assignee)
            .archive(at(1).into());
        save(&store, &active.into_any()).await;
        save(&store, &archived.into_any()).await;
    }
    let app = App::new(store.clone(), SystemClock, UuidV7Generator);
    app.rename_assignee(UnvalidatedRenameAssigneeInput {
        id: ada.id().into(),
        name: "Ada Lovelace".into(),
    })
    .await
    .expect("renamed");
    app.delete_assignee(UnvalidatedDeleteAssigneeInput {
        id: lin.id().into(),
        assigned_todo_policy: AssignedTodoPolicy::Unassign,
    })
    .await
    .expect("unassigned");

    let ada = Some((100, "Ada Lovelace"));
    let grace = Some((101, "Grace"));
    let active = store.list_active().await.expect("active todos");
    assert_eq!(
        active.iter().map(assignment).collect::<Vec<_>>(),
        [(1, ada), (2, grace), (3, None)]
    );
    let query = ListQuery::new(PageLimit::try_from(3).expect("limit"), None);
    let archived = store.list_archived(query).await.expect("archived todos");
    assert_eq!(
        archived.items().iter().map(assignment).collect::<Vec<_>>(),
        [(6, None), (5, grace), (4, ada)]
    );
    for (id, expected) in [(1, ada), (5, grace), (6, None)] {
        let found = store
            .find(Uuid::from_u128(id).into())
            .await
            .expect("query")
            .expect("stored todo");
        assert_eq!(assignment(&found), (id, expected));
    }
}

#[sqlx::test]
async fn an_invalid_name_or_a_reference_to_a_deleted_assignee_is_a_backend_error() {
    let store = test_db::store().await;
    let ada = new_assignee(100);
    save_assignee(&store, &ada).await;
    let active = todo_created_at(1, at(0)).reassign(&ada).into_any();
    let archived = todo_created_at(2, at(0))
        .reassign(&ada)
        .archive(at(1).into())
        .into_any();
    for todo in [&active, &archived] {
        save(&store, todo).await;
    }
    let page = ListQuery::new(PageLimit::try_from(1).expect("limit"), None);
    for update in [
        "UPDATE assignees SET name = 'Ada' || char(10) || 'Lovelace'",
        "UPDATE assignees SET name = 'Ada', deleted_at = created_at",
    ] {
        sqlx::query(update)
            .execute(store.pool())
            .await
            .expect("store invalid assignment");
        assert!(matches!(
            store.find(active.id()).await,
            Err(PortError::Backend(_))
        ));
        assert!(matches!(
            store.list_active().await,
            Err(PortError::Backend(_))
        ));
        assert!(matches!(
            store.list_archived(page).await,
            Err(PortError::Backend(_))
        ));
    }
}

#[sqlx::test]
async fn the_todos_of_an_assignee_are_loaded_in_any_lifecycle_and_checked_for_an_undeleted_one() {
    let store = test_db::store().await;
    let [ada, grace] = [100, 101].map(new_assignee);
    for assignee in [&ada, &grace] {
        save_assignee(&store, assignee).await;
    }
    let of_ada = [
        todo_created_at(1, at(1))
            .reassign(&ada)
            .archive(at(3).into())
            .into_any(),
        todo_created_at(2, at(2))
            .reassign(&ada)
            .delete(at(3))
            .into_any(),
    ];
    let of_grace = todo_created_at(3, at(0))
        .reassign(&grace)
        .delete(at(3))
        .into_any();
    for todo in of_ada.iter().chain([&of_grace]) {
        save(&store, todo).await;
    }

    let mut uow = store.begin().await.expect("begin");
    assert_eq!(uow.load_all_for(ada.id()).await.expect("load"), of_ada);
    assert!(uow.has_undeleted_for(ada.id()).await.expect("query"));
    assert!(!uow.has_undeleted_for(grace.id()).await.expect("query"));
}
