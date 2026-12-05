use domain::todo::Active;
use domain::todo::NotStarted;
use domain::todo::Todo;
use domain::todo::TodoId;
use jiff::Timestamp;
use uuid::Uuid;

use super::RepositionTodoError;
use super::TodoPlacementInput;
use super::UnvalidatedRepositionTodoInput;
use crate::error::AppError;
use crate::error::ErrorInfo;
use crate::port::todo::Repository;
use crate::testing;
use crate::testing::TestApp;
use crate::todo::change_status::TodoStatusInput;
use crate::todo::view::TodoStatusView;

fn card(id: u128, rank: &str) -> Todo<Active, NotStarted> {
    Todo::new(
        Uuid::from_u128(id).into(),
        "Card".parse().expect("title"),
        None,
        None,
        None,
        Timestamp::UNIX_EPOCH.into(),
        rank.parse().expect("rank"),
    )
}

fn request(
    id: TodoId,
    status: TodoStatusInput,
    placement: TodoPlacementInput,
) -> UnvalidatedRepositionTodoInput {
    UnvalidatedRepositionTodoInput {
        id: id.into(),
        target_status: status,
        placement,
    }
}

async fn stored(app: &TestApp, id: TodoId) -> Todo {
    app.transact(async |uow| uow.load_undeleted(id).await)
        .await
        .expect("query")
        .expect("stored todo")
        .into_any()
}

#[tokio::test]
async fn repositioning_into_an_empty_column_keeps_rank_and_repeating_it_skips_the_save() {
    let app = testing::app();
    let started_at = Timestamp::UNIX_EPOCH;
    let now = Timestamp::from_second(42).expect("completion time");
    let card = card(1, "Zz").start(started_at.into());
    let id = card.id();
    let rank = card.rank().clone();
    app.store.seed_todos([card.into_any()]);
    app.set_time(now);
    let reposition_request = request(id, TodoStatusInput::Done, TodoPlacementInput::EndOfColumn);
    let repositioned = app
        .reposition_todo(reposition_request.clone())
        .await
        .expect("reposition into empty column");
    assert_eq!(
        repositioned.status(),
        TodoStatusView::Done {
            started_at,
            completed_at: now
        }
    );
    let persisted = stored(&app, id).await;
    assert_eq!(persisted.rank(), &rank);
    assert_eq!(repositioned, (&persisted).into());
    assert_eq!(app.store.todo_save_count(), 1);

    app.set_time(Timestamp::from_second(43).expect("retry time"));
    assert_eq!(
        app.reposition_todo(reposition_request)
            .await
            .expect("retry"),
        repositioned
    );
    assert_eq!(stored(&app, id).await, persisted);
    assert_eq!(app.store.todo_save_count(), 1);
}

#[tokio::test]
async fn adjacent_visible_cards_and_the_column_tail_are_already_in_position() {
    let app = testing::app();
    let a = card(1, "a0").into_any();
    let b = card(4, "a3").into_any();
    app.store.seed_todos([
        a.clone(),
        card(2, "a1").start(Timestamp::UNIX_EPOCH.into()).into_any(),
        card(3, "a2")
            .archive(Timestamp::UNIX_EPOCH.into())
            .into_any(),
        b.clone(),
    ]);
    let already_placed = async |todo: &Todo, placement| {
        let repositioned = app
            .reposition_todo(request(todo.id(), TodoStatusInput::NotStarted, placement))
            .await
            .expect("current position");
        assert_eq!(repositioned, todo.into());
        assert_eq!(&stored(&app, todo.id()).await, todo);
    };
    already_placed(&a, TodoPlacementInput::Before(b.id().into())).await;
    already_placed(&b, TodoPlacementInput::EndOfColumn).await;
    assert_eq!(app.store.todo_save_count(), 0);
}

#[tokio::test]
async fn missing_deleted_and_archived_sources_keep_their_lifecycle() {
    let app = testing::app();
    let archived = card(1, "a0")
        .archive(Timestamp::UNIX_EPOCH.into())
        .into_any();
    let deleted = card(2, "a1").delete(Timestamp::UNIX_EPOCH).into_any();
    let missing = Uuid::nil().into();
    app.store.seed_todos([archived.clone(), deleted.clone()]);
    let rejection = async |id| {
        app.reposition_todo(request(
            id,
            TodoStatusInput::Done,
            TodoPlacementInput::EndOfColumn,
        ))
        .await
        .expect_err("inactive source")
        .describe()
    };
    assert!(
        matches!(rejection(missing).await, ErrorInfo::NotFound(reason) if reason.code == "todo_not_found")
    );
    assert!(
        matches!(rejection(deleted.id()).await, ErrorInfo::NotFound(reason) if reason.code == "todo_not_found")
    );
    assert!(
        matches!(rejection(archived.id()).await, ErrorInfo::Conflict(reason) if reason.code == "todo_archived")
    );
    assert_eq!(app.store.todo_save_count(), 0);
}

#[tokio::test]
async fn a_stale_anchor_reports_its_id_and_leaves_the_source_untouched() {
    let app = testing::app();
    let now = Timestamp::UNIX_EPOCH;
    let source = card(1, "a0").into_any();
    let repositioned = card(2, "a1").start(now.into()).complete(now.into());
    let archived = card(3, "a2").start(now.into()).archive(now.into());
    let deleted = card(4, "a3").start(now.into()).delete(now);
    let ids = [
        repositioned.id(),
        archived.id(),
        deleted.id(),
        Uuid::nil().into(),
    ];
    app.store.seed_todos([
        source.clone(),
        repositioned.into_any(),
        archived.into_any(),
        deleted.into_any(),
    ]);
    let reject = async |anchor: TodoId| {
        let error = app
            .reposition_todo(request(
                source.id(),
                TodoStatusInput::InProgress,
                TodoPlacementInput::Before(anchor.into()),
            ))
            .await
            .expect_err("stale placement");
        assert!(matches!(error, RepositionTodoError::PlacementChanged(id) if id == anchor));
        assert!(
            matches!(error.describe(), ErrorInfo::Conflict(reason) if reason.code == "todo_placement_changed" && reason.message.contains(&anchor.to_string()))
        );
    };
    let [repositioned, archived, deleted, missing] = ids;
    reject(repositioned).await;
    reject(archived).await;
    reject(deleted).await;
    reject(missing).await;
    assert_eq!(stored(&app, source.id()).await, source);
    assert_eq!(app.store.todo_save_count(), 0);
}

#[tokio::test]
async fn placing_a_card_before_itself_is_invalid_input() {
    let app = testing::app();
    let card = card(1, "a0");
    let id = card.id();
    app.store.seed_todos([card.into_any()]);
    let error = app
        .reposition_todo(request(
            id,
            TodoStatusInput::Done,
            TodoPlacementInput::Before(id.into()),
        ))
        .await
        .expect_err("self anchor");
    assert!(matches!(error.describe(), ErrorInfo::InvalidInput(_)));
    assert_eq!(app.store.todo_save_count(), 0);
}
