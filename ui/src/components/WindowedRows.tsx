/**
 * 0.5.5 J20 (docs/design/growing-lists.md §5.2) — the shared window over
 * a list whose rows draw their own `<li>` (a task card, a reminder): the
 * rows around the view only, inside the screen's own `<ul>` look, the page
 * (or its column) scrolling them. Fed by `useWindowedPages`: the next
 * page is read as the end nears and a page let go above as the start
 * nears, with Load earlier as the keyboard's way back (Load more stays the
 * screen's own button). Each row's `<li>` carries `data-row-key` (`rowKey`
 * in `render`), so it is measured once drawn.
 */
import { useCallback, useEffect, useMemo, useRef, type JSX } from "react";
import type { PagedList } from "../lib/paged";
import { useListWindow } from "../lib/use-list-window";
import { useEdgeReads } from "../lib/use-edge-reads";

export function WindowedRows<T>({
  list,
  keyOf,
  render,
  rowHeight,
  gap = 0,
  className,
  label,
  testId,
  auto = true,
  revealKey = null,
}: {
  list: PagedList<T>;
  keyOf: (row: T) => string;
  /** One row's `<li>`, with `data-row-key={rowKey}` on it. */
  render: (row: T, rowKey: string, index: number) => JSX.Element;
  /** A row's height before it's drawn (px). */
  rowHeight: number;
  /** The space between two rows (the `<ul>`'s gap, px). */
  gap?: number;
  className: string;
  label?: string;
  testId?: string;
  /** Read the next page by itself as the end nears. */
  auto?: boolean;
  /** J20: a row to bring into view once it's kept (a door to one row). */
  revealKey?: string | null;
}): JSX.Element {
  const ul = useRef<HTMLUListElement | null>(null);
  const box = useRef<HTMLElement | null>(null);
  const joined = list.items.map(keyOf).join("\u0000");
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const keys = useMemo(() => list.items.map(keyOf), [joined]);
  const estimate = useCallback(() => rowHeight, [rowHeight]);
  const skipped = list.skipped ?? 0;
  const win = useListWindow({ keys, estimate, gap, edge: "top", box, own: false, list: ul, keyAttr: "rowKey", before: skipped * (rowHeight + gap) });
  const end = win.offsets[keys.length] ?? 0;
  const { top, height } = win.view;
  useEdgeReads(list, end, top, height, { auto });
  const { reveal } = win;
  const revealable = revealKey !== null && keys.includes(revealKey);
  useEffect(() => {
    if (revealable && revealKey !== null) reveal(revealKey);
    // Once, as the row is first kept: not again as the window moves.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [revealable, revealKey]);
  const { loadBefore, loadingBefore } = list;
  const rows: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) rows.push(render(list.items[index]!, keys[index]!, index));
  return (
    <>
      {skipped > 0 && loadBefore && (
        <button type="button" onClick={loadBefore} disabled={loadingBefore} className="self-start rounded-md px-1 text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60 disabled:text-muted" data-testid={testId ? `${testId}-earlier` : undefined}>
          {loadingBefore ? "Loading…" : `Load earlier (${skipped})`}
        </button>
      )}
      <ul ref={ul} className={className} aria-label={label} style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid={testId} data-rows-kept={keys.length}>
        {rows}
      </ul>
    </>
  );
}
