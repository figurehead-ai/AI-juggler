/**
 * Lists that can grow, read a page at a time (0.1.5 review: Usage and
 * History loaded hundreds of rows at once and stayed blank for seconds).
 *
 * `usePagedList(key, fetchPage)` reads the first page, and the next one
 * when asked (`loadMore`: the list's end scrolled into view, or its Load
 * more button). The backend's pages are keyset ones (`paging.rs`): a row
 * added meanwhile never shifts or repeats what's shown.
 *
 * What was read is kept in memory by key: a screen opened again shows its
 * rows at once and reads them again behind them (stale while it
 * revalidates). `prefetchPaged` fills that memory after first paint, so a
 * main screen's first open is instant too; `refreshPaged` reads every
 * shown list under a key prefix again (a backend event said it changed).
 *
 * 0.5.5 J20 (docs/design/growing-lists.md §5.2): a list drawn through
 * `WindowedList` (`useWindowedPages`) keeps at most `KEEP_PAGES` pages
 * around its view. The page furthest from the reader is let go (its
 * rows; its start cursor and size stay), and read again by that cursor
 * when the reader comes back to it. A refresh reads again only the pages
 * kept, from the first one's cursor, as many rows as they held: never
 * "the first 200", which shrank a list scrolled far and snapped it back.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { Page } from "../types/generated/Page";
import { logLoadFailure, withDeadline } from "./loading";
import type { PageRequest } from "../types/generated/PageRequest";
import { entryOf, MAX_PAGE, readBefore, readSpans, spansOf, trimmed, type Entry, type FetchPage } from "./paged-spans";

export { MAX_PAGE, type FetchPage };

export type { Page, PageRequest };

/** Rows a page asks for unless told. */
export const PAGE_SIZE = 50;

/** 0.5.5 J20: the most pages a windowed list keeps around its view. */
export const KEEP_PAGES = 10;
/** What a read past its deadline names: a list's key is for the log. */
const LIST = "the list";
/** The most rows a refresh reads again (a list drawn whole that was
 * scrolled very far), a few reads of `MAX_PAGE`. */
const REREAD_MAX = 2_000;

/** Read lists, by key (in memory, this window only). */
const memory = new Map<string, Entry<unknown>>();
/** Shown lists, by key: each one's "read again". */
const shown = new Map<string, Set<() => void>>();
/** Shared lists shown (`shared`), by key: each one's "show this read". */
const sharing = new Map<string, Map<object, () => void>>();
/** Of the shown lists' "read again", the shared ones' (AJ-E805 R3: a
 * change reads a shared list once, the others show that read). */
const sharedReads = new Set<() => void>();
/** Shared lists' first-page reads, by key: the last one asked for, and
 * the newest one shown (an older answer landing after it is dropped). */
const asked = new Map<string, number>();
const landed = new Map<string, number>();
/** Keeps the memory small: the lists opened most recently. */
const KEPT = 40;

function remember<T>(key: string, entry: Entry<T>, firstOnly = false): void {
  // J20: a windowed list is remembered by its first page only (a screen
  // opened again shows it at once), never every row it read; one whose
  // first page was let go leaves what was remembered as it was.
  if (firstOnly && (entry.above?.length ?? 0) > 0) return;
  const first = spansOf(entry)[0];
  const kept = firstOnly && first ? entryOf([first], entry.total, entry.at) : entry;
  memory.delete(key);
  memory.set(key, kept);
  while (memory.size > KEPT) memory.delete(memory.keys().next().value as string);
}

/** What's remembered for `key` (tests, and screens that peek). */
export function rememberedPage<T>(key: string): Entry<T> | undefined {
  return memory.get(key) as Entry<T> | undefined;
}

const alsoForgotten = new Set<() => void>();

/** What a module keeps from these lists (counts read with a page), to be
 * forgotten with them. */
export function forgetWithPaged(forget: () => void): void {
  alsoForgotten.add(forget);
}

/** Forgets every remembered list (tests; a sign-out). */
export function forgetPaged(): void {
  memory.clear();
  asked.clear();
  landed.clear();
  for (const forget of alsoForgotten) forget();
}

/** Reads `key`'s first page into memory now, if it isn't there: call it
 * after first paint for the screens opened most. */
export async function prefetchPaged<T>(key: string, fetchPage: FetchPage<T>, pageSize = PAGE_SIZE): Promise<void> {
  if (memory.has(key)) return;
  try {
    const page = await fetchPage({ cursor: null, limit: pageSize });
    if (!memory.has(key)) remember(key, { items: page.items, nextCursor: page.next_cursor, total: page.total, at: Date.now() });
  } catch {
    // A prefetch is a nicety: the screen reads it itself when opened.
  }
}

/** Reads every shown list whose key starts with `prefix` again (and
 * marks the remembered ones stale). AJ-E805 R3 (idle CPU, 0.5.3): a
 * shared list is read once, whatever number of places show it, and the
 * others show that read (Needs you's list was read four times for each
 * change, once by each place showing it: the rail, Home, the bell). */
export function refreshPaged(prefix: string): void {
  for (const key of [...memory.keys()]) if (key.startsWith(prefix)) (memory.get(key) as Entry<unknown>).at = 0;
  for (const [key, listeners] of shown) {
    if (!key.startsWith(prefix)) continue;
    let sharedRead = false;
    for (const again of listeners) {
      if (sharedReads.has(again)) {
        if (sharedRead) continue;
        sharedRead = true;
      }
      again();
    }
  }
}

export type PagedList<T> = {
  /** The rows kept, in order (every row read, unless the list is
   * windowed: then the pages around its view). */
  items: T[];
  /** The whole list's size, when the backend knows it. */
  total: number | null;
  /** Nothing to show yet: the first read is under way (show a skeleton). */
  loading: boolean;
  /** The rows shown are remembered ones, being read again. */
  stale: boolean;
  /** The next page is being read. */
  loadingMore: boolean;
  /** Another page follows. */
  hasMore: boolean;
  /** The last read failed (the rows shown, if any, stay). */
  error: unknown;
  loadMore: () => void;
  refresh: () => void;
  /** J20: rows let go above `items` (a windowed list read far down). */
  skipped?: number;
  /** J20: rows let go below `items` (read again by `loadMore`). */
  skippedAfter?: number;
  /** J20: reads again the page let go just above `items`. */
  loadBefore?: () => void;
  /** J20: that page is being read. */
  loadingBefore?: boolean;
  /** J20: back to the list's first page (Home). */
  restart?: () => void;
  /** J20: pages kept now (the proof reads it). */
  pagesKept?: number;
};

type ListOptions<T> = {
  pageSize?: number;
  keyOf?: (row: T) => string;
  /** The first page when the rows are already in memory (a list the UI
   * holds): shown in the first render, then read as usual. */
  seed?: (pageSize: number) => Page<T> | null;
  /** NY1 (0.4.6 rc3a): one list wherever it's shown. A first page read
   * by any list under the key is shown by every shared one under it at
   * once, the newest read winning (Home, opened, read a need back that
   * the rail and the bell, read before, never showed). */
  shared?: boolean;
  /** J20: at most this many pages kept (a list drawn by `WindowedList`,
   * which reads again what it lets go). None: every page read is kept. */
  maxPages?: number;
};

type ListState<T> = { key: string | null; entry: Entry<T> | null; stale: boolean; loadingMore: boolean; loadingBefore: boolean; error: unknown };

/**
 * One list, a page at a time. `key` names the list and everything that
 * shapes it (its scope, its search): a new key starts again from its
 * remembered rows, or a skeleton. `null` reads nothing.
 */
export function usePagedList<T>(key: string | null, fetchPage: FetchPage<T>, options: ListOptions<T> = {}): PagedList<T> {
  const pageSize = Math.min(Math.max(options.pageSize ?? PAGE_SIZE, 1), MAX_PAGE);
  const maxRows = options.maxPages ? Math.max(1, options.maxPages) * pageSize : null;
  const windowed = maxRows !== null;
  const seeded = (): Entry<T> | undefined => {
    const page = key === null ? null : (options.seed?.(pageSize) ?? null);
    return page ? { items: page.items, nextCursor: page.next_cursor, total: page.total, at: 0 } : undefined;
  };
  const remembered = (): Entry<T> | undefined => (key === null ? undefined : ((memory.get(key) as Entry<T> | undefined) ?? seeded()));
  const fresh = (): ListState<T> => {
    const entry = remembered();
    return { key, entry: entry ?? null, stale: entry !== undefined, loadingMore: false, loadingBefore: false, error: null };
  };
  const [state, setState] = useState<ListState<T>>(fresh);
  // A new key shows its own remembered rows in this very render.
  let current = state;
  if (state.key !== key) {
    current = fresh();
    setState(current);
  }
  const fetchRef = useRef(fetchPage);
  fetchRef.current = fetchPage;
  const keyOfRef = useRef(options.keyOf);
  keyOfRef.current = options.keyOf;
  // Each read carries the generation it was started in; an answer for
  // an older one (the key changed, a refresh started) is dropped.
  const generation = useRef(0);
  const entryRef = useRef<Entry<T> | null>(current.entry);
  entryRef.current = current.entry;
  const busyMore = useRef(false);
  const shared = options.shared === true;
  // This list, among the shared ones under its key.
  const [self] = useState(() => ({}));

  const readFrom = useCallback(
    (fromStart: boolean) => {
      if (key === null) return;
      const mine = ++generation.current;
      const order = shared ? (asked.get(key) ?? 0) + 1 : 0;
      if (shared) asked.set(key, order);
      busyMore.current = false;
      // J20: read again the pages kept, from the first one's cursor, as
      // many rows as they hold (a refresh never shrinks a list scrolled
      // far, nor snaps it back); the pages let go above stay let go.
      const before = fromStart ? null : entryRef.current;
      const above = before?.above ?? [];
      const cursor = above.length > 0 ? (spansOf(before!)[0]?.cursor ?? null) : null;
      const shownRows = before?.items.length ?? 0;
      const want = Math.min(Math.max(pageSize, shownRows), maxRows ?? REREAD_MAX);
      setState((now) => (now.key === key ? { ...now, stale: now.entry !== null, error: null } : now));
      // AJ-E1552: within the read deadline, or it failed (logged): never a
      // skeleton for ever.
      // One page shown (or none yet): one read, as the backend pages it.
      readSpans(LIST, fetchRef.current, cursor, want, shownRows <= pageSize).then(
        ({ spans, total }) => {
          if (generation.current !== mine) return;
          // A newer read under the key is shown already: this one is older.
          if (shared && order < (landed.get(key) ?? 0)) return;
          const entry = entryOf(spans, total, Date.now(), above, 0);
          remember(key, entry, windowed);
          setState({ key, entry, stale: false, loadingMore: false, loadingBefore: false, error: null });
          if (!shared) return;
          landed.set(key, order);
          // The newest read asked for shows itself in the others (in a burst
          // of reads, one each, theirs land too: one render, not one a read).
          if (order === asked.get(key)) for (const [who, show] of sharing.get(key) ?? []) if (who !== self) show();
        },
        (error: unknown) => {
          if (generation.current !== mine) return;
          logLoadFailure(key ?? "a list", error);
          setState((now) => (now.key === key ? { ...now, stale: false, error } : now));
        },
      );
    },
    [key, pageSize, shared, self, windowed, maxRows],
  );
  const readFirst = useCallback(() => readFrom(false), [readFrom]);
  const restart = useCallback(() => readFrom(true), [readFrom]);

  // Another shared list under the key read it: shown here too, unless this
  // one shows more rows than that read did (then it reads its own).
  const showRead = useCallback(() => {
    const entry = key === null ? undefined : rememberedPage<T>(key);
    if (!entry) return;
    if (entry.nextCursor !== null && entry.items.length < (entryRef.current?.items.length ?? 0)) {
      readFirst();
      return;
    }
    setState((now) => (now.key === key ? { ...now, entry, stale: false, error: null } : now));
  }, [key, readFirst]);

  // A page read at an edge lands (dropped when the key or a refresh moved
  // on): `build` puts it in what is kept then.
  const settle = useCallback(
    (work: Promise<(before: Entry<T>) => Entry<T>>, entry: Entry<T>, flag: "loadingMore" | "loadingBefore") => {
      const mine = generation.current;
      work.then(
        (build) => {
          busyMore.current = false;
          if (generation.current !== mine || key === null) return;
          const next = build(entryRef.current ?? entry);
          remember(key, next, windowed);
          setState((now) => (now.key === key ? { ...now, entry: next, [flag]: false, error: null } : now));
        },
        (error: unknown) => {
          busyMore.current = false;
          if (generation.current !== mine) return;
          setState((now) => (now.key === key ? { ...now, [flag]: false, error } : now));
        },
      );
    },
    [key, windowed],
  );

  const loadMore = useCallback(() => {
    const entry = entryRef.current;
    if (key === null || !entry || entry.nextCursor === null || busyMore.current) return;
    busyMore.current = true;
    const cursor = entry.nextCursor;
    setState((now) => (now.key === key ? { ...now, loadingMore: true } : now));
    const read = withDeadline(LIST, fetchRef.current({ cursor, limit: pageSize })).then((page) => (before: Entry<T>) => {
      const keyOf = keyOfRef.current;
      const seen = keyOf ? new Set(before.items.map(keyOf)) : null;
      const added = seen && keyOf ? page.items.filter((row) => !seen.has(keyOf(row))) : page.items;
      const spans = [...spansOf(before), { cursor, rows: added, next: page.next_cursor }];
      const after = Math.max(0, (before.after ?? 0) - added.length);
      return trimmed(entryOf(spans, page.total ?? before.total, before.at, before.above, after), maxRows, "top");
    });
    settle(read, entry, "loadingMore");
  }, [key, pageSize, maxRows, settle]);

  // J20: the page let go just above the kept ones, read again by its
  // cursor. Rows put in above meanwhile can push its end past where the
  // kept ones start: it reads on (a few reads at most) until it meets
  // them, by cursor or by a row already kept.
  const loadBefore = useCallback(() => {
    const entry = entryRef.current;
    const gone = entry?.above?.[entry.above.length - 1];
    if (key === null || !entry || !gone || busyMore.current) return;
    busyMore.current = true;
    const meets = spansOf(entry)[0]?.cursor ?? null;
    setState((now) => (now.key === key ? { ...now, loadingBefore: true } : now));
    const keyOf = keyOfRef.current;
    const read = readBefore(LIST, fetchRef.current, gone, meets, keyOf ? new Set(entry.items.map(keyOf)) : null, keyOf, pageSize).then(({ rows, next }) => (before: Entry<T>) => {
      const above = (before.above ?? []).slice(0, -1);
      const spans = [{ cursor: gone.cursor, rows, next }, ...spansOf(before)];
      return trimmed(entryOf(spans, before.total, before.at, above, before.after ?? 0), maxRows, "bottom");
    });
    settle(read, entry, "loadingBefore");
  }, [key, pageSize, maxRows, settle]);

  // Read (again) when shown, and whenever someone says it changed.
  useEffect(() => {
    if (key === null) return;
    readFirst();
    const listeners = shown.get(key) ?? new Set<() => void>();
    listeners.add(readFirst);
    shown.set(key, listeners);
    if (shared) sharedReads.add(readFirst);
    return () => {
      generation.current++;
      listeners.delete(readFirst);
      sharedReads.delete(readFirst);
      if (listeners.size === 0) shown.delete(key);
    };
  }, [key, readFirst, shared]);

  useEffect(() => {
    if (key === null || !shared) return undefined;
    const lists = sharing.get(key) ?? new Map<object, () => void>();
    lists.set(self, showRead);
    sharing.set(key, lists);
    return () => {
      lists.delete(self);
      if (lists.size === 0) sharing.delete(key);
    };
  }, [key, shared, self, showRead]);

  const entry = current.entry;
  const above = entry?.above ?? [];
  const after = entry?.after ?? 0;
  return {
    items: entry?.items ?? [],
    total: entry?.total ?? null,
    loading: key !== null && entry === null && current.error === null,
    stale: current.stale,
    loadingMore: current.loadingMore,
    hasMore: entry !== null && entry.nextCursor !== null,
    error: current.error,
    loadMore,
    refresh: readFirst,
    skipped: above.reduce((sum, gone) => sum + gone.count, 0),
    skippedAfter: after,
    loadBefore,
    loadingBefore: current.loadingBefore,
    restart,
    pagesKept: entry ? spansOf(entry).length : 0,
  };
}

/** J20: a list drawn by `WindowedList`: at most `KEEP_PAGES` pages kept
 * around its view, the rest read again by cursor when the reader comes
 * back to them. */
export function useWindowedPages<T>(key: string | null, fetchPage: FetchPage<T>, options: Omit<ListOptions<T>, "maxPages" | "shared"> = {}): PagedList<T> {
  return usePagedList(key, fetchPage, { ...options, maxPages: KEEP_PAGES });
}

/** A page of a list held whole in the UI (a preview, a test): the same
 * shape as the backend's, offset-cursored. */
export function pageOf<T>(rows: T[], request: PageRequest): Page<T> {
  const start = request.cursor ? Number(request.cursor) : 0;
  const limit = Math.min(Math.max(request.limit ?? PAGE_SIZE, 1), MAX_PAGE);
  const items = rows.slice(start, start + limit);
  const end = start + items.length;
  return { items, next_cursor: end < rows.length ? String(end) : null, total: rows.length };
}
