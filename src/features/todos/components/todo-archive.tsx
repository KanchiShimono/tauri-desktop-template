import { useInfiniteQuery } from "@tanstack/react-query";
import { Archive } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

import { archivedTodosQuery } from "../api/queries";
import type { TodoActions } from "../model";
import { TodoCard } from "./todo-card";
import { TodoError, TodoLoading } from "./todo-feedback";

export function TodoArchive({ busy, onAction }: TodoActions) {
  const { t } = useTranslation();
  const list = useInfiniteQuery(archivedTodosQuery);
  if (list.isPending) return <TodoLoading />;
  return (
    <>
      {list.isError && (
        <TodoError
          error={list.error}
          title={t("todoBoard.loadFailed")}
          fetching={list.isFetching}
          onRetry={() => {
            void (list.isFetchNextPageError ? list.fetchNextPage() : list.refetch());
          }}
        />
      )}
      {list.data?.length === 0 && !list.isError && (
        <Empty>
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Archive aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t("todoBoard.emptyArchive")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      )}
      {list.data && list.data.length > 0 && (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,15rem),1fr))] items-start gap-3 p-1">
          {list.data.map((todo) => (
            <TodoCard key={todo.id} todo={todo} busy={busy} onAction={onAction} />
          ))}
        </div>
      )}
      {list.hasNextPage && !list.isFetchNextPageError && (
        <Button
          className="self-center"
          variant="outline"
          disabled={list.isFetching}
          onClick={() => {
            void list.fetchNextPage();
          }}
        >
          {t(list.isFetchingNextPage ? "loading" : "loadMore")}
        </Button>
      )}
    </>
  );
}
