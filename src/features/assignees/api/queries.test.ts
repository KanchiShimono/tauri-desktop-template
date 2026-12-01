import { InfiniteQueryObserver, QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

import { type Assignee, MAX_LIST_LIMIT, commands } from "@/bindings.gen";

import { activeAssigneesQuery } from "./queries";

afterEach(() => {
  vi.restoreAllMocks();
});

it("uses the offset returned by the command and keeps the earlier assignees", async () => {
  const assignees = Array.from({ length: MAX_LIST_LIMIT + 1 }, (_, index): Assignee => ({
    id: `00000000-0000-0000-0000-${String(index + 1).padStart(12, "0")}`,
    name: `Assignee ${index + 1}`,
    created_at: "2026-11-30T00:00:00Z",
    lifecycle: { kind: "active" },
  }));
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
