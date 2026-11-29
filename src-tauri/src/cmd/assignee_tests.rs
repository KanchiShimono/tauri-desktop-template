use app::assignee::delete::AssignedTodoPolicy;
use app::assignee::delete::UnvalidatedDeleteAssigneeInput;
use serde_json::json;
use uuid::Uuid;

use super::DeleteAssigneeRequest;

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
