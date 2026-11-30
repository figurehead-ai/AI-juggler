/**
 * AJ-E3603 R2 (D-117 point 3, DESIGN-SYSTEM SEC-4): every collapsible in
 * the rail works from the keyboard. Enter and Space press its chevron (a
 * button); ← folds an open one and → unfolds a folded one, as a tree's
 * node does (WAI-ARIA APG, Tree View).
 *
 * One handler on the list, not one per chevron: it covers every fold the
 * rail draws (Needs you, Open now, Inactive apps, Recent, App, profile
 * and project heads, a session's subagents, the folded rail's groups),
 * today's and tomorrow's, with no per-component branch. The key acts on
 * the focused fold itself, or, when the focus is on a line's own way in
 * (an App head's name, a row), on that line's one fold. A line with no
 * fold, or more than one, is left alone; so are menus (`aria-haspopup`),
 * fields and anything that keeps its own arrows (a menu, a radio group,
 * a slider). A key a row's own handler already used is never taken.
 */
import { useEffect, type RefObject } from "react";

/** A row (`data-rail-row`) or a line the board drew (`data-rail-line`), as `lib/roving`. */
const LINE = "[data-rail-row], [data-rail-line]";
/** A disclosure: a button that says whether it is open, and opens no popup. */
const FOLD = "button[aria-expanded]:not([aria-haspopup]):not([disabled])";
/** What keeps its own ← and →. */
const OWN_KEYS = "[role='menu'], [role='menubar'], [role='dialog'], [role='listbox'], [role='tooltip'], [role='radiogroup'], [role='tablist'], [role='slider'], [role='tree'], [role='grid']";

/** The fold a key on `target` acts on, or null. */
export function foldOf(target: HTMLElement, root: HTMLElement): HTMLElement | null {
  if (target.matches(FOLD)) return target;
  const line = target.closest<HTMLElement>(LINE);
  if (!line || line === root || !root.contains(line)) return null;
  // The line's own folds, not a nested row's (a session's subagents are rows of their own).
  const folds = Array.from(line.querySelectorAll<HTMLElement>(FOLD)).filter((fold) => fold.closest(LINE) === line);
  return folds.length === 1 ? folds[0]! : null;
}

export type FoldKeyEvent = Pick<KeyboardEvent, "key" | "altKey" | "metaKey" | "ctrlKey" | "shiftKey" | "target" | "defaultPrevented">;

/** ← folds and → unfolds; true when the key was used. */
export function foldKey(root: HTMLElement, event: FoldKeyEvent): boolean {
  if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return false;
  if (event.defaultPrevented || event.altKey || event.metaKey || event.ctrlKey || event.shiftKey) return false;
  const target = event.target instanceof HTMLElement ? event.target : null;
  if (!target || !root.contains(target)) return false;
  if (target.closest(OWN_KEYS) || target.matches("input, textarea, select, [contenteditable='true']")) return false;
  const fold = foldOf(target, root);
  if (!fold) return false;
  const open = fold.getAttribute("aria-expanded") === "true";
  // → on an open one, ← on a folded one: nothing to do.
  if (open !== (event.key === "ArrowLeft")) return false;
  fold.click();
  return true;
}

/** Listens on the rail's list (the open rail's list box, the folded rail's column). */
export function useRailFoldKeys(root: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const element = root.current;
    if (!element) return undefined;
    const onKey = (event: KeyboardEvent) => {
      if (foldKey(element, event)) event.preventDefault();
    };
    element.addEventListener("keydown", onKey);
    return () => element.removeEventListener("keydown", onKey);
  }, [root]);
}
