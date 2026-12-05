/**
 * 0.5.5 J20 (docs/design/growing-lists.md S3, step 1) — a conversation's
 * turns, windowed and bottom-anchored: the session page, the driven
 * panel, a subagent's conversation and the Subagents tab draw through
 * it. Only the turns around the view are mounted (`use-list-window.ts`);
 * the store keeps at most 10 pages around the reader, where the reader
 * is told it (`setReader`). Pages let go below show as one row with
 * their height, read again when it comes into view (or by its button);
 * earlier turns load as the top comes near (Show earlier stays, the
 * keyboard's way). Opening shows the newest; new words keep the view
 * there only when the reader is already there, else the pill says so
 * and takes them down (back to the newest, if they read far back).
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";
import { atNewest, newestTurn, type FeedState } from "../../lib/conversation-feed-state";
import { setReader, showEarlier, showLater, showNewest } from "../../lib/conversation-store";
import { indexAt } from "../../lib/list-window";
import { useListWindow, type ListWindow } from "../../lib/use-list-window";
import type { TurnInfo } from "../../lib/ipc/conversations";

/** How near an edge (px) its next page is read. */
const AHEAD = 600;
/** A turn's height before it's drawn: yours are short, its replies long. */
const YOURS_PX = 72;
const ITS_PX = 220;

export type TurnRow = { kind: "turn"; turn: TurnInfo; before: TurnInfo | null } | { kind: "gap"; from: number; count: number };

/** A row's key: its turn's id, or the gap's start. */
export function rowKey(row: TurnRow): string {
  return row.kind === "turn" ? row.turn.id : `gap:${row.from}`;
}

/** The turns kept, the pages let go below them as one row, the newest. */
function turnRows(chat: Pick<FeedState, "turns" | "gap" | "tail">): TurnRow[] {
  const rows: TurnRow[] = [];
  let before: TurnInfo | null = null;
  for (const turn of chat.turns) {
    rows.push({ kind: "turn", turn, before });
    before = turn;
  }
  if (chat.gap.length > 0) {
    rows.push({ kind: "gap", from: chat.gap[0]!.from, count: chat.gap.reduce((sum, page) => sum + page.count, 0) });
    before = null;
    for (const turn of chat.tail) {
      rows.push({ kind: "turn", turn, before });
      before = turn;
    }
  }
  return rows;
}

/** Real layout (a webview, not a test's): the box scrolls its content. */
function scrolls(box: HTMLElement | null): boolean {
  return box !== null && box.scrollHeight > box.clientHeight + 1;
}

export function useTurnWindow({
  chat,
  feedKey,
  box,
  list,
  gap,
  lastKey,
  reveal,
}: {
  chat: FeedState;
  /** The conversation store's key for these turns. */
  feedKey: string | null;
  /** The box that scrolls the turns, and the list that holds them. */
  box: RefObject<HTMLElement | null>;
  list: RefObject<HTMLElement | null>;
  /** The space between two turns (px). */
  gap: number;
  /** The newest's key and revision (and anything streaming under it). */
  lastKey: string | null;
  /** Told how to draw a turn by its id (find's way to an unmounted match). */
  reveal?: RefObject<((id: string) => void) | null>;
}): { rows: TurnRow[]; win: ListWindow; toNewest: () => void; newestId: string | null } {
  const { turns, gap: below, tail } = chat;
  const rows = useMemo(() => turnRows({ turns, gap: below, tail }), [turns, below, tail]);
  const keys = useMemo(() => rows.map(rowKey), [rows]);
  const average = useRef(ITS_PX);
  const estimate = useCallback(
    (index: number) => {
      const row = rows[index];
      if (!row) return ITS_PX;
      if (row.kind === "gap") return Math.max(48, row.count * average.current);
      return row.turn.speaker === "you" ? YOURS_PX : ITS_PX;
    },
    [rows],
  );
  // The turn holding the focus stays mounted wherever the box scrolls.
  const [focused, setFocused] = useState<string | null>(null);
  useEffect(() => {
    const element = list.current;
    if (!element) return undefined;
    const inside = (event: FocusEvent) => setFocused(event.target instanceof Element ? (event.target.closest<HTMLElement>("[data-turn-id]")?.dataset.turnId ?? null) : null);
    const outside = (event: FocusEvent) => {
      if (!(event.relatedTarget instanceof Node) || !element.contains(event.relatedTarget)) setFocused(null);
    };
    element.addEventListener("focusin", inside);
    element.addEventListener("focusout", outside);
    return () => {
      element.removeEventListener("focusin", inside);
      element.removeEventListener("focusout", outside);
    };
  }, [list]);
  const win = useListWindow({ keys, estimate, gap, edge: "bottom", box, own: true, list, keyAttr: "turnId", lastKey, keep: focused });
  const drawn = win.offsets[keys.length] ?? 0;
  const turnsDrawn = keys.length - (chat.gap.length > 0 ? 1 : 0);
  if (turnsDrawn > 0 && drawn > 0) average.current = Math.max(48, drawn / Math.max(1, keys.length));

  // Where the reader is, told to the store (the turns kept follow it).
  const { top, height } = win.view;
  useEffect(() => {
    if (!feedKey || rows.length === 0) return;
    if (win.atEdge() && atNewest(chat)) {
      setReader(feedKey, null);
      return;
    }
    const row = rows[indexAt(win.offsets, Math.max(0, top))];
    setReader(feedKey, row ? (row.kind === "turn" ? row.turn.offset : row.from) : null);
    // `win` changes every render; the view and the rows are what move.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [feedKey, rows, top, height]);

  // Earlier turns as the top comes near; the pages let go below as they
  // come into view. Only where the box really scrolls (a short
  // conversation keeps its Show earlier button).
  const { earlier, loadingEarlier, loadingLater, subscription } = chat;
  const gapAt = rows.findIndex((row) => row.kind === "gap");
  useEffect(() => {
    if (!feedKey || subscription === null || !scrolls(box.current)) return;
    // The box's own top, once it was placed at the newest: the first
    // commits draw it at 0 before it scrolls to the end, which read the
    // earlier page on every open (the 0.5.5 baseline round).
    const near = win.placed() && box.current!.scrollTop < AHEAD;
    if (earlier !== null && !loadingEarlier && near) void showEarlier(feedKey);
    else if (gapAt >= 0 && !loadingLater && (win.offsets[gapAt] ?? 0) < top + height + AHEAD && (win.offsets[gapAt + 1] ?? 0) > top - AHEAD) void showLater(feedKey);
    // `win.offsets` moves with `rows`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [feedKey, subscription, earlier, loadingEarlier, loadingLater, gapAt, top, height, box]);

  // Find (⌘F) draws a turn it reached through the window.
  const { reveal: show } = win;
  useLayoutEffect(() => {
    if (reveal) reveal.current = show;
  }, [reveal, show]);

  const toNewest = useCallback(() => {
    if (feedKey) {
      setReader(feedKey, null);
      showNewest(feedKey);
    }
    win.toEdge();
  }, [feedKey, win]);

  return { rows, win, toNewest, newestId: newestTurn(chat)?.id ?? null };
}
