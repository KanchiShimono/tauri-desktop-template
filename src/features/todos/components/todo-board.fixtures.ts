import type { TodoItem } from "../model";

const at = "2026-12-01T00:00:00Z";
const notStarted = { kind: "not_started" } as const;
const inProgress = { kind: "in_progress", started_at: at } as const;

function todo(title: string, status: TodoItem["status"]): TodoItem {
  return {
    id: `todo-${title}`,
    title,
    status,
    lifecycle: { kind: "active" },
    created_at: at,
    description: null,
    assignee: null,
    assignee_id: null,
    due_at: null,
  };
}

// The server returns a single ranked list with the columns interleaved.
export const boardTodos = [
  todo("A", notStarted),
  todo("X", inProgress),
  todo("B", notStarted),
  todo("Y", inProgress),
  todo("C", notStarted),
] as const;
