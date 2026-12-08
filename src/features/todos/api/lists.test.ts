import { InfiniteQueryObserver, MutationObserver, QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

import {
  type CommandError,
  type EditTodoRequest,
  MAX_LIST_LIMIT,
  type Todo,
  commands,
} from "@/bindings.gen";
import { assigneeOptionsQuery } from "@/features/assignees/api/queries";
import type { ReadonlyData } from "@/lib/query";

import { changeTodoMutation, saveTodoMutation } from "./mutations";
import { activeTodosQuery, archivedTodosQuery } from "./queries";

const active = {
  id: "00000000-0000-0000-0000-000000000001",
  title: "First todo",
  description: null,
  assignee_id: null,
  created_at: "2026-11-30T00:00:00Z",
  due_at: null,
  status: { kind: "not_started" },
  lifecycle: { kind: "active" },
} as const satisfies Todo;
const changedAt = "2026-12-01T02:00:00.000Z";
const archived = {
  ...active,
  id: "00000000-0000-0000-0000-000000000002",
  lifecycle: { kind: "archived", archived_at: changedAt },
} satisfies Todo;
const assignee = { id: "00000000-0000-0000-0000-000000000003", name: "Ada" };
const choicesKey = assigneeOptionsQuery(assignee.name).queryKey;
const done = {
  ...active,
  id: "00000000-0000-0000-0000-000000000004",
  status: {
    kind: "done",
    started_at: "2026-12-01T01:00:00Z",
    completed_at: "2026-12-01T03:00:00Z",
  },
} as const satisfies Todo;

const repositionBeforeDone = {
  kind: "reposition",
  request: { id: active.id, target_status: "done", placement: { kind: "before", id: done.id } },
} as const;

function clientWithCachedLists() {
  const client = new QueryClient();
  client.setQueryData(activeTodosQuery.queryKey, [{ ...done, assignee: null }]);
  client.setQueryData(archivedTodosQuery.queryKey, {
    pages: [{ items: [{ ...archived, assignee: null }], next_cursor: null }],
    pageParams: [null],
  });
  client.setQueryData(choicesKey, {
    pages: [{ items: [assignee], next_cursor: null }],
    pageParams: [null],
  });
  return client;
}

function listInvalidation(client: Readonly<QueryClient>) {
  return {
    board: client.getQueryState(activeTodosQuery.queryKey)?.isInvalidated,
    archive: client.getQueryState(archivedTodosQuery.queryKey)?.isInvalidated,
    choices: client.getQueryState(choicesKey)?.isInvalidated,
  };
}

const onlyTodoLists = { board: true, archive: true, choices: false };

function invalidField(
  field: keyof EditTodoRequest,
  code: string,
  message: string,
): ReadonlyData<CommandError> {
  return {
    kind: "invalid_input",
    code: "invalid_input",
    message: "The input is invalid.",
    violations: [{ field, code, message }],
  };
}

async function invalidationAfterRejectedEdit(
  fields: Readonly<Omit<EditTodoRequest, "id">>,
  error: ReadonlyData<CommandError>,
) {
  const client = clientWithCachedLists();
  vi.spyOn(commands, "editTodo").mockRejectedValueOnce(error);
  const save = new MutationObserver(client, saveTodoMutation);
  await expect(save.mutate({ id: done.id, ...fields })).rejects.toEqual(error);
  return listInvalidation(client);
}

afterEach(() => {
  vi.restoreAllMocks();
});

it("returns the board's active todos in one request", async () => {
  const items = [
    { ...active, assignee: null },
    { ...done, assignee: null },
  ];
  const list = vi
    .spyOn(commands, "listActiveTodos")
    .mockResolvedValueOnce({ items, next_cursor: null });

  await expect(new QueryClient().query(activeTodosQuery)).resolves.toEqual(items);
  expect(list).toHaveBeenCalledExactlyOnceWith();
});

it("appends the next archive page and stops even when the final page is full", async () => {
  const count = 2 * MAX_LIST_LIMIT;
  const nextCursor = "T6-z_Q";
  const todos = Array.from({ length: count }, (_, index) => ({
    ...archived,
    assignee: null,
    id: `00000000-0000-0000-0000-${String(count - index).padStart(12, "0")}`,
  }));
  const list = vi
    .spyOn(commands, "listArchivedTodos")
    .mockResolvedValueOnce({ items: todos.slice(0, MAX_LIST_LIMIT), next_cursor: nextCursor })
    .mockResolvedValueOnce({ items: todos.slice(MAX_LIST_LIMIT), next_cursor: null });
  const archive = new InfiniteQueryObserver(new QueryClient(), archivedTodosQuery);
  await archive.refetch();
  expect(archive.getCurrentResult().hasNextPage).toBe(true);
  const result = await archive.fetchNextPage();
  expect(result.data).toEqual(todos);
  expect(result.hasNextPage).toBe(false);
  expect(list.mock.calls).toEqual([
    [{ pagination: { limit: MAX_LIST_LIMIT } }],
    [{ pagination: { limit: MAX_LIST_LIMIT, cursor: nextCursor } }],
  ]);
});

it.each([
  [
    "createTodo",
    { title: "New todo", description: "First draft", assignee_id: assignee.id, due_at: changedAt },
    active,
  ],
  ["editTodo", { id: done.id, title: "Revised title" }, done],
] as const)(
  "saves through %s and invalidates only the todo lists",
  async (command, request, todo) => {
    const client = clientWithCachedLists();
    const send = vi
      .spyOn(commands, command)
      .mockResolvedValueOnce({ todo: { ...todo, ...request } });

    await new MutationObserver(client, saveTodoMutation).mutate(request);

    expect(send).toHaveBeenCalledExactlyOnceWith(request);
    expect(listInvalidation(client)).toEqual(onlyTodoLists);
  },
);

it("moves the selected todo to the requested status", async () => {
  const request = { id: active.id, status: "in_progress" } as const;
  const send = vi.spyOn(commands, "changeTodoStatus").mockResolvedValueOnce({
    todo: { ...active, status: { kind: request.status, started_at: changedAt } },
  });

  await new MutationObserver(new QueryClient(), changeTodoMutation).mutate({
    kind: "move",
    ...request,
  });

  expect(send).toHaveBeenCalledExactlyOnceWith(request);
});

it("sends the reposition request once and invalidates only the todo lists", async () => {
  const client = clientWithCachedLists();
  const send = vi.spyOn(commands, "repositionTodo").mockResolvedValueOnce({
    todo: { ...active, status: done.status },
  });

  await new MutationObserver(client, changeTodoMutation).mutate(repositionBeforeDone);

  expect(send).toHaveBeenCalledExactlyOnceWith(repositionBeforeDone.request);
  expect(listInvalidation(client)).toEqual(onlyTodoLists);
});

it.each([
  { kind: "not_found", code: "todo_not_found", message: "The dragged todo was deleted." },
  { kind: "conflict", code: "todo_placement_changed", message: "The anchor changed columns." },
] as const)(
  "invalidates only the todo lists when repositioning fails with $code",
  async (error) => {
    const client = clientWithCachedLists();
    vi.spyOn(commands, "repositionTodo").mockRejectedValueOnce(error);
    const mutation = new MutationObserver(client, changeTodoMutation);
    await expect(mutation.mutate(repositionBeforeDone)).rejects.toEqual(error);
    expect(listInvalidation(client)).toEqual(onlyTodoLists);
  },
);

it.each([
  ["archive", "archiveTodo", "deleteTodo"],
  ["delete", "deleteTodo", "archiveTodo"],
] as const)("routes %s only to %s", async (kind, command, otherCommand) => {
  const request = { id: active.id };
  vi.spyOn(commands, "archiveTodo").mockResolvedValueOnce({
    todo: { ...active, lifecycle: archived.lifecycle },
  });
  vi.spyOn(commands, "deleteTodo").mockResolvedValueOnce({
    todo: {
      ...active,
      lifecycle: { kind: "deleted", deleted_at: changedAt, previous: active.lifecycle },
    },
  });

  await new MutationObserver(new QueryClient(), changeTodoMutation).mutate({ kind, ...request });

  expect(commands[command]).toHaveBeenCalledExactlyOnceWith(request);
  expect(commands[otherCommand]).not.toHaveBeenCalled();
});

it("restores the selected archived todo and invalidates only the todo lists", async () => {
  const client = clientWithCachedLists();
  const restore = vi
    .spyOn(commands, "unarchiveTodo")
    .mockResolvedValueOnce({ todo: { ...archived, lifecycle: active.lifecycle } });
  await new MutationObserver(client, changeTodoMutation).mutate({
    kind: "restore",
    id: archived.id,
  });
  expect(restore).toHaveBeenCalledExactlyOnceWith({ id: archived.id });
  expect(listInvalidation(client)).toEqual(onlyTodoLists);
});

it.each([
  [
    "the todo was deleted",
    { title: "Renamed" },
    { kind: "not_found", code: "todo_not_found", message: `No Todo matches ${done.id}.` },
  ],
  [
    "the todo was archived",
    { title: "Renamed" },
    { kind: "conflict", code: "todo_archived", message: `Todo ${done.id} is archived.` },
  ],
  [
    "the todo is no longer started",
    { started_at: changedAt },
    invalidField("started_at", "not_started", "The todo has not started."),
  ],
  [
    "the todo is no longer complete",
    { completed_at: changedAt },
    invalidField("completed_at", "not_completed", "The todo is not complete."),
  ],
] as const)("invalidates only the todo lists when %s", async (_reason, fields, error) => {
  expect(await invalidationAfterRejectedEdit(fields, error)).toEqual(onlyTodoLists);
});

it("invalidates both todo lists and the choices when the selected assignee was removed", async () => {
  const error = invalidField(
    "assignee_id",
    "not_found",
    `No active assignee matches ${assignee.id}.`,
  );
  expect(await invalidationAfterRejectedEdit({ assignee_id: assignee.id }, error)).toEqual({
    board: true,
    archive: true,
    choices: true,
  });
});

it.each([
  [
    "the title is too long",
    { title: "a".repeat(101) },
    invalidField("title", "too_long", "Title must be at most 100 characters."),
  ],
  [
    "the store is busy",
    { title: "Renamed" },
    {
      kind: "unavailable",
      code: "temporarily_unavailable",
      message: "The service is temporarily unavailable.",
    },
  ],
] as const)("keeps all cached lists when %s", async (_reason, fields, error) => {
  expect(await invalidationAfterRejectedEdit(fields, error)).toEqual({
    board: false,
    archive: false,
    choices: false,
  });
});
