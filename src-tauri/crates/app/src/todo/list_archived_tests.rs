use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::pagination::UnvalidatedListQuery;
use crate::port::todo::Repository;
use crate::testing;
use crate::todo::view::TodoReadView;

#[tokio::test]
async fn the_requested_page_of_the_archived_todos_is_listed() {
    let todos = [(1, 2), (2, 1), (3, 1)].map(|(id, second)| {
        Todo::new(
            Uuid::from_u128(id).into(),
            "Review design".parse().expect("valid title"),
            None,
            None,
            None,
            Timestamp::UNIX_EPOCH.into(),
        )
        .archive(
            Timestamp::from_second(second)
                .expect("valid archive time")
                .into(),
        )
        .into_any()
    });
    let app = testing::app();
    for todo in &todos {
        app.transact(async |uow| uow.save(todo).await)
            .await
            .expect("stored todo");
    }

    let page = app
        .list_archived_todos(UnvalidatedListQuery {
            limit: 1,
            offset: 1,
        })
        .await
        .expect("valid query");
    let ids: Vec<_> = page.items().iter().map(TodoReadView::id).collect();
    assert_eq!(ids, [Uuid::from_u128(3)]);
    assert_eq!(page.next_offset(), Some(2));
}
