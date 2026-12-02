use crate::error::AppError;
use crate::error::ErrorInfo;
use crate::pagination::AssigneeCursor;
use crate::pagination::ListError;
use crate::pagination::ListQuery;
use crate::pagination::Page;
use crate::pagination::PageLimit;
use crate::pagination::UnvalidatedListQuery;
use crate::port::PortError;

#[test]
fn the_limit_is_bounded_and_fetches_one_more_row() {
    assert_eq!(PageLimit::default().get(), 50);
    for (requested, fetch) in [(1, 2), (50, 51), (100, 101)] {
        let limit = PageLimit::try_from(requested).expect("valid limit");
        assert_eq!(u32::from(limit.get()), requested);
        assert_eq!(limit.get_with_lookahead(), fetch);
    }
}

#[test]
fn invalid_input_identifies_the_field_and_checks_the_limit_first() {
    for (limit, field, code) in [
        (0, "limit", "too_small"),
        (101, "limit", "too_large"),
        (u32::MAX, "limit", "too_large"),
        (50, "cursor", "invalid_cursor"),
    ] {
        let error = ListQuery::<AssigneeCursor>::try_from(UnvalidatedListQuery {
            limit,
            cursor: Some(String::new()),
        })
        .expect_err("invalid query");
        assert!(matches!(
            ListError::from(error).describe(),
            ErrorInfo::InvalidInput(violations)
                if violations.first.field == field && violations.first.reason.code == code
        ));
    }
}

#[test]
fn a_storage_failure_is_described_by_the_port() {
    for (port, expected) in [
        (PortError::Busy("locked".into()), ErrorInfo::Unavailable),
        (PortError::Backend("corrupt".into()), ErrorInfo::Internal),
    ] {
        assert_eq!(ListError::from(port).describe(), expected);
    }
}

#[test]
fn a_lookahead_row_emits_the_cursor_of_the_last_returned_item() {
    let limit = PageLimit::try_from(2).expect("valid limit");
    let rows = ["A", "B", "C"].map(str::to_owned);
    for (fetched, kept, next) in [(0, 0, None), (1, 1, None), (2, 2, None), (3, 2, Some("B"))] {
        let page = Page::<_, String>::from_lookahead(limit, rows[..fetched].to_vec());
        assert_eq!(page.items(), &rows[..kept]);
        assert_eq!(page.next_cursor().map(String::as_str), next);
    }
}
