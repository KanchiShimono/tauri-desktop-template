import { infiniteQueryOptions, queryOptions } from "@tanstack/react-query";

import { type ListResponse, type TodoRead, commands } from "@/bindings.gen";
import { type ReadonlyData, paginationFor, queryKeys } from "@/lib/query";

import type { TodoItem } from "../model";

type TodoList = ReadonlyData<ListResponse<TodoRead>>;

export const activeTodosQuery = queryOptions({
  queryKey: [...queryKeys.todos, "active"],
  queryFn: async (): Promise<readonly TodoItem[]> => (await commands.listActiveTodos()).items,
});

export const archivedTodosQuery = infiniteQueryOptions({
  queryKey: [...queryKeys.todos, "archived"],
  initialPageParam: null,
  queryFn: async ({
    pageParam: cursor,
  }: {
    readonly pageParam: string | null;
  }): Promise<TodoList> => commands.listArchivedTodos({ pagination: paginationFor(cursor) }),
  getNextPageParam: (page) => page.next_cursor,
  select: ({ pages }: { readonly pages: readonly TodoList[] }) =>
    pages.flatMap((page) => page.items),
});
