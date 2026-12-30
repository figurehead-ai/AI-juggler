/**
 * AJ-E1520 (0.3) — who is working for a session: its subagents, the
 * sessions it started and theirs, as the backend's one tree, a page at a
 * time, for one query. A session's (its tab, its Overview, its page's
 * header) or a project's (its page).
 *
 * One source for every place: the read with nothing asked (`BASE`) is one
 * shared list (`usePagedList`'s `shared`), so the Overview's list and the
 * tab draw the same rows, and the counts are kept once per source, from
 * the newest read of any query, so two places can't say two numbers.
 * Followed on one timer per list however many places show it: every 4 s
 * while something works (or a long session is still being read), every
 * 15 s while the session is open; at once when Needs you moves for a
 * session it lists.
 *
 * The rows already shown stay while a changed query (a day opened, a
 * search typed) is read, so nothing blinks.
 */
import { useCallback, useEffect, useRef, useSyncExternalStore } from "react";
import { forgetWithPaged, refreshPaged, usePagedList, type PagedList } from "../../lib/paged";
import { useBackendNeeds } from "../../lib/needs-you";
import { railKeyOf } from "../../lib/session-standing";
import { subagentsList, subagentsProject, type SubagentRowInfo, type SubagentsInfo, type SubagentsQuery } from "../../lib/ipc/subagents";
import type { PageRequest } from "../../types/generated/PageRequest";

/** How often the rows are read again while something works. */
export const FOLLOW_MS = 4_000;
/** How often an open session with nothing working is asked again (one may
 * start). */
const CHECK_MS = 15_000;

/** The query with nothing asked: the one every place shares. */
export const BASE: SubagentsQuery = { view: "all", search: null, kind: null, sort: "newest", open: [], closed: [] };

/** Whose. */
export type SubagentsSource = { kind: "session"; profileId: string; conversationId: string } | { kind: "project"; projectId: string };

export type SubagentsMeta = Omit<SubagentsInfo, "page">;

function sourceKey(source: SubagentsSource): string {
  return source.kind === "session" ? `s:${source.profileId}:${source.conversationId}` : `p:${source.projectId}`;
}

/** What a read said besides its rows: per list, and per source the newest
 * of any list (its `summary` counts everything, whatever the query). */
type Said = { order: number; meta: SubagentsMeta };
const saidBy = new Map<string, Said>();
const listeners = new Set<() => void>();
const SAID_KEPT = 120;
let order = 0;

function say(key: string, said: Said): void {
  const before = saidBy.get(key);
  // An older read landing after a newer one never replaces it.
  if (before && before.order > said.order) return;
  saidBy.delete(key);
  saidBy.set(key, said);
  for (const oldest of saidBy.keys()) {
    if (saidBy.size <= SAID_KEPT) break;
    saidBy.delete(oldest);
  }
}

let told = 0;
function tell(): void {
  told++;
  listeners.forEach((listener) => listener());
}

forgetWithPaged(() => saidBy.clear());

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

/** What the newest read of `source` said (no read of its own); `null`
 * before one landed. */
export function useSaid(source: SubagentsSource | null): SubagentsMeta | null {
  const key = source ? sourceKey(source) : null;
  return useSyncExternalStore(subscribe, () => (key ? (saidBy.get(key)?.meta ?? null) : null));
}

/** Its counts while a place on screen follows it (its page is open), so
 * the rail's row says the very same number; `null` when nothing does. */
export function useFollowedSummary(source: SubagentsSource | null): SubagentsMeta["summary"] | null {
  return useSyncExternalStore(subscribe, () => followedSummary(source));
}

/** The same for several at once: the reader, new whenever a read lands. */
export function useFollowedSummaries(): (source: SubagentsSource | null) => SubagentsMeta["summary"] | null {
  useSyncExternalStore(subscribe, () => told);
  return followedSummary;
}

function followedSummary(source: SubagentsSource | null): SubagentsMeta["summary"] | null {
  const said = source && followers.has(listKey(source, BASE)) ? saidBy.get(sourceKey(source)) : undefined;
  return said?.meta.state === "listed" ? said.meta.summary : null;
}

/** The same, without a hook. */
export function lastSaid(source: SubagentsSource): SubagentsMeta | null {
  return saidBy.get(sourceKey(source))?.meta ?? null;
}

/** Who follows a list, and how often each asks: one timer a list. */
const followers = new Map<string, { every: Map<object, number>; timer: number; ms: number }>();

function follow(key: string, who: object, ms: number): () => void {
  const entry = followers.get(key) ?? { every: new Map<object, number>(), timer: 0, ms: 0 };
  followers.set(key, entry);
  const settle = () => {
    const next = entry.every.size === 0 ? 0 : Math.min(...entry.every.values());
    if (next === entry.ms) return;
    window.clearInterval(entry.timer);
    entry.ms = next;
    if (next === 0 || entry.timer === 0) queueMicrotask(tell);
    if (next === 0) followers.delete(key);
    else entry.timer = window.setInterval(() => document.visibilityState !== "hidden" && refreshPaged(key), next);
  };
  entry.every.set(who, ms);
  settle();
  return () => {
    entry.every.delete(who);
    settle();
  };
}

const listKey = (source: SubagentsSource, query: SubagentsQuery) => `subagents:${sourceKey(source)}:${JSON.stringify(query)}`;

/** Something else saw it change (the rail's count): its shown lists are
 * read again. */
export function refreshSubagents(source: SubagentsSource): void {
  refreshPaged(`subagents:${sourceKey(source)}:`);
}

export function useSubagentRows(
  source: SubagentsSource | null,
  query: SubagentsQuery,
  visible: boolean,
  live = false,
): { list: PagedList<SubagentRowInfo>; rows: SubagentRowInfo[]; meta: SubagentsMeta | null; known: boolean } {
  const key = source ? listKey(source, query) : null;
  const fetchPage = useCallback(
    (page: PageRequest) => {
      if (source === null || key === null) return Promise.resolve({ items: [], next_cursor: null, total: 0 });
      const mine = ++order;
      const read = source.kind === "session" ? subagentsList(source.profileId, source.conversationId, page, query) : subagentsProject(source.projectId, page, query);
      return read.then(({ page: rows, ...meta }) => {
        say(key, { order: mine, meta });
        say(sourceKey(source), { order: mine, meta });
        tell();
        return rows;
      });
    },
    [source, query, key],
  );
  const list = usePagedList<SubagentRowInfo>(key, fetchPage, { keyOf: (row) => row.key, pageSize: 100, shared: true });
  const mine = useSyncExternalStore(subscribe, () => (key ? (saidBy.get(key)?.meta ?? null) : null));
  const newest = useSaid(source);
  // Its counts are the newest read's, whichever query asked it.
  const said = mine ?? newest;
  const meta = said && newest && newest !== said ? merged(said, newest) : said;
  // The rows last shown stand in while another query is read.
  const shown = useRef<Shown>({ source, rows: [] });
  const rows = rowsShown(shown, source, list);
  const ms = !key || !visible ? 0 : meta && (meta.summary.working > 0 || meta.reading) ? FOLLOW_MS : live || meta?.live ? CHECK_MS : 0;
  const who = useRef({});
  useEffect(() => (key && ms > 0 ? follow(key, who.current, ms) : undefined), [key, ms]);
  useNeedsMoved(rows, key);
  return { list, rows, meta, known: !list.loading };
}

/** The rail hears of a need at once: when Needs you says another need than
 * a session's row here, the list is read again then, not at its next turn
 * (once for each difference: a session the rail doesn't list keeps one). */
function useNeedsMoved(rows: readonly SubagentRowInfo[], key: string | null): void {
  const { needOf, loading } = useBackendNeeds();
  const moved = loading
    ? ""
    : rows
        .flatMap(({ session }) => {
          const of = session && railKeyOf(session);
          const need = of ? (needOf.get(of) ?? null) : null;
          return of && need !== (session.snoozed ? null : session.need) ? [`${of}=${need}`] : [];
        })
        .join();
  useEffect(() => {
    if (key && moved) refreshPaged(key);
  }, [key, moved]);
}

type Shown = { source: SubagentsSource | null; rows: SubagentRowInfo[] };

/** The list's rows; while another query of the same source is read, the
 * rows last shown. */
function rowsShown(shown: { current: Shown }, source: SubagentsSource | null, list: PagedList<SubagentRowInfo>): SubagentRowInfo[] {
  if (!list.loading || shown.current.source !== source) shown.current = { source, rows: list.items };
  return shown.current.rows;
}

/** One object a pair, so a render with nothing new keeps it. */
const pairs = new WeakMap<SubagentsMeta, { with: SubagentsMeta; meta: SubagentsMeta }>();
function merged(said: SubagentsMeta, newest: SubagentsMeta): SubagentsMeta {
  const kept = pairs.get(said);
  if (kept?.with === newest) return kept.meta;
  const meta = { ...said, summary: newest.summary, running: newest.running, reading: newest.reading, live: newest.live };
  pairs.set(said, { with: newest, meta });
  return meta;
}
