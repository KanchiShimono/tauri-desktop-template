import { type QueryClient, mutationOptions } from "@tanstack/react-query";

import {
  type CreateAssigneeRequest,
  type DeleteAssigneeRequest,
  type RenameAssigneeRequest,
  commands,
} from "@/bindings.gen";
import { parseCommandError } from "@/lib/command-error";
import { queryKeys } from "@/lib/query";

type InvalidationContext = Readonly<{ client: Readonly<Pick<QueryClient, "invalidateQueries">> }>;

async function refreshAssignees(
  { client }: InvalidationContext,
  error: unknown,
  affectsTodos: boolean,
) {
  if (error !== null && parseCommandError(error)?.kind !== "not_found") return;

  // Renaming or deleting a person also changes the assignee summaries on their todos.
  const keys = affectsTodos ? [queryKeys.assignees, queryKeys.todos] : [queryKeys.assignees];
  await Promise.all(keys.map(async (queryKey) => client.invalidateQueries({ queryKey })));
}

export const saveAssigneeMutation = mutationOptions({
  mutationFn: async (request: Readonly<CreateAssigneeRequest | RenameAssigneeRequest>) =>
    "id" in request ? commands.renameAssignee(request) : commands.createAssignee(request),
  onSettled: async (
    _data: unknown,
    error: unknown,
    request,
    _result,
    context: InvalidationContext,
  ) => refreshAssignees(context, error, "id" in request),
});

export const deleteAssigneeMutation = mutationOptions({
  mutationFn: async (request: Readonly<DeleteAssigneeRequest>) => commands.deleteAssignee(request),
  onSettled: async (
    _data: unknown,
    error: unknown,
    _request,
    _result,
    context: InvalidationContext,
  ) => refreshAssignees(context, error, true),
});
