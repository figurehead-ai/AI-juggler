/**
 * AJ-E3870 (0.5.8, found by the maintainer: "this is not a bot report") —
 * back after a night away, Home rolled the five Bot reports posted while
 * away into the digest ("5 more updates", five rows of "Something
 * changed."), so the reports themselves vanished. Reports are the
 * catch-up: they stay cards, newest first; the digest takes only the
 * rest; the Bot reports lens has no digest; and no feed kind is ever told
 * as "Something changed.".
 */
import { describe, expect, it } from "vitest";
import { AWAY_GROUPS, awayGroups, cardsOf, splitAway, stateOf } from "./feed-rollup";
import { sentence, digestWords } from "./feed-words";
import { templateStory } from "./feed-story";
import { feedItem } from "../preview/feed";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 11, 11, 10, 26, 0).getTime();
const MIN = 60_000;
const HOUR = 3_600_000;

function report(id: string, ago: number, trigger = "important"): FeedItemInfo {
  return feedItem({
    id: `r:${id}`, at_ms: NOW - ago, kind: "bot_report", category: "reports", level: 1, coalesce: `report:${id}`, subject: "Bot report",
    report: {
      id, trigger, window_start_ms: NOW - ago - HOUR, window_end_ms: NOW - ago, state: "posted", needs: [],
      sentences: [{ text: `“api” is held up: “Port the parser ${id}” stopped with an error.`, cites: [0] }],
      cites: [], records_checked: 2, model: "apple-on-device", pinned: false, reaction: null,
    },
  });
}

function ended(id: string, ago: number, kind: "finished" | "failed" = "finished"): FeedItemInfo {
  return feedItem({ id: `l:${id}`, at_ms: NOW - ago, kind, category: kind === "failed" ? "needs" : "finished", level: kind === "failed" ? 3 : 1, coalesce: `s:${id}`, subject: `Session ${id}` });
}

/** The maintainer's morning: last looked 13 h ago (9:29 PM), five reports
 * since (9:49 PM, 7:00, 7:40, 9:00, 22 min ago), session news between. */
const NIGHT = [
  report("e", 22 * MIN),
  ended("s3", 50 * MIN, "failed"),
  report("d", 86 * MIN, "scheduled"),
  report("c", 166 * MIN),
  ended("s2", 3 * HOUR),
  report("b", 206 * MIN),
  report("a", 757 * MIN),
  ended("s1", 12 * HOUR),
  report("old", 778 * MIN),
];
const LOOK = { sinceMs: NOW - 777 * MIN, backMs: NOW };

describe("AJ-E3870 — Bot's reports are never rolled into the away digest", () => {
  it("keeps every report posted while away as a card, newest first, once each", () => {
    const { stream, away } = splitAway(cardsOf(NIGHT), LOOK, false);
    const reports = stream.filter((card) => card.head.kind === "bot_report").map((card) => card.head.id);
    expect(reports).toEqual(["r:e", "r:d", "r:c", "r:b", "r:a", "r:old"]);
    expect(away).not.toBeNull();
    expect(away!.all.some((thing) => thing.head.kind === "bot_report")).toBe(false);
    expect(away!.kinds).toEqual(["failed", "finished", "finished"]);
    expect(digestWords(away!.kinds)).not.toMatch(/more update/);
  });

  it("on the Bot reports lens, only reports: no divider and no digest", () => {
    const lens = NIGHT.filter((item) => item.kind === "bot_report");
    const { stream, away } = splitAway(cardsOf(lens), LOOK, false);
    expect(away).toBeNull();
    expect(stream.map((card) => card.head.id)).toEqual(["r:e", "r:d", "r:c", "r:b", "r:a", "r:old"]);
  });

  it("a report reads as Bot's report, by its own first sentence", () => {
    const words = sentence(report("x", MIN)).map((part) => part.text).join("");
    expect(words).toMatch(/^Bot's report: “api” is held up/);
    const story = templateStory(report("x", MIN)).map((part) => part.text).join("");
    expect(story).toMatch(/^Bot's report: /);
  });
});

/** 0.5.10 usability review: the digest's rows were ordered by importance,
 * then newest, so the times read "4:13, 5:13, 3:13 AM", out of order. */
describe("AJ-E3870 — the away digest groups its rows by importance, oldest first in each", () => {
  const times = (things: ReturnType<typeof awayGroups>[number]["things"]) => things.map((thing) => stateOf(thing).at_ms);
  const ascending = (list: number[]) => list.every((at, i) => i === 0 || list[i - 1]! <= at);

  it("what needs you first, under its heading, then the rest; times in order in each", () => {
    const night = [ended("f5", 5 * HOUR), ended("e4", 6 * HOUR, "failed"), ended("f3", 7 * HOUR), ended("e2", 8 * HOUR, "failed")];
    const { away } = splitAway(cardsOf(night), LOOK, false);
    const groups = awayGroups(away!.all);
    expect(groups.map((group) => group.label)).toEqual([AWAY_GROUPS.needs, AWAY_GROUPS.rest]);
    expect(groups[0]!.things.map((thing) => thing.head.id)).toEqual(["l:e2", "l:e4"]);
    expect(groups[1]!.things.map((thing) => thing.head.id)).toEqual(["l:f3", "l:f5"]);
    for (const group of groups) expect(ascending(times(group.things))).toBe(true);
  });

  it("the top three keep their choice (most important, then newest) and are drawn grouped", () => {
    const night = [ended("f5", 5 * HOUR), ended("e4", 6 * HOUR, "failed"), ended("f3", 7 * HOUR), ended("f2", 8 * HOUR)];
    const { away } = splitAway(cardsOf(night), LOOK, false);
    expect(away!.top.map((thing) => thing.head.id)).toEqual(["l:e4", "l:f5", "l:f3"]);
    const groups = awayGroups(away!.top);
    expect(groups.map((group) => group.things.map((thing) => thing.head.id))).toEqual([["l:e4"], ["l:f3", "l:f5"]]);
  });

  it("one group alone has no heading", () => {
    const quiet = awayGroups(splitAway(cardsOf([ended("a", 5 * HOUR), ended("b", 7 * HOUR)]), LOOK, false).away!.all);
    expect(quiet).toHaveLength(1);
    expect(quiet[0]!.label).toBeNull();
    expect(quiet[0]!.things.map((thing) => thing.head.id)).toEqual(["l:b", "l:a"]);
    const broken = awayGroups(splitAway(cardsOf([ended("a", 5 * HOUR, "failed"), ended("b", 7 * HOUR, "failed")]), LOOK, false).away!.all);
    expect(broken.map((group) => group.label)).toEqual([null]);
    expect(awayGroups([])).toEqual([]);
  });
});

/** Every kind the feed carries (features/feed/items.rs, and the UI's own
 * rollups and digests). */
const KINDS = [
  "finished", "ended", "stopped", "reviewed", "archived", "worked", "failed", "crashed", "restarted", "answered",
  "switch", "switch_failed", "quota", "runway", "reset", "renewal", "credits", "usage_day",
  "task_done", "task_review", "task_blocked", "message", "this_mac", "app_started", "keep_alive_paused",
  "update", "found", "import", "watch", "pr", "commits", "agent_digest", "bot_report",
];

describe("AJ-E3870 — every feed kind has real words", () => {
  for (const kind of KINDS) {
    it(`${kind}: never "Something changed."`, () => {
      const item = feedItem({ id: `k:${kind}`, at_ms: NOW, kind, category: "other", subject: "web-app" });
      const line = sentence(item).map((part) => part.text).join("").trim();
      const story = templateStory(item).map((part) => part.text).join("").trim();
      for (const words of [line, story]) {
        expect(words).not.toMatch(/something changed/i);
        expect(words.length).toBeGreaterThan(3);
      }
    });
  }
});
