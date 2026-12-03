/**
 * 0.5.5 J20 — a windowed list's keyboard and focus (`WindowedList`):
 * ↑/↓ by row, Page Up/Down by a view, Home and End to the ends (Home
 * reads the first page again when it was let go), the row reached drawn
 * first and then focused; the focused row stays mounted wherever the
 * list scrolls, and a focused row whose page is let go leaves the focus
 * on the list, never on the page.
 */
import { useLayoutEffect, useRef, useState, type FocusEvent, type KeyboardEvent, type RefObject } from "react";
import { indexAt } from "../lib/list-window";
import type { ListWindow } from "../lib/use-list-window";

/** The focusable thing in a row (its button, link or tabindex). */
const FOCUSABLE = "button, a, [tabindex]";

type Ends = { skipped: number; more: boolean; restart?: () => void; loadMore: () => void };

/** The row a key press moved to, or null (none, or handled). */
function stepOf(key: string, at: number, count: number, page: number, ends: Ends): number | "home" | null {
  switch (key) {
    case "ArrowDown":
      return at + 1;
    case "ArrowUp":
      return at - 1;
    case "PageDown":
      return Math.min(count - 1, at + page);
    case "PageUp":
      return Math.max(0, at - page);
    case "Home":
      return ends.skipped > 0 && ends.restart ? "home" : 0;
    case "End":
      if (ends.more) ends.loadMore();
      return count - 1;
    default:
      return null;
  }
}

/** The focused row's key, held by the list (its window keeps it mounted). */
export function useFocusKey() {
  return useState<string | null>(null);
}

export function useWindowedKeys(
  list: RefObject<HTMLUListElement | null>,
  keys: readonly string[],
  win: Pick<ListWindow, "offsets" | "from" | "to" | "view" | "reveal">,
  ends: Ends,
  [focusKey, setFocusKey]: ReturnType<typeof useFocusKey>,
) {
  const focusNext = useRef<string | null>(null);

  // The row asked for by key is focused once it's drawn.
  useLayoutEffect(() => {
    const ul = list.current;
    const wanted = focusNext.current;
    if (!ul || wanted === null) return;
    const row = [...ul.querySelectorAll<HTMLElement>("li[data-row-key]")].find((li) => li.dataset.rowKey === wanted);
    const target = row?.matches(FOCUSABLE) ? row : row?.querySelector<HTMLElement>(FOCUSABLE);
    if (target) {
      target.focus({ preventScroll: true });
      focusNext.current = null;
    }
  });
  // A focused row whose page was let go: the list keeps the focus.
  const gone = focusKey !== null && !keys.includes(focusKey);
  useLayoutEffect(() => {
    if (!gone) return;
    setFocusKey(null);
    list.current?.focus({ preventScroll: true });
  }, [gone, list, setFocusKey]);

  const rowOf = (target: EventTarget | null, attr: string): HTMLLIElement | null => (target instanceof Element ? target.closest<HTMLLIElement>(`li[${attr}]`) : null);
  const onFocus = (event: FocusEvent<HTMLUListElement>) => {
    const key = rowOf(event.target, "data-row-key")?.dataset.rowKey;
    if (key) setFocusKey(key);
  };
  const onBlur = (event: FocusEvent<HTMLUListElement>) => {
    const next = event.relatedTarget;
    if (!(next instanceof Node) || !list.current?.contains(next)) setFocusKey(null);
  };

  const { top, height } = win.view;
  const go = (index: number) => {
    const key = keys[index];
    if (key === undefined) return;
    focusNext.current = key;
    const inView = index >= win.from && index < win.to && (win.offsets[index] ?? 0) >= top && (win.offsets[index + 1] ?? 0) <= top + height;
    if (inView) setFocusKey(key);
    else win.reveal(key);
  };
  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    const li = rowOf(event.target, "data-index");
    if (!li) return;
    const at = Number(li.dataset.index);
    const page = Math.max(1, indexAt(win.offsets, (win.offsets[at] ?? 0) + height) - at);
    const next = stepOf(event.key, at, keys.length, page, ends);
    if (next === "home") {
      event.preventDefault();
      ends.restart?.();
      return;
    }
    if (next === null || next < 0 || next >= keys.length || next === at) return;
    event.preventDefault();
    go(next);
  };
  return { onFocus, onBlur, onKeyDown };
}
