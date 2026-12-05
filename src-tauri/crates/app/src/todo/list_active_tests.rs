use domain::todo::StatusKind;
use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::testing;
use crate::todo::view::TodoReadView;

#[tokio::test]
async fn active_todos_across_columns_are_ordered_by_rank() {
    let app = testing::app();
    app.store.seed_todos(
        [
            (3, 0, "a0", StatusKind::InProgress),
            (1, 1, "a1", StatusKind::NotStarted),
            (2, 0, "a2", StatusKind::Done),
        ]
        .map(|(id, second, rank, status)| {
            Todo::new(
                Uuid::from_u128(id).into(),
                "Review design".parse().expect("valid title"),
                None,
                None,
                None,
                Timestamp::from_second(second)
                    .expect("valid creation time")
                    .into(),
                rank.parse().expect("valid rank"),
            )
            .change_status(status, Timestamp::UNIX_EPOCH)
            .into_any()
        }),
    );

    let page = app.list_active_todos().await.expect("query");
    let ids: Vec<_> = page.items().iter().map(TodoReadView::id).collect();
    assert_eq!(ids, [3, 1, 2].map(Uuid::from_u128));
}
