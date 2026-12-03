import { InfiniteQueryObserver, QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

import { type Assignee, MAX_LIST_LIMIT, commands } from "@/bindings.gen";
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

it("requests one page of choices at a time, with a cursor scoped to the search term", async () => {
  const people = registeredAssignees(11);
  const page = { items: people.slice(0, 10), next_cursor: "aK3_-x" };
  const empty = { items: [], next_cursor: null };
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce(page)
    .mockResolvedValueOnce(page)
    .mockResolvedValueOnce({ items: people.slice(10), next_cursor: null })
    .mockResolvedValue(empty);
  const client = new QueryClient();
  const all = await client.infiniteQuery(assigneeOptionsQuery(""));
  expect(all.pages).toEqual([
    { items: page.items.map(({ id, name }) => ({ id, name })), next_cursor: page.next_cursor },
  ]);
  expect(list).toHaveBeenCalledTimes(1);

  const search = new InfiniteQueryObserver(client, assigneeOptionsQuery("Ａ"));
  await search.refetch();
  const next = await search.fetchNextPage();
  expect(next.hasNextPage).toBe(false);
  expect((await client.infiniteQuery(assigneeOptionsQuery("Ｂ"))).pages).toEqual([empty]);
  expect(list.mock.calls).toEqual([
    [{ pagination: { limit: 10 } }],
    [{ search_query: "Ａ", pagination: { limit: 10 } }],
    [{ search_query: "Ａ", pagination: { limit: 10, cursor: page.next_cursor } }],
    [{ search_query: "Ｂ", pagination: { limit: 10 } }],
  ]);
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
