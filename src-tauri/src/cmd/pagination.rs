use std::fmt;

use app::pagination::Page;
use app::pagination::PageLimit;
use app::pagination::UnvalidatedListQuery;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::de::MapAccess;
use serde::de::Visitor;
use serde::de::value::MapAccessDeserializer;
use specta::Type;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Type)]
#[serde(remote = "Self", default, deny_unknown_fields)]
pub(crate) struct Pagination {
    /// Maximum number of resources to return.
    limit: u32,
    /// Number of resources to skip.
    offset: u32,
}

impl<'de> Deserialize<'de> for Pagination {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObjectVisitor;

        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = Pagination;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a pagination object")
            }

            fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                // Reuse derived field parsing after excluding positional arrays.
                Pagination::deserialize(MapAccessDeserializer::new(map))
            }
        }

        deserializer.deserialize_map(ObjectVisitor)
    }
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: PageLimit::default().get().into(),
            offset: 0,
        }
    }
}

impl From<Pagination> for UnvalidatedListQuery {
    fn from(value: Pagination) -> Self {
        Self {
            limit: value.limit,
            offset: value.offset,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListResponse<T> {
    items: Vec<T>,
    next_offset: Option<u32>,
}

impl<'a, V, T> From<&'a Page<V>> for ListResponse<T>
where
    &'a V: Into<T>,
{
    fn from(page: &'a Page<V>) -> Self {
        Self {
            items: page.items().iter().map(Into::into).collect(),
            next_offset: page.next_offset(),
        }
    }
}

#[cfg(test)]
#[path = "pagination_tests.rs"]
mod tests;
