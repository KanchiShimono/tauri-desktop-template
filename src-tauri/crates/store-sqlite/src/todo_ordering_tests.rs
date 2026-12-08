use app::app::App;
use app::id::UuidV7Generator;
use app::port::Clock;
use app::todo::archive::UnvalidatedArchiveTodoInput;
use app::todo::change_status::TodoStatusInput;
use app::todo::change_status::UnvalidatedChangeTodoStatusInput;
use app::todo::create::UnvalidatedCreateTodoInput;
use app::todo::delete::UnvalidatedDeleteTodoInput;
use app::todo::reposition::TodoPlacementInput;
use app::todo::reposition::UnvalidatedRepositionTodoInput;
use app::todo::unarchive::UnvalidatedUnarchiveTodoInput;
use app::todo::view::TodoReadView;
use app::todo::view::TodoStatusView;
use jiff::Timestamp;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::sqlite::SqlitePoolOptions;
use uuid::Uuid;
use uuid::fmt::Hyphenated;

use crate::store::Store;
use crate::test_db;

struct FixedClock(Timestamp);

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0
    }
}

type TestApp = App<Store, FixedClock, UuidV7Generator>;

fn app(store: &Store) -> TestApp {
    App::new(
        store.clone(),
        FixedClock(Timestamp::UNIX_EPOCH),
        UuidV7Generator,
    )
}

async fn create(app: &TestApp, title: &str) -> Uuid {
    app.create_todo(UnvalidatedCreateTodoInput {
        title: title.into(),
        description: None,
        assignee_id: None,
        due_at: None,
    })
    .await
    .expect("create todo")
    .id()
}

async fn create_started(app: &TestApp, title: &str) -> Uuid {
    let id = create(app, title).await;
    app.change_todo_status(UnvalidatedChangeTodoStatusInput {
        id,
        status: TodoStatusInput::InProgress,
    })
    .await
    .expect("start todo")
    .id()
}

fn reposition_to_in_progress(
    id: Uuid,
    placement: TodoPlacementInput,
) -> UnvalidatedRepositionTodoInput {
    UnvalidatedRepositionTodoInput {
        id,
        target_status: TodoStatusInput::InProgress,
        placement,
    }
}

async fn global_order(store: &Store) -> Vec<Uuid> {
    let rows: Vec<(Hyphenated, String)> =
        sqlx::query_as("SELECT id, rank FROM todos ORDER BY rank")
            .fetch_all(store.pool())
            .await
            .expect("global order");
    assert!(rows.windows(2).all(|pair| pair[0].1 < pair[1].1));
    rows.into_iter().map(|(id, _)| id.into_uuid()).collect()
}

async fn board(app: &TestApp) -> Vec<Uuid> {
    app.list_active_todos()
        .await
        .expect("board")
        .items()
        .iter()
        .map(TodoReadView::id)
        .collect()
}

#[sqlx::test]
async fn creating_before_hidden_rows_keeps_the_restored_cards_position() {
    let store = test_db::store().await;
    let app = app(&store);
    let a = create(&app, "A").await;
    let b = create(&app, "B").await;
    let rank_of_b = async || -> String {
        sqlx::query_scalar("SELECT rank FROM todos WHERE id = ?")
            .bind(b.hyphenated())
            .fetch_one(store.pool())
            .await
            .expect("rank of B")
    };
    let original = rank_of_b().await;
    app.archive_todo(UnvalidatedArchiveTodoInput { id: b })
        .await
        .expect("archive B");
    let c = create(&app, "C").await;
    app.delete_todo(UnvalidatedDeleteTodoInput { id: c })
        .await
        .expect("delete C");
    let d = create(&app, "D").await;
    assert_eq!(global_order(&store).await, [d, c, b, a]);
    assert_eq!(board(&app).await, [d, a]);
    app.unarchive_todo(UnvalidatedUnarchiveTodoInput { id: b })
        .await
        .expect("restore B");
    assert_eq!(rank_of_b().await, original);
    assert_eq!(board(&app).await, [d, b, a]);
}

#[sqlx::test(migrations = false)]
async fn placing_before_an_anchor_uses_its_global_predecessor_and_survives_reopening(
    _pool_options: SqlitePoolOptions,
    options: SqliteConnectOptions,
) {
    let path = options.get_filename();
    let store = Store::open(path).await.expect("open");
    let setup = app(&store);
    let c = create(&setup, "C").await;
    let b = create_started(&setup, "B").await;
    let h = create_started(&setup, "H").await;
    setup
        .archive_todo(UnvalidatedArchiveTodoInput { id: h })
        .await
        .expect("hide predecessor");
    let x = create(&setup, "X").await;
    let a = create_started(&setup, "A").await;
    assert_eq!(global_order(&store).await, [a, x, h, b, c]);

    let now = Timestamp::from_second(42).expect("reposition timestamp");
    App::new(store.clone(), FixedClock(now), ())
        .reposition_todo(reposition_to_in_progress(c, TodoPlacementInput::Before(b)))
        .await
        .expect("reposition C before B");
    store.pool().close().await;

    let reopened = Store::open(path).await.expect("reopen");
    assert_eq!(global_order(&reopened).await, [a, x, h, c, b]);
    let reopened = app(&reopened);
    assert_eq!(board(&reopened).await, [a, x, c, b]);
    assert_eq!(
        reopened
            .get_todo(c)
            .await
            .expect("repositioned card")
            .status(),
        TodoStatusView::InProgress { started_at: now }
    );
}

#[sqlx::test]
async fn the_end_of_a_column_precedes_the_next_hidden_global_row() {
    let store = test_db::store().await;
    let app = app(&store);
    let x = create(&app, "X").await;
    let h = create_started(&app, "H").await;
    app.delete_todo(UnvalidatedDeleteTodoInput { id: h })
        .await
        .expect("hide successor");
    let a = create_started(&app, "A").await;
    let c = create(&app, "C").await;
    let repositioned = app
        .reposition_todo(reposition_to_in_progress(
            c,
            TodoPlacementInput::EndOfColumn,
        ))
        .await
        .expect("reposition at column tail");
    assert!(matches!(
        repositioned.status(),
        TodoStatusView::InProgress { .. }
    ));
    assert_eq!(global_order(&store).await, [a, c, h, x]);
}

#[sqlx::test(migrations = false)]
async fn concurrent_prepend_and_reposition_requests_share_global_boundaries_across_connections(
    _pool_options: SqlitePoolOptions,
    options: SqliteConnectOptions,
) {
    let path = options.get_filename();
    let store = Store::open(path).await.expect("first connection pool");
    let other = Store::open(path)
        .await
        .expect("independent connection pool");
    let first = app(&store);
    let second = app(&other);
    let anchor = create_started(&first, "Anchor").await;
    let x = create(&first, "X").await;
    let (a, b) = tokio::join!(create(&first, "A"), create(&second, "B"));
    let order = global_order(&store).await;
    assert!(order == [a, b, x, anchor] || order == [b, a, x, anchor]);

    let before = TodoPlacementInput::Before(anchor);
    let (left, right) = tokio::join!(
        first.reposition_todo(reposition_to_in_progress(a, before)),
        second.reposition_todo(reposition_to_in_progress(b, before)),
    );
    [left, right]
        .map(|result| result.expect("concurrent reposition request"))
        .iter()
        .for_each(|todo| {
            assert!(matches!(todo.status(), TodoStatusView::InProgress { .. }));
        });
    let order = global_order(&store).await;
    assert!(order == [x, a, b, anchor] || order == [x, b, a, anchor]);
}
