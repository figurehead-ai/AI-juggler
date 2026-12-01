/**
 * AJ-E3706 — what agents shipped, in the feed's words: a turn's own
 * commits and pull requests (its commands), a pull request's card by the
 * states seen (never a merge time), the folder's commits worded as the
 * folder's (never "it committed"), a task's closing note quoted (none:
 * no empty quote), and "PR" spelled out for the ear.
 */
import { describe, expect, it } from "vitest";
import { feedItem } from "../preview/feed";
import { attachmentOf, story, storyText } from "./feed-story";
import { digestWords, rollupSentence, said, sentence } from "./feed-words";
import { turnLine, turnStory } from "./feed-standup";
import { prLink, shippedClause } from "./feed-shipped";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 10, 30, 15, 0).getTime();
const MIN = 60_000;
type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "Ship the export", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 3, commands_failed: 0, tests: null, test_runs: 0 };
const APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "work-max", desktop: true, turn_ends: true } as const;
const PR = { host: "github.com", repo: "acme/web-app", number: 142, url: "https://github.com/acme/web-app/pull/142", title: "Add the export button" };
const COMMIT = { sha: "a1b2c3d", subject: "Fix the login race", branch: "feat/export" };

const turnPost = (shipped: Turn["shipped"]) =>
  feedItem({ id: "c:acc-work:conv-1", at_ms: NOW - 9 * MIN, kind: "finished", category: "finished", level: 1, subject: "Export button", author: APP, facts: { project: "web-app", turn: { ...TURN, shipped } } });
const prCard = (state: string | null, extra: Partial<typeof PR> & { auto_fix?: boolean } = {}) =>
  feedItem({ id: "n:7", at_ms: NOW - 5 * MIN, kind: "pr", category: "finished", level: state ? 0 : 1, subject: "PR #142", author: APP, coalesce: "pr:github.com/acme/web-app#142", facts: { pr: { ...PR, ...extra, state } } });
const commits = (subject: string, count: number) =>
  feedItem({ id: "n:8", at_ms: NOW - 2 * MIN, kind: "commits", category: "finished", level: 0, subject, author: APP, facts: { project: "web-app", commits: { count, branch: "feat/export" } } });

describe("a turn's post says what it shipped", () => {
  it("opened a pull request and committed, from its own commands", () => {
    const post = turnPost({ commits: [COMMIT], commits_more: 0, prs: [PR] });
    const told = storyText([...turnStory(post).lead, ...turnStory(post).rest]);
    expect(told).toBe("Export button: opened PR #142 “Add the export button” in web-app, and committed a1b2c3d “Fix the login race”. Finished; nothing waits on you.");
    expect(storyText(turnLine(post))).toBe("Opened PR #142 “Add the export button” in web-app, and committed a1b2c3d “Fix the login race”.");
  });

  it("counts several commits and keeps the last one's words", () => {
    expect(shippedClause({ commits: [{ ...COMMIT, sha: "1111111", subject: "One" }, COMMIT], commits_more: 1, prs: [] })).toBe("committed 3 times on feat/export, the last a1b2c3d “Fix the login race”");
    expect(shippedClause({ commits: [{ ...COMMIT, amended: true }], commits_more: 0, prs: [] })).toBe("amended a1b2c3d “Fix the login race”");
  });

  it("says no title it wasn't given, and nothing when nothing shipped", () => {
    expect(shippedClause({ commits: [], commits_more: 0, prs: [{ ...PR, title: null }] })).toBe("opened PR #142 in web-app");
    expect(shippedClause(null)).toBeNull();
  });
});

describe("a pull request's card", () => {
  it("says who opened it, and the app's Auto-fix when it watches its checks", () => {
    expect(storyText(story(prCard(null)))).toBe("Claude app opened PR #142 “Add the export button” in web-app.");
    expect(storyText(story(prCard(null, { auto_fix: true })))).toContain("The Claude app is watching its checks (Auto-fix).");
  });

  it("says Auto-fix watched, in the past, once a later state on its card merged or closed it", () => {
    const opened = prCard(null, { auto_fix: true });
    const later = (state: string) => ({ ...prCard(state), id: `n:9-${state}`, at_ms: NOW - MIN });
    expect(storyText(story(opened, [later("merged")]))).toBe("Claude app opened PR #142 “Add the export button” in web-app. The Claude app watched its checks (Auto-fix).");
    expect(storyText(story(opened, [later("closed")]))).toContain("The Claude app watched its checks (Auto-fix).");
    expect(storyText(story(opened, [later("open")]))).toContain("The Claude app is watching its checks (Auto-fix).");
    expect(storyText(story(opened))).toContain("is watching its checks");
    expect(storyText(story(prCard(null), [later("merged")]))).not.toMatch(/Auto-fix/);
  });

  it("says a later state as seen, never a merge time", () => {
    expect(storyText(story(prCard("merged")))).toBe("PR #142 in web-app is merged.");
    expect(storyText(story(prCard("closed")))).toBe("PR #142 in web-app is closed without a merge.");
    expect(said(sentence(prCard("merged")))).toBe("PR #142 in web-app is merged");
    expect(storyText(story(prCard("merged")))).not.toMatch(/merged at|was merged/);
  });

  it("opens its own https page, spelled out for the ear", () => {
    expect(prLink(prCard(null))).toEqual({ url: PR.url, label: "PR #142", spoken: "Open pull request #142 in web-app on github.com" });
    expect(prLink(prCard(null, { url: "http://github.com/acme/web-app/pull/142" }))).toBeNull();
    expect(prLink(turnPost(null))).toBeNull();
  });

  it("counts in the away digest", () => {
    expect(digestWords(["pr", "pr", "finished"])).toBe("1 finished, 2 pull requests");
  });
});

describe("a folder's commits at a session's end", () => {
  it("are the folder's, while the session ran, never the agent's", () => {
    const told = storyText(story(commits("api", 3)));
    expect(told).toBe("3 new commits on feat/export while api ran.");
    expect(told).not.toMatch(/committed|it made|agent/);
    expect(storyText(story(commits("", 1)))).toBe("1 new commit on feat/export in web-app while it ran.");
  });
});

describe("a rollup of a folder's commits", () => {
  const head = (subject: string, count: number, branch: string | null = "feat/export") => ({ ...commits(subject, count), id: `n:${subject}`, facts: { ...commits(subject, count).facts, commits: { count, branch } } });

  it("sums the commits while its sessions ran, the folder's, never an agent's", () => {
    const heads = [head("api", 3), head("web", 1), head("docs", 2)];
    const told = said(rollupSentence("commits", heads.length, heads[0]!, heads));
    expect(told).toBe("6 new commits on feat/export while 3 sessions ran in web-app");
    expect(told).not.toMatch(/committed|times|agent/);
  });

  it("names no branch when they differ, and no sum when a count is missing", () => {
    const heads = [head("api", 1, "main"), head("web", 1, "feat/export")];
    expect(said(rollupSentence("commits", 2, heads[0]!, heads))).toBe("2 new commits while 2 sessions ran in web-app");
    const bare = { ...heads[1]!, facts: { ...heads[1]!.facts, commits: null } };
    expect(said(rollupSentence("commits", 2, heads[0]!, [heads[0]!, bare]))).toBe("new commits while 2 sessions ran in web-app");
  });
});

describe("a task's closing note", () => {
  const done = (note: string | null) =>
    feedItem({ id: "t:4", at_ms: NOW - MIN, kind: "task_done", category: "pools", level: 0, subject: "Wire the export button", author: { kind: "agent", name: "builder-2", provider: null, folder: null, folder_label: null, desktop: false }, facts: { pool: "Release", note } });

  it("is quoted beside the story, in its agent's own words", () => {
    expect(storyText(story(done("CSV and JSON both covered.")))).toBe("In the Release pool, builder-2 finished the task Wire the export button.");
    expect(attachmentOf(done("CSV and JSON both covered."))).toEqual({ kind: "quote", text: "CSV and JSON both covered.", who: "builder-2's note" });
  });

  it("shows no empty quote when it left none", () => {
    expect(attachmentOf(done(null))).toBeNull();
    expect(attachmentOf(done("   "))).toBeNull();
  });
});
