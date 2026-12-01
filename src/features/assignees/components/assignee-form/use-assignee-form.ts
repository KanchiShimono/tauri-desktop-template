import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation } from "@tanstack/react-query";
import { useForm } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { z } from "zod";

import type { AssigneeSummary } from "@/bindings.gen";
import { commandErrorKey, parseCommandError } from "@/lib/command-error";

import { saveAssigneeMutation } from "../../api/mutations";

const formSchema = z.object({ name: z.string().regex(/\P{White_Space}/u, "blank") });

function nameErrorKey(code: string) {
  switch (code) {
    case "blank":
      return "assigneeManager.blank";
    case "too_long":
      return "assigneeManager.tooLong";
    case "invalid_character":
      return "assigneeManager.invalidCharacter";
    default:
      return "assigneeManager.invalidName";
  }
}

export function useAssigneeForm(
  assignee: Readonly<AssigneeSummary> | undefined,
  onClose: () => void,
) {
  const { t } = useTranslation();
  const save = useMutation(saveAssigneeMutation);
  const {
    register,
    handleSubmit,
    setError,
    formState: { errors },
  } = useForm({
    resolver: zodResolver(formSchema),
    defaultValues: { name: assignee?.name ?? "" },
  });

  const submit = handleSubmit(({ name }) => {
    if (save.isPending) return;
    save.mutate(assignee ? { id: assignee.id, name } : { name }, {
      onSuccess: onClose,
      onError(cause: unknown) {
        const error = parseCommandError(cause);
        const violation =
          error?.kind === "invalid_input"
            ? error.violations.find((item) => item.field === "name")
            : undefined;
        if (violation) {
          setError("name", { type: "server", message: violation.code }, { shouldFocus: true });
        } else {
          setError("root", { message: t(commandErrorKey(error)) });
        }
      },
    });
  });

  return {
    nameInput: register("name"),
    nameError: errors.name && t(nameErrorKey(errors.name.message ?? "")),
    formError: errors.root?.message,
    isPending: save.isPending,
    submit,
  };
}
