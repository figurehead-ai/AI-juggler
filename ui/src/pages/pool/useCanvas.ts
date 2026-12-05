/**
 * A pool canvas's data, kept live without polling storms: its members a
 * page at a time (up to {@link CANVAS_NODES}; the rest are in View as
 * list), each shown with its live row from the rail when it has one; the
 * canvas read for those members, read again when messages, tasks or
 * sessions change (the backend's events, a burst read once); and where
 * the user put each node, changed at once and saved behind it. With no
 * member drawn, only the pool's stream is read. A pool never laid out
 * opens tidy, once (the rc3 critique: its lines crossed).
 *
 * An edge whose newest activity moved since the last read pulses once.
 */
import { isActiveStatus } from "../../components/indicator";
import { settleAdds, settleRoles, usePendingRoles } from "../../lib/pool-pending";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import { errorText } from "../../lib/bridge";
import { onSessionsUpdated } from "../../lib/ipc/instances";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import { onMessagesChanged } from "../../lib/ipc/messages";
import { onTasksChanged } from "../../lib/ipc/tasks";
import { poolCanvas, poolCanvasPlace, poolCanvasTidy, type NodePositionInfo, type PoolCanvasInfo } from "../../lib/ipc/pool-canvas";
import { poolMembers, type ContextCard, type PoolMemberRow } from "../../lib/ipc/pools";
import { POOL_MEMBERS, openInPool, usePoolMembers, usePools } from "../../lib/pools";
import { prefetchPaged, rememberedPage } from "../../lib/paged";
import { showToast } from "../../components/Toast";
import { layout, type Point } from "./layout";
import { tidyLayout } from "./tidy-layout";
import { nameOf } from "./actions";
import { namedByFacts, sessionNames, tellApart } from "../../lib/session-titles";
import { rememberCanvas, rememberedCanvas } from "./prefetch";
import { nodeTitles, pageNames, type NodeTitle } from "./node-title";

/** The most members drawn on one canvas (smooth at that many). */
export const CANVAS_NODES = 60;
/** Past this many members, broad members' sessions draw as their group. */
export const GROUP_PAST = 50;
/** A burst of changes is read once, this long after it starts. */
const SETTLE_MS = 300;
/** Its members' cards (what each says it's doing) are read again this
 * often while the window is in view: they change on the read model's
 * tick, not by an event. */
const CARDS_EVERY_MS = 15_000;
/** How long an edge's pulse shows. */
export const PULSE_MS = 1_600;

/** `name`: the session's name, told apart from a member of the same name
 * by its start ("web · started 03:07"; the P7 and P11 walks). `title`:
 * what its node leads with, and when it started second (D-126 §4a). */
export type MemberNode = { id: string; session: InstanceInfo; card: ContextCard; role: string; name: string; pending?: boolean; title?: NodeTitle };

/** Each name once: where two sessions share one, each says when it started.
 * `names`: each session's one name (`sessionNames`, SK48-3), so a member
 * reads here as it does everywhere; within the pool only what still reads
 * alike is told apart. */
export function distinctNames<T extends { session: InstanceInfo }>(rows: readonly T[], names: ReadonlyMap<string, string> = new Map()): (T & { name: string })[] {
  const plain = rows.map((row) => names.get(row.session.id) ?? nameOf(row.session));
  const twice = new Set(plain.filter((name, at) => plain.indexOf(name) !== at));
  const clock = (ms: number) => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  // One named by its facts says when it started already (D-96).
  const timed = rows.map((row, at) => ({ ...row, name: twice.has(plain[at]!) && !namedByFacts(row.session) ? `${plain[at]} · started ${clock(row.session.started_at_ms)}` : plain[at]! }));
  // Still alike (the same minute): numbered, as the backend's cards are.
  const apart = tellApart(timed, (row) => row.name, (row) => [row.session.started_at_ms, row.session.id]);
  return timed.map((row) => ({ ...row, name: apart.get(row) ?? row.name }));
}

export const edgeKey = (from: string, to: string) => `${from}>${to}`;

/** Places as the backend keeps them. */
const rowsOf = (at: ReadonlyMap<string, Point>): NodePositionInfo[] => [...at].map(([id, point]) => ({ session_id: id, x: point.x, y: point.y }));

/** Whether two reads of a stream say the same lines. */
const sameStream = (a: PoolCanvasInfo["stream"], b: PoolCanvasInfo["stream"]) => a.length === b.length && a.every((line, at) => line.at_ms === b[at]?.at_ms && line.words === b[at]?.words);

/** The members the canvas draws, as they are now (`live`): the open ones
 * and those named on their own, ended or not. `open`: how many of the
 * pool's sessions are open now (the page's header count), when more may be
 * open than the rows read so far. */
export function drawnMembers(items: readonly PoolMemberRow[], live: ReadonlyMap<string, InstanceInfo>, open = 0, names: ReadonlyMap<string, string> = new Map()): MemberNode[] {
  const own = (row: PoolMemberRow) => row.via === "session" || row.via === "watched";
  const drawable = items
    .map((row) => ({ row, session: live.get(row.session.id) ?? row.session }))
    // A session a sealed pool holds out of this one is in the List view only.
    .filter(({ row }) => !row.held_by)
    .filter(({ row, session }) => isActiveStatus(session.status) || own(row));
  // AJ-E3008 R2: past GROUP_PAST sessions to draw, a broad member's are its
  // group node ("N sessions now · new ones join"), not a node each; only the
  // sessions named on their own, and watched ones, are drawn. F-rc3g-8: the
  // ended ones aren't drawn, so they don't count (88 in a pool, 85 ended,
  // drew none of its 3 open ones: "No one has joined yet").
  const grouped = Math.max(drawable.length, open) > GROUP_PAST;
  const drawn = drawable.filter(({ row }) => !grouped || own(row)).map(({ row, session }) => ({ id: row.session.id, session, card: row.card, role: row.card.role }));
  return distinctNames(drawn, names);
}

/** Pools whose members and canvas are being read ahead. */
const reading = new Set<string>();

/** Reads `poolId`'s members and its canvas ahead, unless they're kept
 * already or being read. A failure is left to the page's own read. */
export async function prefetchPool(poolId: string): Promise<void> {
  if (reading.has(poolId) || rememberedCanvas(poolId)) return;
  reading.add(poolId);
  try {
    const key = `${POOL_MEMBERS}${poolId}`;
    await prefetchPaged(key, (page) => poolMembers(poolId, page));
    const page = rememberedPage<PoolMemberRow>(key);
    if (!page) return;
    const ids = drawnMembers(page.items, new Map())
      .slice(0, CANVAS_NODES)
      .map((member) => member.id);
    rememberCanvas(await poolCanvas(poolId, ids));
  } catch {
    // A prefetch is a nicety: the page reads it itself.
  } finally {
    reading.delete(poolId);
  }
}

/** `desktop`: the pool's desktop sessions (their member refs), drawn in
 * its column, not as nodes here: the canvas is read for them too, so a
 * line to one comes back with the rest (round 7 #7). */
export function useCanvas(poolId: string, sessions: InstanceInfo[], desktop: readonly string[] = []) {
  const list = usePoolMembers(poolId);
  // Its sessions open now, as its header counts them (F-rc3g-8).
  const pools = usePools();
  const open = useMemo(() => openInPool(pools, sessions, poolId).length, [pools, sessions, poolId]);
  const { items, hasMore, loadingMore, loading, loadMore, refresh: refreshMembers } = list;
  // Up to the canvas's cap, a page at a time.
  useEffect(() => {
    if (hasMore && !loadingMore && !loading && items.length < CANVAS_NODES) loadMore();
  }, [hasMore, loadingMore, loading, items.length, loadMore]);
  const live = useMemo(() => new Map(sessions.map((session) => [session.id, session])), [sessions]);
  const names = useMemo(() => sessionNames(sessions), [sessions]);
  // The canvas draws the open work and the sessions named on their own;
  // an ended session a broad member brought in (an App's pile up as they
  // end) stays in the pool and the List view, counted on the canvas's
  // "more in the List view" (the P3 walk).
  const drawn: MemberNode[] = useMemo(() => drawnMembers(items, live, open, names).slice(0, CANVAS_NODES), [items, live, open, names]);
  // Round 4 (#5): a role being changed shows at once, pending, until the
  // backend's answer reaches these rows; the adds and roles they show settle.
  const pendingRoles = usePendingRoles(poolId);
  useEffect(() => {
    settleAdds(poolId, new Set(drawn.map((member) => `session:${member.id}`)));
    settleRoles(poolId, new Map(drawn.map((member) => [member.id, member.role])));
  }, [poolId, drawn]);
  const members: MemberNode[] = useMemo(() => {
    const titles = nodeTitles(drawn, Date.now(), names);
    const called = pageNames(drawn, titles);
    return drawn.map((member) => ({ ...member, name: called.get(member.id) ?? member.name, title: titles.get(member.id), ...(pendingRoles.has(member.id) ? { role: pendingRoles.get(member.id)!, pending: true } : {}) }));
  }, [drawn, pendingRoles, names]);
  const desktopKey = desktop.join("|");
  const ids = useMemo(() => [...members.map((member) => member.id), ...(desktopKey ? desktopKey.split("|") : [])], [members, desktopKey]);
  const idsKey = ids.join("|");

  // X2: a read made ahead (`prefetchPool`) paints at once; it's read again
  // behind it.
  const [canvas, setCanvasState] = useState<PoolCanvasInfo | null>(() => rememberedCanvas(poolId));
  const setCanvas = useCallback((next: PoolCanvasInfo | null | ((was: PoolCanvasInfo | null) => PoolCanvasInfo | null)) => {
    setCanvasState((was) => {
      const value = typeof next === "function" ? next(was) : next;
      if (value) rememberCanvas(value);
      return value;
    });
  }, []);
  const [pulses, setPulses] = useState<Map<string, number>>(new Map());
  const lastSeen = useRef<Map<string, number> | null>(null);
  // AJ-E1552: why the last read failed (cleared by the next answer), so a
  // canvas never read says so with Retry instead of a skeleton for ever.
  const [failed, setFailed] = useState<unknown>(undefined);
  const read = useCallback(async () => {
    if (ids.length === 0) {
      // No member drawn: nothing to place or join, but the pool's stream
      // is still its own (the one who just left says so, P5 step 4).
      setCanvas((was) => (was && was.pool_id === poolId && was.edges.length === 0 ? was : { pool_id: poolId, positions: [], edges: [], asks: [], stream: [], since_ms: Date.now(), anchors: {} }));
      try {
        const next = await poolCanvas(poolId, []);
        setFailed(undefined);
        setCanvas((was) => (was && was.pool_id === poolId && sameStream(was.stream, next.stream) ? was : { ...next, positions: [], edges: [], asks: [] }));
      } catch (cause) {
        // Keep what was there.
        setFailed(cause);
      }
      return;
    }
    try {
      const next = await poolCanvas(poolId, ids);
      const before = lastSeen.current;
      const now = Date.now();
      const moved = new Map<string, number>();
      for (const edge of next.edges) {
        const key = edgeKey(edge.from_session_id, edge.to_session_id);
        if (before && edge.last_at_ms > (before.get(key) ?? 0)) moved.set(key, now);
      }
      lastSeen.current = new Map(next.edges.map((edge) => [edgeKey(edge.from_session_id, edge.to_session_id), edge.last_at_ms]));
      if (moved.size > 0) setPulses((was) => new Map([...was, ...moved]));
      setFailed(undefined);
      setCanvas(next);
    } catch (cause) {
      // Keep what was there: a canvas a moment old is still true enough.
      setFailed(cause);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [poolId, idsKey]);
  useEffect(() => {
    lastSeen.current = null;
  }, [poolId]);
  useEffect(() => {
    void read();
    let timer: number | undefined;
    const soon = () => {
      if (timer !== undefined) return;
      timer = window.setTimeout(() => {
        timer = undefined;
        void read();
      }, SETTLE_MS);
    };
    const offs = [onMessagesChanged(soon), onTasksChanged(soon), onSessionsUpdated(soon)];
    return () => {
      if (timer !== undefined) window.clearTimeout(timer);
      offs.forEach((off) => off());
    };
  }, [read]);
  // The cards' own words, now and then, only while the window shows.
  useEffect(() => {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") refreshMembers();
    }, CARDS_EVERY_MS);
    return () => window.clearInterval(timer);
  }, [refreshMembers]);
  // A pulse fades.
  useEffect(() => {
    if (pulses.size === 0) return;
    const timer = window.setTimeout(() => {
      const now = Date.now();
      setPulses((was) => new Map([...was].filter(([, at]) => now - at < PULSE_MS)));
    }, PULSE_MS);
    return () => window.clearTimeout(timer);
  }, [pulses]);

  // Where the user put each node: theirs at once, saved behind.
  const [mine, setMine] = useState<Map<string, Point>>(new Map());
  useEffect(() => setMine(new Map()), [poolId]);
  const saved = useMemo(() => {
    const out = new Map<string, Point>((canvas?.pool_id === poolId ? canvas.positions : []).map((row) => [row.session_id, { x: row.x, y: row.y }]));
    for (const [id, at] of mine) out.set(id, at);
    return out;
  }, [canvas, mine, poolId]);
  const boxes = useMemo(() => members.map((member) => ({ id: member.id, role: member.role })), [members]);
  const points = useMemo(() => layout(boxes, saved), [boxes, saved]);

  // The rc3 critique: a pool never laid out (no place kept) opens tidy —
  // on its first open whose read has lines, its members go where their
  // lines cross least, and those places are kept, so nothing moves on its
  // own after (a line that starts later moves nothing); the user's own
  // places are kept from then on. Before the frame shows, so it never
  // jumps.
  const opened = useRef<string | null>(null);
  const current = canvas?.pool_id === poolId ? canvas : null;
  // Its members listed, and the canvas read for them (each has its anchor).
  const listed = !loading && !(hasMore && items.length < CANVAS_NODES) && !!current && boxes.every((box) => box.id in current.anchors);
  useLayoutEffect(() => {
    if (opened.current === poolId || !current || !listed) return;
    opened.current = poolId;
    const tidied = saved.size === 0 ? tidyLayout(boxes, current.edges) : null;
    if (!tidied) return;
    // As read back (the read kept for the next open says so too).
    setCanvas((was) => (was && was.pool_id === poolId ? { ...was, positions: rowsOf(tidied) } : was));
    // Kept quietly: a place not saved is tidied again next time.
    poolCanvasPlace(poolId, rowsOf(tidied)).catch(() => undefined);
  }, [poolId, current, listed, saved, boxes, setCanvas]);

  /** Saves where nodes are. The first time the user arranges a pool,
   * every shown node is saved where it is, so the rest stay put. */
  const place = useCallback(
    async (moved: NodePositionInfo[]) => {
      const first = saved.size === 0;
      const rest = first ? [...points].filter(([id]) => !moved.some((row) => row.session_id === id)).map(([id, at]) => ({ session_id: id, x: at.x, y: at.y })) : [];
      const nodes = [...moved, ...rest];
      setMine((was) => {
        const next = new Map(was);
        for (const node of nodes) next.set(node.session_id, { x: node.x, y: node.y });
        return next;
      });
      try {
        await poolCanvasPlace(poolId, nodes);
      } catch (cause) {
        showToast({ message: "Couldn't keep it there", detail: errorText(cause), tone: "error" });
        setMine(new Map());
        void read();
      }
    },
    [poolId, points, saved, read],
  );

  /** Tidy up: forgets every place and lays the pool out again, tidy
   * (its lines crossing least, kept); Undo puts them back. */
  const tidy = useCallback(async () => {
    const before = rowsOf(saved);
    try {
      await poolCanvasTidy(poolId);
      const laid = tidyLayout(boxes, canvas?.pool_id === poolId ? canvas.edges : []);
      if (laid) await poolCanvasPlace(poolId, rowsOf(laid));
      setMine(new Map());
      setCanvas((was) => (was ? { ...was, positions: laid ? rowsOf(laid) : [] } : was));
      if (before.length > 0) {
        showToast({
          message: "Laid out again",
          undo: {
            onUndo: async () => {
              await poolCanvasPlace(poolId, before);
              setMine(new Map(before.map((row) => [row.session_id, { x: row.x, y: row.y }])));
            },
          },
        });
      }
    } catch (cause) {
      showToast({ message: "Couldn't tidy up", detail: errorText(cause), tone: "error" });
    }
  }, [poolId, saved, setCanvas, boxes, canvas]);

  return {
    list,
    members,
    more: Math.max(0, (list.total ?? items.length) - members.length),
    canvas: canvas?.pool_id === poolId ? canvas : null,
    points,
    arranged: saved.size > 0,
    pulses,
    place,
    tidy,
    reread: read,
    failed,
  };
}

export type CanvasData = ReturnType<typeof useCanvas>;
