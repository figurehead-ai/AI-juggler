/**
 * D-118 (AJ-E3702 R4, R5) — the feed's items as cards, by the keys the
 * read model gives each item (`features/feed/items.rs`):
 *
 * 1. **One thing, one card.** Items with the same `coalesce` key (one
 *    session's ending and its finished notice; a crash and its restart)
 *    are one card, at the newest one's place, showing its newest state.
 * 2. **Rollups.** Things with the same `rollup` key within its window are
 *    one card ("finished 4 sessions in web-app"): the key's count, up to 3
 *    sample names and the newest time; it opens to the full list. Another
 *    kind of item of the same App or pool (`scope`) starts the window
 *    again, so a crash is never hidden inside a rollup.
 * 3. **Nothing broken is folded.** The level is part of every rollup key,
 *    and a level-3 thing never joins one, whatever its key says.
 * 4. **One conversation, one thread** (0.5.5 J2): another app's
 *    conversation's turns are one thing while each follows the last
 *    within 2 h, and a rollup never holds one conversation twice.
 *
 * Folded over every page loaded so far, so a rollup that straddles a page
 * boundary is still one card. Pure: the tests hold it to these rules.
 *
 * 5. **A day's repeats come folded** (AJ-E3715): the server folds a day of
 *    one notice ("Over now: your Mac is under memory pressure") into its
 *    newest, with its count (`facts.times`) and first time, so a page of
 *    30 is 30 things. Its key is the fold's `coalesce`, so a fold read
 *    again with a newer notice is still one card, its newest.
 */
import type { FeedItemInfo } from "./ipc/feed";
import { rollupSentence, sentence, type Part } from "./feed-words";
import { same } from "./same";

/** AJ-E3715: the notices a folded item stands for (1 for any other). */
export function timesOf(item: FeedItemInfo): number {
  return item.facts.times ?? 1;
}

/** An item's sentence, with how often when it stands for a day's repeats
 * ("… (9 times)", the count the server folded). */
export function foldedSentence(item: FeedItemInfo): Part[] {
  const times = timesOf(item);
  return times > 1 ? rollupSentence(item.kind, times, item) : sentence(item);
}

/** One thing: its items, newest first (`head` is the newest). */
export interface FeedThing {
  key: string;
  head: FeedItemInfo;
  items: FeedItemInfo[];
}

/** One card: one thing, or a rollup of several. */
export interface FeedCard {
  key: string;
  /** The things, newest first (one, unless rolled up). */
  things: FeedThing[];
  /** The newest thing's newest item. */
  head: FeedItemInfo;
  /** The highest level inside. */
  level: number;
  /** A rollup (two things or more). */
  rolled: boolean;
}

/** 0.5.5 J2: the longest gap between two turns of one conversation that
 * are still one thread: the rollup's own window (`SAME_VERB_MS`, 2 h, in
 * `features/feed/items.rs`). */
const THREAD_GAP_MS = 2 * 3_600_000;

/** The conversation an item is a turn of (another app's session, `c:…`),
 * or `null`. */
function conversationOf(item: FeedItemInfo): string | null {
  return item.coalesce?.startsWith("c:") ? item.coalesce : null;
}

/** The things, in the feed's order (each where its newest item is). */
function thingsOf(items: readonly FeedItemInfo[]): FeedThing[] {
  const things: FeedThing[] = [];
  const at = new Map<string, FeedThing>();
  // A conversation's newest thread so far, and its oldest turn's time.
  const threads = new Map<string, { thing: FeedThing; oldest: number }>();
  for (const item of items) {
    // AJ-E3713 R2: a task's changes are one thread too, as a session's are.
    const own = item.coalesce ?? (item.target.task_id ? `task:${item.target.task_id}` : `id:${item.id}`);
    if (own.startsWith("c:")) {
      // 0.5.5 J2 (this amends AJ-E3705 Part B's one post a period): another
      // app's conversation stays one thread while each turn follows the
      // last within THREAD_GAP_MS, across midnight, 05:00, 12:00 or 17:00
      // alike; a longer gap starts a new post. Split at the period's edge,
      // one session's turns at 23:59 and 00:18 read as "2 sessions
      // overnight" of itself. The newest thread keeps the bare key, so its
      // card is the same one as new turns arrive.
      const open = threads.get(own);
      if (open && open.oldest - item.at_ms <= THREAD_GAP_MS) {
        if (!open.thing.items.some((one) => one.id === item.id)) open.thing.items.push(item);
        open.oldest = Math.min(open.oldest, item.at_ms);
        continue;
      }
      const made = { key: open ? `${own}@${item.id}` : own, head: item, items: [item] };
      threads.set(own, { thing: made, oldest: item.at_ms });
      things.push(made);
      continue;
    }
    const thing = at.get(own);
    if (thing) {
      if (!thing.items.some((one) => one.id === item.id)) thing.items.push(item);
      continue;
    }
    const made = { key: own, head: item, items: [item] };
    at.set(own, made);
    things.push(made);
  }
  return things;
}

/** A thing's state: its newest item, unless a restart follows a crash
 * (the crash is what the card says; the restart is its fact). */
export function stateOf(thing: FeedThing): FeedItemInfo {
  const crash = thing.items.find((item) => item.kind === "failed" || item.kind === "crashed");
  return crash && thing.head.kind === "restarted" ? crash : thing.head;
}

/** The restart that followed a thing's crash, when there was one. */
export function restartOf(thing: FeedThing): FeedItemInfo | null {
  return thing.items.find((item) => item.kind === "restarted") ?? null;
}

function levelOf(thing: FeedThing): number {
  return Math.max(...thing.items.map((item) => item.level));
}

/** AJ-E805 R3 (idle CPU): the cards as built again from a newer read,
 * each one equal to the card of its key shown before kept as it was (its
 * identity), so a post that shows what it showed draws nothing again
 * (`HomeFeedCard` is memoised on its card). With ten sessions at work the
 * feed is read again every few seconds and every post was drawn again with
 * it, about 400 posts a minute. `kept` is the last result's cards by key,
 * updated here. */
export function keepCards(kept: Map<string, FeedCard>, next: readonly FeedCard[]): FeedCard[] {
  const out = next.map((card) => {
    const was = kept.get(card.key);
    return was !== undefined && same(was, card) ? was : card;
  });
  kept.clear();
  for (const card of out) kept.set(card.key, card);
  return out;
}

/** The cards: things coalesced, then rolled up by key and window. A
 * digest never hides a post (0.5.2 G21, over AJ-E2314 L5): a finished
 * post keeps its diff stat and its review, the digest only says it again
 * in a line. */
export function cardsOf(items: readonly FeedItemInfo[]): FeedCard[] {
  const cards: FeedCard[] = [];
  // Rollup key → the card still open for it, and the scope it belongs to.
  const open = new Map<string, { card: FeedCard; scope: string | null }>();
  for (const thing of thingsOf(items)) {
    const state = stateOf(thing);
    const level = levelOf(thing);
    const key = level >= 3 ? null : state.rollup;
    // Another kind of item of the same App or pool (a crash among its
    // finishes) ends that App's open rollups of other kinds: their windows
    // start again after it.
    if (state.scope !== null) {
      for (const [rollup, entry] of open) if (entry.scope === state.scope && rollup !== key && entry.card.head.kind !== state.kind) open.delete(rollup);
    }
    const entry = key ? open.get(key) : undefined;
    // 0.5.5 J2: a rollup is of sessions, so never two threads of one
    // conversation (it would say one session as two).
    const conversation = conversationOf(thing.head);
    const twice = conversation !== null && entry !== undefined && entry.card.things.some((one) => conversationOf(one.head) === conversation);
    if (entry && !twice && entry.card.head.at_ms - state.at_ms <= state.rollup_window_ms) {
      entry.card.things.push(thing);
      entry.card.rolled = true;
      entry.card.level = Math.max(entry.card.level, level);
      continue;
    }
    const card: FeedCard = { key: thing.key, things: [thing], head: state, level, rolled: false };
    cards.push(card);
    if (key) open.set(key, { card, scope: state.scope });
  }
  return cards;
}

/** Two items of one thing this close, of one kind, are one event told
 * twice (a session's ending and its finished notice). */
const SAME_EVENT_MS = 5 * 60_000;

/** AJ-E3713 R2: a thing as a post and its thread: the post is its first
 * item, the follow-ups what came next, oldest first ("↳ 2 min later ·
 * finished"). One event told by two journals is one. */
export interface Thread {
  post: FeedItemInfo;
  follow: FeedItemInfo[];
}

/** A thing's thread. */
export function threadOf(thing: FeedThing): Thread {
  const items = [...thing.items].sort((a, b) => a.at_ms - b.at_ms || (a.id < b.id ? -1 : 1));
  const told: FeedItemInfo[] = [];
  for (const item of items) {
    const twice = told.some((one) => one.kind === item.kind && Math.abs(one.at_ms - item.at_ms) <= SAME_EVENT_MS);
    if (!twice) told.push(item);
  }
  const [post, ...follow] = told;
  return { post: post ?? thing.head, follow };
}

/** The away boundary is shown when the last look is this long ago. */
export const AWAY_MS = 2 * 3_600_000;

/** When the user last looked (`sinceMs`, `summary_seen_at_ms`) and when
 * they came back (`backMs`, the read of it as Home opened). */
export interface LastLook {
  sinceMs: number;
  backMs: number;
}

/** The away divider and digest (R5): where the divider sits in the
 * stream, and what happened while away. */
export interface Away {
  /** The divider goes before this stream card (stream.length: after them all). */
  index: number;
  sinceMs: number;
  /** Each thing's kind while away (the digest counts them). */
  kinds: string[];
  /** The three most important (broken first, then the newest); drawn
   * grouped by [`awayGroups`]. */
  top: FeedThing[];
  /** Every thing while away (Show all). */
  all: FeedThing[];
}

/**
 * The feed split at the last look (R5, proposal §3.6): what happened
 * while away (after the last look, up to the return) is rolled into the
 * digest under the divider and is not a stream card as well; above the
 * divider only what came since the return; under it, what is older than
 * the last look. A card goes whole by its newest thing, so no item is
 * ever both a card and a digest line. No away (`away: null`, every card
 * in the stream) when the last look is under 2 h before the return, was
 * never kept, nothing happened while away, or its boundary isn't loaded
 * yet (more pages follow; the auto pages reach it).
 *
 * AJ-E3870 (0.5.8, the maintainer: "this is not a bot report"): Bot's own
 * reports are never rolled in. A report is already the catch-up, so each
 * stays a card in the stream at its time, with its unseen mark; the
 * digest takes only the rest. On the Bot reports lens every card is a
 * report, so there is no divider and no digest there.
 */
export function splitAway(cards: readonly FeedCard[], look: LastLook | null, more: boolean): { stream: FeedCard[]; away: Away | null } {
  const none = { stream: [...cards], away: null };
  if (look === null || look.backMs - look.sinceMs < AWAY_MS) return none;
  if (more && !cards.some((card) => card.head.at_ms <= look.sinceMs)) return none;
  const since = cards.filter((card) => card.head.at_ms > look.backMs);
  const away = cards.filter((card) => card.head.at_ms <= look.backMs && card.head.at_ms > look.sinceMs);
  const reports = away.filter(isReport);
  const gone = away.filter((card) => !isReport(card));
  const older = cards.filter((card) => card.head.at_ms <= look.sinceMs);
  const all = gone.flatMap((card) => card.things);
  if (all.length === 0) return none;
  const top = [...all].sort((a, b) => levelOf(b) - levelOf(a) || stateOf(b).at_ms - stateOf(a).at_ms).slice(0, 3);
  return {
    stream: [...since, ...reports, ...older],
    away: { index: since.length, sinceMs: look.sinceMs, kinds: all.map((thing) => stateOf(thing).kind), top, all },
  };
}

/** A group of the away digest's rows under its words (`null`: the only
 * group, drawn with no heading). */
export interface AwayGroup {
  label: string | null;
  things: FeedThing[];
}

/** The away digest's group words: what needs the user (broke or waits on
 * them, D-117 L3 and L2), then the rest. */
export const AWAY_GROUPS = { needs: "Needs you", rest: "Also while you were away" } as const;

/**
 * AJ-E3870 (0.5.10 usability review: "4:13, 5:13, 3:13 AM" read as a
 * bug): the digest's rows grouped by how much they matter, so the order
 * is seen: what needs the user first ("Needs you": it broke or waits on
 * them, level 2 or more), then "Also while you were away". Within a
 * group, oldest first, so every run of times reads in order. One group
 * alone gets no heading. Which rows are shown (the three most important,
 * or all) is `splitAway`'s; this only orders and heads them.
 */
export function awayGroups(things: readonly FeedThing[]): AwayGroup[] {
  const oldestFirst = (a: FeedThing, b: FeedThing) => stateOf(a).at_ms - stateOf(b).at_ms || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0);
  const needs = things.filter((thing) => levelOf(thing) >= 2).sort(oldestFirst);
  const rest = things.filter((thing) => levelOf(thing) < 2).sort(oldestFirst);
  if (needs.length === 0) return rest.length ? [{ label: null, things: rest }] : [];
  if (rest.length === 0) return [{ label: null, things: needs }];
  return [
    { label: AWAY_GROUPS.needs, things: needs },
    { label: AWAY_GROUPS.rest, things: rest },
  ];
}

/** Bot's own report: never rolled into the away digest (AJ-E3870). */
function isReport(card: FeedCard): boolean {
  return card.head.kind === "bot_report";
}

/** Day separators: the index of each card that starts a new day. */
export function dayStarts(cards: readonly FeedCard[]): Set<number> {
  const starts = new Set<number>();
  let last = "";
  cards.forEach((card, index) => {
    const day = new Date(card.head.at_ms).toDateString();
    if (day !== last) starts.add(index);
    last = day;
  });
  return starts;
}
