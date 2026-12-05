import { useTranslation } from "react-i18next";

import { Alert, AlertAction, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { commandErrorKey, parseCommandError } from "@/lib/command-error";

export function todoErrorKey(cause: unknown) {
  const error = parseCommandError(cause);
  if (error?.code === "todo_placement_changed") return "todoBoard.validation.placementChanged";
  return error?.code === "todo_archived" ? "todoBoard.validation.archived" : commandErrorKey(error);
}

type ErrorProps = Readonly<{
  error: unknown;
  title?: string;
  onRetry?: () => void;
  fetching?: boolean;
}>;

export function TodoError({ error, title, onRetry, fetching }: ErrorProps) {
  const { t } = useTranslation();
  return (
    <Alert variant="destructive">
      {title !== undefined && <AlertTitle>{title}</AlertTitle>}
      <AlertDescription>{t(todoErrorKey(error))}</AlertDescription>
      {onRetry && (
        <AlertAction>
          <Button variant="outline" size="sm" disabled={fetching} onClick={onRetry}>
            {t("retry")}
          </Button>
        </AlertAction>
      )}
    </Alert>
  );
}

export function TodoLoading() {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-2">
      <output className="sr-only">{t("loading")}</output>
      <Skeleton className="h-20" />
      <Skeleton className="h-20" />
    </div>
  );
}
