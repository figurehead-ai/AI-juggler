/**
 * 0.3.5 (ADR-0024) vitest — the pure steps of a followed conversation:
 * a change replaces only the turns it names (the others keep their
 * objects), new turns go by offset, a stale change is dropped, a missed
 * one asks to follow again, a reset swaps all, earlier pages merge by
 * id, a bound lets old turns go, and nothing shown is ever replaced by
 * an empty list.
 */
import { describe, expect, it } from "vitest";
import type { ConversationDeltaInfo } from "../types/generated/ConversationDeltaInfo";
import type { ConversationSnapshotInfo } from "../types/generated/ConversationSnapshotInfo";
import type { TurnInfo } from "../types/generated/TurnInfo";
import { applyDelta, applyEarlier, applyLater, applySnapshot, atNewest, belowCount, FEED_PAGE, INITIAL, laterBefore, newestTurn, toNewest, TURNS_KEPT, upsert } from "./conversation-feed-state";

const turn = (offset: number, words = `turn ${offset}`, revision = 1, generation = 3): TurnInfo => ({
  id: `${generation}:${offset}`,
  revision,
  offset,
  open: false,
  speaker: offset % 2 ? "assistant" : "you",
  blocks: [{ kind: "text", text: words, steps: [], hidden: 0, calls: [], thoughts: [], title: null, title_running: null, after_thinking: false, message_id: null, at_ms: null, final_answer: false }],
  blocks_hidden: 0,
  at_ms: null,
  model: null,
  redacted: 0,
});

const snapshot = (turns: TurnInfo[], extra: Partial<ConversationSnapshotInfo> = {}): ConversationSnapshotInfo => ({
  state: "shown",
  subscription: 1,
  generation: 3,
  revision: 5,
  layout: "stretches",
  turns,
  earlier: turns[0]?.offset ?? null,
  status: null,
  skipped: 0,
  ...extra,
});

const delta = (extra: Partial<ConversationDeltaInfo>): ConversationDeltaInfo => ({
  subscription: 1,
  generation: 3,
  revision: 6,
  kind: "append",
  upserts: [],
  dropped_before: null,
  earlier: null,
  layout: "stretches",
  status: null,
  skipped: 0,
  ...extra,
});

const shown = applySnapshot(INITIAL, snapshot([turn(10), turn(20), turn(30)]));

describe("0.3.5 a followed conversation's state", () => {
  it("a change replaces only the turns it names; the others keep their objects", () => {
    const grown = turn(30, "turn 30, grown", 2);
    const { state, resync } = applyDelta(shown, delta({ upserts: [grown, turn(40)] }));
    expect(resync).toBe(false);
    expect(state.revision).toBe(6);
    expect(state.turns.map((one) => one.offset)).toEqual([10, 20, 30, 40]);
    expect(state.turns[0]).toBe(shown.turns[0]);
    expect(state.turns[1]).toBe(shown.turns[1]);
    expect(state.turns[2]).toBe(grown);
  });

  it("a turn new by offset goes in its place", () => {
    expect(upsert([turn(10), turn(30)], [turn(20)]).map((one) => one.offset)).toEqual([10, 20, 30]);
  });

  it("a stale change is dropped; a missed one, or another file's, asks to follow again", () => {
    expect(applyDelta(shown, delta({ revision: 5, upserts: [turn(99)] }))).toEqual({ state: shown, resync: false });
    expect(applyDelta(shown, delta({ revision: 8 })).resync).toBe(true);
    expect(applyDelta(shown, delta({ generation: 4 })).resync).toBe(true);
    expect(applyDelta(shown, delta({ subscription: 2, upserts: [turn(99)] })).state).toBe(shown);
  });

  it("a reset swaps everything at once", () => {
    const { state } = applyDelta(shown, delta({ kind: "reset", generation: 9, upserts: [turn(5, "new file", 1, 9)], earlier: null }));
    expect(state.generation).toBe(9);
    expect(state.turns.map((one) => one.id)).toEqual(["9:5"]);
    expect(state.earlier).toBeNull();
  });

  it("turns let go by the feed's own bound stay shown: the page keeps its own bound (J20)", () => {
    const { state } = applyDelta(shown, delta({ dropped_before: 20 }));
    expect(state.turns.map((one) => one.offset)).toEqual([10, 20, 30]);
    expect(state.earlier).toBe(10);
  });

  it("a status is a line over the turns, which stay", () => {
    const { state } = applyDelta(shown, delta({ kind: "state", status: "gone" }));
    expect(state.banner).toBe("gone");
    expect(state.turns).toBe(shown.turns);
    const failed = applySnapshot(shown, { ...snapshot([]), state: "unreadable", subscription: null });
    expect(failed.turns).toBe(shown.turns);
    expect(failed.banner).toBe("unreadable");
  });

  it("only the setting turned off takes the turns away", () => {
    expect(applyDelta(shown, delta({ kind: "state", status: "off" })).state.status).toBe("off");
    expect(applySnapshot(shown, { ...snapshot([]), state: "off", subscription: null }).turns).toEqual([]);
  });

  it("a follow started again merges with what is shown when they meet, else replaces", () => {
    const withOlder = applyEarlier(shown, { state: "shown", generation: 3, turns: [turn(1), turn(2)], earlier: null });
    const again = applySnapshot(withOlder, snapshot([turn(30, "turn 30", 2), turn(40)], { subscription: 2, revision: 9 }));
    expect(again.turns.map((one) => one.offset)).toEqual([1, 2, 10, 20, 30, 40]);
    expect(again.earlier).toBeNull();
    expect(again.subscription).toBe(2);
    const apart = applySnapshot(withOlder, snapshot([turn(500), turn(600)], { subscription: 2 }));
    expect(apart.turns.map((one) => one.offset)).toEqual([500, 600]);
  });

  it("an earlier page merges by id; one of another file is dropped; an empty one with a cursor reads on", () => {
    const page = applyEarlier(shown, { state: "shown", generation: 3, turns: [turn(5), turn(10)], earlier: 2 });
    expect(page.turns.map((one) => one.offset)).toEqual([5, 10, 20, 30]);
    expect(page.turns[1]).toBe(shown.turns[0]);
    expect(page.earlier).toBe(2);
    expect(applyEarlier(shown, { state: "shown", generation: 4, turns: [turn(5, "x", 1, 4)], earlier: null }).turns).toBe(shown.turns);
    const further = applyEarlier(shown, { state: "shown", generation: 3, turns: [], earlier: 4 });
    expect(further.lookingFurther).toBe(true);
    expect(further.turns).toBe(shown.turns);
  });

  it("keeps at most its bound, the latest", () => {
    const many = Array.from({ length: TURNS_KEPT + 50 }, (_, index) => turn(index + 1));
    const state = applySnapshot(shown, snapshot(many, { revision: 9 }));
    const { state: next } = applyDelta(state, delta({ revision: 10, upserts: [turn(5_000)] }));
    expect(next.turns.length).toBe(TURNS_KEPT);
    expect(next.turns[next.turns.length - 1]!.offset).toBe(5_000);
    expect(next.earlier).toBe(next.turns[0]!.offset);
  });
});

// 0.5.5 J20: at most TURNS_KEPT turns, around the reader; Show earlier is
// never undone by the next change (0.5.4: it was, the cut to the newest 400).
describe("J20 a long conversation's turns, kept around the reader", () => {
  const range = (from: number, count: number) => Array.from({ length: count }, (_, index) => turn(from + index));
  /** A conversation at its newest, TURNS_KEPT turns from offset 1000. */
  const full = () => applySnapshot(INITIAL, snapshot(range(1_000, TURNS_KEPT), { earlier: 1_000 }));
  const earlierPage = (from: number) => ({ state: "shown", generation: 3, turns: range(from, FEED_PAGE), earlier: from });

  it("Show earlier read far back is not undone by the next change: the newest kept go instead, still followed", () => {
    const top = full();
    const older = applyEarlier(top, earlierPage(1_000 - FEED_PAGE), 1_000 - FEED_PAGE);
    expect(older.turns[0]!.offset).toBe(1_000 - FEED_PAGE);
    expect(older.turns.length).toBeLessThanOrEqual(TURNS_KEPT);
    expect(atNewest(older)).toBe(false);
    expect(older.tail.length).toBe(FEED_PAGE);
    // A new turn arrives while the reader is up there.
    const { state } = applyDelta(older, delta({ revision: 6, upserts: [turn(5_000)] }), 1_000 - FEED_PAGE);
    expect(state.turns[0]!.offset).toBe(1_000 - FEED_PAGE);
    expect(newestTurn(state)!.offset).toBe(5_000);
    expect(state.turns.length + state.tail.length).toBeLessThanOrEqual(TURNS_KEPT + 2 * FEED_PAGE);
  });

  it("reads back far, then down again: each page let go below is read again by its end and the turns join the newest", () => {
    let state = full();
    for (let page = 1; page <= 12; page += 1) state = applyEarlier(state, earlierPage(1_000 - page * FEED_PAGE), 1_000 - page * FEED_PAGE);
    expect(state.turns.length).toBeLessThanOrEqual(TURNS_KEPT);
    expect(state.turns[0]!.offset).toBe(1_000 - 12 * FEED_PAGE);
    const below = belowCount(state);
    expect(below).toBeGreaterThan(0);
    // Down again: the first page let go is read before the next one's start.
    for (let guard = 0; guard < 40 && !atNewest(state); guard += 1) {
      const wanted = state.gap[0]!;
      const end = laterBefore(state)!;
      const turns = range(wanted.from, wanted.count).filter((one) => one.offset < end);
      state = applyLater(state, { state: "shown", generation: 3, turns, earlier: wanted.from }, wanted.from);
      expect(state.turns.length).toBeLessThanOrEqual(TURNS_KEPT);
    }
    expect(atNewest(state)).toBe(true);
    expect(state.tail).toEqual([]);
    expect(state.turns[state.turns.length - 1]!.offset).toBe(1_000 + TURNS_KEPT - 1);
    const offsets = state.turns.map((one) => one.offset);
    expect(offsets).toEqual([...offsets].sort((a, b) => a - b));
    expect(new Set(offsets).size).toBe(offsets.length);
  });

  it("back to the newest lets go of the turns read far back", () => {
    let state = full();
    for (let page = 1; page <= 3; page += 1) state = applyEarlier(state, earlierPage(1_000 - page * FEED_PAGE), 1_000 - page * FEED_PAGE);
    const newest = toNewest(state);
    expect(atNewest(newest)).toBe(true);
    expect(newest.turns).toBe(state.tail);
    expect(newest.earlier).toBe(state.tail[0]!.offset);
  });
});
