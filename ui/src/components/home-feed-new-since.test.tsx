/**
 * 0.5.7 (D-177) vitest — what's new in Home's feed: no unread dot on any
 * post; one quiet "New since 2:41 PM" line right after the last post
 * newer than the newest one seen, before the first seen one; the posts
 * above it still say ", unread" to a screen reader; no line when nothing
 * is new, when nothing seen is below, or beside the away digest; the line
 * keeps its place for the visit and moves on the next once the feed was
 * in front 10 s.
 */
import { act, cleanup, render, renderHook, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { readHorizon } from "../lib/feed-state";
import { newRun, newSinceWords, SEEN_AFTER_MS, useNewSince } from "../lib/feed-new-since";
import { clock } from "../lib/time-words";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const MIN = 60_000;
const HOUR = 60 * MIN;

/** `count` finished sessions a minute apart, newest first, each its own card. */
function many(count: number): FeedItemInfo[] {
  return Array.from({ length: count }, (_, n) =>
    feedItem({ id: `l:${n}`, at_ms: NOW - (n + 1) * MIN, kind: "finished", category: "finished", level: 1, coalesce: `s:${n}`, rollup: `v:finished:f${n}:-:L1`, rollup_window_ms: 2 * HOUR, scope: `f:f${n}`, subject: `Session ${n}`, target: { session_id: `s${n}` } }),
  );
}

const seed = (items: FeedItemInfo[]) => Reflect.set(window, "__AIJ_FEED__", items);

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: vi.fn(() => true), review: vi.fn(), railOf: () => null }} />,
  );
}

const before = (a: Node, b: Node) => Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
const saysUnread = (card: HTMLElement) => /, unread/.test(card.textContent ?? "");

/** IntersectionObserver that sees nothing (the away digest isn't marked seen). */
class SeeNone implements IntersectionObserver {
  readonly root = null;
  readonly rootMargin = "0px";
  readonly scrollMargin = "0px";
  readonly thresholds: readonly number[] = [0];
  observe(): void {}
  disconnect(): void {}
  unobserve(): void {}
  takeRecords(): IntersectionObserverEntry[] {
    return [];
  }
}

beforeEach(() => vi.stubGlobal("IntersectionObserver", SeeNone));
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  Reflect.deleteProperty(window, "__AIJ_SUMMARY__");
});

describe("0.5.7 — what's new in Home's feed is one line, not a dot a post", () => {
  it("draws no dot on any post, and one line after the last new post, before the first seen one", async () => {
    // Seen up to 2½ min ago: the posts 1 and 2 min old are new.
    readHorizon(NOW - 2.5 * MIN);
    seed(many(5));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(5));
    const cards = screen.getAllByTestId("feed-card");
    // No dot, on any post: nothing drawn in the gutter before the logo.
    expect(document.querySelector("[data-testid='feed-unread']")).toBeNull();
    for (const card of cards) expect(card.querySelectorAll(":scope > span.rounded-full")).toHaveLength(0);
    // One line, in the day label's look, between the second and third posts.
    const lines = screen.getAllByTestId("feed-new-since");
    expect(lines).toHaveLength(1);
    const line = lines[0]!;
    expect(line.className).toContain("section-label");
    expect(line.getAttribute("aria-hidden")).toBe("true");
    expect(line.textContent).toBe(`↑${newSinceWords(NOW - 2.5 * MIN, NOW)}`);
    expect(line.textContent).toContain(`New since ${clock(NOW - 2.5 * MIN)}`);
    expect(cards.map((card) => card.getAttribute("data-feed-ids"))).toEqual(["l:0", "l:1", "l:2", "l:3", "l:4"]);
    expect(before(cards[1]!, line)).toBe(true);
    expect(before(line, cards[2]!)).toBe(true);
    // The same day goes on under the line: its label isn't said again.
    const days = screen.queryAllByTestId("feed-day");
    const next = line.nextElementSibling;
    if (next?.getAttribute("data-testid") === "feed-day") expect(next.textContent).not.toBe(days.filter((day) => before(day, line)).at(-1)?.textContent);
    // Screen readers still hear ", unread" on the posts above the line only.
    expect(cards.map(saysUnread)).toEqual([true, true, false, false, false]);
  });

  it("draws no line when every post was seen", async () => {
    readHorizon(NOW);
    seed(many(4));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(4));
    expect(screen.queryByTestId("feed-new-since")).toBeNull();
    expect(screen.getAllByTestId("feed-card").some(saysUnread)).toBe(false);
  });

  it("draws no line when every post is new (nothing seen under it yet)", async () => {
    readHorizon(NOW - HOUR);
    seed(many(3));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    expect(screen.queryByTestId("feed-new-since")).toBeNull();
    expect(screen.getAllByTestId("feed-card").every(saysUnread)).toBe(true);
  });

  it("draws no line beside the away digest: its line is the boundary then", async () => {
    readHorizon(NOW - 6 * HOUR);
    Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: NOW - 5 * HOUR, generated_ms: NOW - HOUR / 2, default_window: false, rows: [], counts: {}, leftovers: 0 });
    const at = (id: string, ms: number) => ({ ...many(1)[0]!, id, at_ms: ms, coalesce: `s:${id}`, rollup: null, subject: id });
    seed([at("back", NOW - 10 * MIN), at("away-1", NOW - 2 * HOUR), at("old", NOW - 7 * HOUR)]);
    feed();
    await screen.findByTestId("feed-away");
    expect(screen.queryByTestId("feed-new-since")).toBeNull();
  });

  it("the new posts are the run the feed starts with", () => {
    const card = (key: string, at: number) => ({ key, head: { at_ms: at } });
    expect([...newRun([card("a", 30), card("b", 20), card("c", 10)], 15)]).toEqual(["a", "b"]);
    expect([...newRun([card("a", 10), card("b", 20)], 15)]).toEqual([]);
    expect(newSinceWords(NOW - 5 * MIN, NOW)).toBe(new Date(NOW - 5 * MIN).toDateString() === new Date(NOW).toDateString() ? `New since ${clock(NOW - 5 * MIN)}` : `New since yesterday ${clock(NOW - 5 * MIN)}`);
  });

  it("keeps its place for the visit; once the feed was in front 10 s, the next visit moves it", () => {
    vi.useFakeTimers({ now: NOW });
    readHorizon(NOW - HOUR);
    const shown = many(2);
    const { result } = renderHook(() => useNewSince(NOW, shown));
    expect(result.current[0]).toBe(NOW - HOUR);
    act(() => {
      vi.advanceTimersByTime(SEEN_AFTER_MS - 1);
    });
    expect(readHorizon(NOW)).toBe(NOW - HOUR);
    act(() => {
      vi.advanceTimersByTime(1);
    });
    // Seen up to the newest post shown; this visit's line stays put.
    expect(readHorizon(NOW)).toBe(NOW - MIN);
    expect(result.current[0]).toBe(NOW - HOUR);
    // The window back in front: a new visit, the line at its new place.
    act(() => void document.dispatchEvent(new Event("visibilitychange")));
    expect(result.current[0]).toBe(NOW - MIN);
  });
});
