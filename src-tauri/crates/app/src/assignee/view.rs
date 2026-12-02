use domain::assignee::Assignee;
use domain::assignee::Lifecycle;
use domain::assignee::LifecycleState;
use domain::timestamp::CreatedAt;
use jiff::Timestamp;
use uuid::Uuid;

use crate::pagination::Page;

#[derive(Debug, Eq, PartialEq)]
pub struct AssigneeView {
    id: Uuid,
    name: String,
    created_at: CreatedAt,
    lifecycle: AssigneeLifecycleView,
}

impl AssigneeView {
    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn created_at(&self) -> CreatedAt {
        self.created_at
    }

    pub fn lifecycle(&self) -> AssigneeLifecycleView {
        self.lifecycle
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssigneeLifecycleView {
    Active,
    Deleted { deleted_at: Timestamp },
}

impl<L: LifecycleState> From<&Assignee<L>> for AssigneeView {
    fn from(assignee: &Assignee<L>) -> Self {
        let lifecycle = match assignee.lifecycle().into() {
            Lifecycle::Active(_) => AssigneeLifecycleView::Active,
            Lifecycle::Deleted(deleted) => AssigneeLifecycleView::Deleted {
                deleted_at: deleted.deleted_at(),
            },
        };

        Self {
            id: assignee.id().into(),
            name: assignee.name().as_ref().to_owned(),
            created_at: assignee.created_at(),
            lifecycle,
        }
    }
}

impl<L: LifecycleState, C> From<Page<Assignee<L>, C>> for Page<AssigneeView, C> {
    fn from(page: Page<Assignee<L>, C>) -> Self {
        page.map(|assignee| (&assignee).into())
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
