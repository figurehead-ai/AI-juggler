/**
 * D-118 (AJ-E3702 R4, R5) — the feed's cards: one thing one card, rollups
 * by key within their window, another kind of the same App restarting the
 * window, nothing broken ever folded into a quiet rollup, rollups across
 * page boundaries, the away divider and digest, day separators. Plus the
 * reader's place (R6) and Home's layout by width (AJ-E3701 R4).
 */
import { describe, expect, it } from "vitest";
import { AWAY_MS, cardsOf, splitAway, dayStarts, restartOf, stateOf } from "./feed-rollup";
import { heldBack, newWords } from "./use-feed-stream";
import { homeLayout } from "./home-layout";
import { feedItem } from "../preview/feed";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 10, 14, 10, 0, 0).getTime();
const MIN = 60_000;
const HOUR = 3_600_000;

/** A finished session of App `folder` in `project`, `ago` ms ago. */
function finished(id: string, ago: number, { folder = "work", project = "web", level = 1 } = {}): FeedItemInfo {
  return feedItem({ id: `l:${id}`, at_ms: NOW - ago, kind: "finished", category: "finished", level, coalesce: `s:${id}`, rollup: `v:finished:${folder}:${project}:L${level}`, rollup_window_ms: 2 * HOUR, scope: `f:${folder}`, subject: `Session ${id}` });
}
function crashed(id: string, ago: number, folder = "work"): FeedItemInfo {
  // Even were its key a quiet one's, a broken thing never folds.
  return feedItem({ id: `l:${id}`, at_ms: NOW - ago, kind: "crashed", category: "needs", level: 3, coalesce: `s:${id}`, rollup: `v:finished:${folder}:web:L1`, rollup_window_ms: 2 * HOUR, scope: `f:${folder}`, subject: `Session ${id}` });
}

describe("D-118 R4 — one thing, one card; rollups by key", () => {
  it("folds a day of one This Mac alert into one card, and keeps another alert apart (0.5.9 NA1)", () => {
    const over = (alert: string, n: number): FeedItemInfo =>
      feedItem({ id: `n:${alert}-${n}`, at_ms: NOW - n * HOUR, kind: "this_mac", category: "other", level: 0, coalesce: `n:this-mac:${alert}:${n}`, rollup: `tm:${alert}:L0`, rollup_window_ms: 24 * HOUR, subject: "" });
    const items = [...Array.from({ length: 9 }, (_, n) => over("memory", n)), over("swap", 3)].sort((a, b) => b.at_ms - a.at_ms);
    const cards = cardsOf(items);
    expect(cards.map((card) => [card.head.rollup, card.things.length])).toEqual([
      ["tm:memory:L0", 9],
      ["tm:swap:L0", 1],
    ]);
  });

  it("coalesces a session's ending and its finished notice into one card, at the newest's place", () => {
    const notice = { ...finished("a", 1 * MIN), id: "n:7" };
    const cards = cardsOf([notice, finished("a", 2 * MIN), finished("b", 3 * HOUR)]);
    expect(cards).toHaveLength(2);
    expect(cards[0]!.things[0]!.items.map((one) => one.id)).toEqual(["n:7", "l:a"]);
    expect(cards[0]!.rolled).toBe(false);
  });

  it("rolls the same verb, App and project up within 2 h; past it, a new card", () => {
    const cards = cardsOf([finished("a", 10 * MIN), finished("b", 40 * MIN), finished("c", 90 * MIN), finished("d", 3 * HOUR)]);
    expect(cards.map((card) => card.things.length)).toEqual([3, 1]);
    expect(cards[0]!.rolled).toBe(true);
    expect(cards[0]!.head.id).toBe("l:a");
  });

  it("never rolls another App's or another project's finishes into it", () => {
    const cards = cardsOf([finished("a", 10 * MIN), finished("b", 20 * MIN, { folder: "home" }), finished("c", 30 * MIN, { project: "notes" }), finished("d", 40 * MIN)]);
    expect(cards.map((card) => card.things.map((thing) => thing.head.id))).toEqual([["l:a", "l:d"], ["l:b"], ["l:c"]]);
  });

  it("a crash of the same App starts the window again: nothing is hidden inside a rollup", () => {
    const cards = cardsOf([finished("a", 10 * MIN), crashed("x", 20 * MIN), finished("b", 30 * MIN)]);
    expect(cards.map((card) => card.head.kind)).toEqual(["finished", "crashed", "finished"]);
    expect(cards.every((card) => !card.rolled)).toBe(true);
  });

  it("never folds a broken (L3) thing, whatever its key; a level boundary is never crossed", () => {
    const cards = cardsOf([crashed("x", 10 * MIN), crashed("y", 11 * MIN, "home"), finished("a", 12 * MIN, { level: 0 }), finished("b", 13 * MIN, { level: 1 })]);
    for (const card of cards) {
      const levels = new Set(card.things.map((thing) => thing.head.level));
      expect(levels.size).toBe(1);
      if (card.level === 3) expect(card.rolled).toBe(false);
    }
    expect(cards).toHaveLength(4);
  });

  it("is one card across a page boundary: the cards are made over every page loaded", () => {
    const page1 = [finished("a", 10 * MIN), finished("b", 20 * MIN)];
    const page2 = [finished("c", 30 * MIN), finished("d", 5 * HOUR)];
    expect(cardsOf(page1)).toHaveLength(1);
    const both = cardsOf([...page1, ...page2]);
    expect(both.map((card) => card.things.length)).toEqual([3, 1]);
  });

  it("says a crash, not its restart, with the restart as its fact", () => {
    const restart = feedItem({ id: "n:9", at_ms: NOW - MIN, kind: "restarted", category: "needs", level: 3, coalesce: "s:x" });
    const [card] = cardsOf([restart, crashed("x", 2 * MIN)]);
    expect(stateOf(card!.things[0]!).kind).toBe("crashed");
    expect(restartOf(card!.things[0]!)?.id).toBe("n:9");
  });
});

// The keys and windows the read model gives (features/feed/items.rs:
// `m:<thread>:L<level>` for THREAD_MS, 30 min; `t:<pool>:<change>:L<level>`
// for TASKS_MS, 1 h; its Rust test holds the keys).
function note(id: string, ago: number, thread = "th-1", level = 1): FeedItemInfo {
  return feedItem({ id: `m:${id}`, at_ms: NOW - ago, kind: "message", category: "pools", level, rollup: `m:${thread}:L${level}`, rollup_window_ms: 30 * MIN, scope: "p:pool-rel", subject: `Note ${id}`, target: { pool_id: "pool-rel", thread_id: thread } });
}
function task(id: string, ago: number, { pool = "pool-rel", kind = "task_done", level = 0 } = {}): FeedItemInfo {
  return feedItem({ id: `t:${id}`, at_ms: NOW - ago, kind, category: "tasks", level, rollup: `t:${pool}:${kind}:L${level}`, rollup_window_ms: HOUR, scope: `p:${pool}`, subject: `Task ${id}`, target: { pool_id: pool, task_id: id } });
}

describe("D-118 R4's pool and task keys (as AJ-E3713 R2's threads keep them)", () => {
  it("rolls a pool thread's notes up within 30 min; past it, or another thread, a new card", () => {
    // Newest first, as the feed reads.
    const cards = cardsOf([note("a", 5 * MIN), note("e", 10 * MIN, "th-2"), note("b", 20 * MIN), note("c", 34 * MIN), note("d", 70 * MIN)]);
    expect(cards.map((card) => card.things.map((thing) => thing.head.id))).toEqual([["m:a", "m:b", "m:c"], ["m:e"], ["m:d"]]);
  });

  it("rolls a pool's tasks of one change up within an hour, never another pool's", () => {
    const cards = cardsOf([task("1", 5 * MIN), task("2", 30 * MIN), task("3", 40 * MIN, { pool: "pool-web" }), task("5", 64 * MIN), task("6", 2 * HOUR)]);
    expect(cards.map((card) => card.things.map((thing) => thing.head.id))).toEqual([["t:1", "t:2", "t:5"], ["t:3"], ["t:6"]]);
  });

  it("another change in the same pool stands apart and starts the window again", () => {
    const cards = cardsOf([task("1", 5 * MIN), task("4", 20 * MIN, { kind: "task_review", level: 1 }), task("2", 30 * MIN)]);
    expect(cards.map((card) => card.things.map((thing) => thing.head.id))).toEqual([["t:1"], ["t:4"], ["t:2"]]);
  });

  it("keeps one task's own changes one thing (its thread), whatever its rollup", () => {
    const [card] = cardsOf([task("7", 5 * MIN, { kind: "task_review", level: 1 }), { ...task("7", 20 * MIN), id: "t:7-done" }]);
    expect(card!.things).toHaveLength(1);
    expect(card!.things[0]!.items.map((one) => one.id)).toEqual(["t:7", "t:7-done"]);
  });

  it("never folds a broken note or task into its quiet neighbours", () => {
    const cards = cardsOf([note("a", 5 * MIN), note("x", 6 * MIN, "th-1", 3), note("b", 7 * MIN)]);
    expect(cards.find((card) => card.level === 3)?.rolled).toBe(false);
    expect(cards.filter((card) => card.things.some((thing) => thing.head.level === 3))).toHaveLength(1);
  });
});

describe("D-118 R5 — the away divider and digest", () => {
  const items = [finished("a", 10 * MIN), crashed("x", 3 * HOUR), finished("b", 5 * HOUR, { folder: "home" }), finished("old", 10 * HOUR)];

  const look = (sinceAgo: number, backAgo = 0) => ({ sinceMs: NOW - sinceAgo, backMs: NOW - backAgo });
  const keys = (cards: { key: string }[]) => cards.map((card) => card.key);

  it("shows nothing when the last look is under 2 h before the return, or never kept", () => {
    expect(splitAway(cardsOf(items), look(AWAY_MS - MIN), false).away).toBeNull();
    expect(splitAway(cardsOf(items), look(3 * HOUR, 2 * HOUR), false).away).toBeNull();
    const none = splitAway(cardsOf(items), null, false);
    expect(none.away).toBeNull();
    expect(none.stream).toHaveLength(4);
  });

  it("rolls what happened while away into the digest, never a card as well: counts by kind, the broken first", () => {
    const { stream, away } = splitAway(cardsOf(items), look(8 * HOUR), false);
    expect(away!.index).toBe(0);
    expect(away!.kinds).toEqual(["finished", "crashed", "finished"]);
    expect(away!.top.map((thing) => thing.head.id)).toEqual(["l:x", "l:a", "l:b"]);
    expect(keys(stream)).toEqual(["s:old"]);
  });

  it("keeps what came since the return above the divider, and what is older than the last look under it", () => {
    // Away from 8 h ago until 1 h ago: a (10 min) came after the return.
    const { stream, away } = splitAway(cardsOf(items), look(8 * HOUR, HOUR), false);
    expect(keys(stream)).toEqual(["s:a", "s:old"]);
    expect(away!.index).toBe(1);
    expect(away!.all.map((thing) => thing.head.id)).toEqual(["l:x", "l:b"]);
    const shown = new Set(stream.flatMap((card) => card.things.flatMap((thing) => thing.items.map((one) => one.id))));
    expect(away!.all.flatMap((thing) => thing.items.map((one) => one.id)).filter((id) => shown.has(id))).toEqual([]);
  });

  it("nothing while away: no divider, every card in the stream", () => {
    const { stream, away } = splitAway(cardsOf(items), look(30 * HOUR, 20 * HOUR), false);
    expect(away).toBeNull();
    expect(stream).toHaveLength(4);
  });

  it("waits for its boundary to load while more pages follow; at the end of the feed it closes the list", () => {
    const recent = items.slice(0, 3);
    const waiting = splitAway(cardsOf(recent), look(8 * HOUR), true);
    expect(waiting.away).toBeNull();
    expect(waiting.stream).toHaveLength(3);
    const closed = splitAway(cardsOf(recent), look(8 * HOUR), false);
    expect(closed.away!.index).toBe(0);
    expect(closed.stream).toEqual([]);
  });

  it("starts a day separator at each new day", () => {
    const cards = cardsOf([finished("a", MIN), finished("y", 26 * HOUR, { folder: "home" }), finished("z", 27 * HOUR, { project: "x" })]);
    expect([...dayStarts(cards)]).toEqual([0, 1]);
  });
});

describe("D-118 R6 — the reader's place", () => {
  const ids = (list: FeedItemInfo[]) => list.map((one) => one.id);
  const page = [finished("c", 3 * MIN), finished("b", 2 * HOUR + 1), finished("a", 5 * HOUR)];

  it("at the top, everything shows: nothing waits", () => {
    expect(heldBack(page, null)).toEqual({ shown: page, waiting: 0 });
  });

  it("scrolled down, new items wait behind the pill and what's shown never moves", () => {
    const newer = [finished("e", MIN), finished("d", 2 * MIN), ...page];
    const held = heldBack(newer, "l:c");
    expect(held.waiting).toBe(2);
    expect(ids(held.shown)).toEqual(ids(page));
    expect(newWords(held.waiting)).toBe("2 new updates");
    expect(newWords(1)).toBe("1 new update");
  });

  it("a top that left the list holds nothing back", () => {
    expect(heldBack(page, "l:gone").waiting).toBe(0);
  });
});

describe("AJ-E3701 R4 — Home's layout by its main area's width", () => {
  it("is two columns from 860 px (a 1024 px window, ≈ 924, and 1200 with the rail open, ≈ 896, keep Your apps beside the feed); under it, narrow: the right column folds to its edge (AJ-E2114)", () => {
    expect(homeLayout(1280)).toBe("columns");
    expect(homeLayout(924)).toBe("columns");
    expect(homeLayout(896)).toBe("columns");
    expect(homeLayout(860)).toBe("columns");
    expect(homeLayout(859)).toBe("narrow");
    expect(homeLayout(740)).toBe("narrow");
    expect(homeLayout(639)).toBe("narrow");
    // Not measured yet (a test's DOM): the columns.
    expect(homeLayout(0)).toBe("columns");
  });
});
