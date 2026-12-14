/**
 * D-118 (AJ-E3702) vitest — Home's feed as a reader meets it: the W3C
 * feed pattern's roles; the filters (remembered, said when on, never
 * hiding a need); paging (three pages by themselves, then Load more,
 * never more than one page a request; stacked: one page, Show more); the
 * cached first page painting at once; a failed read keeping the cards;
 * seen apart from read; the away divider and digest at the last look.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { endingItem, feedItem } from "../preview/feed";
import { MOCK_PROJECTS, MOCK_SESSIONS } from "../preview/fixtures";
import { keepFirst, keptFilters, markRead, readHorizon, readIds, unread } from "../lib/feed-state";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const HOUR = 3_600_000;

/** `count` finished sessions, each its own card (another App each). */
function many(count: number, from = NOW - 60_000): FeedItemInfo[] {
  return Array.from({ length: count }, (_, n) =>
    feedItem({ id: `l:${n}`, at_ms: from - n * 60_000, kind: "finished", category: "finished", level: 1, coalesce: `s:${n}`, rollup: `v:finished:f${n}:-:L1`, rollup_window_ms: 2 * HOUR, scope: `f:f${n}`, subject: `Session ${n}`, target: { session_id: `s${n}` } }),
  );
}

const seed = (items: FeedItemInfo[]) => Reflect.set(window, "__AIJ_FEED__", items);
const calls = (): unknown[] => {
  const kept: unknown = Reflect.get(window, "__AIJ_FEED_CALLS__");
  return Array.isArray(kept) ? kept : [];
};
const limits = () => calls().map((call) => (typeof call === "object" && call !== null ? Reflect.get(call, "limit") : null));

/** IntersectionObserver that sees every node at once (the end in view). */
class SeeAll implements IntersectionObserver {
  readonly root = null;
  readonly rootMargin = "0px";
  readonly scrollMargin = "0px";
  readonly thresholds: readonly number[] = [0];
  constructor(private readonly callback: IntersectionObserverCallback) {}
  observe(node: Element): void {
    const box = node.getBoundingClientRect();
    const entry: IntersectionObserverEntry = { boundingClientRect: box, intersectionRatio: 1, intersectionRect: box, isIntersecting: true, rootBounds: null, target: node, time: 0 };
    queueMicrotask(() => this.callback([entry], this));
  }
  disconnect(): void {}
  unobserve(): void {}
  takeRecords(): IntersectionObserverEntry[] {
    return [];
  }
}

function feed({ stacked = false, scroller = () => null as HTMLElement | null, open = vi.fn(() => true), projects = [] as typeof MOCK_PROJECTS, needsShown = 0 } = {}) {
  return render(
    <HomeFeed stacked={stacked} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={scroller} needsShown={needsShown}
      facets={{ projects, accounts: [], subscriptions: [], pools: null }} actions={{ open, review: vi.fn(), railOf: () => null }} />,
  );
}

beforeEach(() => vi.stubGlobal("IntersectionObserver", SeeAll));
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  Reflect.deleteProperty(window, "__AIJ_FEED_FAILS__");
  Reflect.deleteProperty(window, "__AIJ_SUMMARY__");
});

describe("D-118 — the feed", () => {
  it("is a role=feed of articles, each with its place, labelled by its author and sentence", async () => {
    seed(many(3));
    feed();
    const list = await screen.findByRole("feed", { name: "Activity" });
    const articles = within(list).getAllByRole("article");
    expect(articles).toHaveLength(3);
    expect(articles.map((one) => one.getAttribute("aria-posinset"))).toEqual(["1", "2", "3"]);
    expect(articles[0]!.getAttribute("aria-setsize")).toBe("-1");
    expect(articles[0]!.getAttribute("aria-labelledby")).toMatch(/-who .*-what$/);
  });

  // 0.5.5 J20: only the posts around the view are drawn (jsdom: a 768 px
  // view), every post read is kept (at most 10 pages); the next page is
  // read as the end nears, Load more is the keyboard's way.
  const kept = () => Number(screen.getByTestId("feed").getAttribute("data-posts-kept"));
  it("reads a page at a time, draws only the posts around the view, and Load more reads the next: one page a request", async () => {
    seed(many(200));
    feed();
    await waitFor(() => expect(kept()).toBe(30));
    expect(screen.getAllByTestId("feed-card").length).toBeLessThan(30);
    expect(await screen.findByTestId("feed-load-more")).toBeTruthy();
    expect(calls()).toHaveLength(1);
    expect(limits().every((limit) => limit === 30)).toBe(true);
    fireEvent.click(screen.getByTestId("feed-load-more"));
    await waitFor(() => expect(kept()).toBe(60));
    expect(screen.getAllByTestId("feed-card").length).toBeLessThan(30);
    expect(calls()).toHaveLength(2);
  });

  it("keeps at most 10 pages however far it is read, and under 60 posts are ever drawn", async () => {
    seed(many(400));
    feed();
    await waitFor(() => expect(kept()).toBe(30));
    for (let page = 2; page <= 12; page += 1) {
      const before = calls().length;
      fireEvent.click(screen.getByTestId("feed-load-more"));
      await waitFor(() => expect(calls().length).toBeGreaterThan(before));
      await waitFor(() => expect(screen.getByTestId("feed-load-more").hasAttribute("disabled")).toBe(false));
      expect(kept()).toBeLessThanOrEqual(300);
      expect(screen.getAllByTestId("feed-card").length).toBeLessThan(60);
    }
    expect(kept()).toBeLessThanOrEqual(300);
  });

  it("stacked: one page's first 12 cards, then Show more; never paging by itself", async () => {
    seed(many(200));
    feed({ stacked: true });
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(12));
    expect(calls()).toHaveLength(1);
    fireEvent.click(screen.getByTestId("feed-show-more"));
    await waitFor(() => expect(kept()).toBe(30));
    expect(screen.getByTestId("feed-load-more")).toBeTruthy();
    expect(calls()).toHaveLength(1);
  });

  it("filters by tab, shows the tab chosen, and remembers it per viewer", async () => {
    seed([...many(2), feedItem({ id: "w:1", at_ms: NOW - 30_000, kind: "switch", category: "switches", subject: "Move it" })]);
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    fireEvent.click(screen.getByRole("button", { name: "Switches & limits" }));
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(1));
    expect(screen.getByRole("button", { name: "Switches & limits" }).getAttribute("aria-pressed")).toBe("true");
    expect(keptFilters().category).toBe("switches");
    fireEvent.click(screen.getByRole("button", { name: "All" }));
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
  });

  it("names the Showing picker as it reads, so its name holds its words (axe: label-content-name-mismatch)", async () => {
    seed(many(1));
    const project = MOCK_PROJECTS[0];
    if (!project) throw new Error("the fixtures carry a project");
    feed({ projects: [project] });
    const words = (text: string | null) => (text ?? "").toLowerCase().replace(/[^a-z0-9]+/g, " ").trim();
    const facet = await screen.findByTestId("feed-facet");
    expect(words(facet.getAttribute("aria-label"))).toContain(words(facet.textContent?.replace(/:/g, ": ") ?? ""));
    fireEvent.click(facet);
    fireEvent.click(screen.getByRole("menuitemradio", { name: new RegExp(project.name) }));
    await waitFor(() => expect(facet.textContent).toContain("Project"));
    expect(facet.getAttribute("aria-label")).toBe(`Showing: ${project.name} · Project`);
  });

  it("paints the last visit's first page at once, then the live one", async () => {
    seed(many(2));
    keepFirst(`home-feed:${JSON.stringify(keptFilters())}`, { items: many(1, NOW - 10 * HOUR).map((one) => ({ ...one, id: "cached", subject: "From last time" })), next_cursor: null, total: null });
    feed();
    // The first render, before any read answers: the cached card.
    expect(screen.getAllByText("From last time").length).toBeGreaterThan(0);
    await waitFor(() => expect(screen.queryAllByText("From last time")).toHaveLength(0));
    expect(screen.getAllByTestId("feed-card")).toHaveLength(2);
  });

  it("keeps what was loaded when a read fails, says when, and retries", async () => {
    seed(many(25));
    feed();
    await waitFor(() => expect(kept()).toBe(25));
    Reflect.set(window, "__AIJ_FEED_FAILS__", true);
    const { refreshPaged } = await import("../lib/paged");
    await act(async () => refreshPaged("home-feed:"));
    await waitFor(() => expect(screen.getByTestId("feed-error").textContent).toMatch(/^Showing what was loaded at .+Retry$/));
    expect(kept()).toBe(25);
    Reflect.deleteProperty(window, "__AIJ_FEED_FAILS__");
    fireEvent.click(within(screen.getByTestId("feed-error")).getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(screen.queryByTestId("feed-error")).toBeNull());
  });

  it("says when it's quiet, with New session and Open an app", async () => {
    seed([]);
    feed();
    expect((await screen.findByTestId("feed-empty")).textContent).toContain("Quiet so far.");
  });

  it("opening an item marks it read (it no longer says unread); seen is the away boundary, apart", async () => {
    const horizon = readHorizon(NOW - HOUR);
    expect(horizon).toBe(NOW - HOUR);
    seed(many(2));
    const open = vi.fn(() => true);
    feed({ open });
    const saidUnread = () => screen.queryAllByTestId("feed-card").filter((card) => /, unread/.test(card.textContent ?? "")).length;
    await waitFor(() => expect(saidUnread()).toBe(2));
    fireEvent.click(screen.getAllByTestId("feed-subject")[0]!);
    expect(open).toHaveBeenCalledOnce();
    await waitFor(() => expect(saidUnread()).toBe(1));
    expect(readIds().has("l:0")).toBe(true);
    markRead(["l:1"]);
    expect(unread({ id: "l:1", at_ms: NOW }, readIds(), horizon)).toBe(false);
    expect(unread({ id: "old", at_ms: NOW - 2 * HOUR }, readIds(), horizon)).toBe(false);
  });

  it("shows the away divider and digest at the last look, 2 h or more ago", async () => {
    // Away from 5 h ago until Home opened 30 min ago.
    Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: NOW - 5 * HOUR, generated_ms: NOW - HOUR / 2, default_window: false, rows: [], counts: {}, leftovers: 0 });
    const at = (id: string, ms: number) => many(1, ms).map((one) => ({ ...one, id, coalesce: `s:${id}`, rollup: null, subject: id }))[0]!;
    seed([at("back", NOW - 10 * 60_000), at("away-1", NOW - 2 * HOUR), at("away-2", NOW - 3 * HOUR), at("old", NOW - 6 * HOUR)]);
    feed();
    const away = await screen.findByTestId("feed-away");
    expect(within(away).getByTestId("feed-away-divider").textContent).toMatch(/^While you were away · since /);
    expect(within(away).getByTestId("feed-digest-words").textContent).toBe("2 finished.");
    // R5: since the return above it, the last look's older ones under it;
    // what happened while away is in the digest only.
    const cards = screen.getAllByTestId("feed-card");
    expect(cards.map((card) => card.getAttribute("data-feed-ids"))).toEqual(["back", "old"]);
    expect(cards[0]!.compareDocumentPosition(away) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(away.compareDocumentPosition(cards[1]!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    await act(async () => {
      fireEvent.click(within(away).getByTestId("feed-digest-seen"));
    });
    expect(within(away).getByTestId("feed-digest-seen").textContent).toBe("Seen");
  });

  it("counts today's failures in the away digest too, and says no zero (0.5.5 J8)", async () => {
    // A clock at 15:00 today, so "today" never depends on when the test runs.
    const day = new Date(NOW);
    day.setHours(15, 0, 0, 0);
    const now = day.getTime();
    const failed = (id: string, ms: number) => feedItem({ id, at_ms: ms, kind: "failed", category: "needs", level: 3, coalesce: `s:${id}`, subject: id, target: { session_id: id } });
    // Away from 5 h ago until Home opened 30 min ago: one failure while away, one yesterday.
    Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: now - 5 * HOUR, generated_ms: now - HOUR / 2, default_window: false, rows: [], counts: {}, leftovers: 0 });
    seed([failed("away", now - 2 * HOUR), failed("yesterday", now - 26 * HOUR)]);
    const props = { stacked: false, nameOf: () => null, quiet: true, onNewSession: vi.fn(), onOpenApp: vi.fn(), toReview: 0, onReviewAll: vi.fn(), scroller: () => null, facets: { projects: [], accounts: [], subscriptions: [], pools: null }, actions: { open: vi.fn(() => true), review: vi.fn(), railOf: () => null } };
    const view = render(<HomeFeed now={now} {...props} />);
    await screen.findByTestId("feed-away");
    await waitFor(() => expect(screen.getByTestId("feed-state-failed").textContent).toBe("Failed 1"));
    view.unmount();
    Reflect.deleteProperty(window, "__AIJ_SUMMARY__");
    // Only yesterday's: no "Failed 0" beside it; the title says none today.
    seed([failed("yesterday", now - 26 * HOUR)]);
    render(<HomeFeed now={now} {...props} />);
    await screen.findAllByTestId("feed-card");
    await waitFor(() => expect(screen.getByTestId("feed-state-failed").getAttribute("title")).toBe("None today"));
    expect(screen.getByTestId("feed-state-failed").textContent).toBe("Failed");
  });

  it("never shows an item both as a card and in the digest (the 54-summary capture showed three twice)", async () => {
    // Back as Home opened: everything since the last look is the digest's.
    Reflect.set(window, "__AIJ_SUMMARY__", { since_ms: NOW - 9 * HOUR, generated_ms: NOW, default_window: false, rows: [], counts: {}, leftovers: 0 });
    seed([...many(5, NOW - HOUR), ...many(2, NOW - 20 * HOUR).map((one, n) => ({ ...one, id: `old:${n}`, coalesce: `s:old${n}` }))]);
    feed();
    const away = await screen.findByTestId("feed-away");
    fireEvent.click(within(away).getByTestId("feed-digest-all"));
    const ids = (nodes: HTMLElement[]) => nodes.flatMap((node) => (node.getAttribute("data-feed-ids") ?? "").split(" ").filter(Boolean));
    const digest = ids(within(away).getAllByTestId("feed-digest-item"));
    const stream = ids(screen.getAllByTestId("feed-card"));
    expect(digest).toHaveLength(5);
    expect(stream).toEqual(["old:0", "old:1"]);
    expect(digest.filter((id) => stream.includes(id))).toEqual([]);
  });

  it("holds new items behind the pill while the reader is scrolled down", async () => {
    const box = document.createElement("div");
    document.body.appendChild(box);
    seed(many(3));
    feed({ scroller: () => box });
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(3));
    box.scrollTop = 400;
    fireEvent.scroll(box);
    seed([...many(1, NOW).map((one) => ({ ...one, id: "new", coalesce: "s:new", subject: "Brand new" })), ...many(3)]);
    const { refreshPaged } = await import("../lib/paged");
    await act(async () => refreshPaged("home-feed:"));
    const pill = await screen.findByTestId("feed-new-pill");
    expect(pill.textContent).toBe("↑ 1 new update");
    expect(screen.queryByText("Brand new")).toBeNull();
    fireEvent.click(pill);
    expect(await screen.findByText("Brand new")).toBeTruthy();
    box.remove();
  });
});

describe("0.5.1 F56 — an empty feed shows no filters (D-127)", () => {
  it("nothing to show and nothing filtered: no chips, Showing: or ⋯; the empty card offers Include my actions", async () => {
    seed([]);
    feed();
    expect(await screen.findByTestId("feed-empty")).toBeTruthy();
    expect(screen.queryByTestId("feed-filters")).toBeNull();
    expect(screen.queryByTestId("feed-more")).toBeNull();
    expect(screen.getByTestId("feed-empty-mine").textContent).toContain("Your own actions aren't shown.");
  });

  it("Include my actions from the empty card shows the user's own actions, and the filters come back with them", async () => {
    seed(many(1).map((one) => ({ ...one, mine: true, subject: "Mine" })));
    feed();
    fireEvent.click(await screen.findByTestId("feed-empty-include-mine"));
    expect((await screen.findByTestId("feed-subject")).textContent).toBe("Mine");
    expect(keptFilters().include_mine).toBe(true);
    expect(screen.getByTestId("feed-filters")).toBeTruthy();
    expect(screen.queryByTestId("feed-empty-mine")).toBeNull();
  });

  it("a filtered feed with nothing in it keeps its filters: the way back is there", async () => {
    seed(many(2));
    feed();
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
    fireEvent.click(screen.getByRole("button", { name: "Switches & limits" }));
    const empty = await screen.findByTestId("feed-empty");
    // AJ-E3713 (usability answer 4): it says so and offers All.
    expect(empty.textContent).toContain("Nothing under Switches & limits yet.");
    expect(screen.getByTestId("feed-filters")).toBeTruthy();
    expect(screen.queryByTestId("feed-empty-mine")).toBeNull();
    fireEvent.click(screen.getByTestId("feed-show-all"));
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
  });

  // 0.5.10 (the NA1 walk: "Nothing under Needs you yet" right below
  // "Needs you now ×3"): the lens points to the needs listed above.
  it("the Needs you lens with nothing posted points to the needs Home lists above, never 'nothing'", async () => {
    seed(many(2));
    feed({ needsShown: 3 });
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
    fireEvent.click(screen.getByRole("button", { name: "Needs you" }));
    const empty = await screen.findByTestId("feed-empty");
    expect(empty.textContent).toContain("Everything that needs you is listed above, under Needs you now.");
    expect(empty.textContent).not.toContain("Nothing under");
  });

  it("the Needs you lens with no needs anywhere still says nothing is there", async () => {
    seed(many(2));
    feed({ needsShown: 0 });
    await waitFor(() => expect(screen.getAllByTestId("feed-card")).toHaveLength(2));
    fireEvent.click(screen.getByRole("button", { name: "Needs you" }));
    expect((await screen.findByTestId("feed-empty")).textContent).toContain("Nothing under Needs you yet.");
  });
});

describe("D-118 — the preview's stand-in", () => {
  it("names a seeded session that came without its folder, never failing the page", () => {
    // The gallery's fixtures seed sessions without a cwd: one such ending
    // made the whole feed "couldn't be read" (capture specs 27, 55, 75).
    const session = { ...MOCK_SESSIONS[0]!, status: "finished" as const, label: undefined, title: undefined };
    Reflect.deleteProperty(session, "cwd");
    const item = endingItem(session);
    expect(item?.subject).toBe("A session");
    expect(item?.facts.cwd).toBeNull();
    expect(item?.category).toBe("finished");
  });
});
