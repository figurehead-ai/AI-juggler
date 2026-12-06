/**
 * 0.5.5 J20 (docs/design/growing-lists.md §5.2) — the shared windowing
 * of a long list: only the rows around the view are mounted, between
 * two paddings that keep the scrollbar honest.
 *
 * - Heights: an estimate per row until it is drawn, then its measured
 *   height (a `ResizeObserver` catches pictures loading and folds
 *   opening). Heights are kept by row key and dropped with the row.
 * - The window: one view above and below, and at least 6 rows each way.
 * - Steady scrolling, by row key: WKWebView has no CSS `overflow-anchor`
 *   (see `rail-hold.tsx`), so whenever rows change above the view (a
 *   page put in or let go, a height measured, a refresh) the row the
 *   reader was at keeps its place on screen. The window is worked out
 *   from that kept place in the same frame, so the row is mounted even
 *   when everything above it moved.
 * - Two edges. `top` (lists, tables, the feed): new rows at the top show
 *   only while the reader is at the top. `bottom` (a conversation): it
 *   opens at the newest and stays there while the reader is there;
 *   scrolled up, nothing moves and `pill` says there is more below.
 * - `keep`: a row always mounted (the focused one, a find's match).
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";
import { indexAt, prefixOffsets, windowRange } from "./list-window";

/** How close to the bottom counts as at it (px). */
const AT_EDGE_PX = 48;
/** Rows past the window a kept row may pull in. */
const KEEP_REACH = 150;

export type ListWindowOptions = {
  /** The kept rows' keys, in order. */
  keys: readonly string[];
  /** A row's height before it's measured (px). */
  estimate: (index: number) => number;
  /** Space between two rows (a flex gap, px). */
  gap?: number;
  /** Every row has its estimated height: nothing is measured. */
  fixed?: boolean;
  /** Space above the first kept row (rows let go or not read yet, px). */
  before?: number;
  /** Space below the last kept row (px). */
  after?: number;
  edge: "top" | "bottom";
  /** The box that scrolls: the list's own (`own`), else its nearest
   * scrolling ancestor (or the page). */
  box: RefObject<HTMLElement | null>;
  own: boolean;
  /** The element whose children are the rows. */
  list: RefObject<HTMLElement | null>;
  /** The data attribute that holds a row's key (`rowKey` → `data-row-key`). */
  keyAttr?: string;
  /** A row always mounted. */
  keep?: string | null;
  /** The newest row's key and revision (bottom edge): a change while the
   * reader is scrolled up shows the pill. */
  lastKey?: string | null;
};

export type ListWindow = {
  from: number;
  to: number;
  /** Extra rows mounted outside the window (`keep`). */
  extra: number[];
  offsets: number[];
  padTop: number;
  padBottom: number;
  /** Rows below came while the reader was scrolled up (bottom edge). */
  pill: boolean;
  /** At the newest edge now. */
  atEdge: () => boolean;
  /** The box has been placed once (bottom edge: opened at the newest).
   * Before that the view's top is the box's unplaced 0, not the reader's. */
  placed: () => boolean;
  /** To the newest edge (bottom: the end; top: the start). */
  toEdge: () => void;
  /** Brings a row into view (a third of the way down), drawn first. */
  reveal: (key: string) => void;
  /** Call from the box's own `onScroll` when `own`. */
  onScroll: () => void;
  /** The view's top over the kept rows (px) and its height. */
  view: { top: number; height: number };
};

/** The nearest ancestor that scrolls (or null: the page). */
function scrollParent(node: HTMLElement | null): HTMLElement | null {
  for (let at = node?.parentElement ?? null; at; at = at.parentElement) {
    const { overflowY } = getComputedStyle(at);
    if (overflowY === "auto" || overflowY === "scroll") return at;
  }
  return null;
}

type Geometry = { scrollTop: number; height: number; base: number; scrollHeight: number };

export function useListWindow(options: ListWindowOptions): ListWindow {
  const { keys, estimate, gap = 0, fixed = false, before = 0, after = 0, edge, box, own, list, keyAttr = "rowKey", keep = null, lastKey = null } = options;
  const heights = useRef(new Map<string, number>());
  const [version, setVersion] = useState(0);
  const [view, setView] = useState({ top: 0, height: typeof window === "undefined" ? 800 : window.innerHeight });
  const [pill, setPill] = useState(false);
  /** Bottom edge, at the newest, in a box that doesn't scroll (all of it
   * fits, or no layout at all): the window is the newest rows. */
  const [atEnd, setAtEnd] = useState(edge === "bottom");
  /** The row the reader is at, and how far the view's top is into it. */
  const anchor = useRef<{ key: string; delta: number } | null>(null);
  /** Bottom edge: the reader is at the newest. */
  const stuck = useRef(edge === "bottom");
  const opened = useRef(false);
  const seenLast = useRef<string | null>(null);

  // Heights of rows no longer kept are dropped (the map stays bounded).
  useMemo(() => {
    if (heights.current.size <= keys.length * 2) return;
    const live = new Set(keys);
    for (const key of heights.current.keys()) if (!live.has(key)) heights.current.delete(key);
  }, [keys]);

  const offsets = useMemo(
    () => prefixOffsets(keys.length, (index) => (fixed ? estimate(index) : (heights.current.get(keys[index]!) ?? estimate(index))), gap),
    // `version` bumps when a height is measured.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [keys, estimate, gap, fixed, version],
  );
  const total = offsets[keys.length] ?? 0;

  const scroller = useCallback((): HTMLElement | null => (own ? box.current : scrollParent(list.current)), [own, box, list]);

  /** The scroller's geometry, and where the kept rows start in it. */
  const geometry = useCallback((): Geometry | null => {
    const element = list.current;
    if (!element) return null;
    const outer = scroller();
    if (outer) {
      const base = element.getBoundingClientRect().top - outer.getBoundingClientRect().top + outer.scrollTop + before;
      return { scrollTop: outer.scrollTop, height: outer.clientHeight || window.innerHeight, base, scrollHeight: outer.scrollHeight };
    }
    const base = element.getBoundingClientRect().top + window.scrollY + before;
    return { scrollTop: window.scrollY, height: window.innerHeight, base, scrollHeight: document.documentElement.scrollHeight };
  }, [list, scroller, before]);

  const scrollTo = useCallback(
    (top: number) => {
      const outer = scroller();
      if (outer) outer.scrollTop = top;
      else window.scrollTo(0, top);
    },
    [scroller],
  );

  const atEdgeOf = (geo: Geometry): boolean => (edge === "bottom" ? geo.scrollHeight - geo.scrollTop - geo.height < AT_EDGE_PX : geo.scrollTop - (geo.base - before) <= 4);

  const capture = useCallback(
    (geo: Geometry, at: readonly number[]) => {
      const y = geo.scrollTop - geo.base;
      if (keys.length === 0) {
        anchor.current = null;
        return;
      }
      const index = indexAt(at, Math.max(0, y));
      anchor.current = { key: keys[index]!, delta: y - at[index]! };
    },
    [keys],
  );

  const look = useCallback(() => {
    const geo = geometry();
    if (!geo) return;
    const top = geo.scrollTop - geo.base;
    setView((now) => (now.top === top && now.height === geo.height ? now : { top, height: geo.height }));
    if (edge === "bottom") {
      stuck.current = atEdgeOf(geo);
      if (stuck.current) setPill(false);
    }
    capture(geo, offsets);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [geometry, edge, capture, offsets]);

  // The page (or an ancestor) scrolls the list: follow it.
  useLayoutEffect(() => {
    if (own) return undefined;
    const outer = scroller();
    const target: HTMLElement | Window = outer ?? window;
    target.addEventListener("scroll", look, { passive: true });
    window.addEventListener("resize", look);
    return () => {
      target.removeEventListener("scroll", look);
      window.removeEventListener("resize", look);
    };
  }, [own, scroller, look]);

  // Its own box resized by this commit (a line over it came or went): a
  // reader at the newest stays at it before anything reads or paints the
  // box (0.5.5 pass 4: the newest was cut by the line's height until the
  // observer below caught up). The observer covers resizes from outside.
  const boxHeight = useRef<number | null>(null);
  useLayoutEffect(() => {
    const outer = own ? box.current : null;
    if (!outer) return;
    const height = outer.clientHeight;
    if (boxHeight.current !== null && height !== boxHeight.current && edge === "bottom" && stuck.current) outer.scrollTop = outer.scrollHeight;
    boxHeight.current = height;
  });

  // Its own box resizing (a line over it came or went) is a scroll too.
  useEffect(() => {
    const outer = own ? box.current : null;
    if (!outer || typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(() => {
      // A reader at the newest stays at it in this frame (0.5.5 pass 4):
      // through `look` alone the box came back down a render later, so
      // the frame the line came in showed the newest cut by its height.
      if (edge === "bottom" && stuck.current) {
        const geo = geometry();
        if (geo) scrollTo(Math.max(0, geo.scrollHeight - geo.height));
      }
      look();
    });
    watch.observe(outer);
    return () => watch.disconnect();
  }, [own, box, look, edge, geometry, scrollTo]);

  // Rows changing height after they were drawn (a picture loaded, a fold
  // opened): measured again.
  const resized = useRef<ResizeObserver | null>(null);
  const watched = useRef(new Set<HTMLElement>());
  useEffect(() => {
    if (fixed || typeof ResizeObserver === "undefined") return undefined;
    const seen = watched.current;
    resized.current = new ResizeObserver((entries) => {
      const attr = `data-${keyAttr.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`)}`;
      const moved = entries.some((entry) => {
        const row = entry.target;
        if (!(row instanceof HTMLElement)) return false;
        const key = row.getAttribute(attr);
        return key !== null && row.offsetHeight > 0 && heights.current.get(key) !== row.offsetHeight;
      });
      if (moved) setVersion((n) => n + 1);
    });
    return () => {
      resized.current?.disconnect();
      resized.current = null;
      seen.clear();
    };
  }, [fixed, keyAttr]);

  /** The rows drawn, measured (and watched while they're on the page):
   * whether a height changed. */
  const measure = (element: HTMLElement): boolean => {
    let changed = false;
    const attr = `data-${keyAttr.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`)}`;
    // Rows gone from the page are no longer watched (never held).
    for (const row of watched.current) {
      if (row.isConnected) continue;
      resized.current?.unobserve(row);
      watched.current.delete(row);
    }
    // 0.5.6 finding 6: two rows with one key (a caller's duplicate) are
    // measured once a pass; their heights told apart would loop forever.
    const pass = new Set<string>();
    for (const row of element.querySelectorAll<HTMLElement>(`[${attr}]`)) {
      const key = row.getAttribute(attr);
      if (row.parentElement !== element || key === null) continue;
      if (pass.has(key)) {
        if (import.meta.env.DEV) console.warn(`list window: two rows share the key ${key}`);
        continue;
      }
      pass.add(key);
      if (resized.current && !watched.current.has(row)) {
        resized.current.observe(row);
        watched.current.add(row);
      }
      const height = row.offsetHeight;
      if (height > 0 && heights.current.get(key) !== height) {
        heights.current.set(key, height);
        changed = true;
      }
    }
    return changed;
  };

  /** Where the box should be: the newest (bottom edge, at it), or the
   * reader's row where it was; null to leave it. */
  const placeOf = (geo: Geometry): number | null => {
    if (edge === "bottom" && (!opened.current || stuck.current)) {
      opened.current = true;
      return Math.max(0, geo.scrollHeight - geo.height);
    }
    if (!anchor.current || (edge === "top" && atEdgeOf(geo) && before === 0)) return null;
    const index = keys.indexOf(anchor.current.key);
    return index >= 0 ? geo.base + (offsets[index] ?? 0) + anchor.current.delta : null;
  };

  // After each commit, before paint: measure what was drawn, then keep
  // the reader's row where it was (or the newest in view).
  useLayoutEffect(() => {
    const element = list.current;
    if (!element) return;
    if (!fixed && measure(element)) {
      setVersion((n) => n + 1);
      return;
    }
    const geo = geometry();
    if (!geo || keys.length === 0) return;
    const pinned = edge === "bottom" && stuck.current && geo.scrollHeight <= geo.height + 1;
    if (pinned !== atEnd) setAtEnd(pinned);
    const target = placeOf(geo);
    if (target !== null && Math.abs(target - geo.scrollTop) > 1) {
      scrollTo(target);
      const moved = geometry();
      if (moved) {
        const top = moved.scrollTop - moved.base;
        setView((now) => (now.top === top && now.height === moved.height ? now : { top, height: moved.height }));
      }
    }
    const now = geometry();
    if (now) capture(now, offsets);
    // Every commit that can move rows: the rows, their heights, the view,
    // the space around them, the newest's growth.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [keys, offsets, view, before, after, lastKey, edge, fixed, atEnd]);

  // Bottom edge: the newest changed while the reader was scrolled up.
  useLayoutEffect(() => {
    if (edge !== "bottom" || lastKey === null) return;
    const seen = seenLast.current;
    seenLast.current = lastKey;
    if (seen !== null && seen !== lastKey && !stuck.current) setPill(true);
  }, [edge, lastKey]);

  const range = windowRange(offsets, atEnd ? Math.max(0, total - view.height) : view.top, view.height);
  const extra: number[] = [];
  if (keep !== null) {
    const index = keys.indexOf(keep);
    if (index >= 0 && (index < range.from || index >= range.to)) {
      if (index < range.from && range.from - index <= KEEP_REACH) range.from = index;
      else if (index >= range.to && index - range.to < KEEP_REACH) range.to = index + 1;
      else extra.push(index);
    }
  }

  const toEdge = useCallback(() => {
    setPill(false);
    if (edge === "bottom") {
      stuck.current = true;
      const outer = scroller();
      scrollTo(outer ? outer.scrollHeight : document.documentElement.scrollHeight);
    } else {
      const geo = geometry();
      scrollTo(geo ? geo.base - before : 0);
    }
    setVersion((n) => n + 1);
  }, [edge, scroller, scrollTo, geometry, before]);

  const reveal = useCallback(
    (key: string) => {
      const index = keys.indexOf(key);
      const geo = geometry();
      if (index < 0 || !geo) return;
      stuck.current = false;
      anchor.current = { key, delta: -geo.height / 3 };
      const top = offsets[index]! - geo.height / 3;
      scrollTo(geo.base + top);
      setView({ top, height: geo.height });
    },
    [keys, geometry, offsets, scrollTo],
  );

  return {
    from: range.from,
    to: range.to,
    extra,
    offsets,
    padTop: before + (offsets[range.from] ?? 0),
    padBottom: total - (offsets[range.to] ?? total) + after,
    pill,
    atEdge: () => {
      const geo = geometry();
      return geo ? atEdgeOf(geo) : true;
    },
    placed: () => edge !== "bottom" || opened.current,
    toEdge,
    reveal,
    onScroll: look,
    view,
  };
}
