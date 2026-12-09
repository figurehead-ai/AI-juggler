/**
 * 0.5.5 J20 (docs/design/growing-lists.md S1, step 3) — the feed's posts
 * as rows of one windowed list (`use-list-window.ts`, top-anchored, in
 * Home's own scroll): the away digest, each section's day label, its
 * posts, its folded line. Only the rows around the view are mounted; the
 * stream keeps at most 10 pages (`useFeedStream`), the pages let go
 * above read again as the reader scrolls back up, the next page as the
 * end nears (Load more and Show newer posts stay, the keyboard's way).
 * Every row is itself an article of the `role="feed"` (or a day label),
 * so the feed's own keys still walk its articles. D-169's X-style post
 * (8803a0dc0) is self-contained, so any slice draws alone. 0.5.7: what's
 * new is one quiet line under the new posts ("↑ New since 2:41 PM", the
 * day label's look), never a dot on each post (`lib/feed-new-since`).
 */
import { useCallback, useMemo, useRef, type JSX } from "react";
import { HomeFeedCard, type CardActions } from "./HomeFeedCard";
import { HomeFeedAway } from "./HomeFeedAway";
import type { Away, FeedCard } from "../lib/feed-rollup";
import type { Section } from "../lib/feed-leans";
import type { FeedItemInfo } from "../lib/ipc/feed";
import { useListWindow } from "../lib/use-list-window";
import { useEdgeReads } from "../lib/use-edge-reads";
import { unread } from "../lib/feed-state";
import { newSinceWords } from "../lib/feed-new-since";

const GHOST = "btn-ghost self-start rounded-md px-3 py-1 text-meta font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60";
/** How near the end (px) the next page is read. */
const AHEAD = 800;
/** A row's height before it's drawn. */
const CARD_PX = 120;
const LABEL_PX = 36;

/** One section as drawn (HomeFeed's `layOut`). */
export interface PlanRow {
  section: Section;
  label: string | null;
  cards: { card: FeedCard; pos: number }[];
  shown: number;
  room: boolean;
}

type FeedRow =
  | { key: string; kind: "away"; pos: number }
  | { key: string; kind: "day"; label: string }
  | { key: string; kind: "new"; label: string }
  | { key: string; kind: "card"; card: FeedCard; pos: number }
  | { key: string; kind: "folded"; section: Section; pos: number };

/** The sections as rows, in the order drawn, each article with its place
 * (`places`, shifted by the posts let go above). */
function rowsOf(plan: { rows: PlanRow[]; left: number }, places: { rows: { away: number; cards: number[]; folded: number }[]; end: number }, away: boolean, awayAt: number, sections: number, unfolded: ReadonlySet<string>, skipped: number, newLine: string): FeedRow[] {
  const rows: FeedRow[] = [];
  // 0.5.7: the "New since" line goes once, before the first seen post
  // drawn after a new one (the new posts' sections are "n|", HomeFeed's).
  let above = false;
  let lined = false;
  let lastLabel: string | null = null;
  plan.rows.forEach((row, index) => {
    const place = places.rows[index]!;
    if (away && index === awayAt && row.room) rows.push({ key: "away", kind: "away", pos: place.away + skipped });
    const fresh = row.section.key.startsWith("n|");
    let label = row.label;
    if (!fresh && above && !lined && row.cards.length > 0) {
      rows.push({ key: "new-since", kind: "new", label: newLine });
      lined = true;
      // The same day goes on under the line: its label isn't said twice.
      if (label === lastLabel) label = null;
    }
    if (fresh && row.cards.length > 0) above = true;
    if (row.label !== null) lastLabel = row.label;
    if (label !== null) rows.push({ key: `day:${row.section.key}`, kind: "day", label });
    row.cards.forEach(({ card }, at) => rows.push({ key: card.key, kind: "card", card, pos: place.cards[at]! + skipped }));
    if (row.shown > 0 && row.section.folded.length > 0 && !unfolded.has(row.section.key)) rows.push({ key: `folded:${row.section.key}`, kind: "folded", section: row.section, pos: place.folded + skipped });
  });
  if (away && awayAt === sections && plan.left > 0) rows.push({ key: "away", kind: "away", pos: places.end + skipped });
  return rows;
}

/** A section's posts a "less" folded: one quiet line, Show in place. */
function Folded({ rowKey, count, onShow, pos }: { rowKey: string; count: number; onShow: () => void; /** Its place in the feed. */ pos: number }): JSX.Element {
  const words = `${count} ${count === 1 ? "post" : "posts"} shown less`;
  // In the feed, as one of its articles (a feed holds articles only; the
  // 0.5.2 RW1 walk first saw this line, and axe its place).
  return (
    <article data-row-key={rowKey} aria-label={words} aria-posinset={pos} aria-setsize={-1} className="flex">
      <button type="button" onClick={onShow} className={GHOST + " text-muted"} data-testid="feed-folded">
        {words} · Show
      </button>
    </article>
  );
}

interface FeedListProps {
  plan: { rows: PlanRow[]; left: number };
  places: { rows: { away: number; cards: number[]; folded: number }[]; end: number };
  away: Away | null;
  awayAt: number;
  sections: number;
  now: number;
  /** The stream's paging (the windowed list reads its edges). */
  list: { skipped?: number; hasMore: boolean; loadingMore: boolean; loadMore: () => void; loadBefore?: () => void; loadingBefore?: boolean; stale: boolean };
  /** Pages read by themselves as the end nears (not when stacked). */
  auto: boolean;
  fresh: (item: FeedItemInfo) => boolean;
  read: ReadonlySet<string>;
  /** The newest post seen (the "New since" line's place, this visit). */
  horizon: number;
  cardActions: CardActions;
  digestActions: CardActions;
  open: (item: FeedItemInfo) => boolean;
  onLeaned: (key: string) => void;
  onSettled: (key: string) => void;
  unfolded: ReadonlySet<string>;
  onUnfold: (key: string) => void;
}

export function HomeFeedList(props: FeedListProps): JSX.Element {
  const { plan, places, away, awayAt, sections, now, list, auto, fresh, read, horizon, cardActions, digestActions, open, onLeaned, onSettled, unfolded, onUnfold } = props;
  const skipped = list.skipped ?? 0;
  const feed = useRef<HTMLDivElement | null>(null);
  const box = useRef<HTMLElement | null>(null);
  const rows = rowsOf(plan, places, away !== null, awayAt, sections, unfolded, skipped, newSinceWords(horizon, now));
  const joined = rows.map((row) => row.key).join("\u0000");
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const keys = useMemo(() => rows.map((row) => row.key), [joined]);
  const estimate = useCallback(
    (index: number) => (rows[index]?.kind === "day" || rows[index]?.kind === "new" || rows[index]?.kind === "folded" ? LABEL_PX : CARD_PX),
    // `rows` follow `keys`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keys],
  );
  const win = useListWindow({ keys, estimate, edge: "top", box, own: false, list: feed, keyAttr: "rowKey", before: skipped * CARD_PX });
  const end = win.offsets[keys.length] ?? 0;
  const { top, height } = win.view;
  useEdgeReads(list, end, top, height, { auto, ahead: AHEAD });
  const { loadingMore, loadBefore, loadingBefore } = list;
  const drawn: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    const row = rows[index]!;
    if (row.kind === "away" && away) drawn.push(<HomeFeedAway key={row.key} rowKey={row.key} away={away} now={now} onOpen={open} pos={row.pos} />);
    else if (row.kind === "day") drawn.push(<p key={row.key} data-row-key={row.key} aria-hidden="true" className="section-label px-0.5 pb-1 pt-4" data-testid="feed-day">{row.label}</p>);
    else if (row.kind === "new") {
      drawn.push(
        <p key={row.key} data-row-key={row.key} aria-hidden="true" className="section-label px-0.5 pb-1 pt-4" data-testid="feed-new-since">
          <span className="mr-1.5">↑</span>{row.label}
        </p>,
      );
    } else if (row.kind === "card") drawn.push(<HomeFeedCard key={row.key} rowKey={row.key} card={row.card} pos={row.pos} now={now} unread={unread(row.card.head, read, horizon)} fresh={fresh(row.card.head)} actions={row.card.head.kind === "agent_digest" ? digestActions : cardActions} onLeaned={onLeaned} onSettled={onSettled} />);
    else if (row.kind === "folded") drawn.push(<Folded key={row.key} rowKey={row.key} count={row.section.folded.length} pos={row.pos} onShow={() => onUnfold(row.section.key)} />);
  }
  return (
    <>
      {skipped > 0 && loadBefore && (
        <button type="button" onClick={loadBefore} disabled={loadingBefore} className={GHOST} data-testid="feed-newer">
          {loadingBefore ? "Loading…" : "Show newer posts"}
        </button>
      )}
      <div ref={feed} role="feed" aria-busy={loadingMore || list.stale} aria-labelledby="activity-h" className="flex flex-col" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid="feed" data-rows-kept={rows.length} data-posts-kept={rows.filter((row) => row.kind === "card").length}>
        {drawn}
      </div>
    </>
  );
}
