/**
 * AJ-E3704 R5 — the journal gaps' four items in words (`feed-words`,
 * `feed-story`): a switch's measured time (W1), a runway crossing (W4,
 * W5), a day's usage (W10), the files a session changed and left (S12).
 * Only what was measured is said: an old switch says no time, an
 * unknown count says nothing (never "0 files").
 */
import { describe, expect, it } from "vitest";
import { feedItem } from "../preview/feed";
import { attachmentOf, story, storyText } from "./feed-story";
import { digestWords, said, sentence } from "./feed-words";
import { dayWords, endFactsWords, usageDayWords } from "./feed-gap-words";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 10, 30, 15, 0).getTime();
const MIN = 60_000;
type Facts = Partial<FeedItemInfo["facts"]>;
const ACCOUNT = { kind: "account", name: "Work Max", provider: null, folder: "acc-work", folder_label: null, desktop: false } as const;
const CLI = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "work-max", desktop: false } as const;

const switched = (facts: Facts) =>
  feedItem({ id: "w:1", at_ms: NOW - 9 * MIN, kind: "switch", category: "switches", level: 1, subject: "Port the parser", facts: { from_label: "Work Max", from_provider: "claude-code", to_label: "Personal", to_provider: "codex", mechanism: "copy", ...facts } });
const crossing = (facts: Facts) =>
  feedItem({ id: "n:9", at_ms: NOW - 9 * MIN, kind: "runway", category: "switches", level: 1, subject: "Work Max", author: ACCOUNT, facts: { window: "5-hour", ...facts } });
const ending = (kind: string, facts: Facts) =>
  feedItem({ id: "l:3", at_ms: NOW - 9 * MIN, kind, category: "finished", level: 1, subject: "api", author: CLI, facts: { duration_ms: 42 * MIN, ...facts }, target: { session_id: "s-api" } });

describe("W1 — a switch at its measured finish", () => {
  it("says how long it took when its finish was measured", () => {
    expect(storyText(story(switched({ duration_ms: 40_000 })))).toBe("Port the parser carries on in Codex CLI · Personal: AI Juggler copied it over from Claude Code CLI · Work Max in under a minute.");
    expect(storyText(story(switched({ duration_ms: 3 * MIN })))).toContain("from Claude Code CLI · Work Max in 3 min.");
  });

  it("says no time for an older switch with no measured finish", () => {
    expect(storyText(story(switched({ duration_ms: null })))).toBe("Port the parser carries on in Codex CLI · Personal: AI Juggler copied it over from Claude Code CLI · Work Max.");
  });
});

describe("W4, W5 — a runway crossing", () => {
  it("says the measured share, an estimate as about, and out of room", () => {
    expect(storyText(story(crossing({ meter: 12, phase: "lower" })))).toBe("Work Max dropped to 12% of its 5-hour window.");
    expect(storyText(story(crossing({ meter: 12, phase: "lower", estimate: true })))).toBe("Work Max dropped to about 12% of its 5-hour window.");
    expect(storyText(story(crossing({ meter: 0, phase: "out" })))).toBe("Work Max ran out of its 5-hour window.");
    expect(said(sentence(crossing({ meter: 22, phase: "low" })))).toBe("dropped to 22% of its 5-hour window.");
  });

  it("shows the room left beside it, as a quota notice does", () => {
    expect(attachmentOf(crossing({ meter: 9, phase: "lower" }))).toEqual({ kind: "usage", left: 9, window: "5-hour", resetsAt: null });
  });

  it("counts as an Account running low in the away digest", () => {
    expect(digestWords(["runway", "runway"])).toBe("2 Accounts ran low");
  });
});

describe("W10 — a day's usage", () => {
  const day = { day_ms: new Date(2026, 10, 29).getTime(), tokens: 1_400_000, sessions: 18, accounts: 3, busiest: "web-app", top: null };

  it("says the day's new tokens, where they went and the busiest project", () => {
    const told = usageDayWords(day);
    expect(told.tokens).toBe("1.4M new tokens");
    expect(told.rest).toBe(" across 3 accounts and 18 sessions. web-app was the busiest.");
    expect(usageDayWords({ ...day, accounts: 1, sessions: 1, busiest: null }).rest).toBe(" across 1 account and 1 session.");
    expect(usageDayWords({ ...day, top: { account: "Work Max", window: "weekly", used: 92 } }).rest).toContain("Work Max reached 92% of its weekly window.");
  });

  it("names the day as the user's own: Yesterday, else its date", () => {
    expect(dayWords(day.day_ms, NOW)).toBe("Yesterday");
    expect(dayWords(new Date(2026, 10, 24).getTime(), NOW)).toMatch(/Nov 24/u);
  });

  it("is never counted as a change in the away digest", () => {
    expect(digestWords(["usage_day"])).toBe("Nothing changed");
  });
});

describe("S12 — what a session left", () => {
  it("says the files it changed and those not committed, each only when measured", () => {
    expect(endFactsWords({ edited_files: 5, dirty_files: 3 })).toBe("It changed 5 files; 3 are not committed.");
    expect(endFactsWords({ edited_files: 1, dirty_files: null })).toBe("It changed 1 file.");
    expect(endFactsWords({ edited_files: null, dirty_files: 1 })).toBe("1 file is not committed.");
    expect(endFactsWords({ edited_files: null, dirty_files: null })).toBeNull();
    expect(endFactsWords({ edited_files: 0, dirty_files: 0 })).toBeNull();
  });

  it("rides inside the finished post, never a post of its own", () => {
    expect(storyText(story(ending("finished", { dirty_files: 3, edited_files: 5 })))).toBe("Claude Code CLI finished api in 42 min. It changed 5 files; 3 are not committed.");
    expect(storyText(story(ending("failed", { dirty_files: 2 })))).toBe("Claude Code CLI hit an error on api and stopped after 42 min. 2 files are not committed.");
    expect(storyText(story(ending("finished", {})))).toBe("Claude Code CLI finished api in 42 min.");
  });
});
