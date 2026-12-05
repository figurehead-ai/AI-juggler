/**
 * 0.5.5 (D-169, PAT-SURF-9, the approved mock `feed-x-reports-055/1-home-
 * feed`) — the X-style post, for every kind the feed draws: no panel
 * behind it (the column is the reading surface), its own thin rule under
 * it, the App's logo (or AI Juggler's mark) on the left, the head "name ·
 * app · project · time", the words, the action row; a name in the words
 * is a plain link, never a pill; and no post depends on its neighbours,
 * so a windowed list can draw any slice of the feed.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import { postHead } from "../lib/feed-post-head";
import type { FeedItemInfo } from "../lib/ipc/feed";
import type { DigestLineInfo } from "../types/generated/DigestLineInfo";

const NOW = (() => {
  const noon = new Date();
  noon.setHours(12, 0, 0, 0);
  return noon.getTime();
})();
const MIN = 60_000;
const CLI = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "work-max", desktop: false, turn_ends: true } as const;
const AGENT = { kind: "agent", name: "builder-2", provider: null, folder: null, folder_label: null, desktop: false } as const;
const TURN = { request: "Make it read ISO week dates", excerpt: "Rewrote the date parser.", question: null, said: "I rewrote the date parser so it reads ISO week dates.", not_done: null, failed_command: null, tests_count: 92, tools: [], commands: 1, commands_failed: 0, tests: "passed", test_runs: 1 };

const turn = feedItem({ id: "c:acc-work:c9", at_ms: NOW - 2 * MIN, kind: "finished", category: "finished", level: 1, coalesce: "c:acc-work:c9", subject: "Date parser", author: CLI, facts: { project: "api", turn: TURN, changes: { turn: "t9", files: 4, names: [], added: 118, removed: 41 } }, target: { account_id: "acc-work", conversation_id: "c9" } });
const pr = feedItem({ id: "n:7", at_ms: NOW - 20 * MIN, kind: "pr", category: "finished", level: 0, coalesce: "n:7", subject: "PR #142", author: CLI, facts: { project: "web-app", pr: { host: "github.com", repo: "acme/web-app", number: 142, url: "https://github.com/acme/web-app/pull/142", title: "Fix the login redirect", state: "merged" } } });
const commits = feedItem({ id: "n:8", at_ms: NOW - 40 * MIN, kind: "commits", category: "finished", level: 0, coalesce: "n:8", subject: "Export button", author: CLI, facts: { project: "web-app", commits: { count: 3, branch: "feat/export" } }, target: { session_id: "s-export" } });
const note = feedItem({ id: "t:4", at_ms: NOW - 60 * MIN, kind: "task_done", category: "pools", level: 0, coalesce: "t:4", subject: "Wire the export button", author: AGENT, facts: { pool: "Release", pool_id: "pool-1", note: "Wired it to the new endpoint; the old one stays until Friday." }, target: { task_id: "t-4", pool_id: "pool-1" } });
const rolled = (id: string, at: number) =>
  feedItem({ id, at_ms: at, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, rollup: "v:finished:acc-work:p-docs:L1", rollup_window_ms: 2 * 60 * MIN, subject: `Docs ${id}`, author: CLI, facts: { project: "docs-site", project_id: "p-docs" }, target: { session_id: id, project_id: "p-docs" } });
const line = (name: string): DigestLineInfo => ({
  session_id: `s-${name}`, name, author: { provider: null, folder: null, folder_label: null, desktop: false }, level: 1, state: "finished", notable: false, stuck_min: null, left_processes: null,
  runway_left: null, restarted: false, task: null, turns: null, files: null, tests: null, passed: null, failed: null, reverted: false, caveat: null, quote: null, quote_kind: null, at_ms: NOW - 200 * MIN,
});
const digest = feedItem({ id: "d:1", at_ms: NOW - 180 * MIN, kind: "agent_digest", category: "digest", level: 0, coalesce: "d:1", digest: { start_ms: NOW - 240 * MIN, end_ms: NOW - 180 * MIN, lines: [line("web"), line("api")], shown: 2, quiet: 0, ai: false } });

const ALL: FeedItemInfo[] = [turn, pr, commits, note, rolled("r1", NOW - 100 * MIN), rolled("r2", NOW - 110 * MIN), rolled("r3", NOW - 120 * MIN), digest];

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: vi.fn(() => true), review: vi.fn(), railOf: () => null, sessionOf: () => null }} running={0} />,
  );
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"], now: NOW + MIN });
  forgetFeedState();
  forgetSharedReads();
  Reflect.set(window, "__AIJ_FEED__", ALL);
});
afterEach(() => {
  vi.useRealTimers();
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
});

const byKind = async () => {
  const cards = [...(await screen.findAllByTestId("feed-card")), ...screen.getAllByTestId("feed-digest").filter((one) => one.tagName === "ARTICLE")];
  return new Map(cards.map((card) => [card.dataset["rolled"] ? "rollup" : card.dataset["kind"]!, card]));
};

describe("every kind of post has the X-style shape", () => {
  it("draws each kind once: a turn, a pull request, commits, a task's note, a rollup, the digest", async () => {
    feed();
    expect([...(await byKind()).keys()].sort()).toEqual(["agent_digest", "commits", "finished", "pr", "rollup", "task_done"]);
  });

  it.each(["finished", "pr", "commits", "task_done", "rollup", "agent_digest"])("%s: no panel, its own rule, a mark on the left, a head with its time", async (kind) => {
    feed();
    const card = (await byKind()).get(kind)!;
    const classes = card.className.split(/\s+/);
    // No panel: no surface, no rounded box; its own rule under it.
    expect(classes.some((one) => one.startsWith("bg-surface") || one.startsWith("rounded"))).toBe(false);
    expect(classes).toEqual(expect.arrayContaining(["border-b", "border-hairline", "hover:bg-hover"]));
    // The App's logo, or AI Juggler's mark, leads it.
    expect(card.firstElementChild?.matches("[data-testid='post-mark'], [data-testid='feed-unread'], span, img")).toBe(true);
    // The head: a name in bold and the time, faint.
    const time = card.querySelector("time")!;
    expect(time.textContent).toMatch(/^· /u);
    expect(card.querySelector("b, [data-testid='feed-head-name']")).not.toBeNull();
  });

  it.each(["finished", "pr", "commits", "task_done", "rollup"])("%s: the action row, with no rule above it", async (kind) => {
    feed();
    const gestures = within((await byKind()).get(kind)!).getByTestId("feed-gestures");
    expect(gestures.className).not.toMatch(/border-t/u);
  });

  it("a turn: the session's name leads the head, then the App, its profile and project; the words don't say the name again", async () => {
    feed();
    const card = (await byKind()).get("finished")!;
    expect(within(card).getByTestId("feed-head-name").textContent).toBe("Date parser");
    expect(within(card).getByTestId("feed-head-app").textContent).toContain("Claude Code");
    expect(within(card).getByTestId("feed-meta-where").textContent).toContain("api");
    const words = within(card).getByTestId("feed-sentence").textContent ?? "";
    expect(words).toMatch(/^Rewrote the date parser/u);
    expect(words).not.toContain("Date parser:");
    // The files changed: a plain line of facts, no box.
    expect(within(card).getByTestId("feed-changes").className).not.toMatch(/bg-surface/u);
  });

  it("a name in the words is a plain link, never a pill", async () => {
    feed();
    const links = await screen.findAllByTestId("feed-subject");
    expect(links.length).toBeGreaterThan(0);
    for (const link of links) {
      expect(link.className).not.toMatch(/bg-accent-soft|inline-block|truncate/u);
      expect(link.className).toContain("text-accent-hi");
    }
  });

  it("a task's note is quoted under a left rule, no box", async () => {
    feed();
    const quote = within((await byKind()).get("task_done")!).getByTestId("feed-quote");
    expect(quote.className).toMatch(/border-l-2/u);
    expect(quote.className).not.toMatch(/bg-surface/u);
  });

  it("the stream itself has no gaps between posts: each post's rule separates it", async () => {
    feed();
    await screen.findAllByTestId("feed-card");
    expect(screen.getByTestId("feed").className).not.toMatch(/\bgap-/u);
  });
});

describe("the head's name (lib/feed-post-head)", () => {
  const chip = (text: string) => ({ text, chip: "subject" as const });
  it("moves a session's leading name to the head and starts the words at what was done", () => {
    expect(postHead([chip("Date parser"), { text: ": rewrote it." }], null, true)).toEqual({ name: "Date parser", parts: [{ text: "Rewrote it." }] });
    expect(postHead([chip("Docs"), { text: " stopped: hit its weekly limit." }, { text: " More." }], null, true)).toEqual({ name: "Docs", parts: [{ text: "Stopped: hit its weekly limit." }, { text: " More." }] });
  });

  it("keeps a turn's title the lead already said", () => {
    expect(postHead([{ text: "Rewrote the date parser." }], "Date parser", true)).toEqual({ name: "Date parser", parts: [{ text: "Rewrote the date parser." }] });
  });

  it("keeps every other story whole: not one session's, a name mid-sentence, nothing after the name", () => {
    const pullRequest = [chip("PR #142"), { text: " in web-app was merged." }];
    expect(postHead(pullRequest, null, false)).toEqual({ name: null, parts: pullRequest });
    const thread = [{ text: "This morning, 3 turns on " }, chip("Docs"), { text: ": wrote it." }];
    expect(postHead(thread, null, true)).toEqual({ name: null, parts: thread });
    expect(postHead([chip("Docs")], null, true)).toEqual({ name: null, parts: [chip("Docs")] });
    expect(postHead([chip("Docs"), chip("Other")], null, true)).toEqual({ name: null, parts: [chip("Docs"), chip("Other")] });
  });
});
