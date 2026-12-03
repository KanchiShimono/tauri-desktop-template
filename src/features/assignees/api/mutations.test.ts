import { MutationObserver, QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

import { type Assignee, type CommandError, commands } from "@/bindings.gen";
import { type ReadonlyData, queryKeys } from "@/lib/query";

import { deleteAssigneeMutation, saveAssigneeMutation } from "./mutations";
import { activeAssigneesQuery, assigneeOptionsQuery } from "./queries";

const ada: Assignee = {
  id: "00000000-0000-0000-0000-000000000001",
  name: "Ada",
  created_at: "2026-11-30T00:00:00Z",
  lifecycle: { kind: "active" },
};
const boardKey = [...queryKeys.todos, "active"];
const archiveKey = [...queryKeys.todos, "archived"];

function clientWithCachedLists(assignees: ReadonlyData<Assignee[]> = [ada]) {
  const client = new QueryClient();
  client.setQueryData(activeAssigneesQuery.queryKey, {
    pages: [{ items: assignees, next_cursor: null }],
    pageParams: [null],
  });
  client.setQueryData(boardKey, []);
  client.setQueryData(archiveKey, []);
  return client;
}

function listInvalidation(client: Readonly<QueryClient>) {
  return {
    assignees: client.getQueryState(activeAssigneesQuery.queryKey)?.isInvalidated,
    board: client.getQueryState(boardKey)?.isInvalidated,
    archive: client.getQueryState(archiveKey)?.isInvalidated,
  };
}

afterEach(() => {
  vi.restoreAllMocks();
});

it("invalidates only the assignee list after creation", async () => {
  const client = clientWithCachedLists([]);
  const save = new MutationObserver(client, saveAssigneeMutation);
  const create = vi.spyOn(commands, "createAssignee").mockResolvedValue({ assignee: ada });
  const request = { name: ada.name };

  await save.mutate(request);

  expect(create).toHaveBeenCalledExactlyOnceWith(request);
  expect(listInvalidation(client)).toEqual({ assignees: true, board: false, archive: false });
});

it("invalidates the assignee list, board and archive after a rename", async () => {
  const client = clientWithCachedLists();
  const choices = assigneeOptionsQuery(ada.name).queryKey;
  client.setQueryData(choices, {
    pages: [{ items: [{ id: ada.id, name: ada.name }], next_cursor: null }],
    pageParams: [null],
  });
  const save = new MutationObserver(client, saveAssigneeMutation);
  const renamed = { ...ada, name: "Ada Lovelace" };
  const rename = vi.spyOn(commands, "renameAssignee").mockResolvedValue({ assignee: renamed });
  const request = { id: ada.id, name: renamed.name };

  await save.mutate(request);

  expect(rename).toHaveBeenCalledExactlyOnceWith(request);
  expect(client.getQueryState(choices)?.isInvalidated).toBe(true);
  expect(listInvalidation(client)).toEqual({ assignees: true, board: true, archive: true });
});

it("invalidates the assignee and todo lists when the assignee to rename no longer exists", async () => {
  const client = clientWithCachedLists();
  const save = new MutationObserver(client, saveAssigneeMutation);
  const notFound = {
    kind: "not_found",
    code: "assignee_not_found",
    message: "Assignee no longer exists.",
  } satisfies CommandError;
  vi.spyOn(commands, "renameAssignee").mockRejectedValueOnce(notFound);

  await expect(save.mutate({ id: ada.id, name: "Ada Lovelace" })).rejects.toEqual(notFound);

  expect(listInvalidation(client)).toEqual({ assignees: true, board: true, archive: true });
});

it("leaves cached lists intact when deletion is blocked by assigned todos", async () => {
  const client = clientWithCachedLists();
  const deletion = new MutationObserver(client, deleteAssigneeMutation);
  const conflict = {
    kind: "conflict",
    code: "assignee_in_use",
    message: "Assignee has todos.",
  } satisfies CommandError;
  const remove = vi.spyOn(commands, "deleteAssignee").mockRejectedValueOnce(conflict);
  const request = { id: ada.id, assigned_todo_policy: "reject" } as const;

  await expect(deletion.mutate(request)).rejects.toEqual(conflict);

  expect(remove).toHaveBeenCalledExactlyOnceWith(request);
  expect(listInvalidation(client)).toEqual({ assignees: false, board: false, archive: false });
});

it("invalidates the assignee list, board and archive after deletion with unassignment", async () => {
  const client = clientWithCachedLists();
  const deletion = new MutationObserver(client, deleteAssigneeMutation);
  const remove = vi.spyOn(commands, "deleteAssignee").mockResolvedValue({
    assignee: { ...ada, lifecycle: { kind: "deleted", deleted_at: ada.created_at } },
  });
  const request = { id: ada.id, assigned_todo_policy: "unassign" } as const;

  await deletion.mutate(request);

  expect(remove).toHaveBeenCalledExactlyOnceWith(request);
  expect(listInvalidation(client)).toEqual({ assignees: true, board: true, archive: true });
});
