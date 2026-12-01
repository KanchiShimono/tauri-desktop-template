import { useInfiniteQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";

import { Alert, AlertAction, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Skeleton } from "@/components/ui/skeleton";
import { commandErrorKey, parseCommandError } from "@/lib/command-error";

import { activeAssigneesQuery } from "../api/queries";
import { AssigneeTable, type AssigneeTableProps } from "./assignee-table";

type AssigneeListProps = Pick<AssigneeTableProps, "onAction">;

export function AssigneeList({ onAction }: AssigneeListProps) {
  const { t } = useTranslation();
  const list = useInfiniteQuery(activeAssigneesQuery);

  if (list.isPending) {
    return (
      <div className="flex flex-col gap-2">
        <output className="sr-only">{t("loading")}</output>
        <Skeleton className="h-10" />
        <Skeleton className="h-10" />
      </div>
    );
  }

  return (
    <>
      {list.isError && (
        <Alert variant="destructive">
          <AlertTitle>{t("assigneeManager.loadFailed")}</AlertTitle>
          <AlertDescription>{t(commandErrorKey(parseCommandError(list.error)))}</AlertDescription>
          <AlertAction>
            <Button
              variant="outline"
              size="sm"
              disabled={list.isFetching}
              onClick={() => {
                void (list.isFetchNextPageError ? list.fetchNextPage() : list.refetch());
              }}
            >
              {t("retry")}
            </Button>
          </AlertAction>
        </Alert>
      )}
      {list.data && list.data.length > 0 && (
        <AssigneeTable assignees={list.data} onAction={onAction} />
      )}
      {list.data?.length === 0 && !list.isError && (
        <Empty>
          <EmptyHeader>
            <EmptyTitle>{t("assigneeManager.empty")}</EmptyTitle>
            <EmptyDescription>{t("assigneeManager.emptyDescription")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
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
