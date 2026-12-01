import { useMutation } from "@tanstack/react-query";
import { useRef } from "react";
import { useTranslation } from "react-i18next";

import type { TodoRead } from "@/bindings.gen";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";

import { changeTodoMutation } from "../api/mutations";
import { TodoError } from "./todo-feedback";

type DeleteProps = Readonly<{
  todo: Readonly<Pick<TodoRead, "id" | "title">>;
  onClose: () => void;
  getFocusAfterDelete: () => HTMLButtonElement | null;
}>;

export function DeleteTodoDialog({ todo, onClose, getFocusAfterDelete }: DeleteProps) {
  const { t } = useTranslation();
  const deletion = useMutation(changeTodoMutation);
  const deleted = useRef(false);
  function confirm() {
    if (deletion.isPending) return;
    deletion.mutate(
      { kind: "delete", id: todo.id },
      {
        onSuccess() {
          deleted.current = true;
          onClose();
        },
      },
    );
  }
  return (
    <AlertDialog
      open
      onOpenChange={(open) => {
        if (!open && !deletion.isPending) onClose();
      }}
    >
      <AlertDialogContent finalFocus={() => (deleted.current ? getFocusAfterDelete() : true)}>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("todoBoard.deleteTitle")}</AlertDialogTitle>
          <AlertDialogDescription className="wrap-anywhere">
            {t("todoBoard.confirmDelete", { title: todo.title })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {deletion.isError && <TodoError error={deletion.error} />}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={deletion.isPending}>{t("cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" disabled={deletion.isPending} onClick={confirm}>
            {t(deletion.isPending ? "deleting" : "remove")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
