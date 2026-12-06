import { DragDropProvider, type DragEndEvent } from "@dnd-kit/react";
import { type UseSortableInput, isSortable } from "@dnd-kit/react/sortable";
import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import type { RepositionTodoRequest, TodoStatusKind } from "@/bindings.gen";

import { activeTodosQuery } from "../api/queries";
import {
  type RepositionTodoHandler,
  type TodoActions,
  type TodoItem,
  todoStatuses,
} from "../model";
import { TodoColumn } from "./todo-column";
import { TodoError, TodoLoading } from "./todo-feedback";

type TodoBoardProps = TodoActions & { readonly onReposition: RepositionTodoHandler };

type DragTargetEvent = {
  readonly operation: {
    readonly target: Readonly<Pick<UseSortableInput, "id" | "group">> | null;
  };
};

function statusForDropTarget(event: DragTargetEvent): TodoStatusKind | undefined {
  const { target } = event.operation;
  const columnId = target?.group ?? target?.id;
  return todoStatuses.find((status) => status === columnId);
}

function repositionRequestForDrop(
  snapshot: readonly TodoItem[],
  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- isSortable needs dnd-kit's live entities.
  { canceled, operation: { source, target } }: DragEndEvent,
): RepositionTodoRequest | null {
  if (canceled || !isSortable(source) || !target) return null;
  const todo = snapshot.find(({ id }) => id === source.id);
  const onCard = isSortable(target);
  const destination = onCard ? source.group : target.id;
  const status = todoStatuses.find((kind) => kind === destination);
  if (!todo || !status) return null;

  const remaining = snapshot.filter((item) => item.status.kind === status && item.id !== todo.id);
  const index = onCard ? source.index : remaining.length;
  if (status === todo.status.kind && index === source.initialIndex) return null;
  if (index < 0 || index > remaining.length) return null;
  return {
    id: todo.id,
    target_status: status,
    placement:
      index === remaining.length
        ? { kind: "end_of_column" }
        : { kind: "before", id: remaining[index].id },
  };
}

export function TodoBoard({ busy, onAction, onReposition }: TodoBoardProps) {
  const { t } = useTranslation();
  const list = useQuery(activeTodosQuery);
  const [{ snapshot, revision, highlightedStatus }, setDrag] = useState<{
    readonly snapshot?: readonly TodoItem[];
    readonly revision: number;
    readonly highlightedStatus?: TodoStatusKind;
  }>({ revision: 0 });
  const todos = snapshot ?? list.data;
  function onDragOver(event: DragTargetEvent) {
    const status = statusForDropTarget(event);
    setDrag((current) =>
      current.snapshot && current.highlightedStatus !== status
        ? { ...current, highlightedStatus: status }
        : current,
    );
  }
  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The provider supplies live dnd-kit entities.
  function onDragEnd(event: DragEndEvent) {
    if (!snapshot) return;
    const request = busy ? null : repositionRequestForDrop(snapshot, event);
    // dnd-kit moves DOM nodes during the preview, even for a drop outside the board.
    // Remount the columns from the query result when the gesture ends.
    setDrag({ revision: revision + 1 });
    if (request) onReposition(request);
  }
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
      {todos && (
        <DragDropProvider
          onDragStart={(event: DragTargetEvent) => {
            setDrag({ snapshot: todos, revision, highlightedStatus: statusForDropTarget(event) });
          }}
          onDragOver={onDragOver}
          onDragEnd={onDragEnd}
        >
          <div className="grid grid-cols-[repeat(3,minmax(10rem,1fr))] gap-3 overflow-x-auto p-1">
            {todoStatuses.map((status) => (
              <TodoColumn
                key={`${revision}-${status}`}
                status={status}
                highlighted={highlightedStatus === status}
                todos={todos.filter((todo) => todo.status.kind === status)}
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
