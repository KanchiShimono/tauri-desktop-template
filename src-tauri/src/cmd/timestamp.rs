use domain::timestamp::CreatedAt;
use domain::todo::ArchivedAt;
use macros::From;
use macros::Into;
use serde::Deserialize;
use serde::Serialize;
use specta::Type;

#[derive(Clone, Copy, Debug, Deserialize, Eq, From, Into, PartialEq, Serialize, Type)]
#[specta(type = String)]
pub(crate) struct Timestamp(jiff::Timestamp);

impl From<CreatedAt> for Timestamp {
    fn from(value: CreatedAt) -> Self {
        Self(value.into())
    }
}

impl From<ArchivedAt> for Timestamp {
    fn from(value: ArchivedAt) -> Self {
        Self(value.into())
    }
}
