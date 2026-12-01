import { infiniteQueryOptions, queryOptions } from "@tanstack/react-query";

import { type ListResponse, MAX_LIST_LIMIT, type TodoRead, commands } from "@/bindings.gen";
import { type ReadonlyData, queryKeys } from "@/lib/query";

import type { TodoItem } from "../model";

type TodoList = ReadonlyData<ListResponse<TodoRead>>;

export const activeTodosQuery = queryOptions({
  queryKey: [...queryKeys.todos, "active"],
  queryFn: async (): Promise<readonly TodoItem[]> => (await commands.listActiveTodos()).items,
});

export const archivedTodosQuery = infiniteQueryOptions({
  queryKey: [...queryKeys.todos, "archived"],
  initialPageParam: 0,
  queryFn: async ({ pageParam }: { readonly pageParam: number }): Promise<TodoList> =>
    commands.listArchivedTodos({ pagination: { offset: pageParam, limit: MAX_LIST_LIMIT } }),
  getNextPageParam: (page) => page.next_offset,
  select: ({ pages }: { readonly pages: readonly TodoList[] }) =>
    pages.flatMap((page) => page.items),
});
