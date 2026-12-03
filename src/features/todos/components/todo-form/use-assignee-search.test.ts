import { assert, expect, it } from "vitest";

import { reduceSearch, resetSearch } from "./use-assignee-search";

it("keeps typed text on open and returns to the first page on blank input or clear", () => {
  const closed = resetSearch(false);
  const typed = reduceSearch(closed, { type: "edit", text: "　Ada " });
  const open = reduceSearch(typed, { type: "open" });
  expect(open).toEqual({ open: true, draft: "　Ada ", search: { kind: "waiting", term: "Ada" } });

  const secondPage = { ...open, search: { kind: "ready", term: "Ada", pageCount: 2 } } as const;
  const firstPage = { kind: "ready", term: "", pageCount: 1 };
  expect(reduceSearch(secondPage, { type: "edit", text: "　" })).toEqual({
    open: true,
    draft: "　",
    search: firstPage,
  });
  expect(reduceSearch(secondPage, { type: "clear" })).toEqual({
    open: true,
    draft: null,
    search: firstPage,
  });
  expect(reduceSearch(closed, { type: "clear" })).toEqual(closed);
});

it("ignores a previous timer or page request even when its search term matches again", () => {
  const open = resetSearch(true);
  const first = reduceSearch(open, { type: "edit", text: "A" });
  const other = reduceSearch(first, { type: "edit", text: "B" });
  const again = reduceSearch(other, { type: "edit", text: "A" });
  assert(first.search.kind === "waiting");
  const lateTimer = reduceSearch(again, { type: "settle", pending: first.search });
  expect(lateTimer.search).toEqual({ kind: "waiting", term: "A" });

  const reopened = reduceSearch(reduceSearch(open, { type: "close" }), { type: "open" });
  assert(open.search.kind === "ready");
  const latePage = reduceSearch(reopened, { type: "show-pages", ready: open.search, count: 2 });
  expect(latePage.search).toEqual({ kind: "ready", term: "", pageCount: 1 });
});
