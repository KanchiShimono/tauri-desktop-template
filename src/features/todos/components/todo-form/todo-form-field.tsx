import { type ReactElement, type ReactNode, useId } from "react";
import { useFormState } from "react-hook-form";
import { useTranslation } from "react-i18next";

import { Field, FieldError, FieldLabel } from "@/components/ui/field";

import type { TodoFormValues } from "./values";

function fieldErrorKey(name: keyof TodoFormValues, code: string | undefined) {
  if (name === "title") {
    if (code === "blank") return "todoBoard.validation.titleBlank";
    if (code === "too_long") return "todoBoard.validation.titleLong";
    return "todoBoard.validation.titleCharacter";
  }
  if (name === "description") {
    return code === "too_long"
      ? "todoBoard.validation.descriptionLong"
      : "todoBoard.validation.descriptionCharacter";
  }
  if (name === "assignee_id") return "todoBoard.validation.unknownAssignee";
  if (name === "started_at" || name === "completed_at") return "todoBoard.validation.statusChanged";
  return "errors.unexpected";
}

type FieldProps = Readonly<{
  name: keyof TodoFormValues;
  disabled?: boolean;
  labelAction?: Readonly<ReactElement>;
  children: (
    props: Readonly<{
      id: string;
      disabled: boolean;
      "aria-invalid": boolean;
      "aria-describedby"?: string;
    }>,
  ) => ReactNode;
}>;

export function TodoFormField({ name, disabled = false, labelAction, children }: FieldProps) {
  const { t } = useTranslation();
  const id = useId();
  const { errors, disabled: formDisabled } = useFormState<TodoFormValues>({ name });
  const isDisabled = formDisabled || disabled;
  const error = errors[name];
  const errorId = `${id}-error`;
  const label = <FieldLabel htmlFor={id}>{t(`todoBoard.fields.${name}`)}</FieldLabel>;
  return (
    <Field data-disabled={isDisabled || undefined} data-invalid={Boolean(error)}>
      {labelAction === undefined ? (
        label
      ) : (
        <div className="flex justify-between">
          {label}
          {labelAction}
        </div>
      )}
      {children({
        id,
        disabled: isDisabled,
        "aria-invalid": Boolean(error),
        "aria-describedby": error && errorId,
      })}
      {error && <FieldError id={errorId}>{t(fieldErrorKey(name, error.message))}</FieldError>}
    </Field>
  );
}
