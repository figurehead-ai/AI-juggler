/**
 * 0.5.5 J20 — a windowed list's edges: the next page read as the end of
 * what's kept comes near (when `auto`), the page let go above as its
 * start does. One rule for WindowedList, WindowedRows and the Home feed.
 */
import { useEffect } from "react";
import type { PagedList } from "./paged";

/** How near an edge (px) its next page is read, unless told. */
const AHEAD = 600;

export function useEdgeReads<T>(list: Pick<PagedList<T>, "hasMore" | "loadingMore" | "loadMore" | "skipped" | "loadBefore" | "loadingBefore">, end: number, top: number, height: number, { auto = true, ahead = AHEAD }: { auto?: boolean; ahead?: number } = {}): void {
  const { hasMore, loadingMore, loadMore, loadBefore, loadingBefore } = list;
  const skipped = list.skipped ?? 0;
  useEffect(() => {
    if (auto && hasMore && !loadingMore && end - (top + height) < ahead) loadMore();
  }, [auto, hasMore, loadingMore, loadMore, end, top, height, ahead]);
  useEffect(() => {
    if (skipped > 0 && loadBefore && !loadingBefore && !loadingMore && top < ahead) loadBefore();
  }, [skipped, loadBefore, loadingBefore, loadingMore, top, ahead]);
}
