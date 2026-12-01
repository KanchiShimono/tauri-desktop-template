import { z } from "zod";

import type { CreateTodoRequest, EditTodoRequest } from "@/bindings.gen";

import type { TodoItem } from "../../model";

export const todoFormSchema = z.object({
  title: z.string().regex(/\P{White_Space}/u, "blank"),
  description: z.string(),
  assignee_id: z.string().nullable(),
  due_at: z.string().nullable(),
  started_at: z.string().nullable(),
  completed_at: z.string().nullable(),
});

export type TodoFormValues = z.infer<typeof todoFormSchema>;

export function todoFormDefaults(todo?: TodoItem): TodoFormValues {
  return {
    title: todo?.title ?? "",
    description: todo?.description ?? "",
    assignee_id: todo?.assignee_id ?? null,
    due_at: todo?.due_at ?? null,
    started_at: todo && todo.status.kind !== "not_started" ? todo.status.started_at : null,
    completed_at: todo?.status.kind === "done" ? todo.status.completed_at : null,
  };
}

export function todoFormRequest(
  values: Readonly<TodoFormValues>,
  todo?: TodoItem,
): CreateTodoRequest | EditTodoRequest {
  const { title, assignee_id, due_at, started_at, completed_at } = values;
  const description = values.description || null;
  if (!todo) return { title, description, assignee_id, due_at };

  const patch: EditTodoRequest = { id: todo.id };
  if (title !== todo.title) patch.title = title;
  if (description !== todo.description) patch.description = description;
  if (assignee_id !== todo.assignee_id) patch.assignee_id = assignee_id;
  if (due_at !== todo.due_at) patch.due_at = due_at;
  if (
    todo.status.kind !== "not_started" &&
    started_at !== null &&
    started_at !== todo.status.started_at
  ) {
    patch.started_at = started_at;
  }
  if (
    todo.status.kind === "done" &&
    completed_at !== null &&
    completed_at !== todo.status.completed_at
  ) {
    patch.completed_at = completed_at;
  }
  return patch;
}
