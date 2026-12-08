import type { RepositionTodoRequest, TodoRead, TodoStatusKind } from "@/bindings.gen";
import type { ReadonlyData } from "@/lib/query";

export type TodoItem = ReadonlyData<TodoRead>;

export const todoStatuses = [
  "not_started",
  "in_progress",
  "done",
] as const satisfies readonly TodoStatusKind[];
export type TodoCardAction = "edit" | "delete" | "archive" | "restore" | TodoStatusKind;
export type TodoActions = Readonly<{
  busy: boolean;
  onAction: (action: TodoCardAction, todo: TodoItem) => void;
}>;

export type RepositionRequest = ReadonlyData<RepositionTodoRequest>;
export type RepositionTodoHandler = (request: RepositionRequest) => Promise<void>;
