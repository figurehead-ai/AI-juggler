/**
 * D-118 (AJ-E3702) — Home's activity feed, the stream under the pinned
 * zone: the filters, then what happened, newest first, never ranked,
 * rolled up so it never spams (`lib/feed-rollup`), day separators as
 * section labels, the "While you were away" divider and digest (what
 * happened while away is rolled into it, never a card as well; above it
 * only what came since the return), every sentence from `lib/feed-words`.
 *
 * Paging (R8; 0.5.5 J20): the next page loads by itself as the end comes
 * near, Load more stays as the keyboard's way, and only the posts around
 * the view are drawn, at most 10 pages kept (`HomeFeedList`); the last visit's first page paints at once, or six
 * skeleton cards without one; an error keeps the cards and says when
 * they were loaded. Stacked (narrow, AJ-E3701 R4): one page's first 12
 * cards, then Show more, never loading by itself, so Apps and Runway stay
 * reachable below. The W3C feed pattern's roles are here (`role="feed"`,
 * articles with their place). AJ-E3707: every article of the feed has its
 * place (the away digest and a folded line too), the keys are Home's
 * (`use-home-keys`' `feedKey`), and new posts are said once a batch.
 */
import { useCallback, useLayoutEffect, useMemo, useRef, useState, type JSX } from "react";
import { type CardActions } from "./HomeFeedCard";
import { useLastLook, useLookedAt } from "./HomeFeedAway";
import { HomeFeedList, type PlanRow } from "./HomeFeedList";
import { HomeFeedReadNote } from "./HomeFeedReadNote";
import { HomeFeedFilters, ReportsEmpty, stateOf as chipOf, tabOf, type Facets } from "./HomeFeedFilters";
import { Button } from "./primitives";
import { cardsOf, keepCards, splitAway, type FeedCard } from "../lib/feed-rollup";
import { dayLabel, EMPTY_FEED } from "../lib/feed-words";
import { inState, STATES, TABS, type StateChip } from "../lib/feed-chips";
import { filteredEmptyWords, needsListedAbove } from "./feed-empty-words";
import { rank, useFeedLeans, type Section } from "../lib/feed-leans";
import { filtered, markRead, readIds, useFeedFilters } from "../lib/feed-state";
import { newRun, useNewSince } from "../lib/feed-new-since";
import { clock } from "../lib/time-words";
import { usePagedState } from "../lib/paged-state";
import { LoadingState } from "./LoadingState";
import { useFeedStream, type FeedStream } from "../lib/use-feed-stream";
import { feedPlaces } from "../lib/feed-places";
import { reportsFilters, useReportsView } from "../lib/bot-reports";
import { HERE_MAX, hereRef, useBotHere } from "../lib/bot-here";
import { learningOpened } from "../lib/ipc/learning";

/** 0.5.6: Home's filter as Bot is told it (its tab, its state), or none. */
function homeFilter(tab: string, state: string | null): string | null {
  const words = [tab !== "all" ? TABS.find((one) => one.value === tab)?.label : null, state ? STATES.find((one) => one.value === state)?.label : null].filter(Boolean);
  return words.length > 0 ? words.join(" \u00b7 ") : null;
}

/** The stream as data: its live region's ref is drawn apart (AJ-E3707 R4). */
type FeedData = Omit<FeedStream, "live">;
import type { FeedFiltersInfo, FeedItemInfo } from "../lib/ipc/feed";

/** Cards a stacked Home shows before Show more. */
const STACKED_CARDS = 12;

const GHOST = "btn-ghost self-start rounded-md px-3 py-1 text-meta font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60";

/** The feed's rows while its first page is read. */
function Skeleton(): JSX.Element {
  return (
    <div aria-hidden="true" className="flex flex-col gap-1" data-testid="feed-skeleton">
      {Array.from({ length: 6 }, (_, at) => (
        <div key={at} className="flex gap-3 px-3 py-2.5">
          <span className="size-5 shrink-0 rounded-md bg-skeleton motion-safe:animate-pulse" />
          <span className="flex flex-1 flex-col gap-1.5">
            <span className="h-3 w-40 rounded bg-skeleton motion-safe:animate-pulse" />
            <span className="h-3.5 w-4/5 rounded bg-skeleton motion-safe:animate-pulse" />
          </span>
        </div>
      ))}
    </div>
  );
}

/** Whether the feed has nothing to show, read and unfiltered (0.5.1 F56,
 * D-127): its filters would have nothing to filter, so they hide, and
 * "Include my actions" moves into the empty card. A filtered empty feed
 * keeps them (the way back is there); so does one still loading. */
function feedIsEmpty(stream: Pick<FeedStream, "list" | "waiting">, filters: FeedFiltersInfo, away: boolean): boolean {
  const { list } = stream;
  return !list.loading && list.error === null && list.items.length === 0 && stream.waiting === 0 && !away && !filtered(filters);
}

/** Loading, a failed read, or nothing yet (R8, R12); under Bot reports,
 * its own empty line (`reports`). */
function States({ stream, quiet, onNewSession, onOpenApp, includeMine, filteredAs, onShowAll, reports = false, needsAbove = false }: { stream: FeedData; quiet: boolean; onNewSession: () => void; onOpenApp: () => void; includeMine: (() => void) | null; filteredAs: string | null; onShowAll: () => void; reports?: boolean; needsAbove?: boolean }): JSX.Element | null {
  const { list } = stream;
  // AJ-E1552: the skeleton only while the first page is read, Still
  // loading after 3 s; the error keeps its own words (what was loaded).
  const { state, slow } = usePagedState(list, "the activity feed");
  const retry = <button type="button" onClick={list.refresh} className="btn-ghost rounded-md px-2 py-0.5 font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60">Retry</button>;
  if (state === "loading") return <LoadingState state={state} slow={slow} what="the activity feed" skeleton={<Skeleton />} empty={null} onRetry={list.refresh}>{null}</LoadingState>;
  if (list.error !== null) {
    return (
      <output className="flex items-center gap-2 rounded-lg bg-surface px-3 py-2 text-meta text-ink-2" data-testid="feed-error">
        {list.items.length > 0 ? `Showing what was loaded${stream.loadedAt ? ` at ${clock(stream.loadedAt)}` : ""}.` : "The feed couldn't be read."}
        {retry}
      </output>
    );
  }
  if (list.items.length > 0) return null;
  if (reports) return <ReportsEmpty onShowAll={onShowAll} />;
  // AJ-E3713 (usability answer 4): a filter with nothing says so and
  // offers All.
  if (filteredAs !== null) {
    return (
      <div className="flex flex-wrap items-center gap-2 rounded-xl bg-surface px-4 py-3" data-testid="feed-empty" data-filtered="yes">
        <p className="text-body text-ink-2">{filteredEmptyWords(filteredAs, needsAbove)}</p>
        <Button size="sm" variant="secondary" onClick={onShowAll} data-testid="feed-show-all">Show all</Button>
      </div>
    );
  }
  return (
    <div className="flex flex-col items-start gap-3 rounded-xl bg-surface px-4 py-4" data-testid="feed-empty">
      <p className="text-body text-ink-2">{EMPTY_FEED}</p>
      <div className="flex gap-2">
        <Button size="sm" variant={quiet ? "primary" : "secondary"} onClick={onNewSession}>New session</Button>
        <Button size="sm" variant="ghost" onClick={onOpenApp}>Open an app</Button>
      </div>
      {/* F56: the hidden filters' one switch that can change an empty feed. */}
      {includeMine && (
        <p className="text-meta text-muted" data-testid="feed-empty-mine">
          {"Your own actions aren't shown. "}
          <button type="button" onClick={includeMine} className="rounded font-medium text-ink-2 underline decoration-hairline underline-offset-2 outline-none hover:text-ink hover:decoration-current focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-empty-include-mine">
            Include my actions
          </button>
        </p>
      )}
    </div>
  );
}

/** J29: Load more reads on from the end, so the reader goes there first
 * (the button stands after the last kept post). Pressed from further up
 * (assistive tech, a script), the next page let go the reader's own page
 * at the top of the 10 kept, the window read it again and let go the page
 * just read, and the feed went nowhere. The read waits two frames, for
 * the window to see the reader at the end. At the end the edge read may
 * take the next page itself (J20): then that page is the one asked for,
 * and the press reads no second one (the baseline round's paging test). */
function readOn(button: HTMLElement, list: { readonly current: FeedData["list"] }): void {
  const rect = button.getBoundingClientRect();
  if (rect.bottom <= 0 || rect.top >= window.innerHeight) {
    const last = list.current.items[list.current.items.length - 1];
    button.scrollIntoView?.({ block: "end" });
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        const now = list.current;
        if (!now.loadingMore && now.items[now.items.length - 1] === last) now.loadMore();
      }),
    );
    return;
  }
  list.current.loadMore();
}

/** The end of the list: Show more (stacked), then Load more (the
 * keyboard's way; J20: unstacked, the next page is read as the end nears). */
function Tail({ stream, stacked, more, hidden, onMore }: { stream: FeedData; stacked: boolean; more: boolean; hidden: number; onMore: () => void }): JSX.Element {
  const { list } = stream;
  // The list as it is when a press's deferred read runs (`readOn`).
  const latest = useRef(list);
  useLayoutEffect(() => {
    latest.current = list;
  });
  const loadMore = list.hasMore && (!stacked || more) && list.error === null;
  return (
    <>
      {stacked && !more && hidden > 0 && (
        <button type="button" onClick={onMore} className={GHOST} data-testid="feed-show-more">Show more ({hidden})</button>
      )}
      {loadMore && (
        <button type="button" onClick={(event) => readOn(event.currentTarget, latest)} disabled={list.loadingMore} className={GHOST} data-testid="feed-load-more">
          {list.loadingMore ? "Loading…" : "Load more"}
        </button>
      )}
    </>
  );
}

/** A section's label: Today, This morning (once it's afternoon),
 * Yesterday, then the date (the mock's day labels). */
function sectionOf(at: number, now: number): string {
  const label = dayLabel(at, now);
  return label === "Today" && new Date(now).getHours() >= 12 && new Date(at).getHours() < 12 ? "This morning" : label;
}

const START_OF_DAY = (now: number) => new Date(new Date(now).toDateString()).getTime();

/** Each state's count today, from the posts loaded: known only when what
 * is loaded reaches back past this morning (or is all there is), and,
 * with a state chip on, only that chip's (R5; a number said is measured).
 * Over every card, the away digest's too (0.5.5 J8: two failures while
 * away were counted nowhere, "Failed 0" over a digest saying 2 failed). */
function countsOf(cards: readonly FeedCard[], now: number, more: boolean, on: StateChip | null, running: number | null, skipped = 0): Record<StateChip, number | null> {
  const today = START_OF_DAY(now);
  // J20: the newest posts let go (read far down): today's aren't all here.
  const reaches = skipped === 0 && (!more || cards.some((card) => card.head.at_ms < today));
  const count = (state: StateChip) => cards.filter((card) => card.head.at_ms >= today && inState(card.head.kind, state)).length;
  const known = (state: StateChip) => reaches && (on === null || on === state);
  return {
    running,
    finished: known("finished") ? count("finished") : null,
    failed: known("failed") ? count("failed") : null,
  };
}

/** How often each App and project comes up in the posts loaded (the
 * Showing picker's suggestions). */
function seenOf(items: readonly FeedItemInfo[]): Map<string, number> {
  const seen = new Map<string, number>();
  const add = (key: string) => seen.set(key, (seen.get(key) ?? 0) + 1);
  for (const item of items) {
    if (item.author.kind === "app" && item.author.folder) add(`app:${item.author.folder}`);
    const project = item.facts.project_id ?? item.target.project_id;
    if (project) add(`project:${project}`);
  }
  return seen;
}

/** The sections as drawn within `budget` posts (stacked: 12, then Show
 * more), folded posts once shown, each post's place in the feed. */
function layOut(sections: readonly Section[], budget: number, unfolded: ReadonlySet<string>): { rows: PlanRow[]; hidden: number; left: number } {
  const rows: PlanRow[] = [];
  let left = budget;
  let pos = 0;
  let total = 0;
  for (const section of sections) {
    const label = section.key.slice(2);
    const room = left > 0;
    const shown = section.cards.slice(0, Math.max(0, left));
    left -= shown.length;
    total += section.cards.length;
    const folded = unfolded.has(section.key) ? section.folded : [];
    const cards = [...shown, ...folded].map((card) => ({ card, pos: ++pos }));
    // Each section is a new run (a day, or the same day past the away
    // divider): its label heads it.
    rows.push({ section, label: cards.length > 0 ? label : null, cards, shown: shown.length, room });
  }
  return { rows, hidden: Math.max(0, total - pos), left };
}

export function HomeFeed({ stacked, now, actions, nameOf, facets, toReview, onReviewAll, onNewSession, onOpenApp, scroller, quiet, running = null, needsShown }: {
  stacked: boolean;
  /** A session's name as every list names it (when Home holds it). */
  nameOf: (item: FeedItemInfo) => string | null;
  now: number;
  actions: CardActions;
  facets: Facets;
  /** Sessions to review (the backend's count); `null` until counted. */
  toReview: number | null;
  onReviewAll: () => void;
  onNewSession: () => void;
  onOpenApp: () => void;
  /** The box the feed scrolls in. */
  scroller: () => HTMLElement | null;
  /** Nothing is pinned either: the empty feed's primary may be filled. */
  quiet: boolean;
  /** Sessions running now (the Running chip's count), `null` unknown. */
  running?: number | null;
  /** The needs Home's Needs you now lists above the feed (0.5.10: the
   * Needs you lens's empty line points to them). */
  needsShown?: number;
}): JSX.Element {
  const [filters, setFilters] = useFeedFilters();
  // 0.5.5 (D-169): Bot reports, its own category (`lib/bot-reports`).
  const reports = useReportsView(filters);
  const view = useMemo(() => (reports.chosen ? reportsFilters(filters) : filters), [reports.chosen, filters]);
  // The live region's callback ref apart: the stream itself is plain data.
  const { live, ...stream } = useFeedStream(view, scroller);
  const leans = useFeedLeans();
  // Show more holds for these filters only: a new choice starts at one page.
  const [moreFor, setMoreFor] = useState<FeedFiltersKey | null>(null);
  const more = moreFor === filters;
  const [read, setRead] = useState(readIds);
  // 0.5.7: the "New since" line's place for this visit (no dot a post).
  const horizon = useNewSince(now, stream.shown);
  // R3: a post just leaned stays in place (its why and Undo at hand);
  // a section's folded posts, once shown.
  const [pinned, setPinned] = useState<ReadonlySet<string>>(() => new Set());
  const [unfolded, setUnfolded] = useState<ReadonlySet<string>>(() => new Set());
  const lastLook = useLastLook();
  // AJ-E805 R3: a card equal to the one shown keeps its identity, and its
  // post isn't drawn again (`keepCards`, `HomeFeedCard`'s memo).
  const [keptCards] = useState(() => new Map<string, FeedCard>());
  const all = useMemo(() => keepCards(keptCards, cardsOf(stream.shown.map((item) => {
    const name = nameOf(item);
    return name ? { ...item, subject: name } : item;
  }))), [keptCards, stream.shown, nameOf]);
  // R5: what happened while away is the digest's, never a card as well.
  const { stream: cards, away } = useMemo(() => splitAway(all, lastLook, stream.list.hasMore), [all, lastLook, stream.list.hasMore]);
  // AJ-E3870: the Bot reports lens has no digest; looking at it never
  // spends All's "while you were away".
  useLookedAt(away === null && !reports.chosen);
  // AJ-E3713 R3: ranked by the leans within each section (the part since
  // the return apart from the part before the last look, and 0.5.7's new
  // posts ("n") apart from the seen, so nothing crosses either line).
  const above = useMemo(() => (away ? new Set<string>() : newRun(cards, horizon)), [away, cards, horizon]);
  const sections: Section[] = useMemo(
    () => rank(cards, leans, pinned, (card) => `${above.has(card.key) ? "n" : away && lastLook && card.head.at_ms <= lastLook.backMs ? "b" : "a"}|${sectionOf(card.head.at_ms, now)}`),
    [cards, leans, pinned, away, lastLook, now, above],
  );
  const empty = feedIsEmpty(stream, view, away !== null);
  const counts = countsOf(all, now, stream.list.hasMore, chipOf(filters), running, stream.list.skipped ?? 0);
  const seen = useMemo(() => seenOf(stream.shown), [stream.shown]);
  // 0.5.6: Bot is told this screen (its filter, the posts it shows); it
  // reads anything beyond it too.
  useBotHere({
    screen: "Home",
    filter: reports.chosen ? "Bot reports" : homeFilter(tabOf(filters), chipOf(filters)),
    about: null,
    visible: all.slice(0, HERE_MAX).map((card) => hereRef("feed_item", card.head.id, card.head.subject)),
  });
  // AJ-E805 R3: the posts' handlers stay the same from draw to draw (the
  // posts are memoised), and each calls Home's latest; an agent digest,
  // which names its sessions as the rail does now while it draws, has
  // Home's own (it draws with every feed draw).
  const latest = useRef(actions);
  // ADR-0042 §5.3: a report's gap line opens All.
  const toAll = useRef(() => {});
  useLayoutEffect(() => {
    latest.current = actions;
    toAll.current = () => setFilters({ include_mine: filters.include_mine });
  });
  const cardActions = useMemo<CardActions>(() => ({
    open: (item) => {
      markRead([item.id]);
      setRead(readIds());
      // ADR-0042 §7.1: a post's target opened is an observation.
      void learningOpened(item.kind, item.facts.project_id ?? item.target.project_id ?? null);
      return latest.current.open(item);
    },
    review: (id) => latest.current.review(id),
    railOf: (item) => latest.current.railOf(item),
    sessionOf: (id) => latest.current.sessionOf?.(id) ?? null,
    // 0.5.5 J18: Wait on a turn stopped at its limit: it is read.
    waited: (item) => {
      markRead([item.id]);
      setRead(readIds());
    },
    showAll: () => toAll.current(),
  }), []);
  const open = cardActions.open;
  const digestActions: CardActions = { ...actions, open };
  const onLeaned = useCallback((key: string) => setPinned((was) => new Set([...was, key])), []);
  const onSettled = useCallback((key: string) => setPinned((was) => new Set([...was].filter((one) => one !== key))), []);
  const plan = layOut(sections, stacked && !more ? STACKED_CARDS : Number.POSITIVE_INFINITY, unfolded);
  const awayAt = away ? sections.filter((section) => section.key.startsWith("a|")).length : -1;
  const tab = tabOf(filters);
  const state = chipOf(filters);
  // Each article's place in the feed, in the order drawn (W3C feed pattern).
  const places = feedPlaces(plan.rows, Boolean(away), awayAt, sections.length, plan.left, unfolded);
  return (
    <section aria-labelledby="activity-h" className="flex min-w-0 flex-col gap-3" data-testid="home-feed">
      <h2 id="activity-h" className="sr-only">Activity</h2>
      {!empty && <HomeFeedFilters filters={filters} onChange={setFilters} facets={facets} seen={seen} counts={counts} toReview={toReview} onReviewAll={onReviewAll} reports={reports} reportsListed={stream.list.items.length > 0} />}
      {stream.waiting > 0 && (
        // 0.5.2 G63 (RW1 F-RW2-9): in a scrolled feed the pill sat on a
        // post's header line, the words running out on both sides of it.
        // It rides a band of the page's own colour, fading below, so the
        // post slides under it (Bot's conversation head, the same way).
        // 0.5.2 G70 (RW1 S15): in the app's web view a sliver of the post
        // showed above the band's top edge while it stuck; the band's
        // colour reaches 12 px above it (clipped by the column itself).
        <div className="pointer-events-none sticky top-0 z-10 -mb-6 flex justify-center bg-linear-to-b from-reading from-60% to-transparent pb-6 pt-1 before:absolute before:inset-x-0 before:-top-3 before:h-3 before:bg-reading before:content-['']" data-testid="feed-new-band">
          <button type="button" onClick={stream.showNew} className="pointer-events-auto rounded-full bg-surface-3 px-3 py-1 text-meta font-medium text-ink shadow-card outline-none hover:bg-selected focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-new-pill">
            ↑ {stream.waiting} new {stream.waiting === 1 ? "update" : "updates"}
          </button>
        </div>
      )}
      <States stream={stream} quiet={quiet} onNewSession={onNewSession} onOpenApp={onOpenApp} includeMine={empty && !filters.include_mine ? () => setFilters({ ...filters, include_mine: true }) : null}
        filteredAs={filtered(filters) ? [tab !== "all" ? TABS.find((one) => one.value === tab)?.label : null, state ? STATES.find((one) => one.value === state)?.label : null].filter(Boolean).join(" · ") || "this filter" : null}
        onShowAll={() => setFilters(reports.chosen ? { ...filters, category: null, state: null } : { include_mine: filters.include_mine })} reports={reports.chosen}
        needsAbove={needsListedAbove(tab, state, needsShown)} />
      {/* AJ-E3705 Part B: Last messages off, said once, not per post. */}
      <HomeFeedReadNote needed={stream.shown.some((one) => one.kind === "worked")} />
      {(cards.length > 0 || away) && (
        <HomeFeedList plan={plan} places={places} away={away} awayAt={awayAt} sections={sections.length} now={now} list={stream.list} auto={!stacked && stream.list.error === null} fresh={stream.fresh} read={read} horizon={horizon}
          cardActions={cardActions} digestActions={digestActions} open={open} onLeaned={onLeaned} onSettled={onSettled} unfolded={unfolded} onUnfold={(key) => setUnfolded((was) => new Set([...was, key]))} />
      )}
      <Tail stream={stream} stacked={stacked} more={more} hidden={plan.hidden} onMore={() => setMoreFor(filters)} />
      {cards.length > 0 && !stacked && (
        <div className="flex flex-col items-center gap-1 pb-2 text-label text-faint" data-testid="feed-foot">
          {stream.list.hasMore && <p>Older posts load as you scroll</p>}
          <p className="self-start">
            <kbd className="rounded bg-surface-3 px-1.5 text-ink-2">j</kbd> <kbd className="rounded bg-surface-3 px-1.5 text-ink-2">k</kbd> move between posts ·{" "}
            <kbd className="rounded bg-surface-3 px-1.5 text-ink-2">l</kbd> more like this · <kbd className="rounded bg-surface-3 px-1.5 text-ink-2">m</kbd> less like this
          </p>
        </div>
      )}
      {/* AJ-E3707 R4: one polite announcement a batch, written by the stream. */}
      <div ref={live} aria-live="polite" className="sr-only" data-testid="feed-announce" />
    </section>
  );
}

type FeedFiltersKey = ReturnType<typeof useFeedFilters>[0];
