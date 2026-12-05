import { useMutation } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { changeTodoMutation } from "../api/mutations";
import type { RepositionTodoHandler, TodoCardAction, TodoItem } from "../model";

type TodoDialog = { kind: "create" } | { kind: "edit" | "delete"; todo: TodoItem };

export function useTodoPage() {
  const [tab, setTab] = useState<"board" | "archive">("board");
  const [dialog, setDialog] = useState<TodoDialog | null>(null);
  const activeTab = useRef<HTMLButtonElement>(null);
  const change = useMutation(changeTodoMutation);
  function close() {
    setDialog(null);
  }
  function onAction(action: TodoCardAction, todo: TodoItem) {
    if (change.isPending) return;
    switch (action) {
      case "edit":
      case "delete":
        setDialog({ kind: action, todo });
        break;
      case "archive":
      case "restore":
        change.mutate({ kind: action, id: todo.id });
        break;
      case "not_started":
      case "in_progress":
      case "done":
        change.mutate({ kind: "move", id: todo.id, status: action });
    }
  }
  const onReposition: RepositionTodoHandler = (request) => {
    if (!change.isPending) change.mutate({ kind: "reposition", request });
  };
  return { tab, setTab, dialog, setDialog, activeTab, change, close, onAction, onReposition };
}
