use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::port::todo::Repository;
use crate::testing;
use crate::todo::view::TodoReadView;

#[tokio::test]
async fn active_todos_are_ordered_by_creation_time_then_id() {
    let app = testing::app();
    for (id, second) in [(3, 0), (1, 1), (2, 0)] {
        let todo = Todo::new(
            Uuid::from_u128(id).into(),
            "Review design".parse().expect("valid title"),
            None,
            None,
            None,
            Timestamp::from_second(second)
                .expect("valid creation time")
                .into(),
        )
        .into_any();
        app.transact(async |uow| uow.save(&todo).await)
            .await
            .expect("stored todo");
    }

    let page = app.list_active_todos().await.expect("query");
    let ids: Vec<_> = page.items().iter().map(TodoReadView::id).collect();
    assert_eq!(ids, [2, 3, 1].map(Uuid::from_u128));
}
