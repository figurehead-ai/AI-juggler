/**
 * 0.5.5 J20 (docs/design/growing-lists.md S2, step 4) — the Bot turns
 * kept: at most `BOT_KEPT` (10 pages) around where the reader is. Read
 * far back, the pages furthest from the reader are let go: above, only
 * how many (read again before the oldest kept turn, `bot_page`'s own
 * keyset); below, each page's first turn and size (`gap`, read again
 * before the next page's first turn, or as the newest page). Turns are
 * never changed or put in between by the backend (only a new ask at the
 * newest end, or Clear), so a page let go reads back the same.
 */

/** Turns a page holds (`bot_page`'s, as the UI asks). */
export const BOT_PAGE = 20;
/** The most turns kept around the reader. */
export const BOT_KEPT = 10 * BOT_PAGE;

/** A turn's place in the keyset `bot_page` reads by (its `cursor` reads
 * the turns before it). */
export type BotKey = { atMs: number; id: string; cursor: string };

/** A page let go below the kept turns: its first turn and its size. */
export type BotGapPage = { first: BotKey; count: number };

/** A turn as the keyset knows it (`BotTurnInfo` has more). */
type Keyed = { id: string; at_ms: number; cursor: string };

export type BotKept<T extends Keyed = Keyed> = { turns: T[]; above: number; gap: BotGapPage[] };

const keyOf = (turn: Keyed): BotKey => ({ atMs: turn.at_ms, id: turn.id, cursor: turn.cursor });

/** At most `BOT_KEPT` turns, the ones furthest from `reader` (a turn's
 * id; null: at the newest) let go a page at a time. */
export function trimmedBot<T extends Keyed>(kept: BotKept<T>, reader: string | null): BotKept<T> {
  let { turns, above, gap } = kept;
  while (turns.length > BOT_KEPT) {
    const found = reader === null ? -1 : turns.findIndex((turn) => turn.id === reader);
    const at = found < 0 ? (reader === null ? turns.length : 0) : found;
    if (at > turns.length - at) {
      above += BOT_PAGE;
      turns = turns.slice(BOT_PAGE);
      continue;
    }
    const page = turns.slice(-BOT_PAGE);
    turns = turns.slice(0, -BOT_PAGE);
    gap = [{ first: keyOf(page[0]!), count: page.length }, ...gap];
  }
  return { turns, above, gap };
}

/** Where the page let go just below the kept turns ends: before the next
 * one's first turn, or null (it is the newest page). */
export function laterBefore(gap: readonly BotGapPage[]): BotKey | null {
  return gap[1]?.first ?? null;
}

/** That page, read again (`bot_page` before its end, newest first), put
 * below the kept turns. */
export function withLater<T extends Keyed>(kept: BotKept<T>, newestFirst: readonly T[], reader: string | null): BotKept<T> {
  const wanted = kept.gap[0];
  if (!wanted) return kept;
  const known = new Set(kept.turns.map((turn) => turn.id));
  const page = [...newestFirst].reverse().filter((turn) => !known.has(turn.id) && (turn.at_ms > wanted.first.atMs || (turn.at_ms === wanted.first.atMs && turn.id >= wanted.first.id)));
  return trimmedBot({ turns: [...kept.turns, ...page], above: kept.above, gap: kept.gap.slice(1) }, reader ?? page.at(-1)?.id ?? null);
}

/** Older turns remain: the page read says so, or turns were let go above
 * (J20 stress: a trim above that left `more` false stranded them). */
export function moreAbove(said: boolean, kept: { above: number }): boolean {
  return said || kept.above > 0;
}

/** Turns let go below (how many). */
export function belowBot(gap: readonly BotGapPage[]): number {
  return gap.reduce((sum, page) => sum + page.count, 0);
}
