use jiff::Timestamp;
use macros::From;
use macros::Into;

#[derive(Clone, Copy, Debug, Eq, From, Hash, Into, Ord, PartialEq, PartialOrd)]
pub struct CreatedAt(Timestamp);
