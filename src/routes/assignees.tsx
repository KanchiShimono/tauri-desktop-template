import { createFileRoute } from "@tanstack/react-router";

import { Empty } from "@/components/ui/empty";

export const Route = createFileRoute("/assignees")({ component: AssigneesPage });

function AssigneesPage() {
  return <Empty />;
}
