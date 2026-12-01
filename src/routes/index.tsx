import { createFileRoute } from "@tanstack/react-router";

import { TodoPage } from "@/features/todos/components/todo-page";

export const Route = createFileRoute("/")({ component: TodoPage });
