/**
 * AJ-E3831 (D-154) vitest — a finished turn's AI summary on its feed
 * post: only while its Beta runs ("AI summaries in the feed"), only for a
 * turn the job covers; tagged AI with whose it is (D-157: never Beta), the agent's
 * own words one tap away, "This is wrong" kept on this Mac; a refused
 * draft shows the agent's words in the line's place; off, nothing shows.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedState } from "../lib/feed-state";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetSharedReads } from "../lib/shared-read";
import type { AiJobInfo } from "../lib/ipc/ai";
import type { FeedItemInfo } from "../lib/ipc/feed";
import { FEED_LINE, type FeedLineInfo } from "../lib/ipc/feed-line";

const NOW = Date.now();
const CLI = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "Work Max", desktop: false } as const;

const job = (over: Partial<AiJobInfo>): AiJobInfo => ({
  job: "feed", state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: null, pick: null, covers: ["claude-code", "codex"], ...over,
});
const done = (id: string, over: Partial<FeedItemInfo> = {}) =>
  feedItem({ id, at_ms: NOW - 240_000, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, subject: `Session ${id}`, author: CLI, facts: { project: "shop-api" }, target: { session_id: id }, ...over });
const SHOWN: FeedLineInfo = {
  state: "shown", turn: "t1", line: "Partly done: added the priority option · open: calendar sync · 6 tests pass", excerpt: "Two of the three are done, and the 6 tests pass.", model: "Apple's on-device model",
};

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={() => undefined} onOpenApp={() => undefined} toReview={0} onReviewAll={() => undefined} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: () => true, review: () => undefined, railOf: () => null }} running={0} />,
  );
}

beforeEach(() => {
  forgetFeedState();
  forgetFeedLeans();
  forgetSharedReads();
});
afterEach(() => {
  cleanup();
  for (const key of ["__AIJ_FEED__", "__AIJ_FEED_LINES__", "__AIJ_FEED_LINE_WRONG__", "__AIJ_AI_JOBS__"]) Reflect.deleteProperty(window, key);
});

describe("AJ-E3831 — the feed's AI summary on a finished turn's post", () => {
  it("shows the line with no AI tag (D-157: never Beta), the agent's words and the model one tap away, and keeps 'This is wrong'", async () => {
    Reflect.set(window, "__AIJ_FEED__", [done("s1")]);
    window.__AIJ_AI_JOBS__ = [job({})];
    window.__AIJ_FEED_LINES__ = { s1: SHOWN };
    feed();
    expect((await screen.findByTestId("feed-summary-line")).textContent).toBe(SHOWN.line);
    const summary = screen.getByTestId("feed-summary");
    // D-172: nothing about the model on the card's face (no "Summary by",
    // no AI label, no model name); it is information inside Show its words.
    expect(screen.queryByTestId("feed-summary-model")).toBeNull();
    expect(summary.textContent).not.toContain("Apple's on-device model");
    expect(summary.textContent).not.toMatch(/Summary by|Written by AI/u);
    expect(summary.textContent).not.toContain("Beta");
    expect(within(summary).queryByText("AI")).toBeNull();
    expect(summary.textContent).toContain("This is wrong");
    expect(screen.queryByTestId("feed-summary-words")).toBeNull();
    fireEvent.click(screen.getByTestId("feed-summary-words-toggle"));
    expect(screen.getByTestId("feed-summary-words").textContent).toContain(SHOWN.excerpt!);
    const model = screen.getByTestId("feed-summary-model");
    expect(model.textContent).toBe("Apple's on-device model, on this Mac.");
    // J35: the model goes with the summary line, above the agent's words,
    // never under the quote (where it read as the quote's author).
    const words = screen.getByTestId("feed-summary-words");
    expect(words.contains(model)).toBe(false);
    expect(model.compareDocumentPosition(words) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    fireEvent.click(screen.getByTestId("feed-summary-wrong"));
    await waitFor(() => expect(window.__AIJ_FEED_LINE_WRONG__).toEqual(["t1"]));
    expect(screen.getByTestId("feed-summary-wrong-kept")).toBeTruthy();
  });

  it("shows the agent's own words when every draft was refused", async () => {
    Reflect.set(window, "__AIJ_FEED__", [done("s1")]);
    window.__AIJ_AI_JOBS__ = [job({})];
    window.__AIJ_FEED_LINES__ = { s1: { ...SHOWN, state: "plain", line: null, model: null } };
    feed();
    expect((await screen.findByTestId("feed-summary-plain")).textContent).toContain(SHOWN.excerpt!);
    expect(screen.queryByTestId("feed-summary-line")).toBeNull();
  });

  it("ADR-0041 §6 (amended): a line still being written shows the agent's words, then the line when it lands", async () => {
    Reflect.set(window, "__AIJ_FEED__", [done("s1")]);
    window.__AIJ_AI_JOBS__ = [job({})];
    window.__AIJ_FEED_LINES__ = { s1: { ...SHOWN, state: "waiting", line: null, model: null } };
    feed();
    expect((await screen.findByTestId("feed-summary-plain")).textContent).toContain(SHOWN.excerpt!);
    // Another turn's line lands: nothing changes here.
    act(() => void window.dispatchEvent(new CustomEvent(FEED_LINE, { detail: { ...SHOWN, turn: "t2" } })));
    expect(screen.queryByTestId("feed-summary-line")).toBeNull();
    // This turn's line lands.
    act(() => void window.dispatchEvent(new CustomEvent(FEED_LINE, { detail: SHOWN })));
    expect((await screen.findByTestId("feed-summary-line")).textContent).toBe(SHOWN.line);
    expect(screen.queryByTestId("feed-summary-plain")).toBeNull();
  });

  it("shows nothing with its Beta off, or for a turn it doesn't cover", async () => {
    Reflect.set(window, "__AIJ_FEED__", [done("s1"), done("s2", { author: { ...CLI, provider: "kiro" } })]);
    window.__AIJ_AI_JOBS__ = [job({ state: "beta_off", beta_on: false })];
    window.__AIJ_FEED_LINES__ = { s1: SHOWN, s2: SHOWN };
    feed();
    await screen.findAllByTestId("feed-card");
    expect(screen.queryByTestId("feed-summary")).toBeNull();
    cleanup();
    forgetSharedReads();
    window.__AIJ_AI_JOBS__ = [job({})];
    Reflect.set(window, "__AIJ_FEED__", [done("s2", { author: { ...CLI, provider: "kiro" } })]);
    feed();
    await screen.findAllByTestId("feed-card");
    expect(screen.queryByTestId("feed-summary")).toBeNull();
    expect(screen.queryByTestId("feed-summary-probe")).toBeNull();
  });

  it("AJ-E3705 Part B (D-157): with an engine, the AI line takes the lead's place and code keeps the facts and the status; without one, the stand-up template; neither says a banned phrase", async () => {
    const turn = { request: "Make it read ISO week dates", excerpt: "Rewrote the date parser.", question: null, said: "I rewrote the date parser so it reads ISO week dates.", not_done: null, failed_command: null, tests_count: 92, tools: [], commands: 1, commands_failed: 0, tests: "passed", test_runs: 1 };
    const parser = done("c9", {
      coalesce: "c:acc-work:c9", subject: "Date parser", author: { ...CLI, desktop: true, turn_ends: true },
      facts: { ...feedItem({ id: "", at_ms: 0, kind: "", category: "" }).facts, project: "api", turn, changes: { turn: "t9", files: 4, names: [], added: 118, removed: 41 } },
      target: { session_id: null, account_id: "acc-work", conversation_id: "c9", project_id: null, page: null, task_id: null, pool_id: null, thread_id: null },
    });
    const bannedIn = (text: string) => /\bworked on\b|\bwas active\b|\bactivity in\b|\bwas busy\b/iu.test(text);
    Reflect.set(window, "__AIJ_FEED__", [parser]);
    window.__AIJ_AI_JOBS__ = [job({})];
    window.__AIJ_FEED_LINES__ = { c9: { ...SHOWN, line: "Done: the parser reads ISO week dates" } };
    feed();
    expect((await screen.findByTestId("feed-summary-line")).textContent).toBe("Done: the parser reads ISO week dates");
    const withAi = screen.getByTestId("feed-sentence").textContent ?? "";
    expect(withAi).toContain("4 files changed, and all 92 tests pass.");
    expect(withAi).toContain("Finished; nothing waits on you.");
    expect(withAi).not.toContain("Rewrote the date parser");
    expect(bannedIn(withAi)).toBe(false);
    expect(screen.getByTestId("feed-summary-words-toggle")).toBeTruthy();
    expect(screen.getByTestId("feed-summary-wrong")).toBeTruthy();
    expect(screen.getAllByTestId("feed-summary-line")).toHaveLength(1);
    cleanup();
    forgetSharedReads();
    // A refused draft, or no engine: the stand-up template.
    for (const jobs of [[job({})], [job({ state: "no_engine", why: "not_this_computer" })]]) {
      window.__AIJ_AI_JOBS__ = jobs;
      window.__AIJ_FEED_LINES__ = { c9: { ...SHOWN, state: "plain", line: null, model: null } };
      Reflect.set(window, "__AIJ_FEED__", [parser]);
      feed();
      await screen.findAllByTestId("feed-card");
      const template = screen.getByTestId("feed-sentence").textContent ?? "";
      expect(template).toBe("Rewrote the date parser so it reads ISO week dates. 4 files changed, and all 92 tests pass. Finished; nothing waits on you.");
      // D-169: the title the lead said is the head's name.
      expect(screen.getByTestId("feed-head-name").textContent).toBe("Date parser");
      expect(bannedIn(template)).toBe(false);
      cleanup();
      forgetSharedReads();
    }
  });

  it("AJ-E3705: a Claude app post asks for its summary when its turn ends are seen, and one whose aren't asks nothing", async () => {
    const APP = { ...CLI, desktop: true };
    const conversation = (id: string, seen: boolean) =>
      done(id, { coalesce: `c:acc-work:${id}`, author: seen ? { ...APP, turn_ends: true } : APP, target: { session_id: null, account_id: "acc-work", conversation_id: id, project_id: null, page: null, task_id: null, pool_id: null, thread_id: null } });
    Reflect.set(window, "__AIJ_FEED__", [conversation("c1", true)]);
    window.__AIJ_AI_JOBS__ = [job({})];
    window.__AIJ_FEED_LINES__ = { c1: SHOWN, c2: SHOWN };
    feed();
    expect((await screen.findByTestId("feed-summary-line")).textContent).toBe(SHOWN.line);
    cleanup();
    forgetSharedReads();
    window.__AIJ_AI_JOBS__ = [job({})];
    Reflect.set(window, "__AIJ_FEED__", [conversation("c2", false)]);
    feed();
    await screen.findAllByTestId("feed-card");
    expect(screen.queryByTestId("feed-summary")).toBeNull();
    expect(screen.queryByTestId("feed-summary-probe")).toBeNull();
  });
});
