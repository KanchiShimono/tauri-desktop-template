import { expect, it } from "vitest";

import type { TodoItem } from "../../model";
import { todoFormDefaults, todoFormRequest, todoFormSchema } from "./values";

const started = "2026-11-30T00:01:02.123456789Z";
const completed = "2026-12-01T11:22:33.987654321Z";
const due = "2026-12-03T09:00:00.123456789Z";
const assignee = { id: "00000000-0000-0000-0000-000000000002", name: "Jo" };
const done: TodoItem = {
  id: "00000000-0000-0000-0000-000000000001",
  title: "Write notes",
  description: "First line\nSecond line",
  assignee_id: assignee.id,
  assignee,
  created_at: "2026-11-29T09:00:00Z",
  due_at: due,
  status: { kind: "done", started_at: started, completed_at: completed },
  lifecycle: { kind: "active" },
};

it("rejects a title made entirely of whitespace", () => {
  expect(todoFormSchema.safeParse({ ...todoFormDefaults(), title: "　 " }).success).toBe(false);
});

it("creates an unassigned todo from just a title", () => {
  const values = todoFormSchema.parse({ ...todoFormDefaults(), title: "Write notes" });
  expect(todoFormRequest(values)).toEqual({
    title: "Write notes",
    description: null,
    due_at: null,
    assignee_id: null,
  });
});

it("includes the description, selected assignee and deadline when creating a todo", () => {
  const request = {
    title: "Plan the release",
    description: "Prepare the notes",
    assignee_id: assignee.id,
    due_at: "2026-12-03T09:00:00.000Z",
  };
  const values = todoFormSchema.parse({ ...todoFormDefaults(), ...request });

  expect(todoFormRequest(values)).toEqual(request);
});

it("renames, reassigns and reschedules an unstarted todo without sending recorded times", () => {
  const unstarted = { ...done, status: { kind: "not_started" } } as const;
  const values = todoFormDefaults(unstarted);
  const changes = {
    title: "Review notes",
    assignee_id: "00000000-0000-0000-0000-000000000003",
    due_at: "2026-12-04T09:00:00.000Z",
  };

  expect(values).toMatchObject({ started_at: null, completed_at: null });
  expect(todoFormRequest({ ...values, ...changes }, unstarted)).toEqual({
    id: unstarted.id,
    ...changes,
  });
});

it("edits only the start time of a todo in progress", () => {
  const running = { ...done, status: { kind: "in_progress", started_at: started } } as const;
  const values = todoFormDefaults(running);
  const updatedStart = "2026-11-30T09:00:00.000Z";

  expect(values).toMatchObject({ started_at: started, completed_at: null });
  expect(todoFormRequest({ ...values, started_at: updatedStart }, running)).toEqual({
    id: running.id,
    started_at: updatedStart,
  });
});

it("edits a completed todo's description and start time while preserving untouched timestamps", () => {
  const values = todoFormDefaults(done);
  const changes = { description: "Revised", started_at: "2026-11-30T09:00:00.000Z" };

  expect(values).toMatchObject({ started_at: started, completed_at: completed, due_at: due });
  expect(todoFormRequest({ ...values, ...changes }, done)).toEqual({ id: done.id, ...changes });
});

it("clears optional fields explicitly and sends only the changed completion time", () => {
  const changed = "2026-12-01T04:05:00.000Z";
  const values = {
    ...todoFormDefaults(done),
    description: "",
    assignee_id: null,
    due_at: null,
    completed_at: changed,
  };
  expect(todoFormRequest(values, done)).toEqual({
    id: done.id,
    description: null,
    assignee_id: null,
    due_at: null,
    completed_at: changed,
  });
});
