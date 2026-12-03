/**
 * 0.3.5 (ADR-0024) — a followed conversation's state on the page, and
 * the pure steps that change it: a snapshot when a follow starts, each
 * change the backend sends, a page of earlier turns. Turns are kept by
 * their id (`generation:offset`); a change replaces only the turns it
 * names, so every other turn keeps its object (React keeps its row and
 * whatever the reader opened in it). Nothing is ever replaced by an
 * empty list once turns were shown: problems become a `banner`.
 *
 * 0.5.5 J20 (docs/design/growing-lists.md, S3): at most `TURNS_KEPT`
 * turns (10 pages) are kept, around where the reader is. Read far back,
 * the pages furthest from the reader are let go: above, only how many
 * (read again by the first kept turn's offset); below, each page's start
 * and size (`gap`, read again by the next page's start), while the
 * newest turns (`tail`) stay followed. A change never cuts what the
 * reader just loaded (0.5.4: Show earlier was undone by the next update,
 * which cut back to the newest 400).
 */
import type { ConversationDeltaInfo } from "../types/generated/ConversationDeltaInfo";
import type { ConversationSnapshotInfo } from "../types/generated/ConversationSnapshotInfo";
import type { EarlierPageInfo } from "../types/generated/EarlierPageInfo";
import type { TurnInfo } from "../types/generated/TurnInfo";

/** Before the first turn: why there's nothing (yet). */
export type FeedStatus = "loading" | "shown" | "off" | "none" | "compressed" | "unreadable" | "failed";

/** A page let go between the kept turns and the newest: where it starts
 * and how many turns it held. */
export type GapPage = { from: number; count: number };

export type FeedState = {
  status: FeedStatus;
  /** Why it failed (`failed` only). */
  why: string | null;
  generation: number;
  revision: number;
  /** `stretches` (the Claude app's way) or `folded` (ChatGPT's Codex). */
  layout: string;
  /** The turns kept, oldest first, by offset (the newest among them
   * unless `gap` has pages). */
  turns: TurnInfo[];
  /** Where the oldest shown turn starts: more before it; null at the start. */
  earlier: number | null;
  loadingEarlier: boolean;
  /** An earlier page passed a long stretch with no turn: still reading back. */
  lookingFurther: boolean;
  /** Said over the turns: `ended`, `gone`, `unreadable`, `retrying`, `earlier`. */
  banner: string | null;
  subscription: number | null;
  /** J20: turns let go above `turns` (how many; read again by `earlier`). */
  above: number;
  /** J20: pages let go between `turns` and `tail`, oldest first. */
  gap: GapPage[];
  /** J20: the newest turns, still followed, while `gap` has pages. */
  tail: TurnInfo[];
  /** J20: a page let go below is being read again. */
  loadingLater: boolean;
};

export const INITIAL: FeedState = {
  status: "loading",
  why: null,
  generation: 0,
  revision: 0,
  layout: "stretches",
  turns: [],
  earlier: null,
  loadingEarlier: false,
  lookingFurther: false,
  banner: null,
  subscription: null,
  above: 0,
  gap: [],
  tail: [],
  loadingLater: false,
};

/** Turns a follow starts with, and a page of earlier ones. */
export const FEED_PAGE = 30;
/** J20: the most pages kept around the reader. */
export const PAGES_KEPT = 10;
/** The most turns kept (older or newer ones go; scrolling brings them). */
export const TURNS_KEPT = PAGES_KEPT * FEED_PAGE;

/** Where the reader is: the offset of the turn in view, or `null` at the
 * newest (the bottom). */
export type Reader = number | null;

function byOffset(a: TurnInfo, b: TurnInfo): number {
  return a.offset - b.offset;
}

/** `turns` with `upserts` put in: replaced by id, new ones placed by
 * offset (normally at the end); untouched turns keep their objects. */
export function upsert(turns: TurnInfo[], upserts: TurnInfo[]): TurnInfo[] {
  if (upserts.length === 0) return turns;
  const index = new Map(turns.map((turn, at) => [turn.id, at]));
  const next = turns.slice();
  let sorted = true;
  for (const turn of upserts) {
    const at = index.get(turn.id);
    if (at !== undefined) next[at] = turn;
    else {
      const last = next[next.length - 1];
      if (last && turn.offset < last.offset) sorted = false;
      index.set(turn.id, next.length);
      next.push(turn);
    }
  }
  return sorted ? next : next.sort(byOffset);
}

/** The kept turns reach the newest (nothing let go below them). */
export function atNewest(state: FeedState): boolean {
  return state.gap.length === 0;
}

/** The newest turn read, kept or followed. */
export function newestTurn(state: FeedState): TurnInfo | undefined {
  return atNewest(state) ? state.turns[state.turns.length - 1] : state.tail[state.tail.length - 1];
}

/** Turns let go below the kept ones (how many). */
export function belowCount(state: FeedState): number {
  return state.gap.reduce((sum, page) => sum + page.count, 0);
}

/** Lets go of the kept turns furthest from the reader, a page at a
 * time, until at most `TURNS_KEPT` are kept. At the newest, the oldest
 * go; read far back, the newest kept go (the newest of all stay as
 * `tail`, still followed). */
export function trimmed(state: FeedState, reader: Reader): FeedState {
  if (state.turns.length <= TURNS_KEPT) return state;
  let { turns, above, earlier, gap, tail } = state;
  while (turns.length > TURNS_KEPT) {
    const found = reader === null ? -1 : turns.findIndex((turn) => turn.offset >= reader);
    const at = found < 0 ? turns.length : found;
    if (at > turns.length - at) {
      const cut = Math.min(FEED_PAGE, turns.length - TURNS_KEPT);
      above += cut;
      turns = turns.slice(cut);
      earlier = turns[0]?.offset ?? earlier;
      continue;
    }
    if (gap.length === 0) {
      // Letting go below the first time: the newest page stays followed
      // (`tail`), and the page before it is the first let go.
      tail = turns.slice(-FEED_PAGE);
      turns = turns.slice(0, -FEED_PAGE);
    }
    const page = turns.slice(-FEED_PAGE);
    turns = turns.slice(0, -FEED_PAGE);
    gap = [{ from: page[0]!.offset, count: page.length }, ...gap];
  }
  return { ...state, turns, above, earlier, gap, tail };
}

/** The newest turns while the kept ones don't reach them: changed in
 * place, at most two pages (the older one is let go into the gap). */
function withTail(state: FeedState, upserts: TurnInfo[]): FeedState {
  const lastKept = state.turns[state.turns.length - 1]?.offset ?? -1;
  const firstTail = state.tail[0]?.offset ?? Number.POSITIVE_INFINITY;
  const kept = upserts.filter((turn) => turn.offset <= lastKept);
  const newest = upserts.filter((turn) => turn.offset >= firstTail || (turn.offset > lastKept && state.tail.length === 0));
  let tail = upsert(state.tail, newest);
  let gap = state.gap;
  if (tail.length > 2 * FEED_PAGE) {
    const page = tail.slice(0, FEED_PAGE);
    tail = tail.slice(FEED_PAGE);
    gap = [...gap, { from: page[0]!.offset, count: page.length }];
  }
  return { ...state, turns: kept.length > 0 ? upsert(state.turns, kept) : state.turns, tail, gap };
}

/** Puts `upserts` where they belong: the kept turns, or the newest. */
function placed(state: FeedState, upserts: TurnInfo[], reader: Reader): FeedState {
  if (atNewest(state)) return trimmed({ ...state, turns: upsert(state.turns, upserts) }, reader);
  return withTail(state, upserts);
}

/** A follow started (or started again). Same file and the turns meet the
 * ones shown: merged (earlier pages stay); else the snapshot replaces. */
export function applySnapshot(state: FeedState, snapshot: ConversationSnapshotInfo, reader: Reader = null): FeedState {
  if (snapshot.state !== "shown") {
    // Turns shown stay shown; only the setting turned off takes them away.
    if (state.turns.length > 0 && snapshot.state !== "off") return { ...state, banner: snapshot.state, subscription: null };
    return { ...INITIAL, status: snapshot.state as FeedStatus };
  }
  const base = {
    status: "shown" as const,
    why: null,
    generation: snapshot.generation,
    revision: Number(snapshot.revision),
    layout: snapshot.layout,
    subscription: snapshot.subscription,
    banner: snapshot.status,
    loadingEarlier: false,
    lookingFurther: false,
    loadingLater: false,
  };
  const last = newestTurn(state);
  const first = snapshot.turns[0];
  const meets = state.status === "shown" && state.generation === snapshot.generation && last !== undefined && (first === undefined || first.offset <= last.offset);
  if (meets) return placed({ ...state, ...base }, snapshot.turns, reader);
  return { ...INITIAL, ...base, turns: snapshot.turns, earlier: snapshot.earlier };
}

/** What a change did: the state after it, and whether a change was
 * missed (follow again to catch up). */
export type Applied = { state: FeedState; resync: boolean };

/** One change from the backend. The feed's own bound letting old turns
 * go (`dropped_before`) takes nothing shown away: the page keeps its own
 * bound, around the reader (J20). */
export function applyDelta(state: FeedState, delta: ConversationDeltaInfo, reader: Reader = null): Applied {
  if (delta.subscription !== state.subscription) return { state, resync: false };
  const revision = Number(delta.revision);
  if (revision <= state.revision) return { state, resync: false };
  if (delta.status === "off") return { state: { ...INITIAL, status: "off" }, resync: false };
  if (delta.status === "closed") return { state: { ...state, subscription: null }, resync: true };
  if (delta.kind === "reset") {
    return {
      state: { ...INITIAL, status: "shown", generation: delta.generation, revision, layout: delta.layout, turns: delta.upserts, earlier: delta.earlier, banner: delta.status, subscription: state.subscription },
      resync: false,
    };
  }
  if (delta.generation !== state.generation || revision !== state.revision + 1) return { state, resync: true };
  return { state: placed({ ...state, revision, layout: delta.layout, banner: delta.status }, delta.upserts, reader), resync: false };
}

/** A page of earlier turns, put above the kept ones; the newest kept go
 * when the reader is up there. */
export function applyEarlier(state: FeedState, page: EarlierPageInfo, reader: Reader = null): FeedState {
  if (page.state !== "shown") return { ...state, loadingEarlier: false, lookingFurther: false, banner: page.state === "gone" ? state.banner : "earlier" };
  if (page.generation !== state.generation) return { ...state, loadingEarlier: false, lookingFurther: false };
  const known = new Set(state.turns.map((turn) => turn.id));
  const older = page.turns.filter((turn) => !known.has(turn.id));
  const next: FeedState = {
    ...state,
    turns: older.length > 0 ? [...older, ...state.turns].sort(byOffset) : state.turns,
    earlier: page.earlier,
    above: Math.max(0, state.above - older.length),
    loadingEarlier: false,
    lookingFurther: page.turns.length === 0 && page.earlier !== null,
  };
  return trimmed(next, reader ?? older[0]?.offset ?? null);
}

/** Where the page let go just below the kept turns ends: the next one's
 * start, or the newest's. */
export function laterBefore(state: FeedState): number | null {
  if (state.gap.length === 0) return null;
  return state.gap[1]?.from ?? state.tail[0]?.offset ?? null;
}

/** That page, read again (`conversations_earlier` before its end): put
 * below the kept turns; the last one joins them to the newest. */
export function applyLater(state: FeedState, page: EarlierPageInfo, reader: Reader): FeedState {
  const wanted = state.gap[0];
  if (!wanted || page.state !== "shown" || page.generation !== state.generation) return { ...state, loadingLater: false };
  const lastKept = state.turns[state.turns.length - 1]?.offset ?? -1;
  const end = laterBefore(state) ?? Number.POSITIVE_INFINITY;
  const fresh = page.turns.filter((turn) => turn.offset > lastKept && turn.offset < end);
  let next: FeedState = { ...state, turns: [...state.turns, ...fresh], gap: state.gap.slice(1), loadingLater: false };
  if (next.gap.length === 0) next = { ...next, turns: upsert(next.turns, next.tail), tail: [] };
  return trimmed(next, reader ?? fresh[fresh.length - 1]?.offset ?? null);
}

/** Back to the newest: the kept turns are the newest ones again (the
 * ones read far back are let go). */
export function toNewest(state: FeedState): FeedState {
  if (atNewest(state)) return state;
  const turns = state.tail;
  return { ...state, turns, tail: [], gap: [], above: state.above + state.turns.length + belowCount(state), earlier: turns[0]?.offset ?? state.earlier, loadingLater: false };
}

/** J20: `offset` lies in turns not kept (before them, or let go below):
 * reaching it reads pages (`reach`). */
export function outsideKept(state: FeedState, offset: number): boolean {
  const first = state.turns[0];
  if (first !== undefined && offset < first.offset && state.earlier !== null) return true;
  const gap = state.gap[0];
  return gap !== undefined && offset >= gap.from && offset < (state.tail[0]?.offset ?? Number.POSITIVE_INFINITY);
}
