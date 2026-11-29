use app::pagination::ListQuery;

use crate::pagination::LimitOffset;

#[test]
fn the_limit_gains_a_lookahead_row_and_the_maximum_offset_is_preserved() {
    let query = ListQuery::try_new(1, u32::MAX).expect("valid query");
    let LimitOffset { limit, offset } = query.into();
    assert_eq!((limit, offset), (2, u32::MAX.into()));
}
