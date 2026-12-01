import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation } from "@tanstack/react-query";
import { useForm } from "react-hook-form";
import { useTranslation } from "react-i18next";

import { parseCommandError } from "@/lib/command-error";

import { saveTodoMutation } from "../../api/mutations";
import type { TodoItem } from "../../model";
import { todoErrorKey } from "../todo-feedback";
import { type TodoFormValues, todoFormDefaults, todoFormRequest, todoFormSchema } from "./values";

export function useTodoForm(todo: TodoItem | undefined, onClose: () => void) {
  const { t } = useTranslation();
  const save = useMutation(saveTodoMutation);
  const form = useForm<TodoFormValues>({
    resolver: zodResolver(todoFormSchema),
    defaultValues: todoFormDefaults(todo),
    disabled: save.isPending,
  });

  function handleError(cause: unknown) {
    const error = parseCommandError(cause);
    if (error?.kind === "invalid_input") {
      let foundField = false;
      for (const violation of error.violations) {
        const name = todoFormSchema.keyof().safeParse(violation.field).data;
        if (name) {
          if (name === "assignee_id" && violation.code === "not_found") {
            form.setValue("assignee_id", null, { shouldDirty: true });
          }
          form.setError(
            name,
            { type: "server", message: violation.code },
            { shouldFocus: !foundField },
          );
          foundField = true;
        }
      }
      if (foundField) return;
    }
    form.setError("root", { message: t(todoErrorKey(cause)) });
  }

  const submit = form.handleSubmit((values) => {
    if (save.isPending) return;
    save.mutate(todoFormRequest(values, todo), { onSuccess: onClose, onError: handleError });
  });

  return { form, submit, isPending: save.isPending };
}
