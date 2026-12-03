/**
 * D-136 — Bot's one state: one conversation, shown in the docked panel or
 * on the Bot page, never both. Switching between them keeps the draft,
 * the scope chip and the place in the conversation (point 4).
 *
 * Lazy (lazy-load-everywhere): nothing is read until Bot first opens;
 * then the newest page, and "Earlier" loads the page above, 20 at a time,
 * never all (instant-and-paged). 0.5.5 J20: at most 10 pages are kept,
 * around where the reader is (`bot-kept.ts`); the ones let go are read
 * again as the reader comes back to them. The width is a per-viewer convenience,
 * kept in local storage.
 */
import { useSyncExternalStore } from "react";
import { readKept, keep } from "./local-store";
import { listeners } from "./listeners";
import { botAsk, botClear, botNewTopic, botPage, botStop, previewScope, type BotTopicInfo, type BotTurnInfo } from "./ipc/bot";
import { errorText } from "./bridge";
import { scopeRef, type BotRef } from "./bot-refs";
import { forgetSteps } from "./bot-harness";
import type { BotScope } from "../types/generated/BotScope";
import { trimmedBot, type BotGapPage } from "./bot-kept";
import { loadLater, showNewestBot } from "./bot-reread";

export { loadLater };

export type { BotScope };

/** Where Bot is. */
type BotMode = "closed" | "panel" | "page";

/** The panel's width: 340 to 560, 400 by default (the mock). */
const WIDTH_MIN = 340;
const WIDTH_MAX = 560;
export const WIDTH_DEFAULT = 400;
const WIDTH_KEY = "aij.bot.width";

/** AJ-E3834: docked beside the page (it reflows) or floating over it.
 * `null` until the user picks one: then the room left decides. */
export type BotDocking = "docked" | "overlay";
const DOCK_KEY = "aij.bot.dock";

/** AJ-E3834 R4: docked by default only while the page beside Bot keeps at
 * least this much room: enough for the conversation with the side column
 * folded to its edge (AJ-E2114). 900 (the task's first figure) floated Bot
 * over a 1440 px window's page, covering its header's actions. */
export const DOCK_ROOM = 640;

function keptDocking(): BotDocking | null {
  const kept = readKept(DOCK_KEY);
  return kept === "docked" || kept === "overlay" ? kept : null;
}

interface BotFind {
  words: string;
  /** Matching turns, oldest first. */
  matches: string[];
  /** When each was asked (J20: which way to read to reach it). */
  stamps: number[];
  /** The current match (an index into `matches`). */
  at: number;
}

/** AJ-E3804 R3: the question being answered now, shown at once with
 * "Thinking…" under it; Stop and Esc end it by its own id. */
export interface BotPending {
  /** The ask's id (Stop names it). */
  ask: string;
  question: string;
  scope: BotScope | null;
  /** ADR-0040 §7: its chips. */
  refs: BotRef[];
  at_ms: number;
  /** Stop was pressed; the answer is ending. */
  stopping: boolean;
}

export interface BotState {
  mode: BotMode;
  width: number;
  /** The user's own pick (AJ-E3834), `null`: the room decides. */
  docking: BotDocking | null;
  draft: string;
  scope: BotScope | null;
  /** ADR-0040 §7: the box's chips, by kind and id (a door's scope too). */
  refs: BotRef[];
  /** Oldest first. */
  turns: BotTurnInfo[];
  topics: BotTopicInfo[];
  more: boolean;
  /** J20: turns let go above the kept ones (read again by Earlier). */
  above: number;
  /** J20: pages let go below the kept ones, oldest first. */
  gap: BotGapPage[];
  /** J20: a page let go below is being read again. */
  loadingLater: boolean;
  loaded: boolean;
  loading: boolean;
  asking: boolean;
  /** The question being answered (`asking`'s, for the thinking state). */
  pending: BotPending | null;
  error: string | null;
  find: BotFind | null;
  /** The turn at the top of the view, kept across panel and page. */
  anchor: string | null;
  /** Bumped to focus the question box (a door, ⌘J). */
  focusKey: number;
}

function keptWidth(): number {
  const n = Number(readKept(WIDTH_KEY));
  return Number.isFinite(n) && n >= WIDTH_MIN && n <= WIDTH_MAX ? n : WIDTH_DEFAULT;
}

const INITIAL: BotState = {
  mode: "closed",
  width: WIDTH_DEFAULT,
  docking: null,
  draft: "",
  scope: null,
  refs: [],
  turns: [],
  topics: [],
  more: false,
  above: 0,
  gap: [],
  loadingLater: false,
  loaded: false,
  loading: false,
  asking: false,
  pending: null,
  error: null,
  find: null,
  anchor: null,
  focusKey: 0,
};

let state: BotState = { ...INITIAL, width: keptWidth(), docking: keptDocking() };
const { subscribe, notify } = listeners();

function set(next: Partial<BotState>): void {
  state = { ...state, ...next };
  notify();
}

/** The state now (tests, non-React callers). */
export function botState(): BotState {
  return state;
}

/** Bot's state, for a view. */
export function useBot(): BotState {
  return useSyncExternalStore(subscribe, botState, botState);
}

/** Back to nothing open and nothing read (tests). */
export function resetBot(): void {
  state = { ...INITIAL, width: keptWidth(), docking: keptDocking() };
  notify();
}

export function mergeTopics(older: BotTopicInfo[], newer: BotTopicInfo[]): BotTopicInfo[] {
  const byId = new Map([...older, ...newer].map((t) => [t.id, t]));
  return [...byId.values()].sort((a, b) => a.started_ms - b.started_ms);
}

async function loadNewest(): Promise<void> {
  if (state.loaded || state.loading) return;
  set({ loading: true, error: null });
  try {
    const page = await botPage(null);
    // 0.5.2 G31: a New topic with nothing asked yet opens empty, as it
    // started; Earlier reads the turns before it.
    const newest = page.turns.items[0];
    const fresh = newest !== undefined && page.topics.some((t) => !t.first && t.started_ms > newest.at_ms);
    set({ turns: fresh ? [] : [...page.turns.items].reverse(), topics: mergeTopics([], page.topics), more: fresh || page.turns.next_cursor !== null, loaded: true, loading: false });
  } catch (cause) {
    set({ loading: false, error: errorText(cause) });
  }
}

/** The page above the oldest turn shown. */
export async function loadEarlier(): Promise<void> {
  const oldest = state.turns[0];
  if (!state.more || state.loading) return;
  set({ loading: true });
  try {
    // A New topic shows none at first: Earlier reads the newest kept.
    const page = await botPage(oldest ? oldest.cursor : null);
    const older = [...page.turns.items].reverse();
    // J20: the reader is up here: the newest kept go if there are too many.
    const kept = trimmedBot({ turns: [...older, ...state.turns], above: Math.max(0, state.above - older.length), gap: state.gap }, state.anchor ?? older[0]?.id ?? null);
    set({ ...kept, topics: mergeTopics(state.topics, page.topics), more: page.turns.next_cursor !== null, loading: false });
  } catch (cause) {
    set({ loading: false, error: errorText(cause) });
  }
}

/** Opens the panel (or keeps the page), the box focused; a door sets the
 * scope (the chip), by id. */
export function openBot(scope?: BotScope | null): void {
  const next: Partial<BotState> = { mode: state.mode === "page" ? "page" : "panel", focusKey: state.focusKey + 1 };
  if (scope !== undefined) next.scope = scope;
  else if (!state.loaded && state.scope === null) next.scope = previewScope();
  if (next.scope !== undefined) next.refs = next.scope ? [scopeRef(next.scope)] : [];
  set(next);
  void loadNewest();
}

/** ⌘J and the icon: open the panel, or close it. */
export function toggleBot(): void {
  if (state.mode === "panel") closeBot();
  else openBot();
}

/** Closes the panel; focus goes back to the icon. */
export function closeBot(): void {
  set({ mode: "closed", find: null });
  window.requestAnimationFrame(() => document.querySelector<HTMLElement>("[data-testid=header-bot]")?.focus());
}

/** The Bot page (Expand, ⋯ › Open the Bot page). */
export function expandBot(): void {
  set({ mode: "page" });
  void loadNewest();
  window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "bot" } }));
}

/** The Bot page is open, however it was reached (Expand, the nav, the
 * palette): the page shows the conversation, so the panel stays closed
 * (the 0.5.0 re-walk, S1: opening the page by mounting it reopened the
 * panel over it). */
export function pageOpened(): void {
  const next: Partial<BotState> = { mode: "page", focusKey: state.focusKey + 1 };
  if (!state.loaded && state.scope === null) next.scope = previewScope();
  set(next);
  void loadNewest();
}

/** "Back to the panel": the same place in the conversation. */
export function backToPanel(): void {
  set({ mode: "panel", focusKey: state.focusKey + 1 });
  window.dispatchEvent(new Event("aij:bot-back"));
}

/** The page was left some other way: the panel stays closed. */
export function leftPage(): void {
  if (state.mode === "page") set({ mode: "closed" });
}

export function setDraft(draft: string): void {
  set({ draft });
}

/** Starts the question with `draft` ("Remember: ") and puts the cursor
 * after it, so the words typed next land in the box (the 0.5 walk's N-04). */
export function startDraft(draft: string): void {
  set({ draft, focusKey: state.focusKey + 1 });
}

/** × on the chip: ask about everything. */
export function widenScope(): void {
  set({ scope: null, refs: [], focusKey: state.focusKey + 1 });
}

export function setWidth(width: number): void {
  const w = Math.round(Math.min(WIDTH_MAX, Math.max(WIDTH_MIN, width)));
  set({ width: w });
  keep(WIDTH_KEY, String(w));
}

/** AJ-E3834 R3: the pin. The pick is remembered and wins over the room. */
export function setDocking(docking: BotDocking): void {
  set({ docking });
  keep(DOCK_KEY, docking);
  pinHintSeen();
}

const PIN_HINT_KEY = "aij.bot.pinHint";

/** The coordinator's review of AJ-E3834: the first time Bot floats by
 * itself (the room chose, not the user), a hint at the pin says it can stay
 * beside the page. Once seen, never again. */
export function pinHintDue(): boolean {
  return readKept(PIN_HINT_KEY) !== "seen";
}

export function pinHintSeen(): void {
  keep(PIN_HINT_KEY, "seen");
}

/** AJ-E3834 R4: how Bot shows with `room` px for the page and Bot together. */
export function dockingFor(pick: BotDocking | null, room: number, width: number): BotDocking {
  if (pick) return pick;
  return room - width >= DOCK_ROOM ? "docked" : "overlay";
}

export function setAnchor(anchor: string | null): void {
  state = { ...state, anchor };
}

/** Asks the draft (or `question`), with the chip riding on it. */
/** The event that says Bot's memory list changed (kept here, where a
 * turn that remembers lands; lib/bot-memory re-exports it). */
export const MEMORY_CHANGED = "aij:bot-memory-changed";

/** AJ-E1548 #2: Ask again: the turn whose answer was marked wrong, its
 * question asked once more with its own chip, saying so. */
export interface AskAgain {
  turn: string;
  scope: BotScope | null;
}

let asks = 0;

/** A new ask's own id: unique in this window, so a Stop names only it. */
function askId(): string {
  asks += 1;
  return `ask-${Date.now().toString(36)}-${asks}-${Math.random().toString(36).slice(2, 8)}`;
}

export async function ask(question?: string, again?: AskAgain): Promise<BotTurnInfo | null> {
  const words = (question ?? state.draft).trim();
  if (!words || state.asking) return null;
  const scope = again ? again.scope : state.scope;
  const refs = again ? (again.scope ? [scopeRef(again.scope)] : []) : state.refs;
  const pending: BotPending = { ask: askId(), question: words, scope, refs, at_ms: Date.now(), stopping: false };
  // ADR-0040 §7: the chips go with the question (its bubble shows them).
  set({ asking: true, pending, error: null, draft: question === undefined ? "" : state.draft, refs: again ? state.refs : [] });
  try {
    const turn = await botAsk(again ? { question: words, scope: again.scope, refs, again: again.turn } : { question: words, scope, refs }, pending.ask);
    forgetSteps(pending.ask);
    // 0.5.2 G31: the chip goes with this ask (the turn keeps it); a
    // follow-up that refers back keeps it on the backend's side, any other
    // question asks about everything (a reminder was drafted about the
    // chip's post long after it was set).
    // J20: read far back, the newest come back first (the answer is newest).
    if (state.gap.length > 0) await showNewestBot().catch(() => undefined);
    const turns = state.turns.some((one) => one.id === turn.id) ? state.turns : [...state.turns, turn];
    set({ ...trimmedBot({ turns, above: state.above, gap: state.gap }, null), asking: false, pending: null, loaded: true, scope: null, anchor: null });
    // "What Bot remembers" reads again at once (the 0.5 walk's N-03: it
    // said 0 beside a note just kept until the tab was opened).
    if (turn.memory) window.dispatchEvent(new Event(MEMORY_CHANGED));
    return turn;
  } catch (cause) {
    forgetSteps(pending.ask);
    set({ asking: false, pending: null, error: errorText(cause), draft: question === undefined ? words : state.draft, refs: again ? state.refs : refs });
    return null;
  }
}

/** AJ-E3804 R3: Stop (the button, Esc): ends the running answer by its
 * id; the turn comes back Stopped, nothing it wrote kept. A second press
 * does nothing. */
export function stopAnswer(): void {
  const pending = state.pending;
  if (!pending || pending.stopping) return;
  set({ pending: { ...pending, stopping: true } });
  // Pressed before the ask reached the app: named again, briefly, until
  // it is running (or has ended).
  const tryStop = (left: number): void => {
    void botStop(pending.ask)
      .then((was) => {
        if (!was && left > 0 && state.pending?.ask === pending.ask) window.setTimeout(() => tryStop(left - 1), 100);
      })
      .catch(() => undefined);
  };
  tryStop(10);
}

/** AJ-E1548 #2: a turn's answer marked wrong (or its Undo), as kept. */
export function markWrong(id: string, flagged: boolean): void {
  set({ turns: state.turns.map((turn) => (turn.id === id ? { ...turn, flagged } : turn)) });
}

/** New topic: follow-ups start fresh; nothing is deleted. 0.5.2 G31: it
 * starts empty (the earlier turns, their cards and Set buttons with them,
 * leave the view; Earlier reads them back as kept) and asks about
 * everything (the chip goes). */
export async function newTopic(): Promise<void> {
  try {
    const topic = await botNewTopic();
    set({ topics: mergeTopics(state.topics, [topic]), turns: [], gap: [], above: 0, more: state.more || state.turns.length > 0 || state.gap.length > 0, anchor: null, find: null, scope: null, refs: [], focusKey: state.focusKey + 1 });
  } catch (cause) {
    set({ error: errorText(cause) });
  }
}

/** Clears the conversation from this Mac. */
export async function clearConversation(): Promise<void> {
  await botClear();
  set({ turns: [], topics: [], more: false, above: 0, gap: [], find: null, anchor: null });
}

/** Bot's state changed from the find (`bot-find.ts`). */
export function patchBot(next: Partial<BotState>): void {
  set(next);
}

export { closeFind, findWords, openFind, stepMatch } from "./bot-find";
export { attachRef, removeRef } from "./bot-chips";
