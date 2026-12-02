use app::pagination::AssigneeCursor;
use app::pagination::ListQuery;
use app::pagination::PageLimit;
use app::port::PortError;
use app::port::UnitOfWork;
use app::port::UnitOfWorkFactory;
use app::port::assignee::Query;
use app::port::assignee::Repository;
use domain::assignee::Active;
use domain::assignee::Assignee;
use jiff::Timestamp;
use uuid::Uuid;

use crate::assignee::AssigneeRow;
use crate::assignee::AssigneeRowError;
use crate::store::Store;
use crate::test_db;

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).expect("valid timestamp")
}

fn new_assignee(id: u128, created_at: Timestamp) -> Assignee<Active> {
    Assignee::new(
        Uuid::from_u128(id).into(),
        "Ada".parse().expect("valid name"),
        created_at.into(),
    )
}

async fn save(store: &Store, assignee: &Assignee) -> Assignee {
    let mut uow = store.begin().await.expect("begin");
    let saved = uow.save(assignee).await.expect("save");
    uow.commit().await.expect("commit");
    saved
}

#[test]
fn a_row_outside_the_queried_lifecycle_is_a_backend_failure() {
    let deleted = new_assignee(1, at(0)).delete(at(1)).into_any();
    let result = Assignee::<Active>::try_from(AssigneeRow::from(&deleted));
    let error = result.expect_err("a deleted row is not active");
    assert!(matches!(error, AssigneeRowError::UnexpectedLifecycle));
    assert!(matches!(PortError::from(error), PortError::Backend(_)));
}

#[sqlx::test]
async fn a_saved_assignee_is_found_by_its_id_and_saving_again_replaces_every_column() {
    let store = test_db::store().await;
    let grace = "Grace".parse().expect("valid name");
    let saves = [
        new_assignee(1, at(1))
            .rename(grace)
            .delete(at(2))
            .into_any(),
        new_assignee(1, at(0)).into_any(),
    ];

    for assignee in saves {
        assert_eq!(save(&store, &assignee).await, assignee);
        let found = store.find(assignee.id()).await.expect("query");
        assert_eq!(found, Some(assignee));
    }
    let other = Uuid::from_u128(2).into();
    assert_eq!(store.find(other).await.expect("query"), None);
}

#[sqlx::test]
async fn only_an_active_assignee_is_loaded() {
    let store = test_db::store().await;
    let active = new_assignee(1, at(0));
    let deleted = new_assignee(2, at(0)).delete(at(1));
    save(&store, &active.clone().into_any()).await;
    save(&store, &deleted.clone().into_any()).await;

    let mut uow = store.begin().await.expect("begin");
    let loaded = uow.load_active(active.id()).await.expect("load");
    assert_eq!(loaded, Some(active));
    assert_eq!(uow.load_active(deleted.id()).await.expect("load"), None);
}

#[sqlx::test]
async fn active_assignees_are_paged_in_creation_order_with_the_id_as_tie_breaker() {
    let store = test_db::store().await;
    let ordered = [(8, 0), (2, 1), (5, 1), (1, 2)].map(|(id, second)| new_assignee(id, at(second)));
    for assignee in ordered.iter().rev() {
        save(&store, &assignee.clone().into_any()).await;
    }
    save(&store, &new_assignee(4, at(0)).delete(at(1)).into_any()).await;

    let first = store
        .list_active(ListQuery::new(PageLimit::try_from(2).expect("limit"), None))
        .await
        .expect("first page");
    assert_eq!(first.items(), &ordered[..2]);
    let first_cursor = first.next_cursor().copied();
    assert_eq!(first_cursor, Some(AssigneeCursor::from(&ordered[1])));

    save(&store, &ordered[1].clone().delete(at(3)).into_any()).await;
    let one = PageLimit::try_from(1).expect("limit");
    let second = store
        .list_active(ListQuery::new(one, first_cursor))
        .await
        .expect("page after deleted assignee");
    assert_eq!(second.items(), &ordered[2..3]);
    let second_cursor = second.next_cursor().copied();
    assert_eq!(second_cursor, Some(AssigneeCursor::from(&ordered[2])));

    let last_query = ListQuery::new(one, second_cursor);
    let last = store.list_active(last_query).await.expect("third page");
    assert_eq!(last.items(), &ordered[3..]);
    assert_eq!(last.next_cursor(), None);

    save(&store, &ordered[3].clone().delete(at(3)).into_any()).await;
    let empty = store
        .list_active(last_query)
        .await
        .expect("no remaining assignees");
    assert!(empty.items().is_empty());
    assert_eq!(empty.next_cursor(), None);
}
