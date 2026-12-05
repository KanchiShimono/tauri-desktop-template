use domain::todo::Active;
use domain::todo::Status;
use domain::todo::StatusKind;
use domain::todo::Todo;
use domain::todo::TodoByUndeleted;
use domain::todo::TodoId;
use domain::todo::TodoRank;
use domain::todo::TodoRankError;
use domain::todo::Undeleted;
use jiff::Timestamp;
use thiserror::Error;
use uuid::Uuid;

use crate::app::App;
use crate::error::AppError;
use crate::error::ErrorInfo;
use crate::error::FieldViolation;
use crate::error::PublicReason;
use crate::error::Violations;
use crate::port::Clock;
use crate::port::PortError;
use crate::port::UnitOfWorkFactory;
use crate::port::todo::Repository;
use crate::todo::TodoArchived;
use crate::todo::TodoNotFound;
use crate::todo::change_status::TodoStatusInput;
use crate::todo::view::TodoView;

#[derive(Clone, Copy, Debug)]
pub enum TodoPlacementInput {
    Before(Uuid),
    EndOfColumn,
}

#[derive(Debug)]
enum TodoPlacement {
    Before(TodoId),
    EndOfColumn,
}

impl From<TodoPlacementInput> for TodoPlacement {
    fn from(input: TodoPlacementInput) -> Self {
        match input {
            TodoPlacementInput::Before(id) => Self::Before(id.into()),
            TodoPlacementInput::EndOfColumn => Self::EndOfColumn,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UnvalidatedRepositionTodoInput {
    pub id: Uuid,
    pub target_status: TodoStatusInput,
    pub placement: TodoPlacementInput,
}

#[derive(Debug)]
struct RepositionTodoCommand {
    id: TodoId,
    target_status: StatusKind,
    placement: TodoPlacement,
}

impl TryFrom<UnvalidatedRepositionTodoInput> for RepositionTodoCommand {
    type Error = RepositionTodoError;

    fn try_from(input: UnvalidatedRepositionTodoInput) -> Result<Self, Self::Error> {
        let id = input.id.into();
        match input.placement.into() {
            TodoPlacement::Before(anchor) if anchor == id => {
                Err(RepositionTodoError::SelfAnchor(id))
            }
            placement => Ok(Self {
                id,
                target_status: input.target_status.into(),
                placement,
            }),
        }
    }
}

#[derive(Debug, Error)]
pub enum RepositionTodoError {
    #[error("Todo {0} cannot be placed before itself.")]
    SelfAnchor(TodoId),
    #[error(transparent)]
    NotFound(#[from] TodoNotFound),
    #[error(transparent)]
    Archived(#[from] TodoArchived),
    #[error("Todo {0} is no longer in the target column.")]
    PlacementChanged(TodoId),
    #[error(transparent)]
    Rank(#[from] TodoRankError),
    #[error(transparent)]
    Port(#[from] PortError),
}

impl AppError for RepositionTodoError {
    fn describe(&self) -> ErrorInfo {
        match self {
            Self::SelfAnchor(_) => ErrorInfo::InvalidInput(Violations::one(FieldViolation::new(
                "placement",
                "self_anchor",
                self.to_string(),
            ))),
            Self::NotFound(error) => error.describe(),
            Self::Archived(error) => error.describe(),
            Self::PlacementChanged(_) => ErrorInfo::Conflict(PublicReason {
                code: "todo_placement_changed",
                message: self.to_string(),
            }),
            Self::Rank(_) => ErrorInfo::Internal,
            Self::Port(error) => error.describe(),
        }
    }
}

impl<S, C, I> App<S, C, I>
where
    S: UnitOfWorkFactory,
    S::UnitOfWork: Repository,
    C: Clock,
{
    pub async fn reposition_todo(
        &self,
        input: UnvalidatedRepositionTodoInput,
    ) -> Result<TodoView, RepositionTodoError> {
        let command = input.try_into()?;
        let now = self.clock.now();
        let todo = self
            .transact(async |uow| reposition_todo(uow, command, now).await)
            .await?;
        Ok((&todo).into())
    }
}

async fn reposition_todo<U: Repository>(
    uow: &mut U,
    command: RepositionTodoCommand,
    now: Timestamp,
) -> Result<Todo, RepositionTodoError> {
    let RepositionTodoCommand {
        id,
        target_status,
        placement,
    } = command;
    let todo = uow.load_undeleted(id).await?;
    let todo = active_source(id, todo)?;

    let plan = match placement {
        TodoPlacement::Before(anchor_id) => {
            let anchor = uow.load_undeleted(anchor_id).await?;
            let anchor = active_anchor(anchor_id, target_status, anchor)?;
            let next_in_same_column = match target_status == todo.status().into() {
                true => {
                    uow.next_active_id_in_status(target_status, todo.rank())
                        .await?
                }
                false => None,
            };
            RepositionPlan::before(&anchor, next_in_same_column)
        }
        TodoPlacement::EndOfColumn => {
            let last = uow.last_active_rank_in_status(target_status).await?;
            RepositionPlan::end_of_column(todo.rank(), last)
        }
    };

    let new_rank = match plan {
        RepositionPlan::Unchanged => return Ok(todo.into_any()),
        RepositionPlan::StatusOnly => None,
        RepositionPlan::Before(right) => {
            let left = uow.global_rank_before(&right, id).await?;
            Some(TodoRank::between(left.as_ref(), Some(&right))?)
        }
        RepositionPlan::After(left) => {
            let right = uow.global_rank_after(&left, id).await?;
            Some(TodoRank::between(Some(&left), right.as_ref())?)
        }
    };
    let todo = match new_rank {
        Some(rank) => todo.reorder(rank),
        None => todo,
    };
    let todo = todo.change_status(target_status, now).into_any();
    Ok(uow.save(&todo).await?)
}

fn active_source(
    id: TodoId,
    todo: Option<Todo<Undeleted, Status>>,
) -> Result<Todo<Active, Status>, RepositionTodoError> {
    match todo.map(Into::into) {
        Some(TodoByUndeleted::Active(todo)) => Ok(todo),
        Some(TodoByUndeleted::Archived(_)) => Err(TodoArchived(id).into()),
        None => Err(TodoNotFound(id).into()),
    }
}

fn active_anchor(
    id: TodoId,
    target_status: StatusKind,
    anchor: Option<Todo<Undeleted, Status>>,
) -> Result<Todo<Active, Status>, RepositionTodoError> {
    match anchor.map(Into::into) {
        Some(TodoByUndeleted::Active(anchor)) if target_status == anchor.status().into() => {
            Ok(anchor)
        }
        _ => Err(RepositionTodoError::PlacementChanged(id)),
    }
}

enum RepositionPlan {
    Unchanged,
    StatusOnly,
    Before(TodoRank),
    After(TodoRank),
}

impl RepositionPlan {
    fn before(anchor: &Todo<Active, Status>, next_in_same_column: Option<TodoId>) -> Self {
        match next_in_same_column {
            Some(id) if id == anchor.id() => Self::Unchanged,
            _ => Self::Before(anchor.rank().clone()),
        }
    }

    fn end_of_column(current: &TodoRank, last: Option<TodoRank>) -> Self {
        match last {
            None => Self::StatusOnly,
            Some(last) if &last == current => Self::Unchanged,
            Some(last) => Self::After(last),
        }
    }
}

#[cfg(test)]
#[path = "reposition_tests.rs"]
mod tests;
