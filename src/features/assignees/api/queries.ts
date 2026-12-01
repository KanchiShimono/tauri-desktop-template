import { infiniteQueryOptions } from "@tanstack/react-query";

import { type Assignee, type ListResponse, MAX_LIST_LIMIT, commands } from "@/bindings.gen";
import { type ReadonlyData, queryKeys } from "@/lib/query";

type AssigneePage = ReadonlyData<ListResponse<Assignee>>;

export const activeAssigneesQuery = infiniteQueryOptions({
  queryKey: [...queryKeys.assignees, "active"],
  initialPageParam: 0,
  queryFn: async ({ pageParam }: { readonly pageParam: number }): Promise<AssigneePage> =>
    commands.listActiveAssignees({ pagination: { offset: pageParam, limit: MAX_LIST_LIMIT } }),
  getNextPageParam: (page) => page.next_offset,
  select: ({ pages }: { readonly pages: readonly AssigneePage[] }) =>
    pages.flatMap((page) => page.items),
});
