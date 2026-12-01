import { Pencil, Trash } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { AssigneeSummary } from "@/bindings.gen";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

export type AssigneeTableProps = Readonly<{
  assignees: readonly Readonly<AssigneeSummary>[];
  onAction: (action: "edit" | "delete", assignee: Readonly<AssigneeSummary>) => void;
}>;

export function AssigneeTable({ assignees, onAction }: AssigneeTableProps) {
  const { t } = useTranslation();
  return (
    <Table aria-label={t("assignees")}>
      <TableHeader>
        <TableRow>
          <TableHead scope="col">{t("assigneeManager.name")}</TableHead>
          <TableHead scope="col">
            <span className="sr-only">{t("actions")}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {assignees.map((assignee) => (
          <TableRow key={assignee.id}>
            <TableCell className="wrap-anywhere whitespace-normal">{assignee.name}</TableCell>
            <TableCell className="w-px">
              <div className="flex justify-end gap-1">
                <Tooltip>
                  <TooltipTrigger
                    render={<Button variant="ghost" size="icon-sm" />}
                    aria-label={t("assigneeManager.editPerson", { name: assignee.name })}
                    aria-haspopup="dialog"
                    onClick={() => {
                      onAction("edit", assignee);
                    }}
                  >
                    <Pencil aria-hidden="true" />
                  </TooltipTrigger>
                  <TooltipContent>{t("edit")}</TooltipContent>
                </Tooltip>
                <Tooltip>
                  <TooltipTrigger
                    render={<Button variant="ghost" size="icon-sm" />}
                    aria-label={t("assigneeManager.deletePerson", { name: assignee.name })}
                    aria-haspopup="dialog"
                    onClick={() => {
                      onAction("delete", assignee);
                    }}
                  >
                    <Trash aria-hidden="true" />
                  </TooltipTrigger>
                  <TooltipContent>{t("remove")}</TooltipContent>
                </Tooltip>
              </div>
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
