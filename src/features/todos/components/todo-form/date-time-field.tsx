import { format, isSameDay, set } from "date-fns";
import { ClockIcon, X } from "lucide-react";
import { useRef } from "react";
import { useController, useFormContext } from "react-hook-form";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
} from "@/components/ui/input-group";

import { CalendarButton } from "./calendar-button";
import { TodoFormField } from "./todo-form-field";
import type { TodoFormValues } from "./values";

type DateFieldName = "due_at" | "started_at" | "completed_at";

export function DateTimeField({ name }: Readonly<{ name: DateFieldName }>) {
  const { t } = useTranslation();
  const { setFocus } = useFormContext<TodoFormValues>();
  const { field } = useController<TodoFormValues, DateFieldName>({ name });
  const timeInputRef = useRef<HTMLInputElement>(null);
  const fieldLabel = t(`todoBoard.fields.${name}`);
  const date = field.value === null ? undefined : new Date(field.value);

  function chooseDay(day: Readonly<Date>) {
    if (!date || !isSameDay(day, date)) {
      field.onChange(
        set(day, {
          hours: date?.getHours() ?? 0,
          minutes: date?.getMinutes() ?? 0,
          seconds: date?.getSeconds() ?? 0,
          milliseconds: date?.getMilliseconds() ?? 0,
        }).toISOString(),
      );
    }
  }

  function chooseTime(time: string) {
    if (!time || !date) return;
    const [hours, minutes] = time.split(":").map(Number);
    field.onChange(set(date, { hours, minutes, seconds: 0, milliseconds: 0 }).toISOString());
  }

  return (
    <TodoFormField
      name={name}
      labelAction={
        name === "due_at" ? (
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            className="aria-hidden:invisible"
            disabled={!date || field.disabled}
            aria-hidden={!date}
            aria-label={t("todoBoard.clearDue")}
            title={t("todoBoard.clearDue")}
            onClick={() => {
              field.onChange(null);
              setFocus(name);
            }}
          >
            <X aria-hidden="true" />
          </Button>
        ) : undefined
      }
    >
      {({ id, disabled, ...validationProps }) => (
        <div className="grid grid-cols-1 gap-1 @2xs/field-group:grid-cols-2">
          <CalendarButton
            {...validationProps}
            id={id}
            disabled={disabled}
            ref={field.ref}
            onBlur={field.onBlur}
            date={date}
            onSelect={chooseDay}
          />
          <InputGroup>
            <InputGroupInput
              {...validationProps}
              ref={timeInputRef}
              type="time"
              className="[&::-webkit-calendar-picker-indicator]:hidden"
              aria-label={t("todoBoard.timeFor", { field: fieldLabel })}
              value={date ? format(date, "HH:mm") : ""}
              disabled={disabled || !date}
              onChange={(event) => {
                chooseTime(event.target.value);
              }}
            />
            <InputGroupAddon>
              <InputGroupButton
                size="icon-xs"
                aria-label={t("todoBoard.editTimeFor", { field: fieldLabel })}
                disabled={disabled || !date}
                onClick={() => {
                  timeInputRef.current?.focus();
                  timeInputRef.current?.showPicker?.();
                }}
              >
                <ClockIcon aria-hidden="true" />
              </InputGroupButton>
            </InputGroupAddon>
          </InputGroup>
        </div>
      )}
    </TodoFormField>
  );
}
