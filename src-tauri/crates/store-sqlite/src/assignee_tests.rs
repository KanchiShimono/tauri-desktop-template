use std::slice;

use app::assignee::list_active::ActiveAssigneeListQuery;
use app::assignee::list_active::UnvalidatedActiveAssigneeListQuery;
use app::pagination::AssigneeCursor;
use app::pagination::UnvalidatedListQuery;
use app::port::PortError;
use app::port::UnitOfWork;
use app::port::UnitOfWorkFactory;
use app::port::assignee::Query;
use app::port::assignee::Repository;
use domain::assignee::Active;
use domain::assignee::Assignee;
use jiff::Timestamp;
use test_fixtures::assignee::search;
use uuid::Uuid;

use crate::assignee::AssigneeRow;
use crate::assignee::AssigneeRowError;
use crate::store::Store;
use crate::test_db;

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).expect("valid timestamp")
}

fn new_assignee(id: u128, name: &str, created_at: Timestamp) -> Assignee<Active> {
    Assignee::new(
        Uuid::from_u128(id).into(),
        name.parse().expect("valid name"),
        created_at.into(),
    )
}

fn list_query(
    term: Option<&str>,
    limit: u32,
    cursor: Option<&AssigneeCursor>,
) -> ActiveAssigneeListQuery {
    UnvalidatedActiveAssigneeListQuery {
        pagination: UnvalidatedListQuery {
            limit,
            cursor: cursor.map(ToString::to_string),
        },
        search_query: term.map(Into::into),
    }
    .try_into()
    .expect("valid list query")
}

async fn save(store: &Store, assignee: &Assignee) -> Assignee {
    let mut uow = store.begin().await.expect("begin");
    let saved = uow.save(assignee).await.expect("save");
    uow.commit().await.expect("commit");
    saved
}

#[test]
fn a_row_outside_the_queried_lifecycle_is_a_backend_failure() {
    let deleted = new_assignee(1, "Ada", at(0)).delete(at(1)).into_any();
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
        new_assignee(1, "Ada", at(1))
            .rename(grace)
            .delete(at(2))
            .into_any(),
        new_assignee(1, "Ada", at(0)).into_any(),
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
    let active = new_assignee(1, "Ada", at(0));
    let deleted = new_assignee(2, "Ada", at(0)).delete(at(1));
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
    let ordered =
        [(8, 0), (2, 1), (5, 1), (1, 2)].map(|(id, second)| new_assignee(id, "Ada", at(second)));
    for assignee in ordered.iter().rev() {
        save(&store, &assignee.clone().into_any()).await;
    }
    save(
        &store,
        &new_assignee(4, "Ada", at(0)).delete(at(1)).into_any(),
    )
    .await;

    let first = store
        .list_active(list_query(None, 2, None))
        .await
        .expect("first page");
    assert_eq!(first.items(), &ordered[..2]);
    let first_cursor = first.next_cursor().copied();
    assert_eq!(first_cursor, Some((&ordered[1]).into()));

    save(&store, &ordered[1].clone().delete(at(3)).into_any()).await;
    let second = store
        .list_active(list_query(None, 1, first_cursor.as_ref()))
        .await
        .expect("page after deleted assignee");
    assert_eq!(second.items(), &ordered[2..3]);
    let second_cursor = second.next_cursor().copied();
    assert_eq!(second_cursor, Some((&ordered[2]).into()));

    let last_query = list_query(None, 1, second_cursor.as_ref());
    let last = store
        .list_active(last_query.clone())
        .await
        .expect("third page");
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

#[sqlx::test]
async fn search_returns_matching_active_ids_and_their_original_names() {
    let store = test_db::store().await;
    for assignee in search::assignees().rev() {
        save(&store, &assignee.into_any()).await;
    }
    for (term, expected) in search::cases() {
        let page = store
            .list_active(list_query(Some(term), 50, None))
            .await
            .expect("search");
        assert_eq!(page.items(), expected, "{term}");
        assert_eq!(page.next_cursor(), None);
    }
}

#[sqlx::test]
async fn a_maximum_length_name_is_searchable_by_its_entire_expanded_key() {
    let store = test_db::store().await;
    let person = new_assignee(1, &"ß".repeat(50), at(0));
    save(&store, &person.clone().into_any()).await;

    let full = store
        .list_active(list_query(Some(&"S".repeat(100)), 10, None))
        .await
        .expect("search by the full expanded name");
    assert_eq!(full.items(), [person]);
    let longer = store
        .list_active(list_query(Some(&"S".repeat(101)), 10, None))
        .await
        .expect("search beyond the expanded name");
    assert!(longer.items().is_empty());
}

#[sqlx::test]
async fn search_reflects_renaming_an_assignee() {
    let store = test_db::store().await;
    let original = new_assignee(1, "José", at(0));
    let jose = new_assignee(2, "Jose", at(0));
    let taro = new_assignee(3, "山田　太郎", at(0));
    for assignee in [&original, &jose, &taro] {
        save(&store, &assignee.clone().into_any()).await;
    }
    let renamed = original.rename("山田 太郎".parse().expect("valid name"));
    save(&store, &renamed.clone().into_any()).await;
    let old = store
        .list_active(list_query(Some("JOSE"), 10, None))
        .await
        .expect("previous name");
    assert_eq!(old.items(), [jose]);
    let new = store
        .list_active(list_query(Some("太郎"), 10, None))
        .await
        .expect("new name");
    assert_eq!(new.items(), [renamed, taro]);
}

#[sqlx::test]
async fn filtering_precedes_pagination_and_a_deleted_boundary_remains_a_valid_cursor() {
    let store = test_db::store().await;
    let matching: Vec<_> = (151..=175)
        .map(|id| new_assignee(id, "山田　太郎", at(1)))
        .collect();
    let mut uow = store.begin().await.expect("begin");
    for id in 1..=150 {
        uow.save(&new_assignee(id, "Ada", at(0)).into_any())
            .await
            .expect("save nonmatch");
    }
    for assignee in matching.iter().rev() {
        uow.save(&assignee.clone().into_any())
            .await
            .expect("save match");
    }
    uow.save(&new_assignee(0, "太郎", at(0)).delete(at(2)).into_any())
        .await
        .expect("save deleted match");
    uow.commit().await.expect("commit");

    let first = store
        .list_active(list_query(Some("太郎"), 10, None))
        .await
        .expect("first page");
    assert_eq!(first.items(), &matching[..10]);
    assert_eq!(first.next_cursor().copied(), Some((&matching[9]).into()));
    save(&store, &matching[9].clone().delete(at(3)).into_any()).await;
    let second = store
        .list_active(list_query(Some("太郎"), 10, first.next_cursor()))
        .await
        .expect("second page");
    assert_eq!(second.items(), &matching[10..20]);
    assert_eq!(second.next_cursor().copied(), Some((&matching[19]).into()));
    let last = store
        .list_active(list_query(Some("太郎"), 10, second.next_cursor()))
        .await
        .expect("last page");
    assert_eq!(last.items(), &matching[20..]);
    assert_eq!(last.next_cursor(), None);
}

#[sqlx::test]
async fn a_full_search_page_only_has_a_cursor_if_an_eleventh_match_exists() {
    let store = test_db::store().await;
    let query = list_query(Some("LIC"), 10, None);
    for id in 1..=10 {
        save(&store, &new_assignee(id, "Ａｌｉｃｅ", at(0)).into_any()).await;
    }
    save(&store, &new_assignee(11, "Ada", at(0)).into_any()).await;
    let ten = store.list_active(query.clone()).await.expect("ten matches");
    assert_eq!(ten.items().len(), 10);
    assert_eq!(ten.next_cursor(), None);

    let last = new_assignee(0, "Alice", at(1));
    save(&store, &last.clone().into_any()).await;
    let eleven = store.list_active(query).await.expect("eleven matches");
    assert_eq!(eleven.items(), ten.items());
    let cursor = eleven.next_cursor().expect("eleventh match");
    let continuation = list_query(Some("LIC"), 10, Some(cursor));
    let tail = store
        .list_active(continuation.clone())
        .await
        .expect("continued search");
    assert_eq!(tail.items(), slice::from_ref(&last));
    assert_eq!(tail.next_cursor(), None);

    save(&store, &last.delete(at(2)).into_any()).await;
    let empty = store
        .list_active(continuation)
        .await
        .expect("search after deletion");
    assert!(empty.items().is_empty());
    assert_eq!(empty.next_cursor(), None);
}
