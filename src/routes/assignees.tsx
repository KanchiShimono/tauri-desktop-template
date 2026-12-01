import { createFileRoute } from "@tanstack/react-router";

import { AssigneesPage } from "@/features/assignees/components/assignees-page";

export const Route = createFileRoute("/assignees")({ component: AssigneesPage });
