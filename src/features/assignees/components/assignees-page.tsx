import { UserRoundPlus } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import type { AssigneeSummary } from "@/bindings.gen";
import { Button } from "@/components/ui/button";

import { AssigneeFormDialog } from "./assignee-form/assignee-form-dialog";
import { AssigneeList } from "./assignee-list";
import { DeleteAssigneeDialog } from "./delete-assignee-dialog";

type AssigneeDialog =
  | { kind: "create" }
  | { kind: "edit" | "delete"; assignee: Readonly<AssigneeSummary> };

export function AssigneesPage() {
  const { t } = useTranslation();
  const addButton = useRef<HTMLButtonElement>(null);
  const [dialog, setDialog] = useState<AssigneeDialog | null>(null);
  const close = () => {
    setDialog(null);
  };

  return (
    <div className="mx-auto flex w-full max-w-4xl flex-col gap-4 p-4">
      <Button
        ref={addButton}
        className="self-end"
        aria-haspopup="dialog"
        onClick={() => {
          setDialog({ kind: "create" });
        }}
      >
        <UserRoundPlus data-icon="inline-start" aria-hidden="true" />
        {t("assigneeManager.add")}
      </Button>
      <AssigneeList
        onAction={(kind, assignee) => {
          setDialog({ kind, assignee });
        }}
      />
      {dialog &&
        (dialog.kind === "delete" ? (
          <DeleteAssigneeDialog
            assignee={dialog.assignee}
            onClose={close}
            getFocusAfterDelete={() => addButton.current}
          />
        ) : (
          <AssigneeFormDialog
            assignee={dialog.kind === "edit" ? dialog.assignee : undefined}
            onClose={close}
          />
        ))}
    </div>
  );
}
