use domain::assignee::Assignee;
use jiff::Timestamp;
use test_fixtures::assignee::search;
use uuid::Uuid;

use crate::assignee::create::UnvalidatedCreateAssigneeInput;
use crate::assignee::delete::AssignedTodoPolicy;
use crate::assignee::delete::UnvalidatedDeleteAssigneeInput;
use crate::assignee::list_active::UnvalidatedActiveAssigneeListQuery;
use crate::assignee::view::AssigneeView;
use crate::pagination::UnvalidatedListQuery;
use crate::port::assignee::Repository;
use crate::testing;

fn list_query(term: &str) -> UnvalidatedActiveAssigneeListQuery {
    UnvalidatedActiveAssigneeListQuery {
        pagination: UnvalidatedListQuery {
            limit: 50,
            cursor: None,
        },
        search_query: Some(term.into()),
    }
}

#[tokio::test]
async fn search_returns_matching_active_ids_and_their_original_names() {
    let app = testing::app();
    for assignee in search::assignees().rev() {
        let person = assignee.into_any();
        app.transact(async |uow| uow.save(&person).await)
            .await
            .expect("stored assignee");
    }
    for (term, matches) in search::cases() {
        let page = app
            .list_active_assignees(list_query(term))
            .await
            .expect("search");
        let expected: Vec<_> = matches.iter().map(Into::into).collect();
        assert_eq!(page.items(), expected, "{term}");
        assert_eq!(page.next_cursor(), None);
    }
}

#[tokio::test]
async fn deleting_an_assignee_leaves_only_the_other_matching_person() {
    let app = testing::app();
    let create = async |name: &str| {
        app.create_assignee(UnvalidatedCreateAssigneeInput { name: name.into() })
            .await
            .expect("created assignee")
    };
    let deleted = create("José").await;
    let active = create("Jose").await;
    app.delete_assignee(UnvalidatedDeleteAssigneeInput {
        id: deleted.id(),
        assigned_todo_policy: AssignedTodoPolicy::Reject,
    })
    .await
    .expect("deleted");
    let remaining = app
        .list_active_assignees(list_query("JOSE"))
        .await
        .expect("active names");
    assert_eq!(remaining.items(), [active]);
}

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
