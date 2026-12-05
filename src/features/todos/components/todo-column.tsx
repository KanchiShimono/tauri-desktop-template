import { pointerIntersection } from "@dnd-kit/collision";
import { useDroppable } from "@dnd-kit/react";
import { useSortable } from "@dnd-kit/react/sortable";
import { useId } from "react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Empty, EmptyDescription } from "@/components/ui/empty";

import type { TodoActions, TodoItem } from "../model";
import { TodoCard } from "./todo-card";

function SortableTodo({
  todo,
  index,
  busy,
  onAction,
}: TodoActions & Readonly<{ todo: TodoItem; index: number }>) {
  const { ref } = useSortable({
    id: todo.id,
    group: todo.status.kind,
    index,
    disabled: busy,
    collisionDetector: pointerIntersection,
  });
  return <TodoCard todo={todo} busy={busy} onAction={onAction} dragRef={ref} />;
}

type ColumnProps = TodoActions &
  Readonly<{
    status: TodoItem["status"]["kind"];
    todos: readonly TodoItem[];
  }>;

export function TodoColumn({ status, todos, busy, onAction }: ColumnProps) {
  const { t } = useTranslation();
  const headingId = useId();
  const { ref, isDropTarget } = useDroppable({
    id: status,
    collisionDetector: pointerIntersection,
    // A card under the pointer takes precedence over its column.
    collisionPriority: 0,
    disabled: busy,
  });
  return (
    <section ref={ref} aria-labelledby={headingId}>
      <Card
        size="sm"
        data-drop-target={isDropTarget || undefined}
        className="h-full min-h-56 data-drop-target:ring-2 data-drop-target:ring-ring"
      >
        <CardHeader>
          <CardTitle>
            <h2 id={headingId}>{t(`todoBoard.status.${status}`)}</h2>
          </CardTitle>
          <CardAction>
            <Badge variant="secondary">{todos.length}</Badge>
          </CardAction>
        </CardHeader>
        <CardContent className="flex flex-1 flex-col gap-2">
          {todos.map((todo, index) => (
            <SortableTodo key={todo.id} todo={todo} index={index} busy={busy} onAction={onAction} />
          ))}
          {todos.length === 0 && (
            <Empty>
              <EmptyDescription>{t("todoBoard.emptyColumn")}</EmptyDescription>
            </Empty>
          )}
        </CardContent>
      </Card>
    </section>
  );
}
