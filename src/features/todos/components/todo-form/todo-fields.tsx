import { useFormContext } from "react-hook-form";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { FieldGroup } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";

import type { TodoItem } from "../../model";
import { AssigneeField } from "./assignee-field";
import { DateTimeField } from "./date-time-field";
import { TodoFormField } from "./todo-form-field";
import type { TodoFormValues } from "./values";

export function TodoFields({ todo }: Readonly<{ todo?: TodoItem }>) {
  const {
    register,
    formState: { errors },
  } = useFormContext<TodoFormValues>();
  return (
    <FieldGroup>
      <TodoFormField name="title">
        {(props) => <Input {...register("title")} {...props} required />}
      </TodoFormField>
      <TodoFormField name="description">
        {(props) => <Textarea {...register("description")} {...props} rows={3} />}
      </TodoFormField>
      <AssigneeField initial={todo?.assignee} />
      <DateTimeField name="due_at" />
      {todo && todo.status.kind !== "not_started" && <DateTimeField name="started_at" />}
      {todo?.status.kind === "done" && <DateTimeField name="completed_at" />}
      {errors.root && (
        <Alert variant="destructive">
          <AlertDescription>{errors.root.message}</AlertDescription>
        </Alert>
      )}
    </FieldGroup>
  );
}
