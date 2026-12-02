import { QueryClient } from "@tanstack/react-query";

import { MAX_LIST_LIMIT, type Pagination } from "@/bindings.gen";

export type ReadonlyData<T> = { readonly [K in keyof T]: ReadonlyData<T[K]> };

export const queryKeys = {
  assignees: ["assignees"],
  todos: ["todos"],
} as const;

export function paginationFor(cursor: string | null): Pagination {
  return cursor === null ? { limit: MAX_LIST_LIMIT } : { limit: MAX_LIST_LIMIT, cursor };
}

// Tauri commands access the local SQLite database even when the machine is offline.
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { networkMode: "always", retry: false },
    mutations: { networkMode: "always" },
  },
});
