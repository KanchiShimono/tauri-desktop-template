use app::pagination::Page;
use serde::Serialize;
use specta::Type;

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
