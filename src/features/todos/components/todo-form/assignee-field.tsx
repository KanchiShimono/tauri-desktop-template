import { useQuery } from "@tanstack/react-query";
import { useController } from "react-hook-form";
import { useTranslation } from "react-i18next";

import type { AssigneeSummary } from "@/bindings.gen";
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
} from "@/components/ui/combobox";
import { assigneeOptionsQuery } from "@/features/assignees/api/queries";

import { TodoError } from "../todo-feedback";
import { TodoFormField } from "./todo-form-field";
import type { TodoFormValues } from "./values";

export function AssigneeField({
  initial,
}: Readonly<{ initial?: Readonly<AssigneeSummary> | null }>) {
  const { t } = useTranslation();
  const options = useQuery(assigneeOptionsQuery);
  const { field } = useController<TodoFormValues, "assignee_id">({ name: "assignee_id" });
  const selected =
    options.data?.find(({ id }) => id === field.value) ??
    (initial?.id === field.value ? initial : null);

  return (
    <TodoFormField name="assignee_id" disabled={options.isPending}>
      {(props) => (
        <>
          <Combobox
            items={options.data ?? []}
            value={selected}
            disabled={props.disabled}
            itemToStringLabel={(person) => person.name}
            itemToStringValue={(person) => person.id}
            isItemEqualToValue={(a, b) => a.id === b.id}
            onValueChange={(person) => {
              field.onChange(person?.id ?? null);
            }}
          >
            <ComboboxInput
              {...props}
              ref={field.ref}
              onBlur={field.onBlur}
              showClear
              placeholder={t(options.isPending ? "loading" : "todoBoard.unassigned")}
            />
            <ComboboxContent>
              <ComboboxEmpty>{t("todoBoard.noMatches")}</ComboboxEmpty>
              <ComboboxList className="wrap-anywhere">
                {(person: Readonly<AssigneeSummary>) => (
                  <ComboboxItem key={person.id} value={person}>
                    {person.name}
                  </ComboboxItem>
                )}
              </ComboboxList>
            </ComboboxContent>
          </Combobox>
          {options.isError && (
            <TodoError
              error={options.error}
              title={t("assigneeManager.loadFailed")}
              fetching={options.isFetching}
              onRetry={() => {
                void options.refetch();
              }}
            />
          )}
        </>
      )}
    </TodoFormField>
  );
}
