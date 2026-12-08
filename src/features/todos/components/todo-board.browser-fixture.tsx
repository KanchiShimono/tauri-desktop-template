import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { ReactElement } from "react";
import { I18nextProvider } from "react-i18next";
import { assert, expect, onTestFailed, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent } from "vitest/browser";

import { commands } from "@/bindings.gen";
import { i18n } from "@/lib/i18n";

import "@/styles/globals.css";

import { activeTodosQuery } from "../api/queries";
import type { TodoItem } from "../model";
import { boardTodos } from "./todo-board.fixtures";
import { TodoPage } from "./todo-page";

export const card = (name: string) => page.getByRole("group", { name, exact: true });
export const column = (name: string) => page.getByRole("region", { name, exact: true });

export function columnTitles(name: string) {
  return column(name)
    .getByRole("group")
    .elements()
    .map(({ ariaLabel }: Readonly<Pick<Element, "ariaLabel">>) => ariaLabel);
}

export function columnCard(name: string) {
  const element = column(name).element().querySelector<HTMLElement>(":scope > [data-slot=card]");
  assert(element);
  return element;
}

export function highlightedColumns() {
  return ["Not started", "In progress", "Done"].filter(
    (name) => columnCard(name).dataset.variant === "highlighted",
  );
}

export async function renderBoard(
  todos: readonly TodoItem[] = boardTodos,
  view: Readonly<ReactElement> = <TodoPage />,
) {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity, retry: false } },
  });
  client.setQueryData(activeTodosQuery.queryKey, todos);
  const reposition = vi
    .spyOn(commands, "repositionTodo")
    .mockResolvedValue({ todo: boardTodos[0] });
  const list = vi
    .spyOn(commands, "listActiveTodos")
    .mockResolvedValue({ items: [...todos], next_cursor: null });
  await page.viewport(960, 640);
  await i18n.changeLanguage("en");
  const withProviders = (content: Readonly<ReactElement>) => (
    <QueryClientProvider client={client}>
      <I18nextProvider i18n={i18n}>{content}</I18nextProvider>
    </QueryClientProvider>
  );
  const rendered = await render(withProviders(view));
  await expect.element(column("Not started")).toBeVisible();
  const rerender = async (content: Readonly<ReactElement>) =>
    rendered.rerender(withProviders(content));
  return { reposition, list, client, rerender };
}

export function point(
  rect: Readonly<Pick<DOMRectReadOnly, "left" | "width" | "top">>,
  offsetY: number,
) {
  return { x: rect.left + rect.width / 2, y: rect.top + offsetY };
}

export async function grab(title: string, offsetY?: number) {
  const source = card(title);
  await expect.element(source).toHaveAttribute("aria-disabled", "false");
  // Release Playwright's mouse if an assertion interrupts the drag.
  onTestFailed(async () => userEvent.pointer({ coords: { x: 0, y: 0 }, keys: "[/MouseLeft]" }));
  const bounds = source.element().getBoundingClientRect();
  const start = point(bounds, offsetY ?? bounds.height / 2);
  await userEvent.pointer([
    { coords: start, keys: "[MouseLeft>]" },
    { coords: { x: start.x + 8, y: start.y } },
  ]);
  await expect.element(source).toHaveAttribute("aria-grabbed", "true");
}

export async function hoverAt(coords: Readonly<{ x: number; y: number }>) {
  await userEvent.pointer({ coords });
  // dnd-kit processes pointer collisions on animation frames.
  await new Promise<number>((resolve) => {
    requestAnimationFrame(() => {
      requestAnimationFrame(resolve);
    });
  });
}

export async function previewAAfterB() {
  const destination = point(card("B").element().getBoundingClientRect(), 10);
  await grab("A");
  await hoverAt(destination);
  await expect.poll(() => columnTitles("Not started")).toEqual(["B", "A", "C"]);
}

export async function dragRightWithKeyboard() {
  const source = card("A");
  await expect.element(source).toHaveAttribute("aria-disabled", "false");
  source.element().focus();
  await userEvent.keyboard("[Space]");
  await expect.poll(highlightedColumns).toEqual(["Not started"]);
  await userEvent.keyboard("{ArrowRight}");
  await expect.poll(highlightedColumns).toEqual(["In progress"]);
}
