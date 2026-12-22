/**
 * The app's destinations: the header's (D-25), the ones under More, and
 * every global screen's id. Moved out of App.tsx (its size budget).
 */
import { useEffect } from "react";

export const GLOBAL_NAV = [
  // 0.3 (the redesign, §1): every project, every pool and every task,
  // each with a door in the header.
  { id: "projects", label: "Projects" },
  { id: "pools", label: "Pools" },
  { id: "tasks", label: "Tasks" },
  // D-25 amendment (AJ-E1021): Triage and Overview folded into Home.
  // AJ-E1007: every ended Instance — search, archive, replay.
  { id: "history", label: "History" },
  { id: "accounts", label: "Accounts" },
  { id: "usage", label: "Usage" },
  { id: "fleet", label: "Fleet" },
  // AJ-E506: the Cleanup Centre is a GLOBAL surface (ADR-0007) —
  // never a rail peer of Projects/Instances/Sessions.
  { id: "cleanup", label: "Processes" },
  // AJ-E1203: Appearance + the optional Account & Cloud (⌘,).
  { id: "settings", label: "Settings" },
  // AJ-E1528: what Home's This Mac panel sums up, in full.
  { id: "thismac", label: "This Mac" },
  // AJ-E1518: what AI Juggler reads, changes and sends, each line tested.
  { id: "privacy", label: "Privacy" },
  // AJ-E3512 (D-78): the Floor's facts as an accessible list.
  { id: "floor", label: "The Floor list" },
  // D-136: the Bot page (Expand in Bot's panel, ⋯ › Open the Bot page).
  { id: "bot", label: "Bot" },
  // AJ-E3816: every watch, from its doors (Watch… on a session, a page's
  // chip, a watch alert, Bot, the notification centre).
  { id: "watches", label: "Watches" },
] as const;

export type GlobalId = (typeof GLOBAL_NAV)[number]["id"];

/** `id` as a screen's id, or `null` when no screen has it (an
 * `aij:open-screen` event can carry anything). */
export function globalId(id: unknown): GlobalId | null {
  return GLOBAL_NAV.find((entry) => entry.id === id)?.id ?? null;
}

/** The header's tab an item's page sits under (its lit tab, the page's
 * title): a project's page under Projects, a pool's under Pools, an
 * account's under Accounts. A session's page names its own place. */
// A paired Mac's session ("Fleet › Mac mini › Session") lights Fleet (the
// 0.3 re-render found no tab lit there).
export const PAGE_UNDER: Partial<Record<string, GlobalId>> = { project: "projects", pool: "pools", app: "accounts", subscription: "accounts", remote: "fleet" };

/** Opens a global screen and brings one of its sections into view
 * (`anchor`: the section's element id), focused for the keyboard. The
 * section may draw a moment after the screen: it is looked for briefly. */
export function openScreenAt(id: GlobalId, anchor: string): void {
  window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id } }));
  const deadline = Date.now() + 2_000;
  const look = () => {
    const target = document.getElementById(anchor);
    if (target) {
      target.scrollIntoView({ block: "start" });
      target.focus({ preventScroll: true });
    } else if (Date.now() < deadline) {
      window.requestAnimationFrame(look);
    }
  };
  window.requestAnimationFrame(look);
}

/** History, searching for `words` (the rail's "Search all history for
 * …", as ⌘K's "Search History for …"). */
export function searchHistory(words: string): void {
  window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "history", query: words } }));
}

/** The screens that are a Settings pane: their id opens it there. */
export const IN_SETTINGS: Partial<Record<GlobalId, string>> = { privacy: "privacy" };

/** One place for Privacy (the review of 0.1.4): its screen id opens
 * Settings' pane, however it's asked for (More, a link, an event). The
 * tool page folded into Settings › Accounts: the returned call opens it
 * there (a session's tool chip, Open tool). */
export function useSettingsLinks(global: GlobalId | null, setGlobal: (id: GlobalId) => void, setSection: (section: string) => void, beforeOpen: () => void): () => void {
  useEffect(() => {
    const pane = global ? IN_SETTINGS[global] : undefined;
    if (!pane) return;
    beforeOpen();
    setSection(pane);
    setGlobal("settings");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [global]);
  return () => {
    beforeOpen();
    setSection("tools");
    setGlobal("settings");
  };
}

/** D-25: the header's destinations (Fleet joins them once a Mac is
 * paired; Cleanup shows as a pill while something is left behind).
 * AJ-E2507: Settings, This Mac, Processes, your other computers and
 * Privacy are one click away in your menu, behind the avatar. 0.3 (the
 * maintainer's ruling, 2026-10-29): exactly Home · Projects · Pools ·
 * Tasks · Accounts · Usage · History, the lit one the page's title. */
export const PRIMARY_NAV: Array<{ id: GlobalId | "home"; label: string }> = [
  { id: "home", label: "Home" },
  { id: "projects", label: "Projects" },
  { id: "pools", label: "Pools" },
  { id: "tasks", label: "Tasks" },
  { id: "accounts", label: "Accounts" },
  // The review of 0.1.4: the page with the most to show, out of More.
  { id: "usage", label: "Usage" },
  { id: "history", label: "History" },
];

/**
 * A screen opened from a menu, a notice or the palette puts the keyboard
 * on that screen's page (§2.5): the app's `<main>` takes focus once the
 * screen has rendered and the menu that opened it has given focus back.
 */
export function focusPageSoon(): void {
  // Where the keyboard was as the screen was asked for (what opened it).
  const opener = document.activeElement;
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      // 0.5.11 (CI a11y 6/6 on PR #313): a screen that put the keyboard
      // on one of its own parts as it opened (a reminder opened from its
      // toast, G23) keeps it there. Drawn within these two frames (its
      // code and its list at hand), the reminder had the focus taken
      // back to the page.
      if (placedOnPage(document.activeElement, opener)) return;
      focusPage();
    }),
  );
}

/** Whether `active` is a part of the page the new screen focused: not
 * what opened it, not the page itself, and in it. */
function placedOnPage(active: Element | null, opener: Element | null): boolean {
  const main = document.querySelector("main");
  return active !== null && active !== opener && active !== main && active.isConnected && main?.contains(active) === true;
}

/** The page's own place for the keyboard: the app's `<main>`. */
export function focusPage(): void {
  document.querySelector<HTMLElement>("main")?.focus({ preventScroll: true });
}

/**
 * A page opened however (a row on Home, the palette, a notice): when what
 * had focus went with the old page, the keyboard lands on the new page,
 * never on the window's body where the next Tab starts at the rail again
 * (the 0.2 walk, F11). Focus that is still somewhere (a rail row, the
 * terminal taking it) stays where it is.
 */
export function focusPageIfLost(): void {
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      const active = document.activeElement;
      if (!active || active === document.body || !active.isConnected) focusPage();
    }),
  );
}
