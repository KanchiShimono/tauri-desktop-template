import { infiniteQueryOptions } from "@tanstack/react-query";

import {
  type Assignee,
  type AssigneeSummary,
  type ListActiveAssigneesRequest,
  type ListResponse,
  commands,
} from "@/bindings.gen";
import { type ReadonlyData, paginationFor, queryKeys } from "@/lib/query";

type AssigneePage = ReadonlyData<ListResponse<Assignee>>;

async function fetchAssigneePage(cursor: string | null): Promise<AssigneePage> {
  return commands.listActiveAssignees({ pagination: paginationFor(cursor) });
}

export const activeAssigneesQuery = infiniteQueryOptions({
  queryKey: [...queryKeys.assignees, "active"],
  initialPageParam: null,
  queryFn: async ({ pageParam: cursor }: { readonly pageParam: string | null }) =>
    fetchAssigneePage(cursor),
  getNextPageParam: (page) => page.next_cursor,
  select: ({ pages }: { readonly pages: readonly AssigneePage[] }) =>
    pages.flatMap((page) => page.items),
});

type AssigneeOptionPage = ReadonlyData<ListResponse<AssigneeSummary>>;
const OPTION_PAGE_SIZE = 10;

function optionRequest(term: string, cursor: string | null): ListActiveAssigneesRequest {
  const pagination = paginationFor(cursor, OPTION_PAGE_SIZE);
  return term === "" ? { pagination } : { pagination, search_query: term };
}

function toOptionPage({ items, next_cursor }: AssigneePage): AssigneeOptionPage {
  return { items: items.map(({ id, name }) => ({ id, name })), next_cursor };
}

export function assigneeOptionsQuery(term: string) {
  return infiniteQueryOptions({
    queryKey: [...queryKeys.assignees, "options", term] as const,
    initialPageParam: null,
    queryFn: async ({ pageParam }: { readonly pageParam: string | null }) =>
      toOptionPage(await commands.listActiveAssignees(optionRequest(term, pageParam))),
    getNextPageParam: (page) => page.next_cursor,
  });
}
