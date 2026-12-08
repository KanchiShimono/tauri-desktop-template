import { Archive, Columns3, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

import { DeleteTodoDialog } from "./delete-todo-dialog";
import { TodoArchive } from "./todo-archive";
import { TodoBoard } from "./todo-board";
import { TodoError } from "./todo-feedback";
import { TodoFormDialog } from "./todo-form/todo-form-dialog";
import { useTodoPage } from "./use-todo-page";

export function TodoPage() {
  const { t } = useTranslation();
  const { tab, setTab, dialog, setDialog, activeTab, change, close, onAction, onReposition } =
    useTodoPage();
  return (
    <div className="mx-auto w-full max-w-7xl p-4">
      <Tabs
        value={tab}
        onValueChange={(next) => {
          setTab(next === "archive" ? "archive" : "board");
        }}
      >
        <div className="flex flex-wrap justify-between gap-2">
          <TabsList aria-label={t("todo")}>
            <TabsTrigger value="board" ref={tab === "board" ? activeTab : undefined}>
              <Columns3 aria-hidden="true" />
              {t("todoBoard.board")}
            </TabsTrigger>
            <TabsTrigger value="archive" ref={tab === "archive" ? activeTab : undefined}>
              <Archive aria-hidden="true" />
              {t("todoBoard.archived")}
            </TabsTrigger>
          </TabsList>
          {tab === "board" && (
            <Button
              aria-haspopup="dialog"
              onClick={() => {
                setDialog({ kind: "create" });
              }}
            >
              <Plus data-icon="inline-start" aria-hidden="true" />
              {t("todoBoard.add")}
            </Button>
          )}
        </div>
        {change.isError && <TodoError error={change.error} />}
        <TabsContent value="board" className="flex flex-col gap-4">
          <TodoBoard busy={change.isPending} onAction={onAction} onReposition={onReposition} />
        </TabsContent>
        <TabsContent value="archive" className="flex flex-col gap-4">
          <TodoArchive busy={change.isPending} onAction={onAction} />
        </TabsContent>
      </Tabs>
      {dialog &&
        (dialog.kind === "delete" ? (
          <DeleteTodoDialog
            todo={dialog.todo}
            onClose={close}
            getFocusAfterDelete={() => activeTab.current}
          />
        ) : (
          <TodoFormDialog todo={dialog.kind === "edit" ? dialog.todo : undefined} onClose={close} />
        ))}
    </div>
  );
}
