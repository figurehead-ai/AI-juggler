/**
 * AJ-E3872 R4 — the places a Bot answer names, as links: a Settings path
 * ("Settings › Accounts › Usage readings") opens that pane at that
 * section; a guide page or one of its sections (“Accounts and apps” ›
 * Add an app) opens that page of the guide. The words stay the model's
 * own: this only finds, in what it wrote, the names the app itself has,
 * and links each by its target's id (actions target by id): a pane's id
 * or a section's anchor through Settings' own links (`targetOf`), a guide
 * page's id and anchor through the guide route (`trust_open`).
 *
 * Only what resolves is linked, so there is never a dead link: a path is
 * linked as far as Settings has it ("Settings › Accounts" of "Settings ›
 * Accounts › Add an app", the rest plain), System Settings never; a guide
 * name only when it is a page's title or a section's heading, and only
 * in an answer that speaks of the guide (a quoted “Accounts and apps”
 * alone could name the screen). The lists are the app's own: Settings'
 * panes and its search index (`panes.ts`, `settings-index.ts`), and the
 * guide as bundled (`guidePages.ts`, written from the bundle Bot reads).
 */
import { GUIDE_PAGES, type GuidePage } from "../types/generated/guidePages";
import { GROUPS, PANES, type PaneId } from "../screens/settings/panes";
import { SETTINGS_INDEX } from "../screens/settings/settings-index";

/** Where a link goes, by id. */
export type PlaceTarget = { kind: "settings"; section: string } | { kind: "guide"; id: string };

/** A run of an answer's words, a link when it names a place. */
export interface PlacePiece {
  text: string;
  target?: PlaceTarget;
}

/** A place found: where its link starts and ends, and where it goes. */
interface Found {
  start: number;
  end: number;
  target: PlaceTarget;
}

/** The target as one key (`settings:accounts`, `guide:accounts#add-an-app`). */
export function placeKey(target: PlaceTarget): string {
  return target.kind === "settings" ? `settings:${target.section}` : `guide:${target.id}`;
}

const WORD = /[\p{L}\p{N}]/u;
const isWord = (c: string | undefined) => c !== undefined && WORD.test(c);

/** `text` at `at` starts with `words` (any case), ending at a word's end. */
function startsWith(text: string, at: number, words: string): boolean {
  if (text.slice(at, at + words.length).toLowerCase() !== words.toLowerCase()) return false;
  return !isWord(text[at + words.length]);
}

/** The longest of `names` that `text` has at `at`, and where it ends. */
function longest<T>(text: string, at: number, names: readonly (readonly [string, T])[]): { end: number; value: T } | null {
  let best: { end: number; value: T } | null = null;
  for (const [name, value] of names) {
    if (name && startsWith(text, at, name) && (!best || at + name.length > best.end)) best = { end: at + name.length, value };
  }
  return best;
}

/** A path's separator at `at` (" › ", or " > " as typed): where its next
 * name starts. */
function separator(text: string, at: number): number | null {
  const found = /^\s?[›>]\s?/.exec(text.slice(at, at + 3));
  return found ? at + found[0].length : null;
}

/** "Settings › Pane (› Section)" at `at`: as far as Settings has it. */
function settingsPath(text: string, at: number): Found | null {
  if (!startsWith(text, at, "Settings") || isWord(text[at - 1])) return null;
  // macOS's own System Settings is never ours.
  if (/(system|macos)\s*$/i.test(text.slice(Math.max(0, at - 8), at))) return null;
  const first = separator(text, at + "Settings".length);
  if (first === null) return null;
  const panes = PANES.filter((pane) => !pane.group).map((pane) => [pane.label, pane.id] as const);
  const groups = Object.values(GROUPS).map((group) => [group.label, group] as const);
  let pane: PaneId;
  let end: number;
  const group = longest(text, first, groups);
  const top = longest(text, first, panes);
  if (group && (!top || group.end >= top.end)) {
    pane = group.value.opens;
    end = group.end;
    const next = separator(text, end);
    const inside = next === null ? null : longest(text, next, PANES.filter((one) => one.group === group.value.id).map((one) => [one.label, one.id] as const));
    if (inside) {
      pane = inside.value;
      end = inside.end;
    }
  } else if (top) {
    pane = top.value;
    end = top.end;
  } else {
    return null;
  }
  const next = separator(text, end);
  const section = next === null ? null : longest(text, next, SETTINGS_INDEX.filter((entry) => entry.pane === pane).map((entry) => [entry.title, entry.anchor] as const));
  if (section) return { start: at, end: section.end, target: { kind: "settings", section: section.value } };
  return { start: at, end, target: { kind: "settings", section: pane } };
}

const OPEN_QUOTES = "“\"";
const CLOSE_QUOTES = "”\"";

/** A page's section named after its title (" › Add an app"). */
function sectionAfter(text: string, at: number, page: GuidePage): { end: number; id: string } {
  const next = separator(text, at);
  const section = next === null ? null : longest(text, next, page.sections.map((one) => [one.heading, one.anchor] as const));
  return section ? { end: section.end, id: `${page.id}#${section.value}` } : { end: at, id: page.id };
}

/** Headings found on one page only (a quoted heading alone names it). */
const UNIQUE_HEADINGS: readonly (readonly [string, string])[] = (() => {
  const seen = new Map<string, string | null>();
  for (const page of GUIDE_PAGES) {
    for (const section of page.sections) {
      const key = section.heading.toLowerCase();
      seen.set(key, seen.has(key) ? null : `${page.id}#${section.anchor}`);
    }
  }
  return [...seen].flatMap(([heading, id]) => (id ? [[heading, id] as const] : []));
})();

const TITLES = GUIDE_PAGES.map((page) => [page.title, page] as const);

/** A guide page or section at `at`: “Title” (› Section), the guide's
 * Title, or a quoted heading found on one page only. */
function guidePlace(text: string, at: number): Found | null {
  const c = text[at]!;
  if (OPEN_QUOTES.includes(c)) {
    const page = longest(text, at + 1, TITLES);
    if (page && CLOSE_QUOTES.includes(text[page.end] ?? "")) {
      const found = sectionAfter(text, page.end + 1, page.value);
      return { start: at, end: found.end, target: { kind: "guide", id: found.id } };
    }
    const heading = longest(text, at + 1, UNIQUE_HEADINGS);
    if (heading && CLOSE_QUOTES.includes(text[heading.end] ?? "")) return { start: at, end: heading.end + 1, target: { kind: "guide", id: heading.value } };
    return null;
  }
  const owner = /^guide['’]s /i.exec(text.slice(at, at + 8));
  if (owner && !isWord(text[at - 1])) {
    const from = at + owner[0].length;
    const page = longest(text, from, TITLES);
    if (page) {
      const found = sectionAfter(text, page.end, page.value);
      // The link is the page's name, not "guide's".
      return { start: from, end: found.end, target: { kind: "guide", id: found.id } };
    }
  }
  return null;
}

/**
 * `text` as runs of words and links to the places it names. `whole` is
 * the whole answer (`text` may be one of its sentences): a guide name is
 * linked only when the answer speaks of the guide.
 */
export function placePieces(text: string, whole: string = text): PlacePiece[] {
  const guide = /\bguide\b/i.test(whole);
  const out: PlacePiece[] = [];
  let plainFrom = 0;
  let at = 0;
  while (at < text.length) {
    const found = (guide ? guidePlace(text, at) : null) ?? settingsPath(text, at);
    if (!found) {
      at += 1;
      continue;
    }
    if (found.start > plainFrom) out.push({ text: text.slice(plainFrom, found.start) });
    out.push({ text: text.slice(found.start, found.end), target: found.target });
    plainFrom = found.end;
    at = found.end;
  }
  if (plainFrom < text.length) out.push({ text: text.slice(plainFrom) });
  return out;
}
