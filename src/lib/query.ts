import { QueryClient } from "@tanstack/react-query";

export type ReadonlyData<T> = { readonly [K in keyof T]: ReadonlyData<T[K]> };

export const queryKeys = {
  assignees: ["assignees"],
  todos: ["todos"],
} as const;

// Tauri commands access the local SQLite database even when the machine is offline.
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { networkMode: "always", retry: false },
    mutations: { networkMode: "always" },
  },
});
