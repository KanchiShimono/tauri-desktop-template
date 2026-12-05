use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use domain::assignee::Active;
use domain::assignee::Assignee;
use domain::timestamp::CreatedAt;
use domain::todo::ArchivedAt;
use domain::todo::StatusKind;
use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use super::ArchivedTodoCursor;
use super::AssigneeCursor;
use super::InvalidCursor;
use crate::todo::view::ArchivedLifecycleView;
use crate::todo::view::TodoReadView;

const ASSIGNEE_TOKEN: &str = "AQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQ";
const ARCHIVE_TOKEN: &str = "AQL_____________________ABEiM0RVZneImaq7zN3u_w";

fn assignee(at: Timestamp, id: Uuid) -> Assignee<Active> {
    Assignee::new(id.into(), "Ada".parse().expect("valid name"), at.into())
}

fn archived(at: Timestamp, id: Uuid) -> TodoReadView<ArchivedLifecycleView> {
    let todo = Todo::new(
        id.into(),
        "Task".parse().expect("valid title"),
        None,
        None,
        None,
        Timestamp::UNIX_EPOCH.into(),
        "a1".parse().expect("valid rank"),
    )
    .change_status(StatusKind::NotStarted, Timestamp::UNIX_EPOCH)
    .archive(at.into());
    TodoReadView::<ArchivedLifecycleView>::new(&todo, None).expect("unassigned todo")
}

#[test]
fn v1_tokens_encode_the_typed_row_keys_and_are_specific_to_each_list() {
    let row = assignee(Timestamp::UNIX_EPOCH, Uuid::from_u128(1));
    let cursor = AssigneeCursor::from(&row);
    let created_at: CreatedAt = row.created_at();
    let boundary: CreatedAt = cursor.created_at();
    assert_eq!((boundary, cursor.id()), (created_at, row.id()));
    assert_eq!(cursor.to_string(), ASSIGNEE_TOKEN);
    assert_eq!(AssigneeCursor::try_from(ASSIGNEE_TOKEN), Ok(cursor));
    assert_eq!(
        ArchivedTodoCursor::try_from(ASSIGNEE_TOKEN),
        Err(InvalidCursor)
    );

    let id = Uuid::from_u128(0x00112233_4455_6677_8899_aabbccddeeff);
    let row = archived(Timestamp::from_nanosecond(-1).expect("valid time"), id);
    let cursor = ArchivedTodoCursor::from(&row);
    let archived_at: ArchivedAt = row.lifecycle().archived_at();
    let boundary: ArchivedAt = cursor.archived_at();
    assert_eq!((boundary, cursor.id()), (archived_at, id.into()));
    assert_eq!(cursor.to_string(), ARCHIVE_TOKEN);
    assert_eq!(ArchivedTodoCursor::try_from(ARCHIVE_TOKEN), Ok(cursor));
    assert_eq!(AssigneeCursor::try_from(ARCHIVE_TOKEN), Err(InvalidCursor));
}

#[test]
fn extreme_timestamps_and_adjacent_nanoseconds_round_trip() {
    for at in [
        Timestamp::MIN,
        Timestamp::from_nanosecond(-1).expect("valid time"),
        Timestamp::UNIX_EPOCH,
        Timestamp::from_nanosecond(1).expect("valid time"),
        Timestamp::MAX,
    ] {
        let cursor = AssigneeCursor::from(&assignee(at, Uuid::max()));
        assert_eq!(
            AssigneeCursor::try_from(cursor.to_string().as_str()),
            Ok(cursor)
        );
    }
}

#[test]
fn malformed_tokens_are_rejected() {
    let mut bytes = URL_SAFE_NO_PAD
        .decode(ASSIGNEE_TOKEN)
        .expect("known vector");
    for (index, value) in [(0, 2), (1, 0xff), (2, 0x7f)] {
        let original = bytes[index];
        bytes[index] = value;
        let token = URL_SAFE_NO_PAD.encode(&bytes);
        assert_eq!(AssigneeCursor::try_from(token.as_str()), Err(InvalidCursor));
        bytes[index] = original;
    }

    for token in [
        String::new(),
        ASSIGNEE_TOKEN[..45].to_owned(),
        format!("{ASSIGNEE_TOKEN}=="),
        ASSIGNEE_TOKEN.replace('Q', "+"),
        format!("{}R", &ASSIGNEE_TOKEN[..45]), // Same payload with nonzero trailing bits.
    ] {
        assert_eq!(AssigneeCursor::try_from(token.as_str()), Err(InvalidCursor));
    }
}
