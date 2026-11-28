/**
 * AJ-E805 R3 (idle CPU, 0.5.3): a feed post draws again only when what it
 * shows can have changed. The probe of the 0.5.3 build with ten sessions
 * at work counted about 12,000 component draws a minute on Home, a third of
 * them the feed's posts drawn again with each draw of Home (each list read,
 * each This Mac reading), showing what they showed before.
 *
 * Draws are counted through what a post calls once per draw: its author's
 * words (`postAuthor`). React's Profiler reports nothing here.
 */
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { cardsOf, keepCards, type FeedCard } from "../lib/feed-rollup";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import type { FeedItemInfo } from "../lib/ipc/feed";

const draws = vi.hoisted(() => ({ post: 0 }));
vi.mock("../lib/feed-story", async (original) => {
  const real = await original<typeof import("../lib/feed-story")>();
  return {
    ...real,
    postAuthor: (...args: Parameters<typeof real.postAuthor>) => {
      draws.post += 1;
      return real.postAuthor(...args);
    },
  };
});

const NOW = Date.now();
const MIN = 60_000;
const CLAUDE = { kind: "app", name: null, provider: "claude-code", folder: "acc-work", folder_label: "work-max", desktop: true } as const;
const done = (id: string, at: number): FeedItemInfo =>
  feedItem({ id, at_ms: at, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, subject: `Session ${id}`, author: CLAUDE, facts: { project: "web-app", project_id: "p-web" }, target: { session_id: id, project_id: "p-web" } });

/** HomeFeed as Home draws it: new handlers and facets on every draw. */
function feedAt(now: number) {
  return (
    <HomeFeed stacked={false} now={now} nameOf={NAME_OF} quiet onNewSession={() => undefined} onOpenApp={() => undefined} toReview={0} onReviewAll={() => undefined} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: () => true, review: () => undefined, railOf: () => null }} running={2} />
  );
}
const NAME_OF = () => null;

beforeEach(() => {
  forgetFeedState();
  forgetFeedLeans();
  forgetSharedReads();
  draws.post = 0;
});
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
});

describe("AJ-E805 R3 — a post draws only when what it shows changed", () => {
  it("Home drawing again with new handlers draws no post again; the clock does", async () => {
    Reflect.set(window, "__AIJ_FEED__", [done("a", NOW - 9 * MIN), done("b", NOW - 20 * MIN), done("c", NOW - 40 * MIN)]);
    const view = render(feedAt(NOW));
    expect(await screen.findAllByTestId("feed-card")).toHaveLength(3);
    const settled = draws.post;
    expect(settled).toBeGreaterThanOrEqual(3);
    // Home draws again (a list read, This Mac's reading): the same posts.
    for (let i = 0; i < 5; i++) act(() => view.rerender(feedAt(NOW)));
    expect(draws.post).toBe(settled);
    // The clock moves: each post says its time again.
    act(() => view.rerender(feedAt(NOW + MIN)));
    expect(draws.post).toBe(settled + 3);
  });

  it("keepCards keeps an equal card's identity and takes a changed one", () => {
    const kept = new Map<string, FeedCard>();
    const first = keepCards(kept, cardsOf([done("a", NOW - MIN), done("b", NOW - 2 * MIN)]));
    const again = keepCards(kept, cardsOf([done("a", NOW - MIN), done("b", NOW - 2 * MIN)]));
    expect(again[0]).toBe(first[0]);
    expect(again[1]).toBe(first[1]);
    const renamed = { ...done("b", NOW - 2 * MIN), subject: "Renamed" };
    const changed = keepCards(kept, cardsOf([done("a", NOW - MIN), renamed]));
    expect(changed[0]).toBe(first[0]);
    expect(changed[1]).not.toBe(first[1]);
    expect(changed[1]!.head.subject).toBe("Renamed");
    // Gone from the read, gone from what is kept.
    keepCards(kept, cardsOf([done("a", NOW - MIN)]));
    expect([...kept.keys()]).toEqual([first[0]!.key]);
  });
});
