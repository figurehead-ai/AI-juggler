/**
 * AJ-E2114 — a page's side column, hidden or shown, remembered per page
 * type (one choice for every session page, another for Home, another for
 * pools). A page too narrow for the column beside its content (its own
 * width, never the window's) folds it to a slim edge; pressing the edge,
 * the header's toggle or ⌥⌘B then floats it over the content until
 * dismissed (never remembered: the room decides again next time).
 *
 * One state per page type, read by the header's toggle, the edge and the
 * shortcut alike, so all three say and do the same (aria-expanded).
 */
import { useSyncExternalStore } from "react";
import { listeners } from "./listeners";
import { keep, readKept } from "./local-store";

/** The page types with a side column (App, Account and Project pages have
 * none, so they have no toggle). "bot": the Bot page's column beside its
 * conversation; "bot-map": the chosen node beside the memory map;
 * "bot-memory": what the memories are about, beside the memory list. */
export type SidePage = "session" | "home" | "pool" | "bot" | "bot-map" | "bot-memory";

interface PageState {
  /** The user hid it on this page type (remembered). */
  hidden: boolean;
  /** The page shown now is too narrow for it beside the content. */
  narrow: boolean;
  /** Floated over the narrow page, until dismissed. */
  open: boolean;
  /** How many mounted pages of this type draw a side column now. */
  present: number;
}

export interface SideNow extends Readonly<PageState> {
  /** What every toggle says: the column is in view. */
  shown: boolean;
  /** It isn't beside the content: the slim edge stands for it. */
  collapsed: boolean;
}

const key = (page: SidePage) => `aij.side.${page}`;
const pages = new Map<SidePage, SideNow>();
/** When each page type's column last came on screen (⌥⌘B's target is the
 * newest: a page being replaced may count itself for a moment longer). */
const shownSince = new Map<SidePage, number>();
let mounts = 0;
const { subscribe, notify } = listeners();

function derive(state: PageState): SideNow {
  return { ...state, shown: state.narrow ? state.open : !state.hidden, collapsed: state.narrow || state.hidden };
}

function now(page: SidePage): SideNow {
  let at = pages.get(page);
  if (!at) {
    at = derive({ hidden: readKept(key(page)) === "hidden", narrow: false, open: false, present: 0 });
    pages.set(page, at);
  }
  return at;
}

function update(page: SidePage, next: Partial<PageState>): void {
  const at = now(page);
  const merged = { hidden: at.hidden, narrow: at.narrow, open: at.open, present: at.present, ...next };
  if (merged.hidden === at.hidden && merged.narrow === at.narrow && merged.open === at.open && merged.present === at.present) return;
  pages.set(page, derive(merged));
  notify();
}

export function useSide(page: SidePage): SideNow {
  return useSyncExternalStore(
    subscribe,
    () => now(page),
    () => now(page),
  );
}

/** A page drawing the column mounts (and unmounts): the toggles show only
 * while one does. Returns the cleanup. */
export function sidePresent(page: SidePage): () => void {
  mounts += 1;
  shownSince.set(page, mounts);
  update(page, { present: now(page).present + 1 });
  return () => update(page, { present: Math.max(0, now(page).present - 1), open: false });
}

/** The page reports whether it is too narrow for its column. A change of
 * room dismisses a floated column. */
export function setSideNarrow(page: SidePage, narrow: boolean): void {
  if (now(page).narrow !== narrow) update(page, { narrow, open: false });
}

/** The header's toggle, the edge and ⌥⌘B: on a narrow page it floats the
 * column or dismisses it; otherwise it hides or shows it for this page
 * type, remembered. */
export function toggleSide(page: SidePage): void {
  const at = now(page);
  if (at.narrow) {
    update(page, { open: !at.open });
    return;
  }
  update(page, { hidden: !at.hidden });
  keep(key(page), at.hidden ? "shown" : "hidden");
}

/** Something chosen that the column shows (a pool member): on a narrow
 * page it floats the column, so the choice is seen; a column the user
 * hid stays hidden. */
export function revealSide(page: SidePage): void {
  if (now(page).narrow) update(page, { open: true });
}

/** Esc, a press outside or its × dismisses the floated column. */
export function dismissSide(page: SidePage): void {
  if (now(page).open) update(page, { open: false });
}

/** ⌥⌘B's target: the page type whose column is drawn now (one page shows
 * at a time; `null` when none has a column). Never two at once: should two
 * count themselves for a moment (one page replacing another), the one that
 * came on screen last, the page in front, is the one. */
export function sideInView(): SidePage | null {
  let best: SidePage | null = null;
  let since = -1;
  for (const [page, at] of pages) {
    const when = shownSince.get(page) ?? 0;
    if (at.present > 0 && when > since) {
      best = page;
      since = when;
    }
  }
  return best;
}

/** Tests: forget every page's state (what's kept stays kept). */
export function forgetSide(): void {
  pages.clear();
  shownSince.clear();
  notify();
}
