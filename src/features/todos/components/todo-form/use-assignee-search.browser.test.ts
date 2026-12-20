import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { type PropsWithChildren, createElement } from "react";
import { afterEach, assert, expect, it, vi } from "vitest";
import { renderHook } from "vitest-browser-react";

import {
  type Assignee,
  type ListActiveAssigneesRequest,
  type ListResponse,
  commands,
} from "@/bindings.gen";
import { type ReadonlyData, queryClient } from "@/lib/query";

import { useAssigneeSearch } from "./use-assignee-search";

type ListCall = ReadonlyData<Parameters<typeof commands.listActiveAssignees>>;

const people: ReadonlyData<Assignee[]> = Array.from({ length: 11 }, (_, index) => ({
  id: String(index + 1),
  name: `Person ${index + 1}`,
  created_at: "2026-11-30T00:00:00Z",
  lifecycle: { kind: "active" },
}));
const empty = { items: [], next_cursor: null };

function delayedPage<T>(getPage: () => T) {
  let release!: () => void;
  const promise = new Promise<void>((resolve) => {
    release = resolve;
  }).then(getPage);
  return { promise, release };
}

function requestedTerms() {
  return vi
    .mocked(commands.listActiveAssignees)
    .mock.calls.map(([request]: ListCall) => request.search_query)
    .filter((term) => typeof term === "string");
}

async function renderSearch() {
  const client = new QueryClient({ defaultOptions: queryClient.getDefaultOptions() });
  const { act, result, rerender } = await renderHook(
    (disabled = false) => useAssigneeSearch(disabled),
    {
      initialProps: false,
      // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- React supplies the wrapper's opaque children.
      wrapper: ({ children }: Readonly<PropsWithChildren>) =>
        createElement(QueryClientProvider, { client }, children),
    },
  );
  async function send(event: Parameters<typeof result.current.onFieldEvent>[0]) {
    await act(() => {
      result.current.onFieldEvent(event);
    });
  }
  async function advance(ms: number) {
    await act(async () => vi.advanceTimersByTimeAsync(ms));
  }
  async function run() {
    const action = result.current.action;
    assert(action && !action.disabled);
    await act(action.run);
  }
  async function waitForAction(kind: "retry" | "more") {
    await expect.poll(() => result.current.action).toMatchObject({ kind, disabled: false });
  }
  return { act, result, rerender, send, advance, run, waitForAction };
}

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

it("searches once 200 ms after IME confirmation and cancels pending input on close or save", async () => {
  vi.useFakeTimers();
  const list = vi.spyOn(commands, "listActiveAssignees").mockResolvedValue(empty);
  const { result, rerender, send, advance } = await renderSearch();
  expect(list).not.toHaveBeenCalled();
  await send({ type: "open" });
  expect(list).toHaveBeenCalledOnce();
  await send({ type: "edit", text: "t" });
  await send({ type: "composition-start" });
  await send({ type: "edit", text: "た" });
  expect(result.current).toMatchObject({ draft: "た", isComposing: true });
  await advance(250);
  expect(list).toHaveBeenCalledTimes(1);

  await send({ type: "composition-end", text: "　太郎 " });
  await advance(199);
  await send({ type: "edit", text: "　太郎 " });
  expect(list).toHaveBeenCalledTimes(1);
  await advance(1);
  expect(requestedTerms()).toEqual(["太郎"]);

  await send({ type: "edit", text: "A" });
  await send({ type: "close" });
  await advance(200);
  await send({ type: "open" });
  await send({ type: "edit", text: "B" });
  await rerender(true);
  expect(result.current.open).toBe(false);
  await advance(200);
  await rerender(false);
  await advance(200);
  expect(result.current).toMatchObject({ open: false, draft: null });
  expect(requestedTerms()).toEqual(["太郎"]);
});

it("hides old choices while typing and shows only the last term even if an earlier response arrives later", async () => {
  vi.useFakeTimers();
  assert(people[0] && people[1]);
  const alice = { ...people[0], name: "Alice" };
  const bob = { ...people[1], name: "Bob" };
  const earlier = delayedPage(() => ({ items: [alice], next_cursor: null }));
  vi.spyOn(commands, "listActiveAssignees")
    .mockResolvedValueOnce({ items: [alice, bob], next_cursor: null })
    .mockReturnValueOnce(earlier.promise)
    .mockResolvedValue({ items: [bob], next_cursor: null });
  const { result, send, advance } = await renderSearch();
  const visibleNames = () => result.current.items.map(({ name }) => name);
  await send({ type: "open" });
  await expect.poll(visibleNames).toEqual(["Alice", "Bob"]);
  await send({ type: "edit", text: "A" });
  expect(visibleNames()).toEqual([]);
  await advance(200);
  expect(requestedTerms()).toEqual(["A"]);

  await send({ type: "edit", text: "B" });
  await advance(100);
  await send({ type: "edit", text: "Bo" });
  await advance(199);
  expect(requestedTerms()).toEqual(["A"]);
  await advance(1);
  expect(requestedTerms()).toEqual(["A", "Bo"]);
  await expect.poll(visibleNames).toEqual(["Bob"]);

  earlier.release();
  await advance(0);
  expect(visibleNames()).toEqual(["Bob"]);
});

it("retries a failed first page for the same term and reports no matches only after success", async () => {
  vi.useFakeTimers();
  const failure = new Error("busy");
  const first = delayedPage(() => {
    throw failure;
  });
  const list = vi
    .spyOn(commands, "listActiveAssignees")
    .mockReturnValueOnce(first.promise)
    .mockResolvedValue(empty);
  const { result, send, advance, run, waitForAction } = await renderSearch();
  await send({ type: "edit", text: "Ada" });
  await send({ type: "open" });
  await advance(200);
  expect(list).toHaveBeenCalledOnce();
  expect(result.current).toMatchObject({
    loading: true,
    noMatches: false,
    error: null,
    action: null,
  });

  first.release();
  await waitForAction("retry");
  expect(result.current).toMatchObject({ loading: false, noMatches: false, error: failure });
  await run();
  await expect
    .poll(() => result.current)
    .toMatchObject({
      items: [],
      loading: false,
      noMatches: true,
      error: null,
      action: null,
    });
  const pages = list.mock.calls.map(([request]: ListCall) => [
    request.search_query,
    request.pagination?.cursor ?? null,
  ]);
  expect(pages).toEqual([
    ["Ada", null],
    ["Ada", null],
  ]);
});

it("coalesces load-more clicks, retries the same cursor and reopens with the first page", async () => {
  const firstPage = { items: people.slice(0, 10), next_cursor: "next" };
  let firstPageResponse = Promise.resolve(firstPage);
  const nextPage = vi
    .fn<(cursor: string) => Promise<ListResponse<Assignee>>>()
    .mockRejectedValueOnce(new Error("busy"))
    .mockRejectedValueOnce(new Error("still busy"))
    .mockResolvedValue({ items: people.slice(10), next_cursor: null });
  vi.spyOn(commands, "listActiveAssignees").mockImplementation(
    async ({ pagination }: ReadonlyData<ListActiveAssigneesRequest>) =>
      typeof pagination?.cursor === "string" ? nextPage(pagination.cursor) : firstPageResponse,
  );
  const { act, result, send, run, waitForAction } = await renderSearch();
  const visibleIds = () => result.current.items.map(({ id }) => id);
  const ids = people.map(({ id }) => id);
  await send({ type: "open" });
  await waitForAction("more");
  await act(() => {
    result.current.action?.run();
    result.current.action?.run();
  });
  await waitForAction("retry");
  expect(visibleIds()).toEqual(ids.slice(0, 10));
  expect(nextPage).toHaveBeenCalledExactlyOnceWith("next");

  await send({ type: "close" });
  const afterFailure = delayedPage(() => firstPage);
  firstPageResponse = afterFailure.promise;
  await send({ type: "open" });
  expect(result.current.error).toBeNull();
  expect(result.current.action?.kind).toBe("more");
  await act(afterFailure.release);
  await waitForAction("more");
  await run();
  await waitForAction("retry");
  await run();
  await expect.poll(visibleIds).toEqual(ids);
  expect(nextPage.mock.calls).toEqual([["next"], ["next"], ["next"]]);

  await send({ type: "close" });
  const refresh = delayedPage(() => firstPage);
  firstPageResponse = refresh.promise;
  await send({ type: "open" });
  expect(visibleIds()).toEqual(ids.slice(0, 10));
  expect(result.current.action?.kind).toBe("more");
  await run();
  expect(visibleIds()).toEqual(ids);
  expect(result.current.action).toBeNull();
  await act(refresh.release);
});
