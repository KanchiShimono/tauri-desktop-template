use crate::app::App;
use crate::assignee::view::AssigneeView;
use crate::pagination::AssigneeCursor;
use crate::pagination::ListError;
use crate::pagination::ListQuery;
use crate::pagination::ListQueryError;
use crate::pagination::Page;
use crate::pagination::UnvalidatedListQuery;
use crate::port::assignee::NameSearchKey;
use crate::port::assignee::Query;

#[derive(Clone, Debug)]
pub struct UnvalidatedActiveAssigneeListQuery {
    pub pagination: UnvalidatedListQuery,
    pub search_query: Option<String>,
}

impl From<UnvalidatedListQuery> for UnvalidatedActiveAssigneeListQuery {
    fn from(pagination: UnvalidatedListQuery) -> Self {
        Self {
            pagination,
            search_query: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActiveAssigneeListQuery {
    pagination: ListQuery<AssigneeCursor>,
    search_query: Option<NameSearchKey>,
}

impl ActiveAssigneeListQuery {
    pub const fn pagination(&self) -> ListQuery<AssigneeCursor> {
        self.pagination
    }

    pub fn search_query(&self) -> Option<&NameSearchKey> {
        self.search_query.as_ref()
    }
}

impl TryFrom<UnvalidatedActiveAssigneeListQuery> for ActiveAssigneeListQuery {
    type Error = ListQueryError;

    fn try_from(raw: UnvalidatedActiveAssigneeListQuery) -> Result<Self, Self::Error> {
        Ok(Self {
            pagination: raw.pagination.try_into()?,
            search_query: raw
                .search_query
                .as_deref()
                .and_then(|text| text.parse::<NameSearchKey>().ok()),
        })
    }
}

impl<S, C, I> App<S, C, I>
where
    S: Query,
{
    pub async fn list_active_assignees(
        &self,
        input: impl Into<UnvalidatedActiveAssigneeListQuery>,
    ) -> Result<Page<AssigneeView, AssigneeCursor>, ListError> {
        let query = input.into().try_into()?;
        Ok(self.store.list_active(query).await?.into())
    }
}

#[cfg(test)]
#[path = "list_active_tests.rs"]
mod tests;
