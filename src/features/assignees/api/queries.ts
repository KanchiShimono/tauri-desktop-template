import { infiniteQueryOptions, queryOptions } from "@tanstack/react-query";

import {
  type Assignee,
  type AssigneeSummary,
  type ListResponse,
  MAX_LIST_LIMIT,
  commands,
} from "@/bindings.gen";
import { type ReadonlyData, queryKeys } from "@/lib/query";

type AssigneePage = ReadonlyData<ListResponse<Assignee>>;

async function fetchAssigneePage(offset: number): Promise<AssigneePage> {
  return commands.listActiveAssignees({ pagination: { offset, limit: MAX_LIST_LIMIT } });
}

export const activeAssigneesQuery = infiniteQueryOptions({
  queryKey: [...queryKeys.assignees, "active"],
  initialPageParam: 0,
  queryFn: async ({ pageParam }: { readonly pageParam: number }) => fetchAssigneePage(pageParam),
  getNextPageParam: (page) => page.next_offset,
  select: ({ pages }: { readonly pages: readonly AssigneePage[] }) =>
    pages.flatMap((page) => page.items),
});

type AssigneeOptionPage = readonly Readonly<AssigneeSummary>[];

async function fetchAssigneeOptions(
  offset: number,
  previousPages: readonly AssigneeOptionPage[] = [],
): Promise<Readonly<AssigneeSummary>[]> {
  const { items, next_offset } = await fetchAssigneePage(offset);
  const options = items.map(({ id, name }) => ({ id, name }));
  const pages = [...previousPages, options];

  if (next_offset === null) return pages.flat();
  return fetchAssigneeOptions(next_offset, pages);
}

export const assigneeOptionsQuery = queryOptions({
  queryKey: [...queryKeys.assignees, "options"],
  queryFn: async () => fetchAssigneeOptions(0),
});
