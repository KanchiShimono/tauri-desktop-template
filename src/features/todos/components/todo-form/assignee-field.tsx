import { X } from "lucide-react";
import { type ComponentProps, useRef, useState } from "react";
import { useController, useFormContext } from "react-hook-form";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Combobox } from "@/components/ui/combobox";

import { AssigneeInput } from "./assignee-input";
import { TodoFormField } from "./todo-form-field";
import { type AssigneeOption, useAssigneeSearch } from "./use-assignee-search";
import type { TodoFormValues } from "./values";

type ValueChange = NonNullable<ComponentProps<typeof Combobox>["onValueChange"]>;
type ChangeDetails = Readonly<
  Pick<Parameters<ValueChange>[1], "reason" | "cancel"> & {
    event: Readonly<{ type: string; target: unknown }>;
  }
>;

function selectionFrom(
  person: AssigneeOption | null,
  { reason, event }: ChangeDetails,
  fieldId: string,
  items: readonly AssigneeOption[],
): AssigneeOption | null | undefined {
  if (person !== null) {
    return reason === "item-press" ? items.find(({ id }) => id === person.id) : undefined;
  }
  const erased =
    reason === "input-clear" &&
    event.type === "input" &&
    event.target instanceof HTMLInputElement &&
    event.target.id === fieldId &&
    event.target.value === "";
  return erased ? null : undefined;
}

export function AssigneeField({ initial }: Readonly<{ initial?: AssigneeOption | null }>) {
  const { t } = useTranslation();
  const { setFocus } = useFormContext<TodoFormValues>();
  const { field, formState } = useController<TodoFormValues, "assignee_id">({
    name: "assignee_id",
  });
  const search = useAssigneeSearch(formState.disabled);
  const highlighted = useRef<string | undefined>(undefined);
  const [picked, setPicked] = useState<AssigneeOption | null>(null);
  const refreshed = search.items.find((person) => person.id === field.value);
  const remembered = [picked, initial].find((person) => person?.id === field.value);
  const selected = refreshed ?? remembered ?? null;
  const showLabelClear = selected !== null && !search.open;
  const selectionDisabled = formState.disabled || search.isComposing;

  if (refreshed && refreshed !== picked) setPicked(refreshed);

  function applySelection(person: AssigneeOption | null) {
    setPicked(person);
    field.onChange(person?.id ?? null);
    if (person === null) search.onFieldEvent({ type: "clear" });
  }

  function clearAssignment() {
    applySelection(null);
  }

  return (
    <TodoFormField
      name="assignee_id"
      labelAction={
        <Button
          type="button"
          variant="ghost"
          size="icon-xs"
          className="aria-hidden:invisible"
          aria-hidden={!showLabelClear}
          aria-label={t("todoBoard.clearAssignee")}
          title={t("todoBoard.clearAssignee")}
          disabled={!showLabelClear || selectionDisabled}
          onClick={() => {
            clearAssignment();
            setFocus("assignee_id");
          }}
        >
          <X aria-hidden="true" />
        </Button>
      }
    >
      {(props) => (
        <Combobox
          open={search.open}
          items={search.items}
          filter={null}
          value={selected}
          inputValue={search.draft ?? selected?.name ?? ""}
          disabled={props.disabled}
          itemToStringLabel={(person) => person.name}
          itemToStringValue={(person) => person.id}
          isItemEqualToValue={(a, b) => a.id === b.id}
          onOpenChange={(open) => {
            search.onFieldEvent({ type: open ? "open" : "close" });
          }}
          onInputValueChange={(text, details: ChangeDetails) => {
            if (details.reason === "input-change" && details.event.type !== "compositionend") {
              search.onFieldEvent({ type: "edit", text });
            }
          }}
          onItemHighlighted={(person) => {
            highlighted.current = person?.id;
          }}
          onValueChange={(person, details: ChangeDetails) => {
            const choice = selectionFrom(person, details, props.id, search.items);
            if (selectionDisabled || choice === undefined) {
              details.cancel();
              return;
            }
            applySelection(choice);
          }}
        >
          <AssigneeInput
            {...props}
            ref={field.ref}
            onBlur={field.onBlur}
            search={search}
            onClear={selected === null ? null : clearAssignment}
            hasHighlight={() => search.items.some(({ id }) => id === highlighted.current)}
          />
        </Combobox>
      )}
    </TodoFormField>
  );
}
