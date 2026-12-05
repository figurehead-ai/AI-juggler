/**
 * 0.5.5 J18 — a turn its tool stopped at a limit, on Home's feed. The
 * maintainer's 0.5.4 Nightly: "This morning, 3 turns on <conversation>:
 * replied "You've hit your weekly limit · resets … You've hit your
 * weekly." Finished; nothing waits on you." Now the stop is the adapter's
 * typed reading (`turn.limit`), said as a state, never as a reply, never
 * "Finished"; the same line three times is one; a cut quote keeps its "…".
 */
import { describe, expect, it } from "vitest";
import { feedItem } from "../preview/feed";
import { excerptOf, followUp, storyText } from "./feed-story";
import { collapsedFollow } from "./feed-follow";
import { limitOnly, rollupStory, statusOf, threadStory, turnLine, turnStory } from "./feed-standup";
import { limitName, limitStopSentence, limitStopWords } from "./limit-stop-words";
import { resetsWords } from "./time-words";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 11, 3, 9, 30).getTime();
const MIN = 60_000;
/** Dec 6, 11 AM local: the reset in the maintainer's report. */
const RESET = new Date(2026, 11, 6, 11, 0).getTime();

type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "continue", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 0, commands_failed: 0, tests: null, test_runs: 0 };
const APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-lab", folder_label: "work-max", desktop: true, turn_ends: true, app: "app:claude-app:work-max" } as const;
const WEEK = { window: "weekly", resets_at_ms: RESET };

let n = 0;
function post(turn: Partial<Turn>, over: Partial<FeedItemInfo> & { files?: number } = {}): FeedItemInfo {
  n += 1;
  const { files, ...rest } = over;
  return feedItem({
    id: `c:acc-lab:release:${n}`, at_ms: NOW - 20 * MIN, kind: "finished", category: "finished", level: 2, coalesce: "c:acc-lab:release",
    rollup: "v:finished:acc-lab:p:L2", rollup_window_ms: 2 * 3_600_000, scope: "f:acc-lab", subject: "Release checks", author: APP,
    facts: { project_id: "p-api", cwd: "/lab/repos/api", turn: { ...TURN, ...turn }, changes: files ? { turn: `t${n}`, files, names: [], added: 10, removed: 2 } : null },
    target: { conversation_id: "release", account_id: "acc-lab" },
    ...rest,
  });
}

const told = (item: FeedItemInfo) => {
  const story = turnStory(item, NOW);
  return storyText([...story.lead, ...story.rest]);
};

describe("0.5.5 J18 — the stop's words", () => {
  it("names the window and writes the reset by the one reset rule", () => {
    expect(limitStopWords(WEEK, NOW)).toBe(`hit its weekly limit (${resetsWords(RESET, NOW)})`);
    expect(limitStopSentence({ window: "five_hour", resets_at_ms: null }, NOW)).toBe("Stopped: hit its 5-hour limit.");
    expect(limitName({ window: null })).toBe("usage limit");
    expect(limitName({ window: "monthly" })).toBe("monthly limit");
    // A reset gone by is never written as one to come.
    expect(limitStopWords({ window: "weekly", resets_at_ms: NOW - MIN }, NOW)).toBe("hit its weekly limit (it has reset since)");
  });
});

describe("0.5.5 J18 — a turn stopped at its limit, on the feed", () => {
  it("is a stop, its state the limit, never Finished and never the limit's words", () => {
    const item = post({ limit: WEEK });
    expect(statusOf(item)).toBe("limit");
    expect(limitOnly(item)).toBe(true);
    const words = told(item);
    expect(words).toBe(`Release checks stopped: hit its weekly limit (${resetsWords(RESET, NOW)}).`);
    expect(words).not.toMatch(/Finished|nothing waits|You've hit|replied/u);
    expect(storyText(turnLine(item, true, NOW))).toBe(`Stopped: hit its weekly limit (${resetsWords(RESET, NOW)}).`);
  });

  it("after work, says the work then the stop", () => {
    const item = post({ limit: { window: "five_hour", resets_at_ms: NOW + 90 * MIN }, commands: 2 }, { files: 4 });
    expect(limitOnly(item)).toBe(false);
    const words = told(item);
    expect(words).toMatch(/^Release checks: changed 4 files\. Stopped: hit its 5-hour limit \(resets at .+\)\.$/u);
    expect(words).not.toMatch(/Finished/u);
  });

  it("three turns stopped at the same limit: the thread says the stop once, its follow-ups are one line", () => {
    const [a, b, c] = [0, 2, 4].map((at) => post({ limit: WEEK }, { at_ms: NOW - (20 - at) * MIN }));
    const thread = threadStory(a!, [b!, c!], NOW);
    const words = storyText([...thread.lead, ...thread.rest]);
    expect(words).toBe(`This morning, 3 turns on Release checks: stopped: hit its weekly limit (${resetsWords(RESET, NOW)}).`);
    expect(words.match(/hit its weekly limit/gu)).toHaveLength(1);
    const lines = collapsedFollow([b!, c!]);
    expect(lines).toHaveLength(1);
    expect(lines[0]).toEqual({ item: c, times: 2 });
  });

  it("a thread whose newest turn stopped says the stop as its status", () => {
    const first = post({ said: "Rewrote the release checklist.", excerpt: "Rewrote the release checklist." }, { files: 2, at_ms: NOW - 40 * MIN, level: 1 });
    const stopped = post({ limit: WEEK });
    const thread = threadStory(first, [stopped], NOW);
    expect(storyText(thread.rest)).toBe(` Stopped: hit its weekly limit (${resetsWords(RESET, NOW)}).`);
  });

  it("different follow-ups in a row stay apart", () => {
    const lines = collapsedFollow([post({ said: "Fixed the tag step.", excerpt: "x" }, { files: 1 }), post({ limit: WEEK })]);
    expect(lines.map((line) => line.times)).toEqual([1, 1]);
    expect(storyText(followUp(lines[1]!.item, true))).toMatch(/^Stopped: hit its weekly limit/u);
  });

  it("its last reply is the stop the story says, never words quoted as its answer", () => {
    const item = post({ limit: WEEK, excerpt: "Looking at the failing step first." });
    expect(excerptOf(item, turnStory(item, NOW).lead)).toBeNull();
  });

  it("a rollup names the limit it hit", () => {
    const other = post({ said: "Rewrote the parser.", tests: "passed" }, { files: 1, subject: "Parser", coalesce: "c:acc-lab:parser", level: 1 });
    const words = storyText(rollupStory("work-max", [post({ limit: WEEK }), other], NOW));
    expect(words).toMatch(/Release checks hit its weekly limit/u);
    expect(words).not.toMatch(/Release checks finished/u);
  });
});

describe("0.5.5 J18 — a reply cut short", () => {
  it("keeps its ellipsis: a cut never reads as a whole sentence", () => {
    const cut = "Tag first, then run the Nightly job; after that Promote moves it to Beta and the notes…";
    expect(told(post({ said: cut }, { level: 1 }))).toContain(`replied “${cut}”`);
    expect(told(post({ said: "Tag first, then run the Nightly job." }, { level: 1 }))).toContain("replied “Tag first, then run the Nightly job.”");
  });
});
