use domain::assignee::Assignee;
use domain::todo::Active;
use domain::todo::NotStarted;
use domain::todo::StatusKind;
use domain::todo::Todo;
use jiff::Timestamp;
use uuid::Uuid;

use crate::port::PortError;
use crate::todo::view::ActiveLifecycleView;
use crate::todo::view::ArchivedLifecycleView;
use crate::todo::view::PreviousTodoLifecycleView;
use crate::todo::view::TodoLifecycleView;
use crate::todo::view::TodoReadView;
use crate::todo::view::TodoStatusView;
use crate::todo::view::TodoView;

fn new_todo(id: u128) -> Todo<Active, NotStarted> {
    Todo::new(
        Uuid::from_u128(id).into(),
        "Task".parse().expect("valid title"),
        None,
        None,
        None,
        Timestamp::UNIX_EPOCH.into(),
        "a1".parse().expect("valid rank"),
    )
}

#[test]
fn a_saved_todo_preserves_each_optional_field_independently() {
    let id = Uuid::from_u128(8);
    let created_at = Timestamp::new(1, 8).expect("valid creation time").into();
    let assignee_id = Uuid::from_u128(15);
    let due_at = Timestamp::new(42, 123).expect("valid deadline");
    let notes = Some("line one\n  line two");
    for (description, assignee, due) in [
        (None, None, None),
        (notes, None, None),
        (None, Some(assignee_id), None),
        (None, None, Some(due_at)),
        (notes, Some(assignee_id), Some(due_at)),
    ] {
        let saved = Todo::new(
            id.into(),
            "Review design".parse().expect("valid title"),
            description.map(|text| text.parse().expect("valid description")),
            assignee.map(Into::into),
            due.map(Into::into),
            created_at,
            "a1".parse().expect("valid rank"),
        )
        .into_any();
        let view = TodoView::from(&saved);
        assert_eq!(view.id(), id);
        assert_eq!(view.title(), "Review design");
        assert_eq!(view.description(), description);
        assert_eq!(view.assignee_id(), assignee);
        assert_eq!(view.due_at(), due);
        assert_eq!(view.created_at(), created_at);
        assert_eq!(view.status(), TodoStatusView::NotStarted);
        assert_eq!(view.lifecycle(), TodoLifecycleView::Active);
    }
}

#[test]
fn status_times_and_the_lifecycle_before_deletion_are_independent() {
    let started_at = Timestamp::new(1, 1).expect("valid start");
    let completed_at = Timestamp::new(2, 2).expect("valid completion");
    let archived_at = Timestamp::new(3, 3).expect("valid archive time").into();
    let deleted_at = Timestamp::new(4, 4).expect("valid deletion time");
    let started = new_todo(8).start(started_at.into());
    assert_eq!(
        TodoView::from(&started).status(),
        TodoStatusView::InProgress { started_at }
    );
    let done = started.complete(completed_at.into());
    let archived = done.clone().archive(archived_at);
    let done_status = TodoStatusView::Done {
        started_at,
        completed_at,
    };
    let view = TodoView::from(&archived);
    assert_eq!(
        view.lifecycle(),
        TodoLifecycleView::Archived { archived_at }
    );
    assert_eq!(view.status(), done_status);

    for (deleted, previous) in [
        (
            done.delete(deleted_at).into_any(),
            PreviousTodoLifecycleView::Active,
        ),
        (
            archived.delete(deleted_at).into_any(),
            PreviousTodoLifecycleView::Archived { archived_at },
        ),
    ] {
        let view = TodoView::from(&deleted);
        assert_eq!(view.status(), done_status);
        assert_eq!(
            view.lifecycle(),
            TodoLifecycleView::Deleted {
                deleted_at,
                previous
            }
        );
    }
}

#[test]
fn a_read_view_pairs_the_todos_assignee_id_with_the_current_name() {
    let ada = Assignee::new(
        Uuid::max().into(),
        "Ada".parse().expect("valid name"),
        Timestamp::UNIX_EPOCH.into(),
    );
    let todo = new_todo(8);
    let todo = todo.change_status(StatusKind::NotStarted, Timestamp::UNIX_EPOCH);
    let active = TodoReadView::<ActiveLifecycleView>::new(&todo, None).expect("unassigned");
    assert_eq!(active.assignee(), None);
    assert!(matches!(
        TodoReadView::<ActiveLifecycleView>::new(&todo, Some(ada.name())),
        Err(PortError::Backend(_))
    ));

    let archived_at = Timestamp::new(3, 1).expect("valid archive time").into();
    let todo = todo.reassign(&ada).archive(archived_at);
    assert!(matches!(
        TodoReadView::<ArchivedLifecycleView>::new(&todo, None),
        Err(PortError::Backend(_))
    ));
    let archived =
        TodoReadView::<ArchivedLifecycleView>::new(&todo, Some(ada.name())).expect("assigned");
    let assignee = archived.assignee().expect("assigned");
    assert_eq!((assignee.id(), assignee.name()), (Uuid::max(), "Ada"));
    assert_eq!(archived.lifecycle().archived_at(), archived_at);
}
