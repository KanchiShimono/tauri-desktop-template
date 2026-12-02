use std::fmt;
use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use domain::assignee::Active;
use domain::assignee::Assignee;
use domain::assignee::AssigneeId;
use domain::timestamp::CreatedAt;
use domain::todo::ArchivedAt;
use domain::todo::TodoId;
use jiff::Timestamp;
use thiserror::Error;
use uuid::Uuid;

use crate::todo::view::ArchivedLifecycleView;
use crate::todo::view::TodoReadView;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Cursor<K, I> {
    sort_key: K,
    id: I,
}

impl<K, I> Cursor<K, I> {
    fn new(sort_key: K, id: I) -> Self {
        Self { sort_key, id }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssigneeCursor(Cursor<CreatedAt, AssigneeId>);

impl AssigneeCursor {
    const KIND: ListKind = ListKind::ActiveAssignees;

    pub fn created_at(&self) -> CreatedAt {
        self.0.sort_key
    }

    pub fn id(&self) -> AssigneeId {
        self.0.id
    }
}

impl From<&Assignee<Active>> for AssigneeCursor {
    fn from(assignee: &Assignee<Active>) -> Self {
        Self(Cursor::new(assignee.created_at(), assignee.id()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchivedTodoCursor(Cursor<ArchivedAt, TodoId>);

impl ArchivedTodoCursor {
    const KIND: ListKind = ListKind::ArchivedTodos;

    pub fn archived_at(&self) -> ArchivedAt {
        self.0.sort_key
    }

    pub fn id(&self) -> TodoId {
        self.0.id
    }
}

impl From<&TodoReadView<ArchivedLifecycleView>> for ArchivedTodoCursor {
    fn from(todo: &TodoReadView<ArchivedLifecycleView>) -> Self {
        Self(Cursor::new(
            todo.lifecycle().archived_at(),
            todo.id().into(),
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("The pagination cursor is invalid.")]
pub struct InvalidCursor;

#[derive(Clone, Copy)]
#[repr(u8)]
enum ListKind {
    ActiveAssignees = 1,
    ArchivedTodos = 2,
}

const VERSION: u8 = 1;
const PAYLOAD_LEN: usize = 34;
const TOKEN_LEN: usize = 46;

fn encode_v1<K, I>(cursor: &Cursor<K, I>, kind: ListKind) -> String
where
    K: Copy,
    I: Copy,
    Timestamp: From<K>,
    Uuid: From<I>,
{
    let at = Timestamp::from(cursor.sort_key);
    let id = Uuid::from(cursor.id);
    let mut bytes = [0; PAYLOAD_LEN];
    bytes[0] = VERSION;
    bytes[1] = kind as u8;
    bytes[2..18].copy_from_slice(&at.as_nanosecond().to_be_bytes());
    bytes[18..].copy_from_slice(id.as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

fn decode_v1<K, I>(token: &str, expected_kind: ListKind) -> Result<Cursor<K, I>, InvalidCursor>
where
    K: From<Timestamp>,
    I: From<Uuid>,
{
    if token.len() != TOKEN_LEN {
        return Err(InvalidCursor);
    }
    let mut bytes = [0; PAYLOAD_LEN];
    if URL_SAFE_NO_PAD.decode_slice(token, &mut bytes) != Ok(PAYLOAD_LEN)
        || bytes[0] != VERSION
        || bytes[1] != expected_kind as u8
    {
        return Err(InvalidCursor);
    }
    let mut nanos = [0; 16];
    nanos.copy_from_slice(&bytes[2..18]);
    let at = Timestamp::from_nanosecond(i128::from_be_bytes(nanos))
        .map_err(|_out_of_range| InvalidCursor)?;
    let mut id = [0; 16];
    id.copy_from_slice(&bytes[18..]);
    Ok(Cursor::new(at.into(), Uuid::from_bytes(id).into()))
}

impl Display for AssigneeCursor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&encode_v1(&self.0, Self::KIND))
    }
}

impl TryFrom<&str> for AssigneeCursor {
    type Error = InvalidCursor;

    fn try_from(token: &str) -> Result<Self, Self::Error> {
        decode_v1(token, Self::KIND).map(Self)
    }
}

impl Display for ArchivedTodoCursor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&encode_v1(&self.0, Self::KIND))
    }
}

impl TryFrom<&str> for ArchivedTodoCursor {
    type Error = InvalidCursor;

    fn try_from(token: &str) -> Result<Self, Self::Error> {
        decode_v1(token, Self::KIND).map(Self)
    }
}

#[cfg(test)]
#[path = "cursor_tests.rs"]
mod tests;
