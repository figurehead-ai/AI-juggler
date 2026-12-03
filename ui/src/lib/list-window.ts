/**
 * 0.5.5 J20 (docs/design/growing-lists.md §5.2) — the window math every
 * long list shares: where each row starts (prefix sums of its height),
 * which row a point falls in, and which rows to draw for a view. The
 * rail (`rail-window.ts`), the paged lists (`WindowedList`) and a
 * conversation's turns all draw through it, so a list mounts only the
 * rows around its view whatever it holds.
 *
 * Offsets are rebuilt in one pass when heights change: with at most ~10
 * pages kept (`paged.ts` KEEP_PAGES, the conversation's TURNS_KEPT) a
 * list holds a few hundred rows, so a pass is microseconds and a tree of
 * sums would only add code.
 */

/** Rows drawn beyond each edge of the view, at least. */
export const OVERSCAN_ROWS = 6;

/** Where each row starts: `out[i]` is row i's top, `out[count]` the
 * whole height. `gap` is the space between two rows (a flex gap). */
export function prefixOffsets(count: number, heightOf: (index: number) => number, gap = 0): number[] {
  const out = new Array<number>(count + 1);
  out[0] = 0;
  for (let i = 0; i < count; i += 1) out[i + 1] = out[i]! + heightOf(i) + (i < count - 1 ? gap : 0);
  return out;
}

/** The first row that ends below `y` (the row `y` falls in); the last
 * row for a `y` past the end, 0 for an empty list. */
export function indexAt(offsets: readonly number[], y: number): number {
  const count = offsets.length - 1;
  if (count <= 0) return 0;
  let lo = 0;
  let hi = count - 1;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (offsets[mid + 1]! <= y) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** The rows to draw for a view `[top, top + height)` over the list:
 * `[from, to)`, reaching `overscanPx` beyond each edge (one view by
 * default) and at least `overscanRows` rows. */
export function windowRange(
  offsets: readonly number[],
  top: number,
  height: number,
  { overscanPx = height, overscanRows = OVERSCAN_ROWS }: { overscanPx?: number; overscanRows?: number } = {},
): { from: number; to: number } {
  const count = offsets.length - 1;
  if (count <= 0) return { from: 0, to: 0 };
  const from = Math.max(0, indexAt(offsets, Math.max(0, top - overscanPx)) - overscanRows);
  const to = Math.min(count, indexAt(offsets, Math.max(0, top + height + overscanPx)) + 1 + overscanRows);
  return { from, to: Math.max(from, to) };
}

/** The rail's window (AJ-E1554): the rows from the first that ends
 * within `overscan` px above the view to the last that starts within
 * `overscan` px below it, and the space above and below them. */
export function windowOfHeights(heights: readonly number[], top: number, height: number, overscan = 240): { start: number; end: number; before: number; after: number } {
  const offsets = prefixOffsets(heights.length, (index) => heights[index]!);
  const total = offsets[heights.length]!;
  let start = 0;
  while (start < heights.length && offsets[start + 1]! < top - overscan) start += 1;
  let end = start;
  while (end < heights.length && offsets[end]! < top + height + overscan) end += 1;
  return { start, end, before: offsets[start]!, after: total - offsets[end]! };
}
