import { InfiniteQueryObserver, QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

import { type Assignee, type CommandError, MAX_LIST_LIMIT, commands } from "@/bindings.gen";
import type { ReadonlyData } from "@/lib/query";

import { activeAssigneesQuery, assigneeOptionsQuery } from "./queries";

function registeredAssignees(count: number): ReadonlyData<Assignee>[] {
  return Array.from({ length: count }, (_, index) => ({
    id: `00000000-0000-0000-0000-${String(index + 1).padStart(12, "0")}`,
    name: `Assignee ${index + 1}`,
    created_at: "2026-11-30T00:00:00Z",
    lifecycle: { kind: "active" },
  }));
}

afterEach(() => {
  vi.restoreAllMocks();
});

it("returns no choices when no assignees are registered", async () => {
  vi.spyOn(commands, "listActiveAssignees").mockResolvedValueOnce({ items: [], next_cursor: null });

  await expect(new QueryClient().query(assigneeOptionsQuery)).resolves.toEqual([]);
});

it("returns every assignee's ID and name in order, including a full final page", async () => {
  const assignees = registeredAssignees(3 * MAX_LIST_LIMIT);
  const thirdPageStart = 2 * MAX_LIST_LIMIT;
  const secondPageCursor = "aK3_-x";
  const thirdPageCursor = "Z9-p_Q";
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({
      items: assignees.slice(0, MAX_LIST_LIMIT),
      next_cursor: secondPageCursor,
    })
    .mockResolvedValueOnce({
      items: assignees.slice(MAX_LIST_LIMIT, thirdPageStart),
      next_cursor: thirdPageCursor,
    })
    .mockResolvedValueOnce({ items: assignees.slice(thirdPageStart), next_cursor: null });

  await expect(new QueryClient().query(assigneeOptionsQuery)).resolves.toEqual(
    assignees.map(({ id, name }) => ({ id, name })),
  );
  expect(list.mock.calls).toEqual([
    [{ pagination: { limit: MAX_LIST_LIMIT } }],
    [{ pagination: { limit: MAX_LIST_LIMIT, cursor: secondPageCursor } }],
    [{ pagination: { limit: MAX_LIST_LIMIT, cursor: thirdPageCursor } }],
  ]);
});

it("rejects the choices query if a later page fails", async () => {
  const error = {
    kind: "unavailable",
    code: "temporarily_unavailable",
    message: "The service is temporarily unavailable.",
  } satisfies CommandError;
  vi.spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({
      items: registeredAssignees(MAX_LIST_LIMIT),
      next_cursor: "aK3_-x",
    })
    .mockRejectedValueOnce(error);

  await expect(new QueryClient().query(assigneeOptionsQuery)).rejects.toEqual(error);
});

it("appends the next assignee page and stops even when the final page is full", async () => {
  const assignees = registeredAssignees(2 * MAX_LIST_LIMIT);
  const firstPage = assignees.slice(0, MAX_LIST_LIMIT);
  const nextCursor = "s4_u-V";
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({ items: firstPage, next_cursor: nextCursor })
    .mockResolvedValueOnce({ items: assignees.slice(MAX_LIST_LIMIT), next_cursor: null });
  const observer = new InfiniteQueryObserver(new QueryClient(), activeAssigneesQuery);
  const first = await observer.refetch();
  expect(first.data).toEqual(firstPage);
  expect(observer.getCurrentResult().hasNextPage).toBe(true);
  const last = await observer.fetchNextPage();
  expect(last.data).toEqual(assignees);
  expect(last.hasNextPage).toBe(false);
  expect(list.mock.calls).toEqual([
    [{ pagination: { limit: MAX_LIST_LIMIT } }],
    [{ pagination: { limit: MAX_LIST_LIMIT, cursor: nextCursor } }],
  ]);
});
