/**
 * AJ-E3715 (the 0.5.9 NA1 lab): a day's repeats of one notice come
 * folded from the server ("Over now: your Mac is under memory pressure",
 * 9 times), so the post says the server's count, not how many items the
 * window holds, and its time runs from the first to the newest. A fold
 * read again with a newer notice is one post, its newest: never a
 * follow-up of itself.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import { foldedSentence, timesOf } from "../lib/feed-rollup";
import { said } from "../lib/feed-words";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const MIN = 60_000;
const LINE = "Over now: your Mac is under memory pressure";
const FOLD = "fold:tm:memory_pressure:L0@1";

/** The day's fold as the server tells it: at its newest notice. */
function fold(id: number, ago: number, times: number): FeedItemInfo {
  return feedItem({
    id: `n:${id}`, at_ms: NOW - ago * MIN, kind: "this_mac", category: "mac", level: 0, coalesce: FOLD,
    facts: { line: LINE, times, first_ms: NOW - 9 * 60 * MIN }, target: { page: "this_mac" },
  });
}

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={() => undefined} onOpenApp={() => undefined} toReview={0} onReviewAll={() => undefined} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: () => true, review: () => undefined, railOf: () => null }} />,
  );
}

beforeEach(() => {
  forgetFeedState();
  forgetFeedLeans();
  forgetSharedReads();
});
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
});

describe("AJ-E3715 — a day's repeats, folded on the server", () => {
  it("says the server's count and the time from the first to the newest", async () => {
    Reflect.set(window, "__AIJ_FEED__", [fold(40, 5, 9)]);
    feed();
    const sentence = await screen.findByTestId("feed-sentence");
    expect(sentence.textContent).toBe(`${LINE} (9 times)`);
    const post = sentence.closest<HTMLElement>("[data-testid='feed-card']");
    if (!post) throw new Error("no post around the sentence");
    expect(post.querySelector("time")?.textContent).toMatch(/–/u);
    expect(post.dataset.rolled).toBeUndefined();
  });

  it("an older read of the same fold is the same post, its newest: no follow-up, no second card", async () => {
    Reflect.set(window, "__AIJ_FEED__", [fold(41, 2, 10), fold(40, 5, 9)]);
    feed();
    const sentence = await screen.findByTestId("feed-sentence");
    expect(sentence.textContent).toBe(`${LINE} (10 times)`);
    expect(screen.getAllByTestId("feed-card")).toHaveLength(1);
    expect(screen.queryByTestId("feed-thread")).toBeNull();
  });

  it("a day with one notice says it once, with no count", () => {
    const one = fold(42, 1, 1);
    expect(timesOf(one)).toBe(1);
    expect(said(foldedSentence(one))).toBe(LINE);
    expect(said(foldedSentence(fold(43, 1, 3)))).toBe(`${LINE} (3 times)`);
    // Any other item stands for itself.
    expect(timesOf(feedItem({ id: "l:1", at_ms: NOW, kind: "finished", category: "finished" }))).toBe(1);
  });
});
