import { expect, it } from "vitest";

import type { RepositionRequest, TodoItem } from "../model";
import {
  type BoardDropTarget,
  type TodoColumns,
  projectTodoColumns,
  repositionForHover,
} from "./todo-board-order";
import { boardTodos as snapshot } from "./todo-board.fixtures";

const [a, x, b, y, c] = snapshot;
const card = (item: TodoItem, belowCenter = false): BoardDropTarget => ({
  kind: "card",
  status: item.status.kind,
  id: item.id,
  belowCenter,
});

const columns = (
  notStarted: readonly TodoItem[],
  inProgress: readonly TodoItem[],
  done: readonly TodoItem[] = [],
): TodoColumns => ({
  not_started: notStarted,
  in_progress: inProgress,
  done,
});

it.each([
  ["down", a, card(b), { kind: "before", id: c.id }, columns([b, a, c], [x, y])],
  ["up", c, card(a), { kind: "before", id: a.id }, columns([c, a, b], [x, y])],
  [
    "above a card in another column",
    a,
    card(x),
    { kind: "before", id: x.id },
    columns([b, c], [a, x, y]),
  ],
  [
    "below a card in another column",
    a,
    card(x, true),
    { kind: "before", id: y.id },
    columns([b, c], [x, a, y]),
  ],
  [
    "onto column space",
    a,
    { kind: "column", status: "in_progress" },
    { kind: "end_of_column" },
    columns([b, c], [x, y, a]),
  ],
  [
    "into an empty column",
    a,
    { kind: "column", status: "done" },
    { kind: "end_of_column" },
    columns([b, c], [x, y], [a]),
  ],
] as const)(
  "projects a move %s and identifies the following card",
  (_label, source, target, placement, expected) => {
    const request = repositionForHover(snapshot, source.id, null, target);
    expect(request).toEqual({ id: source.id, target_status: target.status, placement });
    expect(projectTodoColumns(snapshot, request)).toEqual(expected);
  },
);

it("continues from the displayed column and clears the request on return to the original slot", () => {
  const intoProgress = repositionForHover(snapshot, b.id, null, card(x));
  expect(repositionForHover(snapshot, b.id, intoProgress, null)).toEqual(intoProgress);
  expect(
    repositionForHover(snapshot, b.id, intoProgress, {
      kind: "card",
      status: "in_progress",
      id: b.id,
      belowCenter: false,
    }),
  ).toEqual(intoProgress);
  const pastX = repositionForHover(snapshot, b.id, intoProgress, card(x));
  expect(projectTodoColumns(snapshot, pastX).in_progress).toEqual([x, b, y]);
  expect(repositionForHover(snapshot, b.id, pastX, card(c))).toBeNull();
});

const movedAnchor: TodoItem = { ...y, status: a.status };
it.each([
  ["the source was removed", [x, b, y, c], columns([b, c], [x, y])],
  ["the anchor was removed", [a, x, b, c], columns([a, b, c], [x])],
  ["the anchor changed columns", [a, x, b, movedAnchor, c], columns([a, b, movedAnchor, c], [x])],
] as const)("keeps the latest fetched order when %s", (_reason, latest, expected) => {
  const request: RepositionRequest = {
    id: a.id,
    target_status: "in_progress",
    placement: { kind: "before", id: y.id },
  };
  expect(projectTodoColumns(latest, request)).toEqual(expected);
});
