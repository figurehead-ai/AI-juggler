/**
 * 0.5.5 J20 (docs/design/growing-lists.md §5.2) — a long list, a page at
 * a time, drawing only the rows in view. Grown from `PagedList` (0.1.5
 * review: hundreds of rows drawn at once), which is now this component.
 * Fed by `useWindowedPages` (or `usePagedList`):
 * - a skeleton in the very first render while nothing is read yet;
 * - only the rows in (and around) the scrolled view are mounted, between
 *   two paddings that keep the scrollbar honest (`use-list-window.ts`:
 *   estimated heights by row kind, measured once drawn, one view of
 *   overscan and at least 6 rows);
 * - steady: the row the reader is at keeps its place when rows change
 *   above it (a page read again or let go, a height measured);
 * - at most `KEEP_PAGES` pages kept: a page let go above is read again
 *   by its cursor when the reader comes back to it (and Load earlier
 *   does the same by keyboard);
 * - the next page is read when the list's end scrolls near, and a Load
 *   more button does the same by keyboard (or where scrolling can't);
 * - ↑/↓, Page Up/Down, Home and End move between rows, drawing the one
 *   reached; the focused row stays mounted wherever the list scrolls;
 * - `pinned` is drawn above the rows, never windowed.
 * It scrolls with whatever scrolls around it (the page), not in a box of
 * its own, unless `maxHeight` gives it one.
 */
import { useCallback, useEffect, useMemo, useRef, type JSX, type ReactNode } from "react";
import type { PagedList as Paged } from "../lib/paged";
import { useLoadDeadline } from "../lib/loading";
import { useListWindow } from "../lib/use-list-window";
import { LoadingState } from "./LoadingState";
import { useFocusKey, useWindowedKeys } from "./windowed-keys";

/** How near the end (px) the next page is read. */
const AHEAD = 600;

export type WindowedListProps<T> = {
  list: Paged<T>;
  /** A row's id, unique in the list. */
  keyOf: (row: T) => string;
  /** One row's content (its `<li>` is the list's). `index` is its place
   * among the rows kept. */
  renderRow: (row: T, index: number) => ReactNode;
  /** A row's height before it's measured (px). */
  rowHeight?: number;
  /** J20: a row's kind, for an estimate of its own (`heights`). */
  kindOf?: (row: T) => string;
  /** J20: the estimated height of each kind (px). */
  heights?: Readonly<Record<string, number>>;
  /** J20: every row is `rowHeight` tall: nothing is measured. */
  fixed?: boolean;
  /** J20: drawn above the rows, never windowed (pinned needs, held asks). */
  pinned?: ReactNode;
  /** What the list is, for screen readers. */
  label: string;
  /** Said when the list has no rows. */
  empty: ReactNode;
  /** Skeleton rows while the first page is read. */
  skeletonRows?: number;
  /** Scroll in a box of this height instead of with the page (px, or a
   * CSS length such as "min(30rem, 50vh)"). */
  maxHeight?: number | string;
  /** Plain rows, no box of their own (a list that is a sheet's whole
   * content, under its columns' headings). */
  plain?: boolean;
  /** D-117 round 2 (AJ-E3609): rows told apart by space, no rule between
   * them, in a box without an edge (the session lists). The other lists
   * keep their rules until their screen's calm pass. */
  calm?: boolean;
  /** J20: no box and no rules (a short list inside a line of text, as a
   * Bot run's steps). */
  bare?: boolean;
  className?: string;
  testId?: string;
};

/** The list's box and the rule between its rows: none for plain rows;
 * a calm list's box has no edge and its rows no rule (AJ-E3609). */
function listLook(plain: boolean, calm: boolean, bare = false): { frame: string; rule: string } {
  if (bare) return { frame: "", rule: "" };
  if (plain) return { frame: "overflow-hidden", rule: "border-t border-hairline/60 first:border-t-0" };
  if (calm) return { frame: "overflow-hidden rounded-xl border border-frame bg-surface", rule: "" };
  return { frame: "overflow-hidden rounded-xl border border-hairline bg-surface", rule: "border-t border-hairline/60 first:border-t-0" };
}

type Shown<T> = Required<Pick<WindowedListProps<T>, "rowHeight" | "fixed" | "skeletonRows" | "plain" | "calm" | "className" | "testId">> & WindowedListProps<T>;

export function WindowedList<T>(props: WindowedListProps<T>): JSX.Element {
  const shown: Shown<T> = { rowHeight: 44, fixed: false, skeletonRows: 6, plain: false, calm: false, className: "", testId: "paged-list", ...props };
  const { frame, rule } = listLook(shown.plain, shown.calm, shown.bare);
  const { list } = shown;
  if (list.loading || list.items.length === 0) return <ListStates {...shown} frame={frame} rule={rule} />;
  return <WindowedRows {...shown} frame={frame} rule={rule} />;
}

/** Keys in order, the same array until they change (offsets follow them). */
function useStableKeys<T>(items: readonly T[], keyOf: (row: T) => string): string[] {
  const fresh = items.map(keyOf);
  const joined = fresh.join("\u0000");
  // The same keys are the same array, whatever new array holds the rows.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(() => fresh, [joined]);
}

/** The next page when the end of what's kept comes near; the page let
 * go above when the start of what's kept does. */
function useEdgeReads<T>(list: Paged<T>, kept: number, top: number, height: number): void {
  const { hasMore, loadingMore, loadMore, loadBefore, loadingBefore } = list;
  const skipped = list.skipped ?? 0;
  useEffect(() => {
    if (hasMore && !loadingMore && kept - (top + height) < AHEAD) loadMore();
  }, [hasMore, loadingMore, loadMore, kept, top, height]);
  useEffect(() => {
    if (skipped > 0 && loadBefore && !loadingBefore && !loadingMore && top < AHEAD) loadBefore();
  }, [skipped, loadBefore, loadingBefore, loadingMore, top]);
}

function WindowedRows<T>({ list, keyOf, renderRow, rowHeight, kindOf, heights, fixed, pinned, label, maxHeight, className, testId, frame, rule }: Shown<T> & { frame: string; rule: string }): JSX.Element {
  const { items } = list;
  const skipped = list.skipped ?? 0;
  const skippedAfter = list.skippedAfter ?? 0;
  const own = maxHeight !== undefined;
  const box = useRef<HTMLDivElement | null>(null);
  const listRef = useRef<HTMLUListElement | null>(null);
  const focus = useFocusKey();
  const keys = useStableKeys(items, keyOf);
  const estimate = useCallback(
    (index: number) => {
      const row = items[index];
      return row !== undefined && kindOf && heights ? (heights[kindOf(row)] ?? rowHeight) : rowHeight;
    },
    // The rows behind `keys`: a new row list is a new estimate.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keys, kindOf, heights, rowHeight],
  );
  // Rows let go are estimated by the rows measured so far (a page read
  // again lands where it was, then the reader's row keeps its place).
  const average = useRef(rowHeight);
  const win = useListWindow({ keys, estimate, fixed, before: skipped * average.current, after: skippedAfter * average.current, edge: "top", box, own, list: listRef, keep: focus[0] });
  const kept = win.offsets[keys.length] ?? 0;
  if (keys.length > 0 && kept > 0) average.current = kept / keys.length;
  useEdgeReads(list, kept, win.view.top, win.view.height);
  const more = skippedAfter > 0 || list.hasMore;
  const { onFocus, onBlur, onKeyDown } = useWindowedKeys(listRef, keys, win, { skipped, more, restart: list.restart, loadMore: list.loadMore }, focus);
  const total = skipped + items.length + skippedAfter;
  const setSize = list.total ?? (more ? -1 : total);
  const row = (index: number, extra: boolean) => (
    <li
      key={keys[index]}
      data-row-key={keys[index]}
      data-index={index}
      aria-setsize={setSize}
      aria-posinset={skipped + index + 1}
      className={rule}
      style={extra ? { position: "absolute", left: 0, right: 0, top: win.padTop - (win.offsets[win.from] ?? 0) + (win.offsets[index] ?? 0) } : undefined}
    >
      {renderRow(items[index]!, index)}
    </li>
  );
  const rows: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) rows.push(row(index, false));
  for (const index of win.extra) rows.push(row(index, true));
  const busy = list.stale || list.loadingMore || list.loadingBefore === true;
  return (
    // A box that scrolls on its own can be reached by keyboard, even when its rows hold nothing focusable (WCAG 2.1.1).
    <div
      ref={box}
      className={className}
      style={own ? { maxHeight, overflowY: "auto" } : undefined}
      onScroll={own ? win.onScroll : undefined}
      {...(own ? { tabIndex: 0, role: "region", "aria-label": label } : {})}
      data-testid={testId}
      data-stale={list.stale ? "true" : undefined}
      data-rows-kept={items.length}
      data-pages-kept={list.pagesKept}
      data-rows-total={list.total ?? total}
    >
      {pinned}
      {skipped > 0 && list.loadBefore && (
        <button type="button" onClick={list.loadBefore} disabled={list.loadingBefore} className="mb-2 self-start text-xs text-accent-hi hover:underline disabled:text-muted" data-testid={`${testId}-earlier`}>
          {list.loadingBefore ? "Loading earlier…" : `Load earlier (${skipped} more)`}
        </button>
      )}
      <ul ref={listRef} tabIndex={-1} aria-label={label} aria-busy={busy ? "true" : undefined} className={`relative outline-none ${frame}`} onKeyDown={onKeyDown} onFocus={onFocus} onBlur={onBlur} style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }}>
        {rows}
      </ul>
      <ListFoot list={list} more={more} testId={testId} />
    </div>
  );
}

/** Load more (the keyboard's way to the next page), and a failed read. */
function ListFoot<T>({ list, more, testId }: { list: Paged<T>; more: boolean; testId: string }): JSX.Element {
  const left = list.total !== null ? Math.max(0, list.total - (list.skipped ?? 0) - list.items.length) : null;
  return (
    <>
      {more && (
        <button type="button" onClick={list.loadMore} disabled={list.loadingMore} className="mt-2 self-start text-xs text-accent-hi hover:underline disabled:text-muted" data-testid={`${testId}-more`}>
          {list.loadingMore ? "Loading more…" : left !== null ? `Load more (${left} more)` : "Load more"}
        </button>
      )}
      {list.error !== null && list.items.length > 0 && (
        <p className="mt-1 text-xs text-warning" role="alert">
          The rest couldn't be read. <button type="button" className="underline" onClick={list.refresh}>Try again</button>
        </p>
      )}
    </>
  );
}

/** AJ-E1552: the skeleton only while the first page is read (Still
 * loading after 3 s; the read's deadline makes a hung one an error with
 * Retry); no rows is the list's own empty state. */
function ListStates<T>({ list, label, empty, pinned, skeletonRows, rowHeight, frame, rule, className, testId }: Shown<T> & { frame: string; rule: string }): JSX.Element {
  const { slow } = useLoadDeadline(list.loading, label, { timeoutMs: Number.POSITIVE_INFINITY });
  const state = list.loading ? "loading" : list.error ? "error" : "empty";
  return (
    <LoadingState
      state={state}
      slow={slow}
      what={label.toLowerCase()}
      onRetry={list.refresh}
      empty={
        <div className={className} data-testid={`${testId}-empty`}>
          {pinned}
          {empty}
        </div>
      }
      skeleton={
        <ul aria-label={label} aria-busy="true" className={`${frame} ${className}`} data-testid={`${testId}-skeleton`}>
          {Array.from({ length: skeletonRows }, (_, i) => (
            <li key={i} aria-hidden="true" className={`flex items-center gap-3 px-4 ${rule}`} style={{ height: rowHeight }}>
              <span className="size-2 shrink-0 animate-pulse rounded-full bg-skeleton" />
              <span className="h-3 flex-1 animate-pulse rounded bg-skeleton" style={{ maxWidth: `${60 + ((i * 17) % 30)}%` }} />
              <span className="h-3 w-14 shrink-0 animate-pulse rounded bg-skeleton" />
            </li>
          ))}
          <li className="sr-only">
            <output>Loading…</output>
          </li>
        </ul>
      }
    >
      {null}
    </LoadingState>
  );
}
