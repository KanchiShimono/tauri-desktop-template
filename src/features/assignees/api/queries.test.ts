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
  vi.spyOn(commands, "listActiveAssignees").mockResolvedValueOnce({ items: [], next_offset: null });

  await expect(new QueryClient().query(assigneeOptionsQuery)).resolves.toEqual([]);
});

it("returns every assignee's ID and name in order, including a full final page", async () => {
  const assignees = registeredAssignees(3 * MAX_LIST_LIMIT);
  const thirdPageOffset = 2 * MAX_LIST_LIMIT;
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({
      items: assignees.slice(0, MAX_LIST_LIMIT),
      next_offset: MAX_LIST_LIMIT,
    })
    .mockResolvedValueOnce({
      items: assignees.slice(MAX_LIST_LIMIT, thirdPageOffset),
      next_offset: thirdPageOffset,
    })
    .mockResolvedValueOnce({ items: assignees.slice(thirdPageOffset), next_offset: null });

  await expect(new QueryClient().query(assigneeOptionsQuery)).resolves.toEqual(
    assignees.map(({ id, name }) => ({ id, name })),
  );
  expect(list.mock.calls).toEqual([
    [{ pagination: { offset: 0, limit: MAX_LIST_LIMIT } }],
    [{ pagination: { offset: MAX_LIST_LIMIT, limit: MAX_LIST_LIMIT } }],
    [{ pagination: { offset: thirdPageOffset, limit: MAX_LIST_LIMIT } }],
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
      next_offset: MAX_LIST_LIMIT,
    })
    .mockRejectedValueOnce(error);

  await expect(new QueryClient().query(assigneeOptionsQuery)).rejects.toEqual(error);
});

it("uses the offset returned by the command and keeps the earlier assignees", async () => {
  const assignees = registeredAssignees(MAX_LIST_LIMIT + 1);
  const firstPage = assignees.slice(0, MAX_LIST_LIMIT);
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({ items: firstPage, next_offset: MAX_LIST_LIMIT })
    .mockResolvedValueOnce({ items: assignees.slice(MAX_LIST_LIMIT), next_offset: null });
  const observer = new InfiniteQueryObserver(new QueryClient(), activeAssigneesQuery);
  const first = await observer.refetch();
  expect(first.data).toEqual(firstPage);
  expect(observer.getCurrentResult().hasNextPage).toBe(true);
  const last = await observer.fetchNextPage();
  expect(last.data).toEqual(assignees);
  expect(last.hasNextPage).toBe(false);
  expect(list.mock.calls).toEqual([
    [{ pagination: { offset: 0, limit: MAX_LIST_LIMIT } }],
    [{ pagination: { offset: MAX_LIST_LIMIT, limit: MAX_LIST_LIMIT } }],
  ]);
});
