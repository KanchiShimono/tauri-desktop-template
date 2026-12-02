use domain::assignee::Assignee;
use jiff::Timestamp;
use uuid::Uuid;

use crate::assignee::delete::AssignedTodoPolicy;
use crate::assignee::delete::UnvalidatedDeleteAssigneeInput;
use crate::assignee::view::AssigneeView;
use crate::pagination::UnvalidatedListQuery;
use crate::port::assignee::Repository;
use crate::testing;

#[tokio::test]
async fn pages_follow_creation_time_and_id_even_after_the_boundary_assignee_is_deleted() {
    let app = testing::app();
    let assignees = [(3, 0), (1, 1), (2, 1)].map(|(id, nanos)| {
        Assignee::new(
            Uuid::from_u128(id).into(),
            "Ada".parse().expect("valid name"),
            Timestamp::from_nanosecond(nanos)
                .expect("valid time")
                .into(),
        )
        .into_any()
    });
    for assignee in &assignees {
        app.transact(async |uow| uow.save(assignee).await)
            .await
            .expect("stored assignee");
    }
    let page = app
        .list_active_assignees(UnvalidatedListQuery {
            limit: 2,
            cursor: None,
        })
        .await
        .expect("first page");
    assert_eq!(
        page.items(),
        assignees[..2]
            .iter()
            .map(AssigneeView::from)
            .collect::<Vec<_>>()
    );
    let continuation = UnvalidatedListQuery {
        limit: 1,
        cursor: Some(page.next_cursor().expect("more assignees").to_string()),
    };
    let last = app
        .list_active_assignees(continuation.clone())
        .await
        .expect("continue past the active boundary");
    assert_eq!(last.items(), [AssigneeView::from(&assignees[2])]);
    assert_eq!(last.next_cursor(), None);

    app.delete_assignee(UnvalidatedDeleteAssigneeInput {
        id: assignees[1].id().into(),
        assigned_todo_policy: AssignedTodoPolicy::Reject,
    })
    .await
    .expect("delete boundary");
    let after_deletion = app
        .list_active_assignees(continuation)
        .await
        .expect("continue from deleted assignee");
    assert_eq!(after_deletion, last);
}
