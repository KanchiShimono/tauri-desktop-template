use app::pagination::ListQuery;
use app::pagination::Page;
use serde_json::json;

use super::ListResponse;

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
