use app::pagination::ListQuery;

pub(crate) struct LimitOffset {
    pub(crate) limit: u32,
    pub(crate) offset: u32,
}

impl From<ListQuery> for LimitOffset {
    fn from(query: ListQuery) -> Self {
        Self {
            limit: query.limit() + 1,
            offset: query.offset(),
        }
    }
}

#[cfg(test)]
#[path = "pagination_tests.rs"]
mod tests;
