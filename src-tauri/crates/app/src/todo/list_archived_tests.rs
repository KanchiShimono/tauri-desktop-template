use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::pagination::UnvalidatedListQuery;
use crate::port::todo::Repository;
use crate::testing;
use crate::todo::archive::UnvalidatedArchiveTodoInput;
use crate::todo::unarchive::UnvalidatedUnarchiveTodoInput;
use crate::todo::view::TodoReadView;

#[tokio::test]
async fn a_continuation_survives_unarchiving_and_rearchiving_the_boundary_todo() {
    let app = testing::app();
    for (id, nanos) in [(1, 2), (2, 1), (3, 1)] {
        let todo = Todo::new(
            Uuid::from_u128(id).into(),
            "Task".parse().expect("valid title"),
            None,
            None,
            None,
            Timestamp::UNIX_EPOCH.into(),
            format!("b{id:02}").parse().expect("valid rank"),
        )
        .archive(
            Timestamp::from_nanosecond(nanos)
                .expect("valid time")
                .into(),
        )
        .into_any();
        app.transact(async |uow| uow.save(&todo).await)
            .await
            .expect("stored todo");
    }
    let page = app
        .list_archived_todos(UnvalidatedListQuery {
            limit: 2,
            cursor: None,
        })
        .await
        .expect("first page");
    assert_eq!(
        page.items()
            .iter()
            .map(TodoReadView::id)
            .collect::<Vec<_>>(),
        [1, 3].map(Uuid::from_u128)
    );
    let continuation = UnvalidatedListQuery {
        limit: 1,
        cursor: Some(page.next_cursor().expect("another todo").to_string()),
    };
    let last = app
        .list_archived_todos(continuation.clone())
        .await
        .expect("continue past the archived boundary");
    assert_eq!(
        last.items()
            .iter()
            .map(TodoReadView::id)
            .collect::<Vec<_>>(),
        [Uuid::from_u128(2)]
    );
    assert_eq!(last.next_cursor(), None);

    let id = Uuid::from_u128(3);
    app.unarchive_todo(UnvalidatedUnarchiveTodoInput { id })
        .await
        .expect("restore boundary");
    app.set_time(Timestamp::from_second(1).expect("later time"));
    app.archive_todo(UnvalidatedArchiveTodoInput { id })
        .await
        .expect("rearchive before boundary");

    let after_rearchive = app
        .list_archived_todos(continuation)
        .await
        .expect("continue after rearchiving the boundary");
    assert_eq!(after_rearchive, last);
}
