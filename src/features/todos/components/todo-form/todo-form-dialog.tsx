import { useId } from "react";
import { FormProvider } from "react-hook-form";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

import type { TodoItem } from "../../model";
import { TodoFields } from "./todo-fields";
import { useTodoForm } from "./use-todo-form";

type FormProps = Readonly<{ todo?: TodoItem; onClose: () => void }>;

export function TodoFormDialog({ todo, onClose }: FormProps) {
  const { t } = useTranslation();
  const formId = useId();
  const { form, submit, isPending } = useTodoForm(todo, onClose);
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !isPending) onClose();
      }}
    >
      <DialogContent
        showCloseButton={false}
        className="max-h-[calc(100dvh-2rem)] w-xl grid-rows-[auto_minmax(0,1fr)_auto] sm:max-w-none"
      >
        <DialogHeader>
          <DialogTitle>{t(todo ? "todoBoard.editTitle" : "todoBoard.add")}</DialogTitle>
        </DialogHeader>
        <FormProvider {...form}>
          <form
            id={formId}
            className="overflow-y-auto p-1"
            noValidate
            onSubmit={(event) => {
              void submit(event);
            }}
          >
            <fieldset disabled={isPending}>
              <TodoFields todo={todo} />
            </fieldset>
          </form>
        </FormProvider>
        <DialogFooter>
          <DialogClose disabled={isPending} render={<Button variant="outline" />}>
            {t("cancel")}
          </DialogClose>
          <Button type="submit" form={formId} disabled={isPending}>
            {t(isPending ? "saving" : "save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
