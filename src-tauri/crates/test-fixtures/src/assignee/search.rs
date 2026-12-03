use domain::assignee::Active;
use domain::assignee::Assignee;
use jiff::Timestamp;
use uuid::Uuid;

type AssigneeRecord = (u128, &'static str);

const JOSE_WITH_ACCENT: AssigneeRecord = (1, "José");
const JOSE: AssigneeRecord = (2, "Jose");
const YAMADA_TARO: AssigneeRecord = (3, "山田　太郎");
const A_100_PERCENT: AssigneeRecord = (14, "A_100%");

const SEARCHES: &[(&str, &[AssigneeRecord])] = &[
    ("JOSE", &[JOSE_WITH_ACCENT, JOSE]),
    ("田太", &[YAMADA_TARO]),
    ("_", &[A_100_PERCENT]),
    ("%", &[A_100_PERCENT]),
    ("花子", &[]),
];

/// Assignees to register for the search cases, each with a fixed ID.
pub fn assignees() -> impl DoubleEndedIterator<Item = Assignee<Active>> {
    [JOSE_WITH_ACCENT, JOSE, YAMADA_TARO, A_100_PERCENT]
        .into_iter()
        .map(assignee)
}

/// Search queries and their expected matches in result order.
pub fn cases() -> impl Iterator<Item = (&'static str, Vec<Assignee<Active>>)> {
    SEARCHES.iter().map(|&(query, matches)| {
        let expected = matches.iter().copied().map(assignee).collect();
        (query, expected)
    })
}

#[expect(
    clippy::expect_used,
    reason = "An invalid name in the fixture must fail the calling test."
)]
fn assignee((id, name): AssigneeRecord) -> Assignee<Active> {
    Assignee::new(
        Uuid::from_u128(id).into(),
        name.parse().expect("valid fixture name"),
        Timestamp::UNIX_EPOCH.into(),
    )
}
