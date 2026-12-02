import { infiniteQueryOptions, queryOptions } from "@tanstack/react-query";

import { type Assignee, type AssigneeSummary, type ListResponse, commands } from "@/bindings.gen";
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

type AssigneeOptionPage = readonly Readonly<AssigneeSummary>[];

async function fetchAssigneeOptions(
  cursor: string | null,
  previousPages: readonly AssigneeOptionPage[] = [],
): Promise<Readonly<AssigneeSummary>[]> {
  const { items, next_cursor } = await fetchAssigneePage(cursor);
  const options = items.map(({ id, name }) => ({ id, name }));
  const pages = [...previousPages, options];

  if (next_cursor === null) return pages.flat();
  return fetchAssigneeOptions(next_cursor, pages);
}

export const assigneeOptionsQuery = queryOptions({
  queryKey: [...queryKeys.assignees, "options"],
  queryFn: async () => fetchAssigneeOptions(null),
});
