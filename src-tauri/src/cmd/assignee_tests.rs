use app::assignee::delete::AssignedTodoPolicy;
use app::assignee::delete::UnvalidatedDeleteAssigneeInput;
use app::pagination::UnvalidatedListQuery;
use serde_json::json;
use uuid::Uuid;

use super::DeleteAssigneeRequest;
use super::ListActiveAssigneesRequest;

#[test]
fn the_assigned_todo_policy_is_named_in_snake_case() {
    for (name, expected) in [
        ("reject", AssignedTodoPolicy::Reject),
        ("unassign", AssignedTodoPolicy::Unassign),
    ] {
        let request = json!({ "id": Uuid::from_u128(1), "assigned_todo_policy": name });
        let request: DeleteAssigneeRequest =
            serde_json::from_value(request).expect("valid request");

        let input = UnvalidatedDeleteAssigneeInput::from(request);

        assert_eq!(input.assigned_todo_policy, expected);
    }
}

#[test]
fn a_list_request_keeps_its_limit_and_offset() {
    let request = json!({ "limit": 20, "offset": u32::MAX });
    let request: ListActiveAssigneesRequest =
        serde_json::from_value(request).expect("valid request");

    let query = UnvalidatedListQuery::from(request);

    assert_eq!((query.limit, query.offset), (20, u32::MAX));
}
