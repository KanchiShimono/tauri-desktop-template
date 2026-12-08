use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::error::AppError;
use crate::error::ErrorInfo;
use crate::port::PortError;
use crate::port::todo::Repository;
use crate::testing;
use crate::todo::delete::DeleteTodoError;
use crate::todo::delete::UnvalidatedDeleteTodoInput;
use crate::todo::view::TodoReadView;
use crate::todo::view::TodoView;

#[test]
fn a_storage_failure_is_described_by_the_port() {
    for (port, expected) in [
        (PortError::Busy("locked".into()), ErrorInfo::Unavailable),
        (PortError::Backend("corrupt".into()), ErrorInfo::Internal),
    ] {
        assert_eq!(DeleteTodoError::from(port).describe(), expected);
    }
}

#[tokio::test]
async fn an_active_or_archived_todo_is_deleted_at_the_current_time() {
    let now = Timestamp::from_second(1_000).expect("valid time");
    let active = Todo::new(
        Uuid::from_u128(1).into(),
        "Review design".parse().expect("valid title"),
        None,
        None,
        None,
        Timestamp::UNIX_EPOCH.into(),
        "a1".parse().expect("valid rank"),
    );
    let archived = active.clone().archive(Timestamp::UNIX_EPOCH.into());
    for (todo, expected) in [
        (active.clone().into_any(), active.delete(now).into_any()),
        (archived.clone().into_any(), archived.delete(now).into_any()),
    ] {
        let app = testing::app();
        app.transact(async |uow| uow.save(&todo).await)
            .await
            .expect("stored todo");
        app.set_time(now);

        let deleted = app
            .delete_todo(UnvalidatedDeleteTodoInput {
                id: todo.id().into(),
            })
            .await
            .expect("undeleted todo");

        assert_eq!(deleted, TodoView::from(&expected));
        let stored = app.get_todo(todo.id().into()).await.expect("stored todo");
        assert_eq!(
            stored,
            <TodoReadView>::new(&expected, None).expect("unassigned")
        );
    }
}

#[tokio::test]
async fn a_missing_todo_is_not_found() {
    let app = testing::app();

    let error = app
        .delete_todo(UnvalidatedDeleteTodoInput {
            id: Uuid::from_u128(1),
        })
        .await
        .expect_err("no todo");

    assert!(matches!(
        error.describe(),
        ErrorInfo::NotFound(reason) if reason.code == "todo_not_found"
    ));
}
