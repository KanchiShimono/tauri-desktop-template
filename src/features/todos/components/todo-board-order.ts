import type { TodoStatusKind } from "@/bindings.gen";

import type { RepositionRequest, TodoItem } from "../model";

export type TodoColumns = Readonly<Record<TodoStatusKind, readonly TodoItem[]>>;

export type BoardDropTarget =
  | Readonly<{ kind: "column"; status: TodoStatusKind }>
  | Readonly<{ kind: "card"; status: TodoStatusKind; id: TodoItem["id"]; belowCenter: boolean }>;

function placeTodo(
  columns: TodoColumns,
  todo: TodoItem,
  { target_status: status, placement }: RepositionRequest,
): TodoColumns {
  const withoutTodo = (item: TodoItem) => item.id !== todo.id;
  const destination = columns[status].filter(withoutTodo);
  const index =
    placement.kind === "before"
      ? destination.findIndex(({ id }) => id === placement.id)
      : destination.length;

  return index < 0
    ? columns
    : {
        ...columns,
        [todo.status.kind]: columns[todo.status.kind].filter(withoutTodo),
        [status]: [...destination.slice(0, index), todo, ...destination.slice(index)],
      };
}

export function projectTodoColumns(
  todos: readonly TodoItem[],
  request: RepositionRequest | null,
): TodoColumns {
  const inStatus = (status: TodoStatusKind) => todos.filter((todo) => todo.status.kind === status);
  const columns = {
    not_started: inStatus("not_started"),
    in_progress: inStatus("in_progress"),
    done: inStatus("done"),
  };
  const todo = request && todos.find(({ id }) => id === request.id);
  return request && todo ? placeTodo(columns, todo, request) : columns;
}

function requestForTarget(
  snapshot: readonly TodoItem[],
  todo: TodoItem,
  current: RepositionRequest | null,
  target: BoardDropTarget,
): RepositionRequest | null {
  const column = projectTodoColumns(snapshot, current)[target.status];
  const remaining = column.filter(({ id }) => id !== todo.id);
  const targetIndex =
    target.kind === "card" ? column.findIndex(({ id }) => id === target.id) : remaining.length;
  const sourceStatus = current?.target_status ?? todo.status.kind;
  const insertAfter =
    target.kind === "card" && target.status !== sourceStatus && target.belowCenter;
  const index = insertAfter ? targetIndex + 1 : targetIndex;
  const originalIndex = snapshot
    .filter((item) => item.status.kind === target.status)
    .findIndex(({ id }) => id === todo.id);

  const next = remaining[index];
  const placement: RepositionRequest["placement"] =
    next === undefined ? { kind: "end_of_column" } : { kind: "before", id: next.id };
  const request =
    index === originalIndex ? null : { id: todo.id, target_status: target.status, placement };
  return targetIndex < 0 ? current : request;
}

export function repositionForHover(
  snapshot: readonly TodoItem[],
  sourceId: TodoItem["id"],
  current: RepositionRequest | null,
  target: BoardDropTarget | null,
): RepositionRequest | null {
  const todo = snapshot.find(({ id }) => id === sourceId);
  return todo && target && !(target.kind === "card" && target.id === sourceId)
    ? requestForTarget(snapshot, todo, current, target)
    : current;
}
