/**
 * AJ-E3702's small rows left open by the 2026-11-18 manifest, proven on
 * the feed as built (D-118, with AJ-E3713's story posts):
 *
 * - R5: the away digest lists the three most important things (broken
 *   first, then the newest), Show all opens the rest in place;
 * - R5, R9: the away boundary moves once Home has been in front 10 s with
 *   the digest on screen (never before, never while the window is hidden);
 * - R8: six skeleton rows while the first page is read with no cache; the
 *   live page replaces the cached one without moving the reader's scroll;
 * - R10: a post's exact time is its tooltip and its spoken name, and its
 *   words move with the app's clock (it ticks every 15 s, so at least
 *   once a minute);
 * - R6: a post that arrives while the feed is open fades in once, over
 *   600 ms (`.feed-fresh`; none under Reduce Motion: attention-tokens);
 * - R7 (as AJ-E3713 R5 keeps it): "Showing:" picks one App, Account,
 *   project or pool, the ones the feed shows most first, then All, with
 *   search past 8 (the pickers rule).
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { HomeFeedFilters } from "./HomeFeedFilters";
import { scopeOf } from "../lib/ipc/pools";
import { account, project, subscription } from "../test/fixtures";
import type { PoolInfo } from "../types/generated/PoolInfo";
import { feedItem } from "../preview/feed";
import { keepFirst, keptFilters } from "../lib/feed-state";
import { exactWhen } from "../lib/feed-words";
import { CLOCK_EVERY_MS } from "../lib/clock";
import { refreshPaged } from "../lib/paged";
import styles from "../styles.css?raw";
import * as park from "../lib/ipc/park";
import * as feedIpc from "../lib/ipc/feed";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const HOUR = 3_600_000;

function finished(id: string, at: number, over: Partial<FeedItemInfo> = {}): FeedItemInfo {
  return { ...feedItem({ id, at_ms: at, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, rollup: null, scope: `f:${id}`, subject: id, target: { session_id: id } }), ...over };
}

/** When SeeAll told each node it is on screen. */
const delivered = new Map<Element, number>();

/** IntersectionObserver that sees every node at once. */
class SeeAll implements IntersectionObserver {
  readonly root = null;
  readonly rootMargin = "0px";
  readonly scrollMargin = "0px";
  readonly thresholds: readonly number[] = [0];
  constructor(private readonly callback: IntersectionObserverCallback) {}
  observe(node: Element): void {
    const box = node.getBoundingClientRect();
    const entry: IntersectionObserverEntry = { boundingClientRect: box, intersectionRatio: 1, intersectionRect: box, isIntersecting: true, rootBounds: null, target: node, time: 0 };
    queueMicrotask(() => {
      this.callback([entry], this);
      // When each node was seen, on the test's clock (H13: the digest's
      // timer starts here, not when the test finds the node).
      delivered.set(node, Date.now());
    });
  }
  disconnect(): void {}
  unobserve(): void {}
  takeRecords(): IntersectionObserverEntry[] {
    return [];
  }
}

function feed({ now = NOW, scroller = () => null as HTMLElement | null } = {}) {
  const element = (at: number) => (
    <HomeFeed stacked={false} now={at} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={scroller}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: vi.fn(() => true), review: vi.fn(), railOf: () => null }} />
  );
  const view = render(element(now));
  return { ...view, at: (later: number) => view.rerender(element(later)) };
}

/** Away from 6 h ago until Home opened just now. */
const away = () => Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: NOW - 6 * HOUR, generated_ms: NOW, default_window: false, rows: [], counts: {}, leftovers: 0 });

beforeEach(() => {
  delivered.clear();
  vi.stubGlobal("IntersectionObserver", SeeAll);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  localStorage.clear();
  for (const seam of ["__AIJ_FEED__", "__AIJ_FEED_CALLS__", "__AIJ_SUMMARY__"]) Reflect.deleteProperty(window, seam);
});

describe("R5 — the away digest's three, then Show all", () => {
  it("lists the three most important while away, grouped: what needs you, then the rest, oldest first in each; Show all opens all five in place", async () => {
    away();
    Reflect.set(window, "__AIJ_FEED__", [
      finished("a1", NOW - 1 * HOUR),
      finished("a2", NOW - 2 * HOUR),
      finished("broke", NOW - 4 * HOUR, { kind: "failed", category: "failed", level: 3 }),
      finished("a3", NOW - 3 * HOUR),
      finished("a4", NOW - 5 * HOUR),
    ]);
    feed();
    const digest = await screen.findByTestId("feed-digest");
    const ids = () => within(digest).getAllByTestId("feed-digest-item").map((item) => item.getAttribute("data-feed-ids"));
    // The three chosen (broken first, then the newest), drawn grouped
    // under their headings, oldest first (AJ-E3870, 0.5.10).
    expect(ids()).toEqual(["broke", "a2", "a1"]);
    expect(within(digest).getAllByTestId("feed-digest-group-label").map((label) => label.textContent)).toEqual(["Needs you", "Also while you were away"]);
    expect(within(digest).getByRole("list", { name: "Needs you" })).toBeTruthy();
    const all = within(digest).getByTestId("feed-digest-all");
    expect(all.textContent).toBe("Show all 5");
    expect(all.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(all);
    expect(ids()).toEqual(["broke", "a4", "a3", "a2", "a1"]);
    expect(all.getAttribute("aria-expanded")).toBe("true");
    expect(all.textContent).toBe("Show fewer");
  });
});

describe("R5, R9 — the away boundary moves after 10 s in front with the digest on screen", () => {
  async function digest() {
    away();
    Reflect.set(window, "__AIJ_FEED__", [finished("a1", NOW - HOUR), finished("a2", NOW - 2 * HOUR)]);
    const seen = vi.spyOn(park, "overnightSummarySeen").mockResolvedValue(undefined);
    // The digest's timer starts as it comes on screen: the clock is ours
    // from the start (it still runs, so the reads land).
    vi.useFakeTimers({ shouldAdvanceTime: true });
    feed();
    const box = await screen.findByTestId("feed-digest");
    // 0.5.3 H13: under a busy full run React's effect (and so the observer
    // and the 10 s timer) could run only after the first advance, 8 s late.
    // Wait until the digest was seen, then count from that moment.
    await waitFor(() => expect(delivered.has(box)).toBe(true));
    const from = delivered.get(box) ?? Date.now();
    const to = (after: number) =>
      act(async () => {
        vi.advanceTimersByTime(Math.max(0, from + after - Date.now()));
      });
    return { seen, to };
  }

  it("never before 10 s, then once, and Mark all seen says Seen", async () => {
    const { seen, to } = await digest();
    await to(8_000);
    expect(seen).not.toHaveBeenCalled();
    await to(11_000);
    expect(seen).toHaveBeenCalledOnce();
    expect(screen.getByTestId("feed-digest-seen").textContent).toBe("Seen");
    await act(async () => {
      vi.advanceTimersByTime(60_000);
    });
    expect(seen).toHaveBeenCalledOnce();
  });

  it("not while the window is hidden", async () => {
    vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    const { seen, to } = await digest();
    await to(30_000);
    expect(seen).not.toHaveBeenCalled();
    expect(screen.getByTestId("feed-digest-seen").textContent).toBe("Mark all seen");
  });
});

describe("R8 — the first page's skeleton, and the cache replaced in place", () => {
  it("draws six skeleton rows while the first page is read with nothing cached", async () => {
    let answer: (() => void) | null = null;
    vi.spyOn(feedIpc, "feedPage").mockImplementation(
      () =>
        new Promise((resolve) => {
          answer = () => resolve({ items: [finished("live", NOW - 60_000)], next_cursor: null, total: null });
        }),
    );
    feed();
    const skeleton = screen.getByTestId("feed-skeleton");
    expect(skeleton.children).toHaveLength(6);
    expect(skeleton.getAttribute("aria-hidden")).toBe("true");
    await act(async () => answer?.());
    await waitFor(() => expect(screen.queryByTestId("feed-skeleton")).toBeNull());
    expect(screen.getAllByTestId("feed-card")).toHaveLength(1);
  });

  it("replaces the cached first page with the live one and never moves the reader's place", async () => {
    Reflect.set(window, "__AIJ_FEED__", [finished("live-1", NOW - 60_000), finished("live-2", NOW - 120_000)]);
    keepFirst(`home-feed:${JSON.stringify(keptFilters())}`, { items: [finished("cached", NOW - 10 * HOUR, { subject: "From last time" })], next_cursor: null, total: null });
    const box = document.createElement("div");
    document.body.append(box);
    box.scrollTop = 240;
    const scrolls = vi.fn();
    box.addEventListener("scroll", scrolls);
    const scrollTo = vi.fn();
    box.scrollTo = scrollTo;
    feed({ scroller: () => box });
    // The cached card at once (no skeleton), the live ones replacing it.
    expect(screen.getAllByText("From last time").length).toBeGreaterThan(0);
    expect(screen.queryByTestId("feed-skeleton")).toBeNull();
    await waitFor(() => expect(screen.getAllByTestId("feed-card").map((card) => card.getAttribute("data-feed-ids"))).toEqual(["live-1", "live-2"]));
    expect(box.scrollTop).toBe(240);
    expect(scrollTo).not.toHaveBeenCalled();
    box.remove();
  });
});

describe("R6 — a new post at the top fades in once", () => {
  it("marks only what arrived after the feed opened, with a 600 ms fade that runs once", async () => {
    Reflect.set(window, "__AIJ_FEED__", [finished("old", NOW - 10 * 60_000)]);
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(1));
    expect(screen.getByTestId("feed-card").className).not.toContain("feed-fresh");
    Reflect.set(window, "__AIJ_FEED__", [finished("new", Date.now() + 1_000), finished("old", NOW - 10 * 60_000)]);
    await act(async () => refreshPaged("home-feed:"));
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
    const [fresh, old] = screen.getAllByTestId("feed-card");
    expect(fresh!.getAttribute("data-feed-ids")).toBe("new");
    expect(fresh!.className).toContain("feed-fresh");
    expect(old!.className).not.toContain("feed-fresh");
    expect(styles).toMatch(/\.feed-fresh \{\s*animation: feed-fresh 600ms ease-out 1;/);
  });
});

describe("R10 — a post's time", () => {
  it("is exact in its tooltip and spoken name, and moves with the app's clock", async () => {
    const at = NOW - 5 * 60_000;
    Reflect.set(window, "__AIJ_FEED__", [finished("one", at)]);
    const view = feed();
    const card = await screen.findByTestId("feed-card");
    const time = card.querySelector("time")!;
    expect(time.getAttribute("title")).toBe(exactWhen(at));
    expect(time.getAttribute("aria-label")).toBe(exactWhen(at));
    expect(time.getAttribute("dateTime")).toBe(new Date(at).toISOString());
    expect(time.textContent).toBe("· 5 min");
    // The shell's now is the app's one clock (useClock), ticking every
    // 15 s while shown: a minute later the words say so.
    expect(CLOCK_EVERY_MS).toBeLessThanOrEqual(60_000);
    view.at(NOW + 60_000);
    expect(screen.getByTestId("feed-card").querySelector("time")!.textContent).toBe("· 6 min");
    view.at(NOW + 60 * 60_000);
    expect(screen.getByTestId("feed-card").querySelector("time")!.textContent).not.toMatch(/min/);
  });
});

describe("R7 (AJ-E3713 R5) — Showing: one App, Account, project or pool", () => {
  const pool: PoolInfo = { id: "pool-rel", name: "release", kind: "user", project_id: null, access: { level: "work_together", actions: [], hop_limit: 0, delivery_stopped: false }, rules: [], spans_macs: false, scopes: 1, members: 2, listed: true, ...scopeOf("user", null) };
  const projects = Array.from({ length: 8 }, (_, n) => project({ id: `p${n}`, name: `project-${n}`, last_activity_ms: NOW - n * HOUR }));
  const facets = {
    projects,
    accounts: [account({ id: "work", label: "Work" }), account({ id: "side", label: "Side" })],
    subscriptions: [subscription({ folder: "work", display_name: "Max", profiles: [subscription({ folder: "work" }).profiles[0]!, subscription({ folder: "side" }).profiles[0]!] })],
    pools: { pools: [pool], placements: [] },
  };
  // What the posts loaded name, most first: project-5, then the Side App.
  const seen = new Map([["project:p5", 4], ["app:side", 2], ["project:gone", 9]]);

  function filters(onChange = vi.fn()) {
    render(<HomeFeedFilters filters={keptFilters()} onChange={onChange} facets={facets} seen={seen} toReview={0} onReviewAll={vi.fn()} />);
    fireEvent.click(screen.getByTestId("feed-facet"));
    return onChange;
  }
  const lines = () => screen.getAllByRole("menuitemradio").map((line) => line.textContent ?? "");

  it("lists what the feed shows most first, then the recent projects, then All; search past 8", () => {
    filters();
    const all = lines();
    // "Every app" is pinned first; then In your feed: project-5 (4 posts),
    // the Side App (2), then the two most recent projects; then All.
    expect(all[0]).toBe("Every app");
    expect(all.slice(1, 5)).toEqual(["project-5Project", "Claude Code CLI · SideApp", "project-0Project", "project-1Project"]);
    expect(all.slice(5)).toEqual(["Claude Code CLI · WorkApp", "MaxAccount", ...[2, 3, 4, 6, 7].map((n) => `project-${n}Project`), "releasePool"]);
    // A value the feed names that isn't offered (a project gone) is no suggestion.
    expect(all.some((line) => line.includes("gone"))).toBe(false);
    // Every kind is offered under All, each said by its kind.
    for (const kind of ["App", "Account", "Project", "Pool"]) expect(all.some((line) => line.endsWith(kind)), kind).toBe(true);
    expect(screen.getByRole("searchbox", { name: "Search Apps, Accounts and projects" })).toBeTruthy();
  });

  it.each([
    [/^project-3/, { project: "p3", folders: null, pool: null }],
    [/Work.*App$/, { folders: ["work"], project: null, pool: null }],
    [/Account$/, { folders: ["work", "side"], project: null, pool: null }],
    [/^release/, { pool: "pool-rel", folders: null, project: null }],
  ])("picking %s narrows the feed to it alone", (name, narrowed) => {
    const onChange = filters();
    const line = screen.getAllByRole("menuitemradio").find((one) => name.test(one.textContent ?? ""));
    if (!line) throw new Error(`no line ${String(name)}`);
    fireEvent.click(line);
    expect(onChange).toHaveBeenCalledWith(expect.objectContaining(narrowed));
  });
});
