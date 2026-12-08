import {
  DragDropProvider,
  type DragEndEvent,
  type DragOverEvent,
  type DragStartEvent,
} from "@dnd-kit/react";
import { isSortable } from "@dnd-kit/react/sortable";
import { useQuery } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import type { TodoStatusKind } from "@/bindings.gen";

import { activeTodosQuery } from "../api/queries";
import {
  type RepositionRequest,
  type RepositionTodoHandler,
  type TodoActions,
  type TodoItem,
  todoStatuses,
} from "../model";
import { type BoardDropTarget, projectTodoColumns, repositionForHover } from "./todo-board-order";
import { TodoColumn } from "./todo-column";
import { TodoError, TodoLoading } from "./todo-feedback";

type BoardState =
  | Readonly<{ kind: "idle" }>
  | Readonly<{
      kind: "dragging";
      sourceId: TodoItem["id"];
      snapshot: readonly TodoItem[];
      preview: RepositionRequest | null;
      highlightedStatus: TodoStatusKind | null;
    }>
  | Readonly<{ kind: "saving"; request: RepositionRequest }>;

type TodoBoardProps = TodoActions & Readonly<{ onReposition: RepositionTodoHandler }>;

// oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- isSortable takes dnd-kit's live droppable.
function statusForDropTarget(target: DragOverEvent["operation"]["target"]) {
  const columnId = isSortable(target) ? target.group : target?.id;
  return todoStatuses.find((status) => status === columnId) ?? null;
}

// oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The target and its geometry belong to dnd-kit.
function dropTargetForHover({ operation }: DragOverEvent): BoardDropTarget | null {
  const { target } = operation;
  const status = statusForDropTarget(target);
  const centerY = operation.shape?.current.center.y ?? operation.position.current.y;
  const targetCenterY = target?.shape?.center.y;
  return target && status
    ? isSortable(target) && typeof target.id === "string"
      ? {
          kind: "card",
          status,
          id: target.id,
          belowCenter: targetCenterY !== undefined && centerY > targetCenterY,
        }
      : { kind: "column", status }
    : null;
}

export function TodoBoard({ busy, onAction, onReposition }: TodoBoardProps) {
  const { t } = useTranslation();
  const list = useQuery(activeTodosQuery);
  const [state, setState] = useState<BoardState>({ kind: "idle" });
  const latest = useRef(state);
  const drag = state.kind === "dragging" ? state : null;
  const todos = drag?.snapshot ?? list.data;
  const preview = state.kind === "saving" ? state.request : (drag?.preview ?? null);
  const columns = todos && projectTodoColumns(todos, preview);

  function transition(next: BoardState) {
    // A drop can follow a hover before React renders the new preview.
    latest.current = next;
    setState(next);
  }

  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The provider supplies live drag entities.
  function onDragStart({ operation }: DragStartEvent) {
    const snapshot = list.data ?? [];
    const todo = snapshot.find(({ id }) => id === operation.source?.id);
    transition(
      latest.current.kind === "idle" && !busy && todo
        ? {
            kind: "dragging",
            sourceId: todo.id,
            snapshot,
            preview: null,
            highlightedStatus: statusForDropTarget(operation.target) ?? todo.status.kind,
          }
        : latest.current,
    );
  }

  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The provider supplies live drag entities.
  function onDragOver(event: DragOverEvent) {
    const current = latest.current;
    const target = dropTargetForHover(event);
    transition(
      current.kind === "dragging"
        ? {
            ...current,
            preview: repositionForHover(
              current.snapshot,
              current.sourceId,
              current.preview,
              target,
            ),
            highlightedStatus: target?.status ?? null,
          }
        : current,
    );
  }

  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The provider supplies live drag entities.
  function onDragEnd({ canceled, operation }: DragEndEvent) {
    const current = latest.current;
    const droppedOnBoard = !canceled && !busy && statusForDropTarget(operation.target) !== null;
    const request = current.kind === "dragging" && droppedOnBoard ? current.preview : null;
    switch (request) {
      case null:
        transition(current.kind === "dragging" ? { kind: "idle" } : current);
        return;
      default: {
        transition({ kind: "saving", request });
        const finish = () => {
          transition({ kind: "idle" });
        };
        // TodoPage displays the mutation error. Either outcome releases the preview.
        void onReposition(request).then(finish, finish);
      }
    }
  }

  return list.isPending && !todos ? (
    <TodoLoading />
  ) : (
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
      {columns && (
        <DragDropProvider onDragStart={onDragStart} onDragOver={onDragOver} onDragEnd={onDragEnd}>
          <div className="grid grid-cols-[repeat(3,minmax(10rem,1fr))] gap-3 overflow-x-auto p-1">
            {todoStatuses.map((status) => (
              <TodoColumn
                key={status}
                status={status}
                highlighted={drag?.highlightedStatus === status}
                todos={columns[status]}
                busy={busy || state.kind === "saving"}
                onAction={onAction}
              />
            ))}
          </div>
        </DragDropProvider>
      )}
    </>
  );
}
