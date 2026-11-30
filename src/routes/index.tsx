import { createFileRoute } from "@tanstack/react-router";

import { Empty } from "@/components/ui/empty";

export const Route = createFileRoute("/")({ component: TodoPage });

function TodoPage() {
  return <Empty />;
}
