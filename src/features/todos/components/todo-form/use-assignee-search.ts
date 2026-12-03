import { useInfiniteQuery } from "@tanstack/react-query";
import { type Dispatch, useEffect, useReducer } from "react";

import type { AssigneeSummary } from "@/bindings.gen";
import { assigneeOptionsQuery } from "@/features/assignees/api/queries";

const SEARCH_DELAY_MS = 200;

export type AssigneeOption = Readonly<AssigneeSummary>;
type WaitingSearch = Readonly<{ kind: "waiting"; term: string }>;
type ReadySearch = Readonly<{ kind: "ready"; term: string; pageCount: number }>;
type Search = Readonly<{ kind: "composing" }> | WaitingSearch | ReadySearch;
type SearchState = Readonly<{ open: boolean; draft: string | null; search: Search }>;

type FieldEvent =
  | Readonly<{ type: "open" | "close" | "clear" | "composition-start" }>
  | Readonly<{ type: "edit" | "composition-end"; text: string }>;
type SearchEvent =
  | FieldEvent
  | Readonly<{ type: "settle"; pending: WaitingSearch }>
  | Readonly<{ type: "show-pages"; ready: ReadySearch; count: number }>;

function firstPage(term: string): ReadySearch {
  return { kind: "ready", term, pageCount: 1 };
}

export function resetSearch(open: boolean): SearchState {
  return { open, draft: null, search: firstPage("") };
}

function applyText(state: SearchState, draft: string): SearchState {
  const term = draft.replace(/^\p{White_Space}+/u, "").replace(/\p{White_Space}+$/u, "");
  const previous = state.search;
  if (previous.kind !== "composing" && previous.term === term) {
    return state.draft === draft ? state : { ...state, draft };
  }
  return { ...state, draft, search: term === "" ? firstPage("") : { kind: "waiting", term } };
}

export function reduceSearch(state: SearchState, event: SearchEvent): SearchState {
  switch (event.type) {
    case "open":
      return { ...state, open: true };
    case "close":
      return resetSearch(false);
    case "clear":
      return resetSearch(state.open);
    case "composition-start":
      return { ...state, search: { kind: "composing" } };
    case "edit":
      return state.search.kind === "composing"
        ? { ...state, draft: event.text }
        : applyText(state, event.text);
    case "composition-end":
      return state.search.kind === "composing" ? applyText(state, event.text) : state;
    case "settle":
      if (!state.open || state.search !== event.pending) return state;
      return { ...state, search: firstPage(event.pending.term) };
    case "show-pages":
      if (!state.open || state.search !== event.ready || event.count <= event.ready.pageCount) {
        return state;
      }
      return { ...state, search: { ...event.ready, pageCount: event.count } };
    default:
      throw new Error("Unknown search event: " + JSON.stringify(event satisfies never));
  }
}

type PageAction = Readonly<{ kind: "retry" | "more"; disabled: boolean; run: () => void }>;

function useSearchPages(ready: ReadySearch | null, dispatch: Dispatch<SearchEvent>) {
  const query = useInfiniteQuery({
    ...assigneeOptionsQuery(ready?.term ?? ""),
    enabled: ready !== null,
  });
  const pages = query.data?.pages ?? [];
  const visiblePages = pages.slice(0, ready?.pageCount ?? 0);
  const items: readonly AssigneeOption[] = visiblePages.flatMap((page) => page.items);
  const hasCachedPage = visiblePages.length < pages.length;
  const noMatches = ready !== null && query.isSuccess && items.length === 0;
  // Reopening a failed search keeps the old error until its cached pages finish refetching.
  const hasError =
    ready !== null &&
    query.isError &&
    !query.isRefetching &&
    (!query.isFetchNextPageError || ready.pageCount > pages.length);
  const error: unknown = hasError ? query.error : null;

  function showMore() {
    if (ready === null || (!hasCachedPage && (!query.hasNextPage || query.isFetching))) return;
    dispatch({ type: "show-pages", ready, count: visiblePages.length + 1 });
    if (!hasCachedPage) void query.fetchNextPage({ cancelRefetch: false });
  }

  function pageAction(): PageAction | null {
    function refetch() {
      void query.refetch({ cancelRefetch: false });
    }
    if (error !== null) {
      return {
        kind: "retry",
        disabled: query.isFetching,
        run: query.isFetchNextPageError ? showMore : refetch,
      };
    }
    if (ready !== null && (hasCachedPage || query.hasNextPage)) {
      return { kind: "more", disabled: !hasCachedPage && query.isFetching, run: showMore };
    }
    return null;
  }

  return { items, isPending: query.isPending, noMatches, error, action: pageAction() };
}

function scheduleSearch(pending: WaitingSearch, dispatch: Dispatch<SearchEvent>) {
  const timer = window.setTimeout(() => {
    dispatch({ type: "settle", pending });
  }, SEARCH_DELAY_MS);
  return () => {
    window.clearTimeout(timer);
  };
}

export function useAssigneeSearch(formDisabled: boolean) {
  const [state, dispatch] = useReducer(reduceSearch, false, resetSearch);
  const open = state.open && !formDisabled;
  const pending = open && state.search.kind === "waiting" ? state.search : null;
  const ready = open && state.search.kind === "ready" ? state.search : null;
  const { isPending, ...pages } = useSearchPages(ready, dispatch);

  useEffect(() => {
    if (formDisabled) dispatch({ type: "close" });
  }, [formDisabled]);

  useEffect(() => (pending === null ? undefined : scheduleSearch(pending, dispatch)), [pending]);

  function onFieldEvent(event: FieldEvent) {
    if (!formDisabled) dispatch(event);
  }

  return {
    ...pages,
    open,
    draft: state.draft,
    isComposing: state.search.kind === "composing",
    loading: open && (ready === null || isPending),
    onFieldEvent,
  } as const;
}
