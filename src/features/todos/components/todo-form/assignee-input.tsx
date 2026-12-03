import { type ComponentProps, type RefCallback, useImperativeHandle, useRef } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
} from "@/components/ui/combobox";

import { TodoError } from "../todo-feedback";
import type { AssigneeOption, useAssigneeSearch } from "./use-assignee-search";

type SearchResults = Readonly<ReturnType<typeof useAssigneeSearch>>;
type NavigationKey = Readonly<Pick<KeyboardEvent, "key" | "shiftKey" | "preventDefault">>;
type InputValueEvent = Readonly<{ currentTarget: Readonly<Pick<HTMLInputElement, "value">> }>;
type InputKey = NavigationKey &
  Readonly<{
    nativeEvent: Pick<KeyboardEvent, "isComposing" | "keyCode">;
    preventBaseUIHandler: () => void;
  }>;

function AssigneeOptions({ search }: Readonly<{ search: SearchResults }>) {
  const { t } = useTranslation();
  return (
    <>
      <ComboboxEmpty>
        {search.loading && t("loading")}
        {search.noMatches && t("todoBoard.noMatches")}
      </ComboboxEmpty>
      <ComboboxList className="wrap-anywhere">
        {(person: AssigneeOption) => (
          <ComboboxItem key={person.id} value={person}>
            {person.name}
          </ComboboxItem>
        )}
      </ComboboxList>
      {search.error !== null && (
        <TodoError error={search.error} title={t("assigneeManager.loadFailed")} />
      )}
    </>
  );
}

type AssigneeInputProps = Readonly<
  Pick<ComponentProps<"input">, "id" | "aria-invalid" | "aria-describedby"> & {
    disabled: boolean;
    ref: RefCallback<HTMLInputElement>;
    onBlur: () => void;
    search: SearchResults;
    hasHighlight: () => boolean;
    onClear: (() => void) | null;
  }
>;

export function AssigneeInput({
  search,
  hasHighlight,
  onClear,
  ref,
  ...input
}: AssigneeInputProps) {
  const { t } = useTranslation();
  const inputRef = useRef<HTMLInputElement>(null);
  useImperativeHandle<HTMLInputElement | null, HTMLInputElement | null>(
    ref,
    () => inputRef.current,
    [],
  );
  const pageButton = useRef<HTMLButtonElement>(null);
  const clearButton = useRef<HTMLButtonElement>(null);
  const { action } = search;

  function firstButton() {
    return action?.disabled === false ? pageButton.current : clearButton.current;
  }

  function onButtonKeyDown(event: NavigationKey & Readonly<{ currentTarget: unknown }>) {
    if (event.key === "Tab" && event.shiftKey && event.currentTarget === firstButton()) {
      event.preventDefault();
      inputRef.current?.focus();
    }
  }

  function onKeyDown(event: InputKey) {
    const first = firstButton();
    if (event.key === "Tab" && !event.shiftKey && search.open && first?.disabled === false) {
      event.preventDefault();
      event.preventBaseUIHandler();
      first.focus();
      return;
    }
    if (event.key !== "Enter") return;
    // oxlint-disable-next-line typescript/no-deprecated -- WebKit may clear isComposing before the IME confirmation keyup.
    if (search.isComposing || event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) {
      event.preventBaseUIHandler();
    } else if (search.open && !hasHighlight()) {
      event.preventBaseUIHandler();
      event.preventDefault();
    }
  }

  return (
    <>
      <ComboboxInput
        {...input}
        ref={inputRef}
        aria-label={t("todoBoard.fields.assignee_id")}
        placeholder={t("todoBoard.unassigned")}
        onCompositionStart={() => {
          search.onFieldEvent({ type: "composition-start" });
        }}
        onCompositionEnd={({ currentTarget }: InputValueEvent) => {
          search.onFieldEvent({ type: "composition-end", text: currentTarget.value });
        }}
        onKeyDown={onKeyDown}
      />
      <ComboboxContent className="flex flex-col">
        <AssigneeOptions search={search} />
        {action && (
          <Button
            ref={pageButton}
            type="button"
            variant="ghost"
            size="sm"
            disabled={action.disabled}
            onKeyDown={onButtonKeyDown}
            onClick={() => {
              inputRef.current?.focus();
              action.run();
            }}
          >
            {t(action.disabled ? "loading" : action.kind === "retry" ? "retry" : "loadMore")}
          </Button>
        )}
        {search.open && onClear && (
          <Button
            ref={clearButton}
            type="button"
            variant="ghost"
            size="sm"
            className="self-start"
            disabled={input.disabled || search.isComposing}
            onKeyDown={onButtonKeyDown}
            onClick={() => {
              inputRef.current?.focus();
              onClear();
            }}
          >
            {t("todoBoard.clearAssignee")}
          </Button>
        )}
      </ComboboxContent>
    </>
  );
}
