/**
 * 0.5.5 J18 vitest — a Claude app conversation whose turns its tool
 * stopped at the weekly limit, as Home's feed draws it: one post that
 * says the stop as a state at L2 ("Limit reached", with Switch account…
 * and Wait), never "Finished; nothing waits on you", never the limit's
 * message quoted as its last reply, and its three stops one line.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedState } from "../lib/feed-state";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetSharedReads } from "../lib/shared-read";
import { WATCHES_CATALOGUE, made } from "../preview/watches";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = (() => {
  const morning = new Date();
  morning.setHours(10, 0, 0, 0);
  return morning.getTime();
})();
const MIN = 60_000;
const RESET = NOW + 3 * 24 * 3_600_000;
const CLAUDE_APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "work-max", desktop: true, turn_ends: true, app: "app:claude-app:work-max" } as const;
type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "continue", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 0, commands_failed: 0, tests: null, test_runs: 0, limit: { window: "weekly", resets_at_ms: RESET } };

const stop = (offset: number, level: number) =>
  feedItem({
    id: `c:acc-work:conv-1:${offset}`, at_ms: NOW - (60 - offset * 10) * MIN, kind: "finished", category: "finished", level, coalesce: "c:acc-work:conv-1",
    rollup: `v:finished:acc-work:-:L${level}`, rollup_window_ms: 2 * 3_600_000, scope: "f:acc-work", subject: "Release checks", author: CLAUDE_APP,
    facts: { cwd: "/w/api", turn: TURN }, target: { conversation_id: "conv-1", account_id: "acc-work" },
  });

function feed(open = vi.fn(() => true)) {
  render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open, review: vi.fn(), railOf: () => null }} running={0} />,
  );
  return open;
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"], now: NOW + MIN });
  forgetFeedState();
  forgetFeedLeans();
  forgetSharedReads();
  window.__AIJ_WATCH_VIEW__ = { watches: [], catalogue: { ...WATCHES_CATALOGUE }, made: (draft, id) => made(draft, id, { createdAgo: 0 }), calls: [] };
});
afterEach(() => {
  vi.useRealTimers();
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
  Reflect.deleteProperty(window, "__AIJ_WATCH_VIEW__");
});

describe("0.5.5 J18 — a conversation stopped at its weekly limit, on Home's feed", () => {
  it("is one L2 post that says the stop once, Limit reached, with Switch account… and Wait", async () => {
    Reflect.set(window, "__AIJ_FEED__", [stop(4, 2), stop(2, 1), stop(0, 1)]);
    const open = feed();
    const [card, ...more] = await screen.findAllByTestId("feed-card");
    expect(more).toHaveLength(0);
    expect(card!.dataset.level).toBe("2");
    const sentence = screen.getByTestId("feed-sentence").textContent ?? "";
    expect(sentence).toMatch(/^This morning, 3 turns on Release checks: stopped: hit its weekly limit \(resets .+\)\.$/u);
    expect(sentence).not.toMatch(/Finished|nothing waits|You've hit/u);
    // Its two later stops said the same: one line, counted.
    expect(screen.getAllByTestId("feed-followup")).toHaveLength(1);
    expect(screen.getByTestId("feed-followup-times").textContent).toBe(" (2 times)");
    // No last reply quoted: the stop is the story's.
    expect(card!.textContent).not.toMatch(/last reply/iu);
    expect(screen.getByTestId("feed-limit-state").textContent).toBe("Limit reached");
    fireEvent.click(screen.getByTestId("feed-limit-switch"));
    expect(open).toHaveBeenCalledWith(expect.objectContaining({ id: "c:acc-work:conv-1:4" }));
    expect(screen.getByTestId("feed-limit-wait").textContent).toContain("Wait");
  });

  it("an older stop the conversation carried on from offers no choice", async () => {
    Reflect.set(window, "__AIJ_FEED__", [stop(0, 1)]);
    feed();
    await screen.findAllByTestId("feed-card");
    expect(screen.queryByTestId("feed-limit-state")).toBeNull();
    // D-169: the post's head names the conversation; its words say the stop.
    expect(screen.getByTestId("feed-head-name").textContent).toBe("Release checks");
    expect(screen.getByTestId("feed-sentence").textContent).toMatch(/^Stopped: hit its weekly limit \(resets .+\)\.$/u);
  });
});
