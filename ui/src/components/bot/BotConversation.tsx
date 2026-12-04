/**
 * D-136 point 2 — the one conversation, readable at length: it opens at
 * the newest, "Earlier, since 2 Nov" loads the page above (20 at a time,
 * never all), a divider marks each day and each New topic, and find
 * marks its matches without filtering anything. A finished look-up is
 * announced once, politely. 0.5.5 J20: only the rows around the view are
 * mounted (the shared window, bottom-anchored), at most 10 pages kept
 * around the reader, earlier and later pages read as an edge nears.
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type JSX, type ReactNode, type RefObject } from "react";
import { IconChevronDown } from "../icons-controls";
import { BotPendingTurn, BotTurn } from "./BotTurn";
import { BotWatchCard } from "./BotWatchCard";
import { WORDS, dayDivider, dayKey, lead, leadText } from "../../lib/bot-words";
import { loadEarlier, loadLater, setAnchor, useBot, type BotState } from "../../lib/bot-store";
import { indexAt } from "../../lib/list-window";
import { useListWindow } from "../../lib/use-list-window";
import { botCount } from "../../lib/ipc/bot";
import { readPosted } from "../../lib/bot-reread";
import { JOB_ENDED } from "../../lib/bot-harness";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { BotTopicInfo } from "../../types/generated/BotTopicInfo";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

function DayDivider({ ms, now }: { ms: number; now: number }): JSX.Element {
  return (
    <div className="flex items-center gap-2.5 text-label font-medium tracking-[.07em] text-section-label uppercase before:h-px before:flex-1 before:bg-divider after:h-px after:flex-1 after:bg-divider" data-testid="bot-day">
      {dayDivider(ms, now)}
    </div>
  );
}

function TopicDivider({ topic, withNote }: { topic: BotTopicInfo; withNote: boolean }): JSX.Element {
  return (
    <div className="flex flex-col items-center gap-1" data-testid="bot-topic">
      <span className="flex w-full items-center gap-2.5 text-label font-semibold tracking-[.07em] text-accent-hi uppercase before:h-px before:flex-1 before:bg-[color-mix(in_srgb,var(--color-accent)_40%,var(--color-divider))] after:h-px after:flex-1 after:bg-[color-mix(in_srgb,var(--color-accent)_40%,var(--color-divider))]">
        {WORDS.topicDivider(topic.started_ms)}
      </span>
      {withNote && <span className="text-label text-muted">{WORDS.topicNote}</span>}
    </div>
  );
}

/** What a finished look-up says, for the polite announcement. */
function announcement(turn: BotTurnInfo | undefined): string {
  if (!turn) return "";
  if (turn.outcome === "dont_know") return "Bot: I don’t know.";
  if (turn.outcome === "stopped") return `Bot: ${WORDS.stopped}`;
  if (turn.outcome === "rows" || turn.outcome === "answered") return WORDS.answered(leadText(lead(turn.rows, turn.lang, turn.scope, turn.tallies)));
  return "Bot answered.";
}

/** A row's estimated height (px) before it's drawn. */
const TURN_PX = 180;
const DIVIDER_PX = 24;

/** J20: the turns let go below the kept ones (read far back): their room,
 * read again as they come into view, or by this button. */
function LaterAnswers({ count, height, loading }: { count: number; height: number; loading: boolean }): JSX.Element {
  return (
    <div className="flex items-start justify-center" style={{ height: Math.max(48, height) }} data-testid="bot-later-gap">
      <button type="button" onClick={() => void loadLater()} disabled={loading} className="inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-ink inset-ring-1 inset-ring-hairline outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="bot-later">
        {loading ? "Loading…" : count === 1 ? "Show 1 later answer" : `Show ${count} later answers`}
      </button>
    </div>
  );
}

type Row =
  | { key: string; kind: "day"; ms: number }
  | { key: string; kind: "topic"; topic: BotTopicInfo }
  | { key: string; kind: "turn"; turn: BotTurnInfo }
  | { key: string; kind: "gap"; count: number };

/** The thread as rows (J20: windowed): day and topic dividers, each
 * turn, and the turns let go below as one row. */
function threadRows(bot: BotState, now: number): Row[] {
  const rows: Row[] = [];
  let lastDay = "";
  const topics = bot.topics.filter((t) => !t.first);
  const oldestShown = bot.turns[0]?.at_ms ?? Number.POSITIVE_INFINITY;
  bot.turns.forEach((turn, i) => {
    const day = dayKey(turn.at_ms);
    const prev = bot.turns[i - 1];
    const startedHere = topics.filter((t) => t.started_ms > (prev?.at_ms ?? (bot.more ? oldestShown : Number.NEGATIVE_INFINITY)) && t.started_ms <= turn.at_ms);
    if (day !== lastDay && (i > 0 || bot.more || dayDivider(turn.at_ms, now) !== "Today")) rows.push({ key: `d-${turn.id}`, kind: "day", ms: turn.at_ms });
    lastDay = day;
    for (const topic of startedHere) rows.push({ key: topic.id, kind: "topic", topic });
    rows.push({ key: turn.id, kind: "turn", turn });
  });
  const below = bot.gap.reduce((sum, page) => sum + page.count, 0);
  if (below > 0) rows.push({ key: "gap", kind: "gap", count: below });
  return rows;
}

/** Real layout (a webview, not a test's): the box scrolls its content. */
function scrolls(box: HTMLElement | null): boolean {
  return box !== null && box.scrollHeight > box.clientHeight + 1;
}

/** How near an edge (px) its next page is read. */
const AHEAD = 600;

/** The thread's window over its rows: the end shown for the user's own
 * new turn, the place kept across panel and page, find's match brought
 * into view, the reader told to the store, the next pages read as an
 * edge nears. */
function useThreadWindow(bot: BotState, rows: Row[], scroller: RefObject<HTMLDivElement | null>, list: RefObject<HTMLDivElement | null>, wide: boolean) {
  // The newest turn ever kept here (its time): a newer one is news.
  const lastAt = bot.turns.at(-1)?.at_ms ?? null;
  const [newest, setNewest] = useState<number | null>(null);
  if (lastAt !== null && (newest === null || lastAt > newest)) setNewest(lastAt);
  const pendingAsk = bot.pending?.ask;
  const openTopic = bot.topics.find((t) => !t.first && t.started_ms > (bot.turns.at(-1)?.at_ms ?? Number.NEGATIVE_INFINITY))?.id;
  const joined = rows.map((row) => row.key).join("\u0000");
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const keys = useMemo(() => rows.map((row) => row.key), [joined]);
  const average = useRef(TURN_PX);
  const end = rows.at(-1);
  const below = end?.kind === "gap" ? end.count : 0;
  // The turns let go below stand as one row of their estimated height:
  // drawn at that height, never at a height read back from its own
  // measure (the last row has no gap after it, so "measured minus the
  // gap" shrank it 18 to 20 px a commit: React's update-depth error past
  // 200 turns, J20 stress).
  const gapPx = useCallback((count: number) => Math.max(48, count * average.current), []);
  const estimate = useCallback(
    (index: number) => {
      const row = rows[index];
      if (row?.kind === "gap") return gapPx(row.count);
      return row?.kind === "turn" ? TURN_PX : DIVIDER_PX;
    },
    // `rows` follow `keys`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keys],
  );
  const win = useListWindow({ keys, estimate, gap: wide ? 20 : 18, edge: "bottom", box: scroller, own: true, list, keyAttr: "rowKey", lastKey: `${newest ?? ""}:${pendingAsk ?? ""}:${openTopic ?? ""}` });
  const drawn = win.offsets[keys.length] ?? 0;
  if (keys.length > 0 && drawn > 0 && below === 0) average.current = drawn / keys.length;
  const { toEdge, reveal } = win;
  // To the end for a turn newer than any kept yet (an answer, a posted
  // job), an ask or a new topic: never for the newest page read back
  // after it was let go (that jumped the reader to the end, where the
  // page was let go again, and so on: J20 stress past 200 turns).
  useLayoutEffect(() => {
    if (newest !== null) toEdge();
  }, [newest, toEdge]);
  useLayoutEffect(() => {
    if (pendingAsk || openTopic) toEdge();
  }, [openTopic, pendingAsk, toEdge]);
  const [anchorAtOpen] = useState(bot.anchor);
  useLayoutEffect(() => {
    if (anchorAtOpen && keys.includes(anchorAtOpen)) reveal(anchorAtOpen);
    // Once, when it opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const current = bot.find?.matches[bot.find.at] ?? null;
  const turns = bot.turns;
  useEffect(() => {
    if (current && turns.some((t) => t.id === current)) reveal(current);
  }, [current, turns, reveal]);
  const { top, height } = win.view;
  const gapAt = keys.indexOf("gap");
  useEffect(() => {
    const el = scroller.current;
    if (!el) return;
    const at = indexAt(win.offsets, Math.max(0, top));
    const turn = rows.slice(at).find((one) => one.kind === "turn")?.key;
    setAnchor(win.atEdge() && below === 0 ? null : (turn ?? null));
    if (!scrolls(el)) return;
    if (bot.more && !bot.loading && top < AHEAD) void loadEarlier();
    else if (gapAt >= 0 && !bot.loadingLater && (win.offsets[gapAt] ?? 0) < top + height + AHEAD) void loadLater();
    // `rows` and `win` follow `keys` and the view.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [keys, top, height, bot.more, bot.loading, bot.loadingLater, gapAt, below]);
  return { win, gapPx };
}

/** One row of the thread. */
function ThreadRow({ row, height, bot, now, watching, onWatch, onUnwatch }: { row: Row; height: number; bot: BotState; now: number; watching: { turn: string; row: BotRowInfo } | null; onWatch: (turn: string, row: BotRowInfo) => void; onUnwatch: () => void }): JSX.Element {
  if (row.kind === "day") return <DayDivider ms={row.ms} now={now} />;
  if (row.kind === "topic") return <TopicDivider topic={row.topic} withNote={false} />;
  if (row.kind === "gap") return <LaterAnswers count={row.count} height={height} loading={bot.loadingLater} />;
  const { turn } = row;
  const current = bot.find?.matches[bot.find.at] ?? null;
  return (
    <>
      <BotTurn turn={turn} now={now} latest={turn === bot.turns.at(-1) && bot.gap.length === 0} find={bot.find?.matches.includes(turn.id) ? bot.find.words : undefined} current={turn.id === current} onWatch={(watched) => onWatch(turn.id, watched)} />
      {watching?.turn === turn.id && <BotWatchCard key={watching.row.id} row={watching.row} turnId={turn.id} onClose={onUnwatch} />}
    </>
  );
}

export function BotConversation({ now, empty, wide = false }: { now: number; empty: ReactNode; wide?: boolean }): JSX.Element {
  const bot = useBot();
  const scroller = useRef<HTMLDivElement | null>(null);
  const list = useRef<HTMLDivElement | null>(null);
  const [watching, setWatching] = useState<{ turn: string; row: BotRowInfo } | null>(null);
  const last = bot.turns.at(-1);
  const [since, setSince] = useState<number | null>(null);
  const [edge, setEdge] = useState({ up: false, more: false });
  useEffect(() => {
    if (bot.more && since === null) void botCount().then((c) => setSince(c.since_ms)).catch(() => undefined);
  }, [bot.more, since]);
  // ADR-0040 §6.6: a background job's result lands as a turn of its own.
  useEffect(() => {
    const read = () => void readPosted().catch(() => undefined);
    window.addEventListener(JOB_ENDED, read);
    return () => window.removeEventListener(JOB_ENDED, read);
  }, []);
  const rows = threadRows(bot, now);
  const { win, gapPx } = useThreadWindow(bot, rows, scroller, list, wide);
  const topics = bot.topics.filter((t) => !t.first);
  // Earlier: the reader goes up to the oldest kept turn, then the page
  // above is read (from far down, the page was read and let go at once,
  // the reader being down there: J20 stress).
  const earlier = () => {
    const el = scroller.current;
    if (el) el.scrollTop = 0;
    win.onScroll();
    void loadEarlier();
  };
  const onScroll = () => {
    win.onScroll();
    const el = scroller.current;
    if (!el) return;
    const up = el.scrollTop > 0;
    const more = el.scrollTop + el.clientHeight < el.scrollHeight - 1;
    if (up !== edge.up || more !== edge.more) setEdge({ up, more });
  };
  const items: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    const row = rows[index]!;
    items.push(
      <div key={row.key} data-row-key={row.key} className={row.kind === "turn" ? "flex flex-col gap-[18px]" : undefined}>
        <ThreadRow row={row} height={row.kind === "gap" ? gapPx(row.count) : 0} bot={bot} now={now} watching={watching} onWatch={(turn, watched) => setWatching({ turn, row: watched })} onUnwatch={() => setWatching(null)} />
      </div>,
    );
  }
  // A New topic with nothing asked yet: its divider at the end, with its
  // note; 0.5.2 G31: it starts empty, so with no turn shown it stands over
  // the empty state.
  const fresh = topics.filter((t) => t.started_ms > (last?.at_ms ?? Number.NEGATIVE_INFINITY)).map((topic) => <TopicDivider key={topic.id} topic={topic} withNote />);
  // 0.5.5 (D-169): the thread is a reading surface (COL-12): its tone
  // and text levels come from the `.reading` scope.
  return (
    <div ref={scroller} onScroll={onScroll} data-scrolled={edge.up ? "" : undefined} data-more={edge.more ? "" : undefined} className={"reading scroll-edge relative flex min-h-0 flex-1 flex-col overflow-y-auto before:shrink-0 " + (wide ? "gap-5 px-7 pt-5 pb-2.5 before:-mb-[21px]!" : "gap-[18px] px-4 pt-[18px] pb-2.5 before:-mb-[19px]!")} data-testid="bot-conversation">
      {bot.more && (
        // The pill floats over the oldest turn shown, the turns fading under it (the mock's top fade).
        <div className={"pointer-events-none sticky top-0 z-[4] -mb-12 flex shrink-0 justify-center bg-linear-to-b from-surface from-40% to-transparent pt-0 pb-8 " + (wide ? "-mx-7 -mt-5" : "-mx-4 -mt-[18px]")}>
          <button type="button" className="pointer-events-auto mt-2.5 inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-ink shadow-[0_18px_48px_-12px_rgba(0,0,0,.45)] inset-ring-1 inset-ring-hairline outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={earlier} data-testid="bot-earlier">
            <IconChevronDown width={13} height={13} aria-hidden="true" className="rotate-180" />
            {bot.loading ? "Loading…" : WORDS.earlier(since)}
          </button>
        </div>
      )}
      {bot.turns.length === 0 && !bot.loading && !bot.pending ? (
        <>
          {bot.more && fresh}
          {empty}
        </>
      ) : (
        <>
          <div ref={list} className={"flex flex-col " + (wide ? "gap-5" : "gap-[18px]")} style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid="bot-thread" data-turns-kept={bot.turns.length}>
            {items}
          </div>
          {fresh}
        </>
      )}
      {bot.pending && <BotPendingTurn key={bot.pending.ask} pending={bot.pending} />}
      {bot.error && (
        <p className="text-meta text-danger" role="alert">
          {bot.error}
        </p>
      )}
      <span className="sr-only" aria-live="polite" data-testid="bot-announce">
        {announcement(last)}
      </span>
    </div>
  );
}
