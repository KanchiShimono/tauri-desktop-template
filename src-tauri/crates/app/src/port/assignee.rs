mod name_search;

use domain::assignee::Active;
use domain::assignee::Assignee;
use domain::assignee::AssigneeId;

pub use self::name_search::BlankSearch;
pub use self::name_search::NameSearchKey;
use crate::assignee::list_active::ActiveAssigneeListQuery;
use crate::pagination::AssigneeCursor;
use crate::pagination::Page;
use crate::port::PortError;
use crate::port::UnitOfWork;

pub trait Query: Send + Sync {
    fn find(
        &self,
        id: AssigneeId,
    ) -> impl Future<Output = Result<Option<Assignee>, PortError>> + Send;

    /// One page of active assignees in a deterministic order with a unique tie-breaker.
    fn list_active(
        &self,
        query: ActiveAssigneeListQuery,
    ) -> impl Future<Output = Result<Page<Assignee<Active>, AssigneeCursor>, PortError>> + Send;
}

pub trait Repository: UnitOfWork {
    fn load_active(
        &mut self,
        id: AssigneeId,
    ) -> impl Future<Output = Result<Option<Assignee<Active>>, PortError>> + Send;

    fn save(
        &mut self,
        assignee: &Assignee,
    ) -> impl Future<Output = Result<Assignee, PortError>> + Send;
}
