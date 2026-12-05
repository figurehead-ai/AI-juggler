/**
 * AJ-E2404 — the rows a Processes view shows, read a page at a time and
 * kept live:
 * - a view opened again shows its last rows at once (kept in memory, this
 *   window only) and reads them again behind them;
 * - the next page is read when the list's end comes near (`loadMore`);
 * - when the backend says the graph changed (`processes://changed`), the
 *   pages already shown are read again, one refresh at a time, so a busy
 *   Mac never queues them up.
 *
 * 0.5.5 J20 (W14): at most 10 pages (2,000 rows) are kept around the
 * view: read far down, the top pages are let go (their cursor kept) and
 * read again as the start nears; a change reads again only the pages
 * kept, from the first kept page's cursor (before: every page read so
 * far, from the start, for each change: 25 reads at 5,000 rows), and
 * Load more reads one page, not every page again.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { entryOf, readSpans, spansOf, trimmed, type Entry } from "../../lib/paged-spans";
import {
  onProcessesChanged,
  processesPage,
  processesStatus,
  processQuery,
  type ProcessCountsInfo,
  type ProcessGraphRowInfo,
  type ProcessQueryInput,
} from "../../lib/ipc/processes";

/** Rows a page asks for (the backend's most). */
export const PAGE_ROWS = 200;
/** J20: the most rows kept around the view (10 pages). */
const KEPT_ROWS = 10 * PAGE_ROWS;

type Kept = { key: string; entry: Entry<ProcessGraphRowInfo>; counts: ProcessCountsInfo | null; degraded: boolean };

/** What a read does: the first page, the kept pages again, the next
 * page, or the page let go just above. */
type Read = "first" | "again" | "more" | "before";

/** The last rows of each view, by its query (in memory only). */
const kept = new Map<string, Kept>();
const KEPT_VIEWS = 12;

/** Tests: forget what was kept. */
export function forgetProcessRows(): void {
  kept.clear();
}

function keyOf(query: ProcessQueryInput): string {
  return JSON.stringify(query);
}

/** The page's first view (Needs attention, no filter), read in idle time
 * after the first paint, so opening Processes shows its rows at once and
 * reads them again behind them. Kept only if nothing newer was. */
export async function prefetchProcessRows(): Promise<void> {
  const query = processQuery({ view: "attention" });
  const key = keyOf(query);
  if (kept.has(key)) return;
  const [status, page] = await Promise.all([processesStatus(), processesPage(query, { cursor: null, limit: PAGE_ROWS })]);
  if (kept.has(key)) return;
  kept.set(key, { key, entry: entryOf([{ cursor: null, rows: page.items, next: page.next_cursor }], page.total ?? page.items.length, Date.now()), counts: status.counts, degraded: status.ledger_degraded });
}

type Fetch = (request: { cursor: string | null; limit: number | null }) => Promise<{ items: ProcessGraphRowInfo[]; next_cursor: string | null; total: number | null }>;

/** The rows kept after a read of `kind` (J20): one page more (the top
 * let go past 10 pages), the page let go just above (the bottom let go),
 * or the kept pages again from the first kept page's cursor. */
async function nextEntry(kind: Read, known: Entry<ProcessGraphRowInfo> | null, fetch: Fetch): Promise<Entry<ProcessGraphRowInfo>> {
  if (kind === "more" && known?.nextCursor) {
    const page = await fetch({ cursor: known.nextCursor, limit: PAGE_ROWS });
    return trimmed(entryOf([...spansOf(known), { cursor: known.nextCursor, rows: page.items, next: page.next_cursor }], page.total ?? known.total, Date.now(), known.above, 0), KEPT_ROWS, "top");
  }
  const gone = known?.above?.at(-1);
  if (kind === "before" && known && gone) {
    const page = await fetch({ cursor: gone.cursor, limit: PAGE_ROWS });
    return trimmed(entryOf([{ cursor: gone.cursor, rows: page.items, next: page.next_cursor }, ...spansOf(known)], page.total ?? known.total, Date.now(), (known.above ?? []).slice(0, -1), 0), KEPT_ROWS, "bottom");
  }
  const above = kind === "first" || !known ? [] : (known.above ?? []);
  const from = known && above.length > 0 ? (spansOf(known)[0]?.cursor ?? null) : null;
  const want = Math.min(KEPT_ROWS, Math.max(PAGE_ROWS, kind === "first" || !known ? 0 : known.items.length));
  const { spans, total } = await readSpans("the processes", fetch, from, want, want <= PAGE_ROWS);
  return entryOf(spans, total, Date.now(), above, 0);
}

export interface ProcessRows {
  rows: ProcessGraphRowInfo[];
  total: number;
  counts: ProcessCountsInfo | null;
  /** The ledger can't record: nothing of AI Juggler's can be stopped. */
  degraded: boolean;
  /** The first read hasn't answered yet (and nothing was kept). */
  loading: boolean;
  /** The rows shown are this query's (not the last one's, while it reads). */
  current: boolean;
  error: string | null;
  hasMore: boolean;
  loadMore: () => void;
  refresh: () => void;
  /** J20: rows let go above the kept ones. */
  skipped: number;
  /** J20: reads the page let go just above. */
  loadBefore: () => void;
}

export function useProcessRows(query: ProcessQueryInput): ProcessRows {
  const key = keyOf(query);
  const [state, setState] = useState<Kept | null>(() => kept.get(key) ?? null);
  const [error, setError] = useState<string | null>(null);
  const busy = useRef(false);
  const again = useRef(false);
  const latest = useRef({ key, query, state });
  latest.current = { key, query, state };
  // A read can answer after the view has gone (a page closed, a test
  // ended): it's kept for the next view, never set on this one.
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  /** One read at a time; a change asked meanwhile reads the kept pages
   * again after it. */
  const read = useCallback(async (kind: Read) => {
    if (busy.current) {
      if (kind === "again" || kind === "first") again.current = true;
      return;
    }
    busy.current = true;
    const { key: readKey, query: readQuery, state: before } = latest.current;
    const fetch = (request: { cursor: string | null; limit: number | null }) => processesPage(readQuery, request);
    const known = before?.key === readKey ? before.entry : null;
    try {
      const status = await processesStatus();
      const entry = await nextEntry(kind, known, fetch);
      const next: Kept = { key: readKey, entry, counts: status.counts, degraded: status.ledger_degraded };
      kept.delete(readKey);
      kept.set(readKey, next);
      while (kept.size > KEPT_VIEWS) kept.delete(kept.keys().next().value as string);
      if (mounted.current && latest.current.key === readKey) {
        setState(next);
        setError(null);
      }
    } catch (failure) {
      if (mounted.current && latest.current.key === readKey) setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      busy.current = false;
      if (again.current && mounted.current) {
        again.current = false;
        void read("again");
      }
    }
  }, []);

  useEffect(() => {
    // 0.3.2: a new query (a session unfolded, a filter) keeps the last
    // rows on screen until its own arrive (`current` says which), so the
    // table never blanks while the backend answers.
    setState((prior) => kept.get(key) ?? prior);
    void read(kept.has(key) ? "again" : "first");
  }, [key, read]);

  useEffect(() => onProcessesChanged(() => void read("again")), [read]);

  const loadMore = useCallback(() => {
    if (latest.current.state?.entry.nextCursor) void read("more");
  }, [read]);
  const loadBefore = useCallback(() => {
    if (latest.current.state?.entry.above?.length) void read("before");
  }, [read]);

  const entry = state?.entry;
  return {
    rows: entry?.items ?? [],
    total: entry?.total ?? 0,
    counts: state?.counts ?? null,
    degraded: state?.degraded ?? false,
    loading: state === null && error === null,
    current: state?.key === key,
    error,
    hasMore: Boolean(entry?.nextCursor),
    loadMore,
    refresh: () => void read("again"),
    skipped: (entry?.above ?? []).reduce((sum, gone) => sum + gone.count, 0),
    loadBefore,
  };
}
