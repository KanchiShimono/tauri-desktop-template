import { pointerIntersection } from "@dnd-kit/collision";
import { SortableKeyboardPlugin } from "@dnd-kit/dom/sortable";
import { useDroppable } from "@dnd-kit/react";
import { useSortable } from "@dnd-kit/react/sortable";
import { useId } from "react";
import { useTranslation } from "react-i18next";

import type { TodoStatusKind } from "@/bindings.gen";
import { Badge } from "@/components/ui/badge";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Empty, EmptyDescription } from "@/components/ui/empty";

import type { TodoActions, TodoItem } from "../model";
import { TodoCard } from "./todo-card";

type SortableTodoProps = TodoActions &
  Readonly<{ todo: TodoItem; status: TodoStatusKind; index: number }>;

function SortableTodo({ todo, status, index, busy, onAction }: SortableTodoProps) {
  const { ref } = useSortable({
    id: todo.id,
    group: status,
    index,
    plugins: [SortableKeyboardPlugin],
    disabled: busy,
    collisionDetector: pointerIntersection,
  });
  return <TodoCard todo={todo} busy={busy} onAction={onAction} dragRef={ref} />;
}

type ColumnProps = TodoActions &
  Readonly<{
    status: TodoStatusKind;
    highlighted: boolean;
    todos: readonly TodoItem[];
  }>;

export function TodoColumn({ status, highlighted, todos, busy, onAction }: ColumnProps) {
  const { t } = useTranslation();
  const headingId = useId();
  const { ref } = useDroppable({
    id: status,
    collisionDetector: pointerIntersection,
    // A card under the pointer takes precedence over its column.
    collisionPriority: 0,
    disabled: busy,
  });
  return (
    <section aria-labelledby={headingId}>
      <Card
        ref={ref}
        size="sm"
        variant={highlighted ? "highlighted" : "default"}
        className="h-full min-h-56"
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
            <SortableTodo
              key={todo.id}
              todo={todo}
              status={status}
              index={index}
              busy={busy}
              onAction={onAction}
            />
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
