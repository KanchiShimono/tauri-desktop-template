use app::pagination::ListQuery;
use app::pagination::Page;
use app::pagination::UnvalidatedListQuery;
use serde_json::json;

use super::ListResponse;
use super::Pagination;

#[test]
fn pagination_defaults_each_omitted_field() {
    for (input, limit, offset) in [
        (json!({}), 50, 0),
        (json!({ "limit": 20 }), 20, 0),
        (json!({ "offset": 80 }), 50, 80),
        (json!({ "limit": 20, "offset": u32::MAX }), 20, u32::MAX),
    ] {
        let pagination = serde_json::from_value::<Pagination>(input).expect("valid pagination");
        let query = UnvalidatedListQuery::from(pagination);
        assert_eq!((query.limit, query.offset), (limit, offset));
    }
}

#[test]
fn pagination_requires_an_object_with_known_u32_fields() {
    let out_of_range = u64::from(u32::MAX) + 1;
    for input in [
        json!(null),
        json!([20, 80]),
        json!({ "extra": 1 }),
        json!({ "limit": null }),
        json!({ "offset": null }),
        json!({ "limit": -1 }),
        json!({ "offset": 1.5 }),
        json!({ "limit": out_of_range }),
        json!({ "offset": out_of_range }),
    ] {
        let error = serde_json::from_value::<Pagination>(input).expect_err("invalid pagination");
        assert!(error.is_data(), "{error}");
    }
}

#[test]
fn a_page_response_preserves_the_next_offset() {
    let query = ListQuery::try_new(1, u32::MAX - 1).expect("valid query");
    let rows = ["Ada".to_owned(), "Grace".to_owned()];

    for (fetched, next_offset) in [(1, None), (2, Some(u32::MAX))] {
        let page = Page::from_lookahead(query, rows[..fetched].to_vec()).expect("valid page");
        let response = ListResponse::<String>::from(&page);

        assert_eq!(
            serde_json::to_value(response).expect("serializable"),
            json!({ "items": ["Ada"], "next_offset": next_offset })
        );
    }
}
