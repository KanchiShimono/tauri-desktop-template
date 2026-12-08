import {
  Archive,
  ArchiveRestore,
  ArrowRightLeft,
  Ellipsis,
  Pencil,
  Trash,
  UserRound,
} from "lucide-react";
import type { RefCallback } from "react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { cn } from "@/lib/utils";

import { type TodoActions, type TodoCardAction, type TodoItem, todoStatuses } from "../model";

type CardProps = TodoActions & Readonly<{ todo: TodoItem }>;

function TodoMenu({ todo, busy, onAction }: CardProps) {
  const { t } = useTranslation();
  function select(action: TodoCardAction) {
    return () => {
      onAction(action, todo);
    };
  }
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant="ghost" size="icon-xs" />}
        aria-label={t("todoBoard.cardActions", { title: todo.title })}
        disabled={busy}
      >
        <Ellipsis aria-hidden="true" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuGroup>
          {todo.lifecycle.kind === "archived" ? (
            <DropdownMenuItem onClick={select("restore")}>
              <ArchiveRestore aria-hidden="true" />
              {t("todoBoard.restore")}
            </DropdownMenuItem>
          ) : (
            <>
              <DropdownMenuItem onClick={select("edit")}>
                <Pencil aria-hidden="true" />
                {t("edit")}
              </DropdownMenuItem>
              <DropdownMenuSub>
                <DropdownMenuSubTrigger>
                  <ArrowRightLeft aria-hidden="true" />
                  {t("todoBoard.moveTo")}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <DropdownMenuGroup>
                    {todoStatuses
                      .filter((status) => status !== todo.status.kind)
                      .map((status) => (
                        <DropdownMenuItem key={status} onClick={select(status)}>
                          {t(`todoBoard.status.${status}`)}
                        </DropdownMenuItem>
                      ))}
                  </DropdownMenuGroup>
                </DropdownMenuSubContent>
              </DropdownMenuSub>
              <DropdownMenuItem onClick={select("archive")}>
                <Archive aria-hidden="true" />
                {t("todoBoard.archive")}
              </DropdownMenuItem>
            </>
          )}
        </DropdownMenuGroup>
        <DropdownMenuSeparator />
        <DropdownMenuGroup>
          <DropdownMenuItem variant="destructive" onClick={select("delete")}>
            <Trash aria-hidden="true" />
            {t("remove")}
          </DropdownMenuItem>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function TodoCard({
  todo,
  busy,
  onAction,
  dragRef,
}: CardProps &
  Readonly<{
    dragRef?: RefCallback<HTMLDivElement>;
  }>) {
  const { t, i18n } = useTranslation();
  const archived = todo.lifecycle.kind === "archived";
  return (
    <Card
      size="sm"
      // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Keep the card's menu accessible when dnd-kit configures the drag activator.
      role="group"
      aria-label={todo.title}
      ref={dragRef}
      className={cn(dragRef !== undefined && !busy && "cursor-grab")}
    >
      <CardHeader className={cn("wrap-anywhere", dragRef !== undefined && "@container-normal")}>
        <CardTitle>{todo.title}</CardTitle>
        {todo.description !== null && (
          <CardDescription className={cn("whitespace-pre-wrap", !archived && "line-clamp-3")}>
            {todo.description}
          </CardDescription>
        )}
        <CardAction>
          <TodoMenu todo={todo} busy={busy} onAction={onAction} />
        </CardAction>
      </CardHeader>
      {(todo.assignee !== null || todo.due_at !== null || archived) && (
        <CardContent className="flex flex-wrap items-center gap-1.5">
          {archived && (
            <Badge variant="secondary">{t(`todoBoard.status.${todo.status.kind}`)}</Badge>
          )}
          {todo.assignee && (
            <Badge variant="outline" className="max-w-full">
              <UserRound data-icon="inline-start" aria-hidden="true" />
              <span className="sr-only">{t("todoBoard.fields.assignee_id")} </span>
              <span className="truncate">{todo.assignee.name}</span>
            </Badge>
          )}
          {todo.due_at !== null && (
            <span>
              {t("todoBoard.fields.due_at")}{" "}
              <time dateTime={todo.due_at}>
                {new Date(todo.due_at).toLocaleString(i18n.resolvedLanguage, {
                  dateStyle: "short",
                  timeStyle: "short",
                })}
              </time>
            </span>
          )}
        </CardContent>
      )}
    </Card>
  );
}
