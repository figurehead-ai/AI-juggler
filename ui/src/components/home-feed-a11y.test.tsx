/**
 * AJ-E3707 — the feed's accessibility, as a keyboard and a screen reader
 * meet it (the WAI-ARIA APG feed pattern; WCAG 2.1.1, 2.4.3, 4.1.3):
 *
 * - R1 roles: `role="feed"` with `aria-busy`, every article of it (the
 *   away digest's too) with its place and `aria-setsize="-1"`, labelled
 *   by its author and sentence, described by its quote and facts; a
 *   rollup's Show all a disclosure (`aria-expanded`);
 * - R2 landmarks: the feed's section "Activity", the right column's aside
 *   "Apps and runway", the pinned zone's region "Needs you now";
 * - R3 keys: Page Down / Page Up and J / K move post by post, Enter opens,
 *   A runs the post's action, ⌃End / ⌃Home leave the feed, Tab walks the
 *   post's own controls, and focus never moves when posts arrive; a key
 *   move within 16 ms;
 * - R4 one polite announcement a batch ("3 new updates"), at most one per
 *   30 s, never one per post, and drawn without a render;
 * - R5 the fade stops under Reduce Motion (styles.css).
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import styles from "../styles.css?raw";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { useHomeKeys } from "../lib/use-home-keys";
import { ANNOUNCE_EVERY_MS, GATHER_MS } from "../lib/use-feed-stream";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const HOUR = 3_600_000;

/** `count` finished sessions, each its own post, from `from` back. */
function posts(count: number, from = NOW - 60_000, prefix = "p"): FeedItemInfo[] {
  return Array.from({ length: count }, (_, n) =>
    feedItem({ id: `${prefix}:${n}`, at_ms: from - n * 60_000, kind: "finished", category: "finished", level: 1, coalesce: `s:${prefix}${n}`, rollup: `v:finished:${prefix}${n}:-:L1`, rollup_window_ms: 2 * HOUR, scope: `f:${prefix}${n}`, subject: `Session ${prefix}${n}`, target: { session_id: `${prefix}${n}` } }),
  );
}

const seed = (items: FeedItemInfo[]) => Reflect.set(window, "__AIJ_FEED__", items);

/** The feed between two controls, with Home's keys (as Home holds it). */
function Harness({ open, review }: { open: (item: FeedItemInfo) => boolean; review: (id: string) => void }) {
  const restoreUntil = useRef(0);
  const keys = useHomeKeys({ busy: null, restoreUntil, onOpenSession: vi.fn(), onArchive: vi.fn() });
  // As Home holds its keys, on one box around the feed (listened to here as
  // the DOM delivers the keys; Home's own root takes them through React).
  const box = (node: HTMLDivElement | null) => {
    keys.attach(node);
    if (!node) return undefined;
    const down = (event: KeyboardEvent) => keys.onKeyDown(event);
    const focus = (event: FocusEvent) => keys.onFocus(event);
    node.addEventListener("keydown", down);
    node.addEventListener("focusin", focus);
    return () => {
      node.removeEventListener("keydown", down);
      node.removeEventListener("focusin", focus);
    };
  };
  return (
    <div ref={box}>
      <button type="button">Before</button>
      <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={() => null}
        facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open, review, railOf: () => null }} />
      <button type="button">After</button>
    </div>
  );
}

function feed() {
  const open = vi.fn(() => true);
  const review = vi.fn();
  const view = render(<Harness open={open} review={review} />);
  return { view, open, review };
}

/** The feed's articles, in order. */
const articles = () => Array.from(screen.getByRole("feed").querySelectorAll<HTMLElement>(":scope > article"));
/** The article holding focus now. */
const focusedPost = () => document.activeElement?.closest("article") ?? null;
/** The element holding focus, as an element (never null in these tests). */
const focused = (): HTMLElement => {
  const at = document.activeElement;
  if (!(at instanceof HTMLElement)) throw new Error("nothing has focus");
  return at;
};

/** IntersectionObserver that never sees anything (no auto paging). */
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
  Reflect.deleteProperty(window, "__AIJ_FEED__");
  Reflect.deleteProperty(window, "__AIJ_SUMMARY__");
  localStorage.clear();
});

describe("AJ-E3707 R1 — the feed pattern", () => {
  it("every article has its place, a set size of -1, a label and a description that exist; the feed says when it is busy", async () => {
    // Away from 5 h ago until Home opened 30 min ago: the away digest is an article of the feed too.
    Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: NOW - 5 * HOUR, generated_ms: NOW - HOUR / 2, default_window: false, rows: [], counts: {}, leftovers: 0 });
    const single = (id: string, ms: number) => posts(1, ms, id)[0]!;
    seed([single("back", NOW - 10 * 60_000), single("away1", NOW - 2 * HOUR), single("away2", NOW - 3 * HOUR), single("old", NOW - 6 * HOUR)]);
    feed();
    const list = await screen.findByRole("feed", { name: "Activity" });
    await screen.findByTestId("feed-away");
    expect(list.getAttribute("aria-busy")).toBe("false");
    const all = articles();
    expect(all.length).toBe(3);
    expect(all.map((one) => one.getAttribute("aria-posinset"))).toEqual(["1", "2", "3"]);
    expect(all.every((one) => one.getAttribute("aria-setsize") === "-1")).toBe(true);
    for (const post of screen.getAllByTestId("feed-card")) {
      const ids = [...(post.getAttribute("aria-labelledby") ?? "").split(" "), ...(post.getAttribute("aria-describedby") ?? "").split(" ")];
      expect(ids).toHaveLength(3);
      for (const id of ids) expect(document.getElementById(id), id).toBeTruthy();
      // Labelled by its author and sentence: its name holds the sentence.
      expect(document.getElementById(ids[1]!)!.textContent).not.toBe("");
    }
    // The away digest is named by what happened while away.
    expect(screen.getByTestId("feed-away").getAttribute("aria-label")).toMatch(/^While you were away/);
  });

  it("a rollup is an article whose Show all is a disclosure", async () => {
    // Six that finished in one place within the window: one rolled-up post.
    seed(posts(6).map((one) => ({ ...one, rollup: "v:finished:here:-:L1", scope: "f:here" })));
    feed();
    const all = await screen.findByTestId("feed-rollup-all");
    expect(all.closest("article")?.getAttribute("aria-posinset")).toBe("1");
    expect(all.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(all);
    expect(all.getAttribute("aria-expanded")).toBe("true");
  });
});

describe("AJ-E3707 R3 — keys", () => {
  it("Page Down and Page Up move post by post, J and K too; within 16 ms", async () => {
    seed(posts(4));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(4));
    fireEvent.keyDown(document.body, { key: "j" });
    expect(focusedPost()).toBe(articles()[0]);
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    expect(focusedPost()).toBe(articles()[1]);
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    expect(focusedPost()).toBe(articles()[2]);
    fireEvent.keyDown(document.activeElement!, { key: "PageUp" });
    expect(focusedPost()).toBe(articles()[1]);
    fireEvent.keyDown(document.activeElement!, { key: "j" });
    expect(focusedPost()).toBe(articles()[2]);
    fireEvent.keyDown(document.activeElement!, { key: "k" });
    expect(focusedPost()).toBe(articles()[1]);
    // The last post: Page Down stays on it.
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    expect(focusedPost()).toBe(articles()[3]);
    // The budget: a key move in 16 ms or less (the best of ten).
    let best = Number.POSITIVE_INFINITY;
    for (let i = 0; i < 10; i += 1) {
      const start = performance.now();
      fireEvent.keyDown(document.activeElement!, { key: i % 2 ? "PageDown" : "PageUp" });
      best = Math.min(best, performance.now() - start);
    }
    expect(best).toBeLessThanOrEqual(16);
  });

  it("⌃End leaves the feed for what comes after it, ⌃Home for what comes before it", async () => {
    seed(posts(3));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    fireEvent.keyDown(document.body, { key: "j" });
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    fireEvent.keyDown(document.activeElement!, { key: "End", ctrlKey: true });
    expect(document.activeElement?.textContent).toBe("After");
    focused().blur();
    fireEvent.keyDown(document.body, { key: "j" });
    const feedNode = screen.getByRole("feed");
    expect(feedNode.contains(document.activeElement)).toBe(true);
    fireEvent.keyDown(document.activeElement!, { key: "Home", ctrlKey: true });
    // The last control before the feed (its filters', else Before).
    expect(feedNode.contains(document.activeElement)).toBe(false);
    expect(feedNode.compareDocumentPosition(document.activeElement!) & Node.DOCUMENT_POSITION_PRECEDING).toBeTruthy();
    // Outside the feed the keys are not the feed's: Page Down does nothing here.
    const before = document.activeElement;
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    expect(document.activeElement).toBe(before);
  });

  it("Enter opens the post, A runs its action (Mark reviewed), Tab walks its own controls", async () => {
    seed(posts(2));
    const { open, review } = feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
    const user = userEvent.setup();
    fireEvent.keyDown(document.body, { key: "j" });
    const row = focused();
    expect(row.hasAttribute("data-home-row")).toBe(true);
    await user.keyboard("{Enter}");
    expect(open).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(document.activeElement!, { key: "a" });
    expect(review).toHaveBeenCalledWith("p0");
    // Tab: from the post's first control, the next is the same post's.
    const post = row.closest("article")!;
    const own = Array.from(post.querySelectorAll<HTMLElement>("button:not([disabled]), a[href], [tabindex='0']"));
    expect(own.length).toBeGreaterThan(1);
    own[0]!.focus();
    await user.tab();
    expect(post.contains(document.activeElement)).toBe(true);
  });

  it("focus never moves when posts arrive", async () => {
    seed(posts(3));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    fireEvent.keyDown(document.body, { key: "j" });
    fireEvent.keyDown(document.activeElement!, { key: "PageDown" });
    const held = document.activeElement;
    const heldPost = focusedPost();
    seed([...posts(2, Date.now() + 60_000, "new"), ...posts(3)]);
    const { refreshPaged } = await import("../lib/paged");
    await act(async () => refreshPaged("home-feed:"));
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(5));
    expect(document.activeElement).toBe(held);
    expect(held?.isConnected).toBe(true);
    expect(focusedPost()).toBe(heldPost);
  });
});

describe("AJ-E3707 R4 — one batched announcement", () => {
  it("says new posts once a batch, politely, at most once in 30 s, never one per post, written straight into its live region", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ["setTimeout", "clearTimeout", "Date"] });
    seed(posts(3));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    const live = screen.getByTestId("feed-announce");
    expect(live.getAttribute("aria-live")).toBe("polite");
    const said: string[] = [];
    const watch = new MutationObserver(() => said.push(live.textContent ?? ""));
    watch.observe(live, { childList: true, characterData: true, subtree: true });
    const { refreshPaged } = await import("../lib/paged");
    let current = posts(3);
    const arrive = async (n: number, prefix: string) => {
      const now = Date.now();
      const fresh = posts(n, now, prefix).map((one, i) => ({ ...one, at_ms: now + 1_000 + (n - i) * 1_000 }));
      current = [...fresh, ...current];
      seed(current);
      await act(async () => refreshPaged("home-feed:"));
    };
    // Three arrive one by one in a burst: said once, as three.
    await arrive(1, "a");
    await arrive(1, "b");
    await arrive(1, "c");
    expect(said).toEqual([]);
    await act(async () => vi.advanceTimersByTime(GATHER_MS + 10));
    expect(said).toEqual(["3 new updates"]);
    // Two more inside the 30 s: nothing until the 30 s are up, then once.
    await arrive(2, "d");
    await act(async () => vi.advanceTimersByTime(GATHER_MS + 10));
    expect(said).toHaveLength(1);
    await act(async () => vi.advanceTimersByTime(ANNOUNCE_EVERY_MS));
    expect(said).toEqual(["3 new updates", "2 new updates"]);
    watch.disconnect();
  });
});

describe("AJ-E3707 R5 — Reduce Motion", () => {
  it("stops the feed's fade and every transition when Reduce Motion is on", () => {
    const reduced = styles.slice(styles.indexOf("@media (prefers-reduced-motion: reduce)"));
    const block = reduced.slice(0, reduced.indexOf("\n}\n") + 2);
    expect(block).toMatch(/transition:\s*none\s*!important/);
    expect(block).toMatch(/\.feed-fresh[^{]*\{\s*animation:\s*none\s*!important/);
    // The fade runs once, never loops.
    expect(styles).toMatch(/\.feed-fresh\s*\{\s*animation:\s*feed-fresh 600ms ease-out 1;/);
  });
});

describe("AJ-E3707 R2 — landmarks", () => {
  it("Home names its columns: Activity, Apps and runway, and Needs you now", async () => {
    vi.doMock("./TerminalView", () => ({ TerminalView: () => <div /> }));
    localStorage.setItem("aij.onboarding.dismissed", "1");
    sessionStorage.setItem("aij.ready.skipped", "1");
    window.matchMedia ??= ((query: string) =>
      ({ matches: false, media: query, onchange: null, addListener() {}, removeListener() {}, addEventListener() {}, removeEventListener() {}, dispatchEvent: () => false }) as MediaQueryList);
    seed(posts(3));
    const { default: App } = await import("../App");
    const view = render(<App />);
    await view.findByTestId("home-heading");
    expect(await view.findByRole("region", { name: "Activity" })).toBeTruthy();
    expect(view.getByRole("complementary", { name: "Apps and runway" })).toBeTruthy();
    await waitFor(() => expect(view.getByRole("region", { name: /^Needs you now/ })).toBeTruthy());
    expect(await within(view.getByRole("region", { name: "Activity" })).findByRole("feed", { name: "Activity" })).toBeTruthy();
    sessionStorage.clear();
  });
});
