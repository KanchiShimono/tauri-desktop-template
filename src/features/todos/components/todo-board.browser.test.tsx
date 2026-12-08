import { act } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { page, userEvent } from "vitest/browser";

import { activeTodosQuery } from "../api/queries";
import type { RepositionTodoHandler } from "../model";
import { TodoBoard } from "./todo-board";
import {
  card,
  column,
  columnCard,
  columnTitles,
  dragRightWithKeyboard,
  grab,
  highlightedColumns,
  hoverAt,
  point,
  previewAAfterB,
  renderBoard,
} from "./todo-board.browser-fixture";
import { boardTodos } from "./todo-board.fixtures";

const [a, x, b, y, c] = boardTodos;

afterEach(() => {
  vi.restoreAllMocks();
});

function delayed<T>(value: T) {
  let release!: () => void;
  const promise = new Promise<void>((resolve) => {
    release = resolve;
  }).then(() => value);
  return { promise, release };
}

it("keeps the destination column highlighted across card edges until drop", async () => {
  await renderBoard();
  const destination = columnCard("In progress");
  const bounds = card("X").element().getBoundingClientRect();
  const pointerY = bounds.top + 10;
  await grab("A");
  await expect.poll(highlightedColumns).toEqual(["Not started"]);
  await hoverAt(point(bounds, 10));
  await expect.poll(highlightedColumns).toEqual(["In progress"]);

  const onVariantChange = vi.fn<() => void>();
  const observer = new MutationObserver(onVariantChange);
  observer.observe(destination, { attributes: true, attributeFilter: ["data-variant"] });
  try {
    await hoverAt({ x: bounds.left - 2, y: pointerY });
    await hoverAt({ x: bounds.left + 2, y: pointerY });
    expect(onVariantChange).not.toHaveBeenCalled();
  } finally {
    observer.disconnect();
    await userEvent.pointer("[/MouseLeft]");
  }
  await expect.element(card("A")).toHaveAttribute("aria-grabbed", "false");
  expect(highlightedColumns()).toEqual([]);
});

it("highlights the keyboard destination and clears it on cancel", async () => {
  const { reposition } = await renderBoard();
  await dragRightWithKeyboard();
  await userEvent.keyboard("{Escape}");
  await expect.element(card("A")).toHaveAttribute("aria-grabbed", "false");
  expect(highlightedColumns()).toEqual([]);
  expect(reposition).not.toHaveBeenCalled();
  expect(columnTitles("Not started")).toEqual(["A", "B", "C"]);
});

it("keeps keyboard focus on the moved card after a cross-column drop", async () => {
  const { list, reposition } = await renderBoard();
  list.mockResolvedValueOnce({
    items: [{ ...a, status: x.status }, x, b, y, c],
    next_cursor: null,
  });
  await dragRightWithKeyboard();
  await expect.poll(() => columnTitles("In progress")).toEqual(["A", "X", "Y"]);
  await userEvent.keyboard("[Space]");
  const moved = column("In progress").getByRole("group", { name: "A" });
  await expect.element(moved).toHaveAttribute("aria-grabbed", "false");
  await expect.element(moved).toHaveFocus();
  expect(reposition).toHaveBeenCalledExactlyOnceWith({
    id: a.id,
    target_status: "in_progress",
    placement: { kind: "before", id: x.id },
  });
});

it("keeps the cross-column placement chosen by the dragged card's center through save and refresh", async () => {
  const { client, list, reposition } = await renderBoard();
  const moved = { ...a, status: x.status };
  const write = delayed({ todo: moved });
  const refresh = delayed({
    items: [x, b, moved, { ...y, title: "Updated Y" }, c],
    next_cursor: null,
  });
  reposition.mockReturnValueOnce(write.promise);
  list.mockReturnValueOnce(refresh.promise);
  const region = columnCard("Not started");
  const bounds = card("X").element().getBoundingClientRect();
  // The pointer stays above X's center while the center of A crosses below it.
  await grab("A", 8);
  await hoverAt(point(bounds, bounds.height / 2 - 4));
  await expect.poll(() => columnTitles("In progress")).toEqual(["X", "A", "Y"]);
  expect(reposition).not.toHaveBeenCalled();
  const sourceContainsA = vi.fn<(present: boolean) => void>();
  const observer = new MutationObserver(() => {
    sourceContainsA(columnTitles("Not started").includes("A"));
  });
  observer.observe(region, { childList: true, subtree: true });
  try {
    await userEvent.pointer("[/MouseLeft]");
    await expect.element(card("B")).toHaveAttribute("aria-disabled", "true");
    await expect.element(card("A")).not.toHaveAttribute("data-dnd-dragging");
    await userEvent.pointer({ target: card("B"), keys: "[MouseLeft>]" });
    await hoverAt(point(card("C").element().getBoundingClientRect(), 10));
    await expect.element(card("B")).toHaveAttribute("aria-grabbed", "false");
    await userEvent.pointer("[/MouseLeft]");
    expect(columnTitles("In progress")).toEqual(["X", "A", "Y"]);
    client.setQueryData(activeTodosQuery.queryKey, [a, x, b, { ...y, title: "Edited Y" }, c]);
    await expect.poll(() => columnTitles("In progress")).toEqual(["X", "A", "Edited Y"]);
    write.release();
    await expect.poll(() => list).toHaveBeenCalledOnce();
    expect(columnTitles("In progress")).toEqual(["X", "A", "Edited Y"]);
    refresh.release();
    await expect.element(card("B")).toHaveAttribute("aria-disabled", "false");
    expect(columnTitles("In progress")).toEqual(["X", "A", "Updated Y"]);
    expect(columnCard("Not started")).toBe(region);
    expect(sourceContainsA).not.toHaveBeenCalledWith(true);
    expect(reposition).toHaveBeenCalledExactlyOnceWith({
      id: a.id,
      target_status: "in_progress",
      placement: { kind: "before", id: y.id },
    });
  } finally {
    observer.disconnect();
  }
});

it("keeps the bottom of a long column in view after dropping a card from the top", async () => {
  const others = Array.from({ length: 25 }, (_, index) => ({
    ...a,
    id: `row-${index}`,
    title: `Row ${index}`,
    description: index % 2 === 0 ? "A longer description. ".repeat(8) : null,
  }));
  const { list, reposition } = await renderBoard([a, ...others]);
  list.mockResolvedValueOnce({ items: [...others, a], next_cursor: null });
  await grab("A");
  window.scrollTo(0, document.documentElement.scrollHeight);
  const bounds = column("Not started").element().getBoundingClientRect();
  await hoverAt(point(bounds, bounds.height - 5));
  await expect
    .element(column("Not started").getByRole("group").last())
    .toHaveAttribute("aria-label", "A");
  const releaseY = window.scrollY;
  await userEvent.pointer("[/MouseLeft]");
  await expect.poll(() => list).toHaveBeenCalledOnce();
  await expect.element(card("A")).toHaveAttribute("aria-grabbed", "false");
  await expect.element(card("A")).not.toHaveAttribute("data-dnd-dragging");
  const bottom = document.documentElement.scrollHeight - window.innerHeight;
  expect(releaseY).toBeGreaterThan(window.innerHeight);
  expect(window.scrollY).toBe(Math.min(releaseY, bottom));
  expect(reposition).toHaveBeenCalledExactlyOnceWith({
    id: a.id,
    target_status: "not_started",
    placement: { kind: "end_of_column" },
  });
});

it("restores the order and reports an immediately rejected write", async () => {
  const { list, reposition } = await renderBoard();
  reposition.mockRejectedValueOnce({
    kind: "unavailable",
    code: "temporarily_unavailable",
    message: "Busy.",
  });
  await previewAAfterB();
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(page.getByRole("alert")).toMatchTextContent("The database is busy.");
  await expect.element(card("B")).toHaveAttribute("aria-disabled", "false");
  expect(columnTitles("Not started")).toEqual(["A", "B", "C"]);
  expect(reposition).toHaveBeenCalledOnce();
  expect(list).not.toHaveBeenCalled();
});

it("retries only the list when the write succeeds and the refresh fails", async () => {
  const { list, reposition } = await renderBoard();
  list
    .mockRejectedValueOnce(new Error("Read failed"))
    .mockResolvedValueOnce({ items: [b, x, a, y, c], next_cursor: null });
  await previewAAfterB();
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(page.getByRole("alert")).toMatchTextContent("Couldn’t load todos");
  await expect.poll(() => columnTitles("Not started")).toEqual(["A", "B", "C"]);
  await page.getByRole("button", { name: "Retry" }).click();
  await expect.poll(() => columnTitles("Not started")).toEqual(["B", "A", "C"]);
  await expect.element(page.getByRole("alert")).not.toBeInTheDocument();
  expect(list).toHaveBeenCalledTimes(2);
  expect(reposition).toHaveBeenCalledOnce();
});

it("submits the last hover when the pointer is released before the preview renders", async () => {
  const { reposition } = await renderBoard();
  await previewAAfterB();
  const last = point(card("C").element().getBoundingClientRect(), 10);
  // Batch the pointer events so React cannot commit the final hover before release.
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  try {
    await act(async () => {
      await hoverAt(last);
      expect(columnTitles("Not started")).toEqual(["B", "A", "C"]);
      await userEvent.pointer("[/MouseLeft]");
    });
  } finally {
    vi.unstubAllGlobals();
  }
  await expect
    .poll(() => reposition)
    .toHaveBeenCalledExactlyOnceWith({
      id: a.id,
      target_status: "not_started",
      placement: { kind: "end_of_column" },
    });
});

it("discards a drop when the board becomes busy during the drag", async () => {
  const onReposition = vi.fn<RepositionTodoHandler>().mockResolvedValue();
  const onAction = vi.fn<() => void>();
  const board = (busy: boolean) => (
    <TodoBoard busy={busy} onAction={onAction} onReposition={onReposition} />
  );
  const { rerender } = await renderBoard(boardTodos, board(false));
  await previewAAfterB();
  await rerender(board(true));
  expect(columnTitles("Not started")).toEqual(["B", "A", "C"]);
  await userEvent.pointer("[/MouseLeft]");
  await expect.poll(() => columnTitles("Not started")).toEqual(["A", "B", "C"]);
  expect(onReposition).not.toHaveBeenCalled();
});

it("uses the drag-start anchor and shows the refreshed board after a conflict", async () => {
  const { reposition, list, client } = await renderBoard();
  const latest = [a, x, b, c];
  list.mockResolvedValueOnce({ items: [b, x, a, c], next_cursor: null });
  reposition.mockRejectedValueOnce({
    kind: "conflict",
    code: "todo_placement_changed",
    message: "The anchor changed.",
  });
  const destination = point(card("Y").element().getBoundingClientRect(), 10);
  await grab("C");
  client.setQueryData(activeTodosQuery.queryKey, latest);
  await hoverAt(destination);
  await expect.element(card("Y")).toBeVisible();
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(card("Y")).not.toBeInTheDocument();
  await expect.element(page.getByRole("alert")).toMatchTextContent("The drop target has changed.");
  expect(reposition).toHaveBeenCalledExactlyOnceWith({
    id: c.id,
    target_status: "in_progress",
    placement: { kind: "before", id: y.id },
  });
  expect(list).toHaveBeenCalledOnce();
  await expect.poll(() => columnTitles("Not started")).toEqual(["B", "A", "C"]);
});

it("drops into an empty column", async () => {
  const { reposition } = await renderBoard();
  const bounds = column("Done").element().getBoundingClientRect();
  await grab("A");
  await hoverAt(point(bounds, bounds.height - 5));
  await expect.poll(() => columnTitles("Done")).toEqual(["A"]);
  await userEvent.pointer("[/MouseLeft]");
  const request = { id: a.id, target_status: "done", placement: { kind: "end_of_column" } };
  await expect.poll(() => reposition).toHaveBeenCalledExactlyOnceWith(request);
});

it("keeps the preview outside the board and discards it on release", async () => {
  const { reposition } = await renderBoard();
  await previewAAfterB();
  const bounds = column("Not started").element().getBoundingClientRect();
  await hoverAt(point(bounds, bounds.height + 5));
  await expect.poll(highlightedColumns).toEqual([]);
  expect(columnTitles("Not started")).toEqual(["B", "A", "C"]);
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(card("A")).toHaveAttribute("aria-grabbed", "false");
  expect(reposition).not.toHaveBeenCalled();
  await expect.poll(() => columnTitles("Not started")).toEqual(["A", "B", "C"]);
});

it("skips a drop in the original position", async () => {
  const { reposition } = await renderBoard();
  await grab("B");
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(card("B")).toHaveAttribute("aria-grabbed", "false");
  expect(reposition).not.toHaveBeenCalled();
});
