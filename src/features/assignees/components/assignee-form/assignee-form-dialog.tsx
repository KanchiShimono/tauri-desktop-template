import { useId } from "react";
import { useTranslation } from "react-i18next";

import type { AssigneeSummary } from "@/bindings.gen";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";

import { useAssigneeForm } from "./use-assignee-form";

type AssigneeFormDialogProps = Readonly<{
  assignee?: Readonly<AssigneeSummary>;
  onClose: () => void;
}>;

export function AssigneeFormDialog({ assignee, onClose }: AssigneeFormDialogProps) {
  const { t } = useTranslation();
  const formId = useId();
  const nameId = `${formId}-name`;
  const errorId = `${nameId}-error`;
  const form = useAssigneeForm(assignee, onClose);
  const invalid = form.nameError !== undefined;

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !form.isPending) onClose();
      }}
    >
      <DialogContent showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>
            {t(assignee ? "assigneeManager.editTitle" : "assigneeManager.add")}
          </DialogTitle>
        </DialogHeader>
        <form
          id={formId}
          noValidate
          onSubmit={(event) => {
            void form.submit(event);
          }}
        >
          <FieldGroup>
            <Field data-invalid={invalid}>
              <FieldLabel htmlFor={nameId}>{t("assigneeManager.name")}</FieldLabel>
              <Input
                {...form.nameInput}
                id={nameId}
                required
                readOnly={form.isPending}
                aria-invalid={invalid}
                aria-describedby={invalid ? errorId : undefined}
              />
              {invalid && <FieldError id={errorId}>{form.nameError}</FieldError>}
            </Field>
            {form.formError !== undefined && (
              <Alert variant="destructive">
                <AlertDescription>{form.formError}</AlertDescription>
              </Alert>
            )}
          </FieldGroup>
        </form>
        <DialogFooter>
          <DialogClose disabled={form.isPending} render={<Button variant="outline" />}>
            {t("cancel")}
          </DialogClose>
          <Button type="submit" form={formId} disabled={form.isPending}>
            {t(form.isPending ? "saving" : "save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
