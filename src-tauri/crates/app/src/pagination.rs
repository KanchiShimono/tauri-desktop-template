mod cursor;

use thiserror::Error;

pub use self::cursor::ArchivedTodoCursor;
pub use self::cursor::AssigneeCursor;
pub use self::cursor::InvalidCursor;
use crate::error::AppError;
use crate::error::ErrorInfo;
use crate::error::FieldViolation;
use crate::error::Violations;
use crate::port::PortError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageLimit(u8);

impl PageLimit {
    pub const MAX: u8 = 100;

    pub const fn get(self) -> u8 {
        self.0
    }

    pub fn get_with_lookahead(self) -> u16 {
        u16::from(self.0) + 1
    }
}

impl Default for PageLimit {
    fn default() -> Self {
        Self(50)
    }
}

impl TryFrom<u32> for PageLimit {
    type Error = ListQueryError;

    fn try_from(limit: u32) -> Result<Self, Self::Error> {
        match u8::try_from(limit) {
            Ok(0) => Err(ListQueryError::ZeroLimit),
            Ok(value) if value <= Self::MAX => Ok(Self(value)),
            _ => Err(ListQueryError::LimitTooLarge {
                limit,
                maximum: Self::MAX.into(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UnvalidatedListQuery {
    pub limit: u32,
    pub offset: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListQuery {
    limit: u32,
    offset: u32,
}

impl ListQuery {
    pub const MAX_LIMIT: u32 = 100;

    pub const fn try_new(limit: u32, offset: u32) -> Result<Self, ListQueryError> {
        if limit == 0 {
            return Err(ListQueryError::ZeroLimit);
        }
        if limit > Self::MAX_LIMIT {
            return Err(ListQueryError::LimitTooLarge {
                limit,
                maximum: Self::MAX_LIMIT,
            });
        }

        Ok(Self { limit, offset })
    }

    pub const fn limit(self) -> u32 {
        self.limit
    }

    pub const fn offset(self) -> u32 {
        self.offset
    }
}

impl TryFrom<UnvalidatedListQuery> for ListQuery {
    type Error = ListQueryError;

    fn try_from(query: UnvalidatedListQuery) -> Result<Self, Self::Error> {
        Self::try_new(query.limit, query.offset)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ListQueryError {
    #[error("list limit must be at least 1")]
    ZeroLimit,
    #[error("list limit must not exceed {maximum}, got {limit}")]
    LimitTooLarge { limit: u32, maximum: u32 },
    #[error(transparent)]
    InvalidCursor(#[from] InvalidCursor),
}

impl From<&ListQueryError> for FieldViolation {
    fn from(error: &ListQueryError) -> Self {
        let (field, code) = match error {
            ListQueryError::ZeroLimit => ("limit", "too_small"),
            ListQueryError::LimitTooLarge { .. } => ("limit", "too_large"),
            ListQueryError::InvalidCursor(_) => ("cursor", "invalid_cursor"),
        };
        Self::new(field, code, error.to_string())
    }
}

/// The failures of every paginated list.
#[derive(Debug, Error)]
pub enum ListError {
    #[error(transparent)]
    InvalidQuery(#[from] ListQueryError),
    #[error(transparent)]
    Port(#[from] PortError),
}

impl AppError for ListError {
    fn describe(&self) -> ErrorInfo {
        match self {
            Self::InvalidQuery(error) => ErrorInfo::InvalidInput(Violations::one(error.into())),
            Self::Port(error) => error.describe(),
        }
    }
}

/// An ordered collection and the position of its last returned item if more rows exist.
#[derive(Debug, Eq, PartialEq)]
pub struct Page<T, C = u32> {
    items: Vec<T>,
    next_cursor: Option<C>,
}

impl<T, C> Page<T, C> {
    pub(crate) fn complete(items: Vec<T>) -> Self {
        Self {
            items,
            next_cursor: None,
        }
    }

    pub fn items(&self) -> &[T] {
        &self.items
    }

    pub fn next_cursor(&self) -> Option<&C> {
        self.next_cursor.as_ref()
    }

    #[must_use]
    pub(crate) fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U, C> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            next_cursor: self.next_cursor,
        }
    }
}

impl<T> Page<T, u32> {
    /// The query must fetch up to one row beyond its limit to distinguish a full last page.
    pub fn from_lookahead(query: ListQuery, mut rows: Vec<T>) -> Result<Self, NextOffsetOverflow> {
        let page_len = (0..query.limit()).zip(&rows).count();
        if rows.len() == page_len {
            return Ok(Self::complete(rows));
        }

        let next_offset = query
            .offset()
            .checked_add(query.limit())
            .ok_or(NextOffsetOverflow {
                offset: query.offset(),
                limit: query.limit(),
            })?;
        rows.truncate(page_len);
        Ok(Self {
            items: rows,
            next_cursor: Some(next_offset),
        })
    }

    pub fn next_offset(&self) -> Option<u32> {
        self.next_cursor().copied()
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("next page offset exceeds u32 (offset {offset}, limit {limit})")]
pub struct NextOffsetOverflow {
    offset: u32,
    limit: u32,
}

#[cfg(test)]
#[path = "pagination_tests.rs"]
mod tests;
