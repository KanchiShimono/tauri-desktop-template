use app::pagination::Page;
use app::pagination::PageLimit;
use app::pagination::UnvalidatedListQuery;
use serde::Deserialize;
use serde::Serialize;
use specta::Type;

/// Implements Serde's `Deserialize` for a DTO with `#[serde(remote = "Self")]`.
/// `expecting` describes the required object in type errors. The remote derive parses its fields.
macro_rules! deserialize_as_object {
    (impl Deserialize for $target:ty { expecting = $expecting:literal; }) => {
        impl<'de> ::serde::Deserialize<'de> for $target {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                use std::fmt;

                use serde::de::MapAccess;
                use serde::de::Visitor;
                use serde::de::value::MapAccessDeserializer;

                struct ObjectVisitor;

                impl<'de> Visitor<'de> for ObjectVisitor {
                    type Value = $target;

                    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                        formatter.write_str($expecting)
                    }

                    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                        <$target>::deserialize(MapAccessDeserializer::new(map))
                    }
                }

                deserializer.deserialize_map(ObjectVisitor)
            }
        }
    };
}
pub(super) use deserialize_as_object;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Type)]
#[serde(remote = "Self", default, deny_unknown_fields)]
pub(crate) struct Pagination {
    /// Maximum number of resources to return.
    limit: u32,
    /// Number of resources to skip.
    offset: u32,
}

deserialize_as_object! {
    impl Deserialize for Pagination {
        expecting = "a pagination object";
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
