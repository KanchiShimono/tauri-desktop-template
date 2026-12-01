import { DragDropProvider } from "@dnd-kit/react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";

import { activeTodosQuery } from "../api/queries";
import { type TodoActions, todoStatuses } from "../model";
import { TodoColumn } from "./todo-column";
import { TodoError, TodoLoading } from "./todo-feedback";

type DropEntity = { readonly id: string | number } | null;
type BoardDrop = Readonly<{
  canceled: boolean;
  operation: Readonly<{ source: DropEntity; target: DropEntity }>;
}>;

export function TodoBoard({ busy, onAction }: TodoActions) {
  const { t } = useTranslation();
  const list = useQuery(activeTodosQuery);
  if (list.isPending) return <TodoLoading />;
  return (
    <>
      {list.isError && (
        <TodoError
          error={list.error}
          title={t("todoBoard.loadFailed")}
          fetching={list.isFetching}
          onRetry={() => {
            void list.refetch();
          }}
        />
      )}
      {list.data && (
        <DragDropProvider
          onDragEnd={({ canceled, operation: { source, target } }: BoardDrop) => {
            if (canceled || busy) return;
            const status = todoStatuses.find((kind) => kind === target?.id);
            const todo = list.data.find(({ id }) => id === source?.id);
            if (status && todo && todo.status.kind !== status) onAction(status, todo);
          }}
        >
          <div className="grid grid-cols-[repeat(3,minmax(10rem,1fr))] gap-3 overflow-x-auto p-1">
            {todoStatuses.map((status) => (
              <TodoColumn
                key={status}
                status={status}
                todos={list.data.filter((todo) => todo.status.kind === status)}
                busy={busy}
                onAction={onAction}
              />
            ))}
          </div>
        </DragDropProvider>
      )}
    </>
  );
}
