import { type QueryClient, mutationOptions } from "@tanstack/react-query";

import {
  type CreateTodoRequest,
  type EditTodoRequest,
  type RepositionTodoRequest,
  type TodoStatusKind,
  commands,
} from "@/bindings.gen";
import { parseCommandError } from "@/lib/command-error";
import { type ReadonlyData, queryKeys } from "@/lib/query";

type TodoChange =
  | { readonly kind: "move"; readonly id: string; readonly status: TodoStatusKind }
  | { readonly kind: "reposition"; readonly request: ReadonlyData<RepositionTodoRequest> }
  | { readonly kind: "archive" | "restore" | "delete"; readonly id: string };

async function refreshTodoLists(
  _data: unknown,
  cause: unknown,
  _variables: unknown,
  _result: unknown,
  { client }: Readonly<{ client: Readonly<Pick<QueryClient, "invalidateQueries">> }>,
) {
  const error = parseCommandError(cause);
  if (error?.kind === "invalid_input") {
    const staleAssignee = error.violations.some(
      ({ field, code }) => field === "assignee_id" && code === "not_found",
    );
    const staleStatus = error.violations.some(
      ({ code }) => code === "not_started" || code === "not_completed",
    );
    if (staleAssignee) {
      await client.invalidateQueries({ queryKey: queryKeys.assignees });
    } else if (!staleStatus) {
      return;
    }
  } else if (cause !== null && error?.kind !== "not_found" && error?.kind !== "conflict") {
    return;
  }
  await client.invalidateQueries({ queryKey: queryKeys.todos });
}

export const saveTodoMutation = mutationOptions({
  mutationFn: async (request: Readonly<CreateTodoRequest | EditTodoRequest>) =>
    "id" in request ? commands.editTodo(request) : commands.createTodo(request),
  onSettled: refreshTodoLists,
});

export const changeTodoMutation = mutationOptions({
  mutationFn: async (change: TodoChange) => {
    if (change.kind === "move") {
      return commands.changeTodoStatus({ id: change.id, status: change.status });
    }
    if (change.kind === "reposition") return commands.repositionTodo(change.request);
    const command = {
      archive: commands.archiveTodo,
      restore: commands.unarchiveTodo,
      delete: commands.deleteTodo,
    };
    return command[change.kind]({ id: change.id });
  },
  onSettled: refreshTodoLists,
});
