/**
 * AJ-E2502, D-49 — Needs you, as the backend works it out
 * (features/notifications/needs.rs, on its own tick): one list and one
 * count for the rail, Home, the bell, the app badge and the menu-bar item.
 * The window works nothing out: it reads the list (what counts: a snoozed
 * need waits until its snooze ends) and the summary's count, and marks
 * its rows from it. The rail's snoozes are the backend's too.
 */
import { useCallback, useEffect, useMemo, useRef, useSyncExternalStore } from "react";
import { archivedHere, subscribeArchived, withoutArchived } from "./archived-here";
import type { HomeNeed, HomeNeedKind } from "./home-needs";
import { placeWords, type ItemInputs, type Need, type RailItem } from "./rail-items";
import { readSnooze, forgetSnooze, type SnoozeState } from "./railview";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { notificationsPage, notificationsSnooze, notificationsSnoozes, standInNeedsKnown, standInNeedsPage, type NeedSnoozeInfo, type NoticeInfo } from "./ipc/notices";
import { acted, useNoticeSummary } from "./notices-store";
import { usePagedList, MAX_PAGE } from "./paged";
import { quotaDetail } from "./notice-words";
import { openOnAccount } from "./handover-focus";
import { waitingSince } from "./waiting";
import type { ConversationInfo } from "./ipc/conversations";
import type { KnownPlaceInfo } from "./ipc/places";
import { ownersOf } from "./rail-apps";
import { counted, noticeLevel } from "./attention";

/** The kinds that are a session's (the rail's Needs you shows them). */
const SESSION_KINDS = new Set<string>(["asks", "stuck", "limit", "resume", "failed", "review"]);

/** Home's order: what blocks work first (lib/home-needs.ts). */
const HOME_KIND: Record<string, HomeNeedKind> = { asks: "session", stuck: "session", review: "session", resume: "session", limit: "limit", failed: "failed", quota: "quota", signin: "signin", room: "mac", heavy: "heavy", leftovers: "leftovers" };
const HOME_ORDER: HomeNeedKind[] = ["session", "limit", "failed", "quota", "signin", "mac", "heavy", "leftovers"];
const NEED_ORDER = ["asks", "limit", "resume", "failed", "stuck", "review"];

/** The backend's Needs you by rail key, and the keys whose state it worked out (H36). */
type NeedsOf = NonNullable<ItemInputs["needOf"]>;

export interface BackendNeeds {
  /** What counts now, oldest first (snoozed ones left out). */
  rows: NoticeInfo[];
  /** The one count (the bell's, the badge's, the menu-bar item's): what
   * waits on you or broke (L2, L3; D-117), never a note; the rows', so
   * the bell never says one its list doesn't show (NY1). */
  count: number;
  /** The subjects of `rows` ("cap:…", "message:…", "task:…", "s:…"). */
  subjects: ReadonlySet<string>;
  /** A session's or another app's session's need, by its rail key, and
   * the keys whose state the backend worked out (H36, `facts.probably`). */
  needOf: NeedsOf;
  /** The first read hasn't answered yet. */
  loading: boolean;
  /** D-103.6: the needs are known (the first read answered with them):
   * until then Home's Needs you holds its place, so nothing moves when
   * they arrive. */
  known: boolean;
}

/** The backend's Needs you, kept current by its events. */
export function useBackendNeeds(): BackendNeeds {
  // NY1 (0.4.6 rc3a): one list for the rail, Home and the bell (`shared`):
  // Home, opened, read a need back that the rail and the bell never showed.
  const list = usePagedList<NoticeInfo>("notices:needs", (request) => notificationsPage("needs", request), { pageSize: MAX_PAGE, keyOf: (row) => String(row.id), seed: standInNeedsPage, shared: true });
  const summary = useNoticeSummary();
  // NY1 (rc32): a session archived here leaves at once, not when the
  // list is read again
  const archived = useSyncExternalStore(subscribeArchived, archivedHere);
  // D-103.6: read on every render (the preview's first tick moves the
  // summary, which renders this again, not always the rows); a summary
  // that counts none says so before the list answers.
  const known = standInNeedsKnown(list.items) && (!list.loading || summary?.count === 0);
  return useMemo(() => {
    const awake = list.items.filter((row) => !row.snoozed);
    const rows = withoutArchived(awake, archived);
    const byKey = new Map<string, Need>();
    const probably = new Set<string>();
    const grouped = new Set<string>();
    for (const row of rows) {
      if (!SESSION_KINDS.has(row.kind)) continue;
      // One line for a few sessions with one cause (their account's limit):
      // each session's row is marked by it, and the line stands for them.
      const members = row.target.sessions ?? [];
      for (const key of members.length > 0 ? members : [row.subject]) {
        byKey.set(key, row.kind as Need);
        if (row.facts.probably === true) probably.add(key);
      }
      for (const key of members) grouped.add(key);
    }
    const needOf: NeedsOf = Object.assign(byKey, { probably, grouped });
    // D-117: only what waits on you or broke (L2, L3) counts, never a note.
    // NY1 (rc3a): the count is the rows' (the bell said 1 over its own
    // "You're all caught up"); the summary's only before the list answers,
    // and for what lies past its one page, less what's archived here.
    const countedRows = rows.filter((row) => counted(noticeLevel(row))).length;
    const countedAwake = awake.filter((row) => counted(noticeLevel(row))).length;
    const count = list.loading ? (summary?.count ?? 0) : list.hasMore ? Math.max(countedRows, (summary?.count ?? 0) - (countedAwake - countedRows)) : countedRows;
    return { rows, count, subjects: new Set(rows.map((row) => row.subject)), needOf, loading: list.loading, known };
  }, [list.items, list.loading, list.hasMore, summary?.count, archived, known]);
}


/** Home's rows for the backend's list: a session's need shows its rail
 * item (its place, its words); the rest say what the backend said. Caps,
 * agents' messages and tasks have their own rows (their own controls).
 * ADR-0032 (0.4.4): a session is named by the App that owns it, as the
 * rail's Needs you names it (`ownersOf`, given the remembered `known`). */
export function homeNeedsOf(rows: NoticeInfo[], items: RailItem[], accounts: AccountInfo[], sessions: InstanceInfo[], macLevel: string | null, now: number, known: readonly KnownPlaceInfo[] = []): HomeNeed[] {
  const { theirs } = ownersOf(known);
  const byKey = new Map(items.map((item) => [item.key, theirs(item)]));
  const out: HomeNeed[] = [];
  for (const row of rows) {
    const kind = HOME_KIND[row.kind];
    if (!kind) continue;
    const item = SESSION_KINDS.has(row.kind) ? byKey.get(row.subject) : undefined;
    const level = noticeLevel(row); // D-117: the backend's row says it
    if (item) {
      out.push({ key: item.key, kind, title: item.title, detail: [item.project, ...placeWords(item.place)].filter(Boolean).join(" · "), severe: kind !== "session", item, level, need: row.kind });
      continue;
    }
    if (SESSION_KINDS.has(row.kind)) {
      // E3104: a session the list hasn't loaded (past its working set)
      // still needs you, as the bell counts it: the notice's own words,
      // opened by its ids.
      const ids = row.target.account_id && row.target.conversation_id ? { accountId: row.target.account_id, id: row.target.conversation_id } : undefined;
      // A few sessions with one cause are one line, on their account.
      const account = row.target.sessions?.length && row.target.account_id ? accounts.find((entry) => entry.id === row.target.account_id) : undefined;
      out.push({ key: row.subject, kind, title: row.title, detail: row.detail, severe: kind !== "session", sessionId: row.target.session_id ?? undefined, conversationIds: row.target.session_id ? undefined : ids, since: row.created_ms, level, need: row.kind, ...(account ? { account } : {}) });
      continue;
    }
    const account = row.target.account_id ? accounts.find((entry) => entry.id === row.target.account_id) : undefined;
    out.push({
      key: row.subject,
      kind,
      title: row.title,
      detail: row.kind === "quota" ? quotaDetail(row, now) : row.detail,
      severe: kind === "mac" && macLevel === "pressure",
      account,
      ...(row.kind === "quota" ? continueOn(items, sessions, row.target.account_id) : { sessionId: row.target.session_id ?? undefined }),
      level,
      need: row.kind,
    });
  }
  const rank = (need: HomeNeed) => (need.item?.need ? NEED_ORDER.indexOf(need.item.need) : 0);
  // Within a kind, the one waiting longest first (deep/11 §4.1, "Waiting
  // longest"; AJ-E3307 D2): since it began to wait, the rail's rule.
  const since = (need: HomeNeed) => (need.item ? waitingSince(need.item) : (need.since ?? Number.MAX_SAFE_INTEGER));
  return out.sort((a, b) => HOME_ORDER.indexOf(a.kind) - HOME_ORDER.indexOf(b.kind) || rank(a) - rank(b) || since(a) - since(b));
}

/** SK-2: what an account's card continues, by the rule the bell and the
 * rail use (`openOnAccount`): its newest open session that can switch,
 * AI Juggler's or another app's (the rail's items); none, its account. */
function continueOn(items: RailItem[], sessions: InstanceInfo[], accountId: string | null): { sessionId?: string; conversation?: ConversationInfo } {
  const found = openOnAccount(accountId, sessions, items.flatMap((item) => (item.conversation ? [item.conversation] : [])));
  if (!found) return {};
  return "session" in found ? { sessionId: found.session.id } : { conversation: found.conversation };
}

function stateOf(rows: NeedSnoozeInfo[]): SnoozeState {
  const out: SnoozeState = {};
  for (const row of rows) if (row.subject.startsWith("s:")) out[row.subject.slice(2)] = { until: row.until_ms, muted: row.until_ms === null };
  return out;
}

/** AJ-E3104 R2: Home's own rows (caps, agents' messages, tasks) without
 * the snoozed ones, as the bell counts them; Home's heading counts these. */
export function notSnoozed<C extends { id: number | string }, M extends { key: string }, T extends { id: number | string }>(
  snoozed: ReadonlySet<string>,
  rows: { caps: readonly C[]; messages: readonly M[]; tasks: readonly T[] },
): { caps: C[]; messages: M[]; tasks: T[] } {
  return {
    caps: rows.caps.filter((cap) => !snoozed.has(`cap:${cap.id}`)),
    messages: rows.messages.filter((need) => !snoozed.has(`message:${need.key}`)),
    tasks: rows.tasks.filter((need) => !snoozed.has(`task:${need.id}`)),
  };
}

/** The caps, agents' messages and tasks the backend's Needs you lists
 * (`listed`: its rows' subjects), the one list the bell counts. Home reads
 * them again at once on each change, for their own rows and controls,
 * while the backend works Needs you out on its tick: one it hasn't listed
 * yet waits for it, so Home's heading and the bell never count apart (the
 * rc27 pool pass: Home said 16 while the bell said 15, on a pool whose
 * messages and tasks kept moving). */
export function listedOnly<C extends { id: number | string }, M extends { key: string }, T extends { id: number | string }>(
  listed: ReadonlySet<string>,
  rows: { caps: readonly C[]; messages: readonly M[]; tasks: readonly T[] },
): { caps: C[]; messages: M[]; tasks: T[] } {
  return {
    caps: rows.caps.filter((cap) => listed.has(`cap:${cap.id}`)),
    messages: rows.messages.filter((need) => listed.has(`message:${need.key}`)),
    tasks: rows.tasks.filter((need) => listed.has(`task:${need.id}`)),
  };
}

/** AJ-E3104: what's snoozed now, by subject ("cap:…", "message:…",
 * "task:…"): those rows are out of Needs you until then, as the bell
 * counts them. */
export function useSnoozedSubjects(now: number): ReadonlySet<string> {
  // AJ-E805 R3: one list wherever it's shown (read once for each change).
  const list = usePagedList<NeedSnoozeInfo>("notices:snoozes", notificationsSnoozes, { pageSize: MAX_PAGE, keyOf: (row) => row.subject, shared: true });
  return useMemo(() => new Set(list.items.filter((row) => row.until_ms === null || row.until_ms > now).map((row) => row.subject)), [list.items, now]);
}

/** The rail's snoozes, the backend's (D-49): out of Needs you until they
 * end. An updater form too, so Undo applies to the state as it is then.
 * Snoozes this window kept itself before 0.2 move over once. */
export function useRailSnoozes(): [SnoozeState, (next: SnoozeState | ((current: SnoozeState) => SnoozeState)) => void] {
  const list = usePagedList<NeedSnoozeInfo>("notices:snoozes", notificationsSnoozes, { pageSize: MAX_PAGE, keyOf: (row) => row.subject, shared: true });
  const snooze = useMemo(() => stateOf(list.items), [list.items]);
  const current = useRef(snooze);
  current.current = snooze;
  useEffect(() => {
    const old = readSnooze();
    const ids = Object.keys(old);
    if (ids.length === 0) return;
    forgetSnooze();
    for (const id of ids) {
      const entry = old[id]!;
      if (entry.muted) void acted(() => notificationsSnooze(`s:${id}`, null, true));
      else if (entry.until !== null && entry.until > Date.now()) void acted(() => notificationsSnooze(`s:${id}`, entry.until));
    }
  }, []);
  const update = useCallback((next: SnoozeState | ((state: SnoozeState) => SnoozeState)) => {
    const before = current.current;
    const after = typeof next === "function" ? next(before) : next;
    current.current = after;
    for (const id of new Set([...Object.keys(before), ...Object.keys(after)])) {
      const was = before[id];
      const now = after[id];
      if (was?.until === now?.until && was?.muted === now?.muted) continue;
      void acted(() => notificationsSnooze(`s:${id}`, now ? now.until : null, now ? now.muted || now.until === null : false), "Couldn't snooze it");
    }
  }, []);
  return [snooze, update];
}
