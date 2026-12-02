use app::pagination::UnvalidatedListQuery;
use serde_json::json;

use super::Pagination;

#[test]
fn pagination_defaults_each_omitted_field() {
    for (input, limit, cursor) in [
        (json!({}), 50, None),
        (json!({ "limit": 20 }), 20, None),
        (json!({ "cursor": null }), 50, None),
        (json!({ "cursor": "opaque" }), 50, Some("opaque")),
        (
            json!({ "limit": 20, "cursor": "opaque" }),
            20,
            Some("opaque"),
        ),
    ] {
        let pagination = serde_json::from_value::<Pagination>(input).expect("valid pagination");
        let query = UnvalidatedListQuery::from(pagination);
        assert_eq!((query.limit, query.cursor.as_deref()), (limit, cursor));
    }
}

#[test]
fn pagination_requires_an_object_with_typed_known_fields() {
    for input in [
        json!([20, "token"]),
        json!({ "extra": 1 }),
        json!({ "limit": null }),
        json!({ "limit": -1 }),
        json!({ "limit": 1.5 }),
        json!({ "limit": u64::from(u32::MAX) + 1 }),
    ] {
        let error = serde_json::from_value::<Pagination>(input).expect_err("invalid pagination");
        assert!(error.is_data(), "{error}");
    }
}
