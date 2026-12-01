import { useDraggable, useDroppable } from "@dnd-kit/react";
import { useId } from "react";
import { useTranslation } from "react-i18next";

import type { TodoStatusKind } from "@/bindings.gen";
import { Badge } from "@/components/ui/badge";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Empty, EmptyDescription } from "@/components/ui/empty";
import { cn } from "@/lib/utils";

import type { TodoActions, TodoItem } from "../model";
import { TodoCard } from "./todo-card";

function DraggableTodo(props: TodoActions & Readonly<{ todo: TodoItem }>) {
  const { ref } = useDraggable({ id: props.todo.id, disabled: props.busy });
  return <TodoCard {...props} dragRef={ref} />;
}

type ColumnProps = TodoActions &
  Readonly<{
    status: TodoStatusKind;
    todos: readonly TodoItem[];
  }>;

export function TodoColumn({ status, todos, busy, onAction }: ColumnProps) {
  const { t } = useTranslation();
  const headingId = useId();
  const { ref, isDropTarget } = useDroppable({ id: status });
  return (
    <section ref={ref} aria-labelledby={headingId}>
      <Card size="sm" className={cn("h-full min-h-56", isDropTarget && "ring-2 ring-ring")}>
        <CardHeader>
          <CardTitle>
            <h2 id={headingId}>{t(`todoBoard.status.${status}`)}</h2>
          </CardTitle>
          <CardAction>
            <Badge variant="secondary">{todos.length}</Badge>
          </CardAction>
        </CardHeader>
        <CardContent className="flex flex-1 flex-col gap-2">
          {todos.map((todo) => (
            <DraggableTodo key={todo.id} todo={todo} busy={busy} onAction={onAction} />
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
