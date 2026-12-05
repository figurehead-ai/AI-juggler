/**
 * 0.5.5 J20 — the pages a paged list keeps (`paged.ts`): each kept page
 * with its start cursor, the pages let go above (cursor and size, read
 * again by that cursor), the rows let go below, and the trim that keeps a
 * windowed list within its pages. Split from paged.ts (one concern each,
 * and under its size).
 */
import type { Page } from "../types/generated/Page";
import type { PageRequest } from "../types/generated/PageRequest";
import { withDeadline } from "./loading";

/** The backend's ceiling (`paging::MAX_LIMIT`). */
export const MAX_PAGE = 200;

export type FetchPage<T> = (request: PageRequest) => Promise<Page<T>>;

/** A page kept: where it starts, its rows, where the next starts. */
export type Span<T> = { cursor: string | null; rows: T[]; next: string | null };
/** A page let go above the kept ones: where it starts and its size. */
export type Gone = { cursor: string | null; count: number };

export type Entry<T> = {
  /** The rows kept, in order (the kept pages' rows). */
  items: T[];
  nextCursor: string | null;
  total: number | null;
  /** When it was read, ms. */
  at: number;
  /** The kept pages, in order (J20). */
  spans?: Span<T>[];
  /** Pages let go above them, oldest first. */
  above?: Gone[];
  /** Rows let go below them (read again from the last kept page's next). */
  after?: number;
};

export function entryOf<T>(spans: Span<T>[], total: number | null, at: number, above: Gone[] = [], after = 0): Entry<T> {
  // One page: its own rows (a screen may know a page's rows by identity).
  const items = spans.length === 1 ? spans[0]!.rows : spans.flatMap((span) => span.rows);
  return { items, nextCursor: spans[spans.length - 1]?.next ?? null, total, at, spans, above, after };
}

export function spansOf<T>(entry: Entry<T>): Span<T>[] {
  return entry.spans ?? [{ cursor: null, rows: entry.items, next: entry.nextCursor }];
}

/** Keeps `entry` within `maxRows`, letting go of whole pages at the end
 * away from the one just read (`from`): above it after a page below was
 * read, below it after one above. */
export function trimmed<T>(entry: Entry<T>, maxRows: number | null, from: "top" | "bottom"): Entry<T> {
  if (maxRows === null) return entry;
  const spans = spansOf(entry).slice();
  const above = (entry.above ?? []).slice();
  let after = entry.after ?? 0;
  let rows = spans.reduce((sum, span) => sum + span.rows.length, 0);
  while (spans.length > 1 && rows > maxRows) {
    if (from === "top") {
      const gone = spans.shift()!;
      above.push({ cursor: gone.cursor, count: gone.rows.length });
      rows -= gone.rows.length;
    } else {
      const gone = spans.pop()!;
      after += gone.rows.length;
      rows -= gone.rows.length;
    }
  }
  return entryOf(spans, entry.total, entry.at, above, after);
}

/** Rows read from `cursor` on, `want` of them at most, in reads of at
 * most `MAX_PAGE`: one page each, in order (`once`: one read only). */
export async function readSpans<T>(what: string, fetch: FetchPage<T>, cursor: string | null, want: number, once = false): Promise<{ spans: Span<T>[]; total: number | null }> {
  const spans: Span<T>[] = [];
  let at = cursor;
  let read = 0;
  let total: number | null = null;
  do {
    const limit = Math.min(Math.max(want - read, 1), MAX_PAGE);
    const page = await withDeadline(what, fetch({ cursor: at, limit }));
    spans.push({ cursor: at, rows: page.items, next: page.next_cursor });
    total = page.total ?? total;
    read += page.items.length;
    at = page.next_cursor;
    if (page.items.length === 0 || once) break;
  } while (at !== null && read < want);
  return { spans, total };
}


/** Reads at most to close a gap when a page let go is read again. */
const GAP_READS = 3;

/** J20: the page let go just above the kept ones (`gone`), read again
 * by its cursor. Rows put in above meanwhile can push its end past where
 * the kept ones start (`meets`): it reads on, a few reads at most, until
 * it meets them, by cursor or by a row already kept (`kept`). */
export async function readBefore<T>(
  what: string,
  fetch: FetchPage<T>,
  gone: Gone,
  meets: string | null,
  kept: ReadonlySet<string> | null,
  keyOf: ((row: T) => string) | undefined,
  pageSize: number,
): Promise<{ rows: T[]; next: string | null }> {
  const rows: T[] = [];
  let at = gone.cursor;
  let next: string | null = null;
  for (let read = 0; read < GAP_READS; read += 1) {
    const page = await withDeadline(what, fetch({ cursor: at, limit: Math.min(MAX_PAGE, read === 0 ? Math.max(gone.count, 1) : pageSize) }));
    const overlap = kept && keyOf ? page.items.findIndex((row) => kept.has(keyOf(row))) : -1;
    rows.push(...(overlap >= 0 ? page.items.slice(0, overlap) : page.items));
    next = page.next_cursor;
    if (overlap >= 0 || next === null || next === meets) break;
    at = next;
  }
  return { rows, next };
}
