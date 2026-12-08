use app::presence::Presence;
use app::todo::change_status::TodoStatusInput;
use app::todo::change_status::UnvalidatedChangeTodoStatusInput;
use app::todo::edit::UnvalidatedEditTodoInput;
use app::todo::view::TodoView;
use domain::todo;
use jiff::Timestamp;
use serde_json::Value;
use serde_json::json;
use uuid::Uuid;

use super::ChangeTodoStatusRequest;
use super::CreateTodoRequest;
use super::EditTodoRequest;
use super::RepositionTodoRequest;
use super::Todo;

fn edit(request: Value) -> UnvalidatedEditTodoInput {
    serde_json::from_value::<EditTodoRequest>(request)
        .expect("valid request")
        .into()
}

#[test]
fn an_archived_done_todo_serializes_each_recorded_timestamp() {
    let created_at = Timestamp::from_nanosecond(1).expect("valid creation time");
    let started_at = Timestamp::from_second(1).expect("valid time");
    let completed_at = Timestamp::from_second(2).expect("valid time");
    let archived_at = Timestamp::new(3, 123_456_789).expect("valid archive time");

    let archived = todo::Todo::new(
        Uuid::nil().into(),
        "Task".parse().expect("valid title"),
        None,
        None,
        None,
        created_at.into(),
        "a1".parse().expect("valid rank"),
    )
    .start(started_at.into())
    .complete(completed_at.into())
    .archive(archived_at.into());
    let dto = Todo::from(&TodoView::from(&archived));
    let value = serde_json::to_value(dto).expect("serializable");

    assert_eq!(value["created_at"], "1970-01-01T00:00:00.000000001Z");
    assert_eq!(
        value["status"],
        json!({
            "kind": "done",
            "started_at": "1970-01-01T00:00:01Z",
            "completed_at": "1970-01-01T00:00:02Z",
        })
    );
    assert_eq!(
        value["lifecycle"],
        json!({ "kind": "archived", "archived_at": "1970-01-01T00:00:03.123456789Z" })
    );
}

#[test]
fn an_omitted_field_is_absent_and_a_null_field_is_cleared() {
    let id = Uuid::from_u128(1);

    let UnvalidatedEditTodoInput {
        id: _,
        title,
        description,
        assignee_id,
        due_at,
        started_at,
        completed_at,
    } = edit(json!({ "id": id }));
    assert!(title.is_absent());
    assert!(description.is_absent());
    assert!(assignee_id.is_absent());
    assert!(due_at.is_absent());
    assert!(started_at.is_absent());
    assert!(completed_at.is_absent());

    let cleared =
        edit(json!({ "id": id, "description": null, "assignee_id": null, "due_at": null }));
    assert_eq!(cleared.description, Presence::Present(None));
    assert_eq!(cleared.assignee_id, Presence::Present(None));
    assert_eq!(cleared.due_at, Presence::Present(None));

    let changed =
        edit(json!({ "id": id, "title": "Renamed", "started_at": "2026-11-27T00:00:00Z" }));
    assert_eq!(changed.title, Presence::Present("Renamed".to_owned()));
    assert!(changed.started_at.is_present());
}

#[test]
fn a_field_that_cannot_be_null_rejects_null() {
    for field in ["title", "started_at", "completed_at"] {
        let request = json!({ "id": Uuid::from_u128(1), field: null });

        let error = serde_json::from_value::<EditTodoRequest>(request).expect_err("rejected");

        assert!(error.is_data(), "{field}: {error}");
    }
}

#[test]
fn unknown_request_fields_are_rejected() {
    let creating =
        json!({ "title": "Task", "description": null, "assignee_id": null, "dueAt": null });
    let editing = json!({ "id": Uuid::from_u128(1), "dueAt": null });
    let repositioning = json!({
        "id": Uuid::from_u128(1), "target_status": "done",
        "placement": { "kind": "end_of_column", "id": Uuid::from_u128(2) },
    });

    assert!(serde_json::from_value::<CreateTodoRequest>(creating).is_err());
    assert!(serde_json::from_value::<EditTodoRequest>(editing).is_err());
    assert!(serde_json::from_value::<RepositionTodoRequest>(repositioning).is_err());
}

#[test]
fn the_status_is_named_in_snake_case() {
    for (name, expected) in [
        ("not_started", TodoStatusInput::NotStarted),
        ("in_progress", TodoStatusInput::InProgress),
        ("done", TodoStatusInput::Done),
    ] {
        let request = json!({ "id": Uuid::from_u128(1), "status": name });
        let request: ChangeTodoStatusRequest =
            serde_json::from_value(request).expect("valid request");

        let input = UnvalidatedChangeTodoStatusInput::from(request);

        assert_eq!(input.status, expected);
    }
}
