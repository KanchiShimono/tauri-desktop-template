use std::env;
use std::fs;
use std::process;

use app::clock::SystemClock;
use app::id::UuidV7Generator;
use app::port::UnitOfWork;
use app::port::UnitOfWorkFactory;
use app::port::todo::Repository;
use domain::todo::Todo;
use jiff::Timestamp;
use serde_json::Value;
use serde_json::json;
use specta_typescript::Typescript;
use store_sqlite::store::Store;
use store_sqlite::test_db;
use tauri::Manager;
use tauri::WebviewWindow;
use tauri::WebviewWindowBuilder;
use tauri::Wry;
use tauri::async_runtime;
use tauri::ipc::CallbackFn;
use tauri::ipc::InvokeBody;
use tauri::test;
use tauri::test::INVOKE_KEY;
use tauri::test::MockRuntime;
use tauri::webview::InvokeRequest;
use uuid::Uuid;

use crate::App;

const BINDINGS: &str = "../src/bindings.gen.ts";

#[test]
fn bindings_are_up_to_date() {
    let exported = env::temp_dir().join(format!("kanban-bindings-{}.ts", process::id()));
    super::builder::<Wry>()
        .export(Typescript::default(), &exported)
        .expect("export bindings");
    let generated = fs::read_to_string(&exported).expect("read exported bindings");
    fs::remove_file(&exported).expect("remove exported bindings");

    if env::var_os("UPDATE_BINDINGS").is_some() {
        fs::write(BINDINGS, &generated).expect("write bindings");
    }

    let committed = fs::read_to_string(BINDINGS).unwrap_or_default();
    assert!(
        committed == generated,
        "{BINDINGS} is stale; run `UPDATE_BINDINGS=1 cargo test bindings_are_up_to_date`"
    );
}

fn window() -> WebviewWindow<MockRuntime> {
    window_with_store(async_runtime::block_on(test_db::store()))
}

fn window_with_store(store: Store) -> WebviewWindow<MockRuntime> {
    let app = test::mock_builder()
        .invoke_handler(super::builder().invoke_handler())
        .build(test::mock_context(test::noop_assets()))
        .expect("build app");
    app.manage(App::new(store, SystemClock, UuidV7Generator));
    WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("build window")
}

fn invoke(window: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> Result<Value, Value> {
    let request = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().expect("valid url"),
        body: InvokeBody::Json(args),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    test::get_ipc_response(window, request).map(|body| body.deserialize().expect("JSON response"))
}

fn assert_invalid_cursor(window: &WebviewWindow<MockRuntime>, cmd: &str, cursor: &str) {
    let error = invoke(
        window,
        cmd,
        json!({ "request": { "pagination": { "cursor": cursor } } }),
    )
    .expect_err("cursor belongs to the other list");
    assert_eq!(
        error,
        json!({
            "kind": "invalid_input",
            "code": "invalid_input",
            "message": "The input is invalid.",
            "violations": [{
                "field": "cursor",
                "code": "invalid_cursor",
                "message": "The pagination cursor is invalid.",
            }],
        }),
        "{cmd}"
    );
}

#[test]
fn a_todo_round_trips_through_ipc() {
    let window = window();

    let created = invoke(
        &window,
        "create_todo",
        json!({ "request": {
            "title": " Write the design ",
            "description": null,
            "assignee_id": null,
            "due_at": "2026-12-01T00:00:00+09:00",
        } }),
    )
    .expect("created");
    let todo = &created["todo"];
    assert_eq!(todo["title"], "Write the design");
    assert_eq!(todo.get("assignee_id"), Some(&Value::Null));
    assert_eq!(todo["due_at"], "2026-11-30T15:00:00Z");
    assert_eq!(todo["status"], json!({ "kind": "not_started" }));
    assert_eq!(todo["lifecycle"], json!({ "kind": "active" }));

    let moved = invoke(
        &window,
        "change_todo_status",
        json!({ "request": { "id": todo["id"], "status": "in_progress" } }),
    )
    .expect("moved");
    assert_eq!(moved["todo"]["status"]["kind"], "in_progress");

    let edited = invoke(
        &window,
        "edit_todo",
        json!({ "request": { "id": todo["id"], "due_at": null } }),
    )
    .expect("edited");
    assert_eq!(edited["todo"]["title"], "Write the design");
    assert_eq!(edited["todo"]["due_at"], Value::Null);
    assert_eq!(edited["todo"]["status"], moved["todo"]["status"]);

    let listed = invoke(&window, "list_active_todos", json!({})).expect("listed");
    let mut read = edited["todo"].clone();
    read["assignee"] = Value::Null;
    assert_eq!(listed, json!({ "items": [read], "next_cursor": null }));

    let id = json!({ "request": { "id": todo["id"] } });
    let archived = invoke(&window, "archive_todo", id.clone()).expect("archived");
    let listed = invoke(&window, "list_archived_todos", json!({ "request": {} })).expect("listed");
    read["lifecycle"] = archived["todo"]["lifecycle"].clone();
    assert_eq!(listed, json!({ "items": [read], "next_cursor": null }));
    let deleted = invoke(&window, "delete_todo", id.clone()).expect("deleted");
    assert_eq!(deleted["todo"]["lifecycle"]["kind"], "deleted");
    assert_eq!(
        deleted["todo"]["lifecycle"]["previous"],
        archived["todo"]["lifecycle"]
    );
    read["lifecycle"] = deleted["todo"]["lifecycle"].clone();
    assert_eq!(
        invoke(&window, "get_todo", id).expect("found"),
        json!({ "todo": read })
    );
}

#[test]
fn same_column_repositioning_accepts_both_placements_and_preserves_completion_times() {
    let store = async_runtime::block_on(test_db::store());
    let window = window_with_store(store.clone());
    let [c, b, a] = ["C", "B", "A"].map(|title| {
        let created = invoke(
            &window,
            "create_todo",
            json!({ "request": { "title": title } }),
        )
        .expect("create card");
        let done = invoke(
            &window,
            "change_todo_status",
            json!({
                "request": { "id": created["todo"]["id"], "status": "done" },
            }),
        )
        .expect("complete card");
        done["todo"].clone()
    });

    let neighbor_ranks = || {
        [&a, &b].map(|todo| {
            let id: Uuid = serde_json::from_value(todo["id"].clone()).expect("card id");
            async_runtime::block_on(async {
                let mut uow = store.begin().await.expect("read ranks");
                let stored = uow
                    .load_undeleted(id.into())
                    .await
                    .expect("query")
                    .expect("neighbor");
                uow.commit().await.expect("finish reading");
                stored.rank().clone()
            })
        })
    };
    let original_ranks = neighbor_ranks();
    [
        (json!({ "kind": "before", "id": a["id"] }), [&c, &a, &b]),
        (json!({ "kind": "end_of_column" }), [&a, &b, &c]),
    ]
    .into_iter()
    .for_each(|(placement, expected)| {
        let repositioned = invoke(
            &window,
            "reposition_todo",
            json!({ "request": {
                "id": c["id"], "target_status": "done", "placement": placement,
            }}),
        )
        .expect("reposition completed card");
        assert_eq!(repositioned["todo"], c);
        let page = invoke(&window, "list_active_todos", json!({})).expect("board");
        let ids: Vec<_> = page["items"]
            .as_array()
            .expect("cards")
            .iter()
            .map(|todo| &todo["id"])
            .collect();
        assert_eq!(ids, expected.map(|card| &card["id"]));
        assert_eq!(neighbor_ranks(), original_ranks);
    });
}

#[test]
fn todo_read_responses_expose_the_current_assignee_over_ipc() {
    let window = window();
    let ada = invoke(
        &window,
        "create_assignee",
        json!({ "request": { "name": "Ada" } }),
    )
    .expect("created");
    let assignee_id = &ada["assignee"]["id"];
    let create = |title: &str| {
        invoke(
            &window,
            "create_todo",
            json!({ "request": {
                "title": title,
                "description": "Review notes",
                "assignee_id": assignee_id,
                "due_at": "2026-11-30T15:00:00Z",
            } }),
        )
        .expect("assigned todo")
    };
    let created = create("Review design");
    let todo = &created["todo"];
    assert_eq!(todo.get("assignee_id"), Some(assignee_id));
    assert!(todo.get("assignee").is_none());
    let request = json!({ "request": { "id": todo["id"] } });
    for response in [created, create("Review tests")] {
        invoke(
            &window,
            "archive_todo",
            json!({ "request": { "id": response["todo"]["id"] } }),
        )
        .expect("archived");
    }
    let page = invoke(
        &window,
        "list_archived_todos",
        json!({ "request": { "pagination": { "limit": 1 } } }),
    )
    .expect("first archive page");
    let cursor = page["next_cursor"].as_str().expect("archive cursor");
    assert_invalid_cursor(&window, "list_active_assignees", cursor);
    let last = invoke(
        &window,
        "list_archived_todos",
        json!({ "request": { "pagination": { "limit": 1, "cursor": cursor } } }),
    )
    .expect("last archive page");
    assert_eq!(last["items"].as_array().expect("items").len(), 1);
    assert_eq!(last["items"][0]["id"], request["request"]["id"]);
    assert_ne!(last["items"][0]["id"], page["items"][0]["id"]);
    assert_eq!(last.get("next_cursor"), Some(&Value::Null));
    let todo = &page["items"][0];
    assert_eq!(todo["description"], "Review notes");
    assert_eq!(todo["due_at"], "2026-11-30T15:00:00Z");
    assert_eq!(todo.get("assignee_id"), Some(assignee_id));
    assert_eq!(
        todo["assignee"],
        json!({ "id": assignee_id, "name": "Ada" })
    );

    invoke(&window, "delete_todo", request.clone()).expect("deleted archived todo");
    invoke(
        &window,
        "rename_assignee",
        json!({ "request": { "id": assignee_id, "name": "Ada Lovelace" } }),
    )
    .expect("renamed");
    let found = invoke(&window, "get_todo", request.clone()).expect("deleted todo");
    assert_eq!(
        found["todo"]["assignee"],
        json!({ "id": assignee_id, "name": "Ada Lovelace" })
    );
    invoke(
        &window,
        "delete_assignee",
        json!({ "request": { "id": assignee_id, "assigned_todo_policy": "unassign" } }),
    )
    .expect("unassigned");
    let found = invoke(&window, "get_todo", request).expect("deleted todo");
    let todo = &found["todo"];
    assert_eq!(todo.get("assignee"), Some(&Value::Null));
    assert_eq!(todo.get("assignee_id"), Some(&Value::Null));
}

fn create_assignee(window: &WebviewWindow<MockRuntime>, name: &str) -> Value {
    let response = invoke(
        window,
        "create_assignee",
        json!({ "request": { "name": name } }),
    )
    .expect("created");
    response["assignee"].clone()
}

fn list_assignees(window: &WebviewWindow<MockRuntime>, request: Value) -> Value {
    invoke(
        window,
        "list_active_assignees",
        json!({ "request": request }),
    )
    .expect("listed")
}

#[test]
fn an_assignee_round_trips_through_ipc() {
    let window = window();
    let ada = create_assignee(&window, "Ada");
    let grace = create_assignee(&window, "Grace");
    assert_eq!(ada["name"], "Ada");
    assert_eq!(ada["lifecycle"], json!({ "kind": "active" }));

    assert_eq!(
        list_assignees(&window, json!({})),
        json!({ "items": [ada, grace], "next_cursor": null })
    );
    let first = list_assignees(
        &window,
        json!({ "pagination": { "limit": 1, "cursor": null } }),
    );
    assert_eq!(first["items"], json!([ada]));
    let cursor = first["next_cursor"].as_str().expect("assignee cursor");
    assert_invalid_cursor(&window, "list_archived_todos", cursor);
    assert_eq!(
        list_assignees(&window, json!({ "pagination": { "cursor": cursor } })),
        json!({ "items": [grace], "next_cursor": null })
    );

    let deleted = invoke(
        &window,
        "delete_assignee",
        json!({ "request": { "id": ada["id"], "assigned_todo_policy": "reject" } }),
    )
    .expect("deleted");
    assert_eq!(deleted["assignee"]["lifecycle"]["kind"], "deleted");
}

#[test]
fn assignee_search_accepts_optional_text_and_pages_only_matching_names() {
    let window = window();
    let yamada = create_assignee(&window, "山田　太郎");
    let ada = create_assignee(&window, "Ada");
    let sato = create_assignee(&window, "佐藤 太郎");
    for request in [
        json!({}),
        json!({ "search_query": null }),
        json!({ "search_query": "" }),
        json!({ "search_query": "　\t\u{00a0}" }),
    ] {
        assert_eq!(
            list_assignees(&window, request),
            json!({ "items": [yamada, ada, sato], "next_cursor": null })
        );
    }
    let first = list_assignees(
        &window,
        json!({ "search_query": "太郎", "pagination": { "limit": 1 } }),
    );
    assert_eq!(first["items"], json!([yamada]));
    let cursor = first["next_cursor"].as_str().expect("next matching page");
    assert_eq!(
        list_assignees(
            &window,
            json!({ "search_query": "太郎", "pagination": { "limit": 1, "cursor": cursor } })
        ),
        json!({ "items": [sato], "next_cursor": null }),
    );
    assert_eq!(
        list_assignees(&window, json!({ "search_query": "花子" })),
        json!({ "items": [], "next_cursor": null })
    );

    for (pagination, field, code) in [
        (json!({ "limit": 0 }), "limit", "too_small"),
        (json!({ "limit": 101 }), "limit", "too_large"),
        (json!({ "cursor": "invalid" }), "cursor", "invalid_cursor"),
    ] {
        let rejection = invoke(
            &window,
            "list_active_assignees",
            json!({ "request": { "search_query": "太郎", "pagination": pagination } }),
        )
        .expect_err("invalid pagination");
        assert_eq!(rejection["kind"], "invalid_input");
        assert_eq!(rejection["violations"][0]["field"], field);
        assert_eq!(rejection["violations"][0]["code"], code);
    }
}

#[test]
fn the_board_returns_more_than_one_hundred_todos_in_one_response() {
    let expected_ids: Vec<_> = (1..=101).map(Uuid::from_u128).collect();
    let store = async_runtime::block_on(async {
        let store = test_db::store().await;
        let mut uow = store.begin().await.expect("begin seeding the board");
        for &id in &expected_ids {
            let todo = Todo::new(
                id.into(),
                "Task".parse().expect("valid title"),
                None,
                None,
                None,
                Timestamp::UNIX_EPOCH.into(),
                format!("c{:03}", id.as_u128()).parse().expect("valid rank"),
            );
            uow.save(&todo.into_any()).await.expect("store active todo");
        }
        uow.commit().await.expect("commit board todos");
        store
    });
    let window = window_with_store(store);
    let page = invoke(&window, "list_active_todos", json!({})).expect("whole board");
    let items = page["items"].as_array().expect("board items");
    assert_eq!(items.len(), expected_ids.len());
    for (item, id) in items.iter().zip(expected_ids) {
        assert_eq!(item["id"], json!(id));
    }
    assert_eq!(page.get("next_cursor"), Some(&Value::Null));
}

#[test]
fn a_failed_command_rejects_with_a_command_error() {
    let window = window();

    let invalid = invoke(
        &window,
        "create_todo",
        json!({ "request": { "title": " ", "description": null, "assignee_id": null, "due_at": null } }),
    )
    .expect_err("invalid");
    assert_eq!(
        invalid,
        json!({
            "kind": "invalid_input",
            "code": "invalid_input",
            "message": "The input is invalid.",
            "violations": [{
                "field": "title",
                "code": "blank",
                "message": "Title must contain a non-whitespace character.",
            }],
        })
    );

    for (limit, code) in [(0, "too_small"), (101, "too_large")] {
        let invalid = invoke(
            &window,
            "list_archived_todos",
            json!({ "request": { "pagination": { "limit": limit } } }),
        )
        .expect_err("invalid limit");
        assert_eq!(invalid["kind"], "invalid_input");
        assert_eq!(invalid["violations"][0]["field"], "limit");
        assert_eq!(invalid["violations"][0]["code"], code);
    }

    let missing = invoke(
        &window,
        "get_todo",
        json!({ "request": { "id": "00000000-0000-0000-0000-000000000001" } }),
    )
    .expect_err("missing");
    assert_eq!(missing["kind"], "not_found");
    assert_eq!(missing["code"], "todo_not_found");
}

#[test]
fn a_malformed_request_rejects_with_a_message() {
    let window = window();

    for (cmd, args) in [
        ("get_todo", json!({ "request": { "id": "not-a-uuid" } })),
        (
            "get_todo",
            json!({ "request": { "id": "00000000-0000-0000-0000-000000000001", "extra": true } }),
        ),
        ("get_todo", json!({})),
        (
            "list_active_assignees",
            json!({ "request": { "offset": 1 } }),
        ),
        (
            "list_active_assignees",
            json!({ "request": { "search_query": 7 } }),
        ),
        ("list_archived_todos", json!({ "request": { "limit": 20 } })),
        ("list_archived_todos", json!({})),
        (
            "list_active_assignees",
            json!({ "request": { "pagination": { "offset": 0 } } }),
        ),
        (
            "list_archived_todos",
            json!({ "request": { "pagination": { "cursor": 7 } } }),
        ),
        (
            "list_archived_todos",
            json!({ "request": { "pagination": null } }),
        ),
    ] {
        let rejection = invoke(&window, cmd, args).expect_err("rejected");
        assert!(rejection.is_string(), "{cmd}: {rejection}");
    }
}

#[test]
fn list_commands_report_which_object_is_expected() {
    let window = window();

    for (cmd, request, expected) in [
        (
            "list_active_assignees",
            json!([{}]),
            "expected a list request object",
        ),
        (
            "list_archived_todos",
            json!([{}]),
            "expected a list request object",
        ),
        (
            "list_archived_todos",
            json!({ "pagination": [] }),
            "expected a pagination object",
        ),
    ] {
        let error = invoke(&window, cmd, json!({ "request": request })).expect_err("array input");
        let message = error.as_str().expect("IPC deserialization error message");
        assert!(message.contains(expected), "{cmd}: {message}");
    }
}
