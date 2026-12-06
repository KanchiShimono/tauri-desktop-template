import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { I18nextProvider } from "react-i18next";
import { assert, expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent } from "vitest/browser";

import { i18n } from "@/lib/i18n";

import "@/styles/globals.css";

import { activeTodosQuery } from "../api/queries";
import type { RepositionTodoHandler, TodoActions, TodoItem } from "../model";
import { TodoBoard } from "./todo-board";

const at = "2026-12-01T00:00:00Z";
function todo(title: string, started = false): TodoItem {
  return {
    id: `todo-${title}`,
    title,
    status: started ? { kind: "in_progress", started_at: at } : { kind: "not_started" },
    lifecycle: { kind: "active" },
    description: null,
    assignee_id: null,
    assignee: null,
    due_at: null,
    created_at: at,
  };
}
const a = todo("A");
const b = todo("B");
const c = todo("C");
const x = todo("X", true);
const y = todo("Y", true);
const items = [a, x, b, y, c];
const card = (name: string) => page.getByRole("group", { name, exact: true });
const column = (name: string) => page.getByRole("region", { name, exact: true });

async function renderBoard() {
  const client = new QueryClient({ defaultOptions: { queries: { staleTime: Infinity } } });
  client.setQueryData(activeTodosQuery.queryKey, items);
  const onAction = vi.fn<TodoActions["onAction"]>();
  const onReposition = vi.fn<RepositionTodoHandler>();
  await page.viewport(960, 640);
  await i18n.changeLanguage("en");
  await render(
    <QueryClientProvider client={client}>
      <I18nextProvider i18n={i18n}>
        <TodoBoard busy={false} onAction={onAction} onReposition={onReposition} />
      </I18nextProvider>
    </QueryClientProvider>,
  );
  await expect.element(card("A")).toBeVisible();
  return { onReposition, client };
}

function point(rect: Readonly<Pick<DOMRectReadOnly, "left" | "width" | "top">>, offsetY: number) {
  return { x: rect.left + rect.width / 2, y: rect.top + offsetY };
}

async function grab(title: string) {
  const source = card(title);
  await expect.element(source).toHaveAttribute("aria-disabled", "false");
  await userEvent.pointer({ target: source, keys: "[MouseLeft>]" });
  const bounds = source.element().getBoundingClientRect();
  const center = point(bounds, bounds.height / 2);
  await userEvent.pointer({ coords: { x: center.x + 8, y: center.y } });
  await expect.element(source).toHaveAttribute("aria-grabbed", "true");
}

async function hoverAt(coords: Readonly<{ x: number; y: number }>) {
  await userEvent.pointer({ coords });
  // Let dnd-kit measure the collision and project the sortable index before releasing.
  await new Promise<number>((resolve) => {
    requestAnimationFrame(() => {
      requestAnimationFrame(resolve);
    });
  });
}

function columnTitles(name: string) {
  return column(name)
    .getByRole("group")
    .elements()
    .map(({ ariaLabel }: Readonly<Pick<Element, "ariaLabel">>) => ariaLabel);
}

function columnCard(name: string) {
  const element = column(name).element().querySelector<HTMLElement>(":scope > [data-slot=card]");
  assert(element);
  return element;
}

function highlightedColumns() {
  return ["Not started", "In progress", "Done"].filter(
    (name) => columnCard(name).dataset.variant === "highlighted",
  );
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
  await renderBoard();
  const source = card("A");
  source.element().focus();
  await userEvent.keyboard("[Space]");
  await expect.poll(highlightedColumns).toEqual(["Not started"]);
  await userEvent.keyboard("{ArrowRight}");
  await expect.poll(highlightedColumns).toEqual(["In progress"]);
  await userEvent.keyboard("{Escape}");
  await expect.element(source).toHaveAttribute("aria-grabbed", "false");
  expect(highlightedColumns()).toEqual([]);
});

it.each([
  ["up", c, a, { kind: "before", id: a.id }],
  ["down", a, b, { kind: "before", id: c.id }],
  ["onto the last card", a, c, { kind: "end_of_column" }],
] as const)("repositions a card %s within its column", async (_name, source, target, placement) => {
  const { onReposition } = await renderBoard();
  const destination = point(card(target.title).element().getBoundingClientRect(), 10);
  await grab(source.title);
  await hoverAt(destination);
  expect(onReposition).not.toHaveBeenCalled();
  await userEvent.pointer("[/MouseLeft]");
  await expect
    .poll(() => onReposition)
    .toHaveBeenCalledExactlyOnceWith({
      id: source.id,
      target_status: "not_started",
      placement,
    });
});

it("uses the drag-start anchor when dropping onto a card in another column", async () => {
  const { onReposition, client } = await renderBoard();
  const destination = point(card("Y").element().getBoundingClientRect(), 10);
  await grab("C");
  client.setQueryData(activeTodosQuery.queryKey, [a, x, b, c]);
  await hoverAt(destination);
  await expect.element(card("Y")).toBeVisible();
  await userEvent.pointer("[/MouseLeft]");
  await expect
    .poll(() => onReposition)
    .toHaveBeenCalledExactlyOnceWith({
      id: c.id,
      target_status: "in_progress",
      placement: { kind: "before", id: y.id },
    });
  await expect.element(card("Y")).not.toBeInTheDocument();
});

it.each([
  ["In progress", "in_progress"],
  ["Done", "done"],
] as const)("drops on the end of the %s column", async (name, status) => {
  const { onReposition } = await renderBoard();
  const bounds = column(name).element().getBoundingClientRect();
  await grab("A");
  await hoverAt(point(bounds, bounds.height - 5));
  await expect.poll(highlightedColumns).toEqual([name]);
  await userEvent.pointer("[/MouseLeft]");
  await expect
    .poll(() => onReposition)
    .toHaveBeenCalledExactlyOnceWith({
      id: a.id,
      target_status: status,
      placement: { kind: "end_of_column" },
    });
});

it.each(["cancel", "outside", "same position"])("skips a drop on %s", async (reason) => {
  const { onReposition } = await renderBoard();
  const target = point(card("A").element().getBoundingClientRect(), 10);
  const bounds = column("Not started").element().getBoundingClientRect();
  await grab("B");
  if (reason !== "same position") await hoverAt(target);
  if (reason === "outside") {
    await hoverAt({ x: target.x, y: bounds.bottom + 5 });
    await expect.poll(highlightedColumns).toEqual([]);
  }
  if (reason === "cancel") await userEvent.keyboard("{Escape}");
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(card("B")).toHaveAttribute("aria-grabbed", "false");
  expect(onReposition).not.toHaveBeenCalled();
  await expect.poll(() => columnTitles("Not started")).toEqual(["A", "B", "C"]);
});
