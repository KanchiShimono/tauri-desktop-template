import { useMutation } from "@tanstack/react-query";
import { useRef } from "react";
import { useTranslation } from "react-i18next";

import type { AssigneeSummary } from "@/bindings.gen";
import { Alert, AlertDescription } from "@/components/ui/alert";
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
import { commandErrorKey, parseCommandError } from "@/lib/command-error";

import { deleteAssigneeMutation } from "../api/mutations";

type DeleteAssigneeDialogProps = Readonly<{
  assignee: Readonly<AssigneeSummary>;
  onClose: () => void;
  getFocusAfterDelete: () => HTMLButtonElement | null;
}>;

export function DeleteAssigneeDialog({
  assignee,
  onClose,
  getFocusAfterDelete,
}: DeleteAssigneeDialogProps) {
  const { t } = useTranslation();
  const deletion = useMutation(deleteAssigneeMutation);
  const deleted = useRef(false);
  const error = parseCommandError(deletion.error);
  const inUse = error?.kind === "conflict" && error.code === "assignee_in_use";
  const needsUnassignment = inUse || deletion.variables?.assigned_todo_policy === "unassign";

  function confirm() {
    if (deletion.isPending) return;
    deletion.mutate(
      { id: assignee.id, assigned_todo_policy: needsUnassignment ? "unassign" : "reject" },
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
          <AlertDialogTitle>{t("assigneeManager.deleteTitle")}</AlertDialogTitle>
          <AlertDialogDescription aria-live="polite" className="wrap-anywhere">
            {t(
              needsUnassignment
                ? "assigneeManager.confirmUnassign"
                : "assigneeManager.confirmDelete",
              { name: assignee.name },
            )}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {deletion.isError && !inUse && (
          <Alert variant="destructive">
            <AlertDescription>{t(commandErrorKey(error))}</AlertDescription>
          </Alert>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={deletion.isPending}>{t("cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" disabled={deletion.isPending} onClick={confirm}>
            {deletion.isPending
              ? t("deleting")
              : t(needsUnassignment ? "assigneeManager.unassignAndDelete" : "remove")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
