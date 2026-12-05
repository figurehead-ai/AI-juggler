/**
 * Pools (AJ-E1702): the words and lookups the rail's Pool lens, the pool page
 * and the pool sheet share, and the one copy of the pools they all read
 * ({@link usePools}). The user owns every pool; nothing here reaches a
 * session.
 *
 * Instant and paged (I6): the pools' answer holds the pools with their
 * counts and the working set's places that aren't a project's default; a
 * session past the working set is read alone ({@link usePoolPlace}), and
 * a pool's members come a page at a time ({@link usePoolMembers}).
 */
import { useEffect, useSyncExternalStore } from "react";

import { onSessionsUpdated } from "./ipc/instances";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { ALL_SESSIONS, NO_PROJECT_POOL_ID, defaultPoolIdOf, poolMembers, poolPlace, poolsList, type PoolInfo, type PoolMemberInfo, type PoolMemberRow, type PoolRole, type PoolsInfo } from "./ipc/pools";
import { refreshPaged, useWindowedPages, type PagedList } from "./paged";
import type { MessageNeedInfo } from "./ipc/messages";
import type { TaskNeedInfo } from "./ipc/tasks";
import { sessionState } from "./rail-items";
import { OWN_LEVELS } from "./pool-words";
import { setPoolsFailure } from "./pools-failure";

export { NO_PROJECT_POOL_ID, defaultPoolIdOf };
export type { PoolRole };

export const ROLES: { id: PoolRole; label: string }[] = [
  { id: "lead", label: "Lead" },
  { id: "member", label: "Member" },
  { id: "reviewer", label: "Reviewer" },
  { id: "observer", label: "Observer" },
];

/** D-92: Lead is one session's role. A broad member (an App, Account,
 * tool, Mac or everyone) brings in many sessions, so it is never offered
 * Lead; the word names what it is, for the hint. */
const BROAD_WORDS: Record<string, string> = { app: "App", account: "Account", tool: "tool", mac: "Mac", all: "pool", everyone: "pool" };

/** The broad word of a member kind (`app`) or stored member (`app:…`,
 * `all`); `null` for a session (`session:`, `work:`, `conversation:`). */
function broadWord(kindOrRef: string): string | null {
  const kind = kindOrRef === "all" ? "all" : (kindOrRef.split(":")[0] ?? "");
  return BROAD_WORDS[kind] ?? null;
}

/** The roles a member may take: no Lead for a broad one (D-92). */
export function rolesFor(kindOrRef: string): PoolRole[] {
  const all = ROLES.map((role) => role.id);
  return broadWord(kindOrRef) ? all.filter((role) => role !== "lead") : all;
}

/** Why a broad member has no Lead, in a line; `null` for a session. */
export function leadHint(kindOrRef: string): string | null {
  const word = broadWord(kindOrRef);
  return word ? `Lead is one session; pick one of this ${word}'s sessions to lead.` : null;
}

/** D-28: what sessions in a pool may do on their own, set by you in the
 * app only. 0.4.6 (AJ-E3011): "Level" is gone; the three are Look only,
 * Work together, and Work together and wake each other (one vocabulary,
 * `pool-words.ts`); Custom stays for picking each action. */
export const LEVELS: { id: string; label: string; words: string }[] = [
  ...OWN_LEVELS.map((one) => ({ id: one.id, label: one.label, words: one.line })),
  { id: "custom", label: "Custom", words: "You pick each action." },
];

/** Each agent action, in plain words (the catalog's order). */
export const ACTION_WORDS: Record<string, string> = {
  read_roster: "See who's in the pool",
  read_cards: "See what each one is working on",
  read_tasks: "See the tasks",
  read_messages: "Read their messages and the shared docs",
  set_status: "Say what it's doing",
  post_message: "Post messages",
  share_doc: "Share documents",
  create_task: "Create tasks",
  claim_task: "Take a task",
  update_task: "Update a task",
  assign_task: "Give a task to someone else",
  deliver_to_session: "Put a message straight into another session",
  prepare_launch: "Get a new session ready for you to start",
};

export function levelLabel(level: string): string {
  return LEVELS.find((entry) => entry.id === level)?.label ?? "Look only";
}

export function roleLabel(role: string): string {
  return ROLES.find((entry) => entry.id === role)?.label ?? "Member";
}

/** A session's first place when the pools name it (one set apart from
 * its project's default, or read alone). */
function placed(pools: PoolsInfo | null, sessionId: string): PoolMemberInfo | undefined {
  return pools?.placements.find((row) => row.session_id === sessionId);
}

/** D-62: every pool a session is in, its first pool first; a session the
 * pools don't name is in its project's own pool. */
export function poolIdsOf(pools: PoolsInfo | null, session: InstanceInfo): string[] {
  const rows = pools?.placements.filter((row) => row.session_id === session.id) ?? [];
  return rows.length > 0 ? rows.map((row) => row.pool_id) : [defaultPoolIdOf(session.project_id)];
}

/** Item 9 (P7's rc3a follow-ups): whether a sealed pool holds `sessionId`
 * out of `poolId`: it's placed in a sealed pool and not in this one (the
 * List view shows it greyed, "in Client (sealed)"; a Pools card drew it
 * as a member beside "0 sessions"). */
export function heldOut(pools: { pools: readonly Pick<PoolInfo, "id" | "sealed">[]; placements: readonly Pick<PoolMemberInfo, "session_id" | "pool_id">[] } | null, sessionId: string, poolId: string): boolean {
  const rows = pools?.placements.filter((row) => row.session_id === sessionId) ?? [];
  return !rows.some((row) => row.pool_id === poolId) && rows.some((row) => pools?.pools.find((pool) => pool.id === row.pool_id)?.sealed === true);
}

/** A pool's sessions open now, as its page's header counts them (its
 * canvas and its Now say the same, F-rc3g-8). */
export function openInPool(pools: PoolsInfo | null, sessions: readonly InstanceInfo[], poolId: string): InstanceInfo[] {
  return sessions.filter((session) => sessionState(session).state !== "ended" && poolIdsOf(pools, session).includes(poolId));
}

/** The pool a session is in: the place the pools name, else its
 * project's default pool. */
export function poolIdOf(pools: PoolsInfo | null, session: InstanceInfo): string {
  return placed(pools, session.id)?.pool_id ?? defaultPoolIdOf(session.project_id);
}

/** A session's role in `poolId` (else in its first pool). */
export function roleOf(pools: PoolsInfo | null, sessionId: string, poolId?: string): PoolRole {
  const row = poolId ? pools?.placements.find((one) => one.session_id === sessionId && one.pool_id === poolId) : placed(pools, sessionId);
  const role = row?.role;
  return role === "lead" || role === "observer" || role === "reviewer" ? role : "member";
}

/** A pool of the user's has members: the rail can group by pool (AJ-E2802
 * R3: once there is something to group, never greyed "once you make a
 * pool"). */
export function hasPoolsToGroup(pools: PoolsInfo | null): boolean {
  return (pools?.pools ?? []).some((pool) => pool.kind === "user" && pool.members > 0);
}

/** The user has made a pool (pools stay out of sight until then). */
export function hasUserPools(pools: PoolsInfo | null): boolean {
  return (pools?.pools ?? []).some((pool) => pool.kind === "user");
}

export function poolById(pools: PoolsInfo | null, id: string): PoolInfo | undefined {
  return pools?.pools.find((pool) => pool.id === id);
}

/** What in a pool needs you, counted one way for its Pools card and its
 * page's header (the 0.3 review: the header said "1 asks you" beside a
 * card's "4 need you"): its messages that wait on you (an ask, a delivery,
 * an agent's question), its tasks that do, and its open sessions whose
 * state needs you. `open` is the pool's open sessions. */
export function poolNeedCount(poolId: string, messages: readonly MessageNeedInfo[], tasks: readonly TaskNeedInfo[], open: readonly InstanceInfo[]): number {
  return (
    messages.filter((need) => need.pool_id === poolId && (need.kind === "ask" || need.kind === "deliver" || need.kind === "question")).length +
    tasks.filter((need) => need.pool_id === poolId).length +
    open.filter((session) => sessionState(session).needs).length
  );
}

/** SK-14: where a pool's page shows what needs you, for its header's
 * "2 need you" to open: its Tasks for a task's need, else its Messages; a
 * session's own need is on its node (null). */
export function needsPanel(poolId: string, messages: readonly MessageNeedInfo[], tasks: readonly TaskNeedInfo[]): "tasks" | "messages" | null {
  if (tasks.some((need) => need.pool_id === poolId)) return "tasks";
  return messages.some((need) => need.pool_id === poolId && (need.kind === "ask" || need.kind === "deliver" || need.kind === "question")) ? "messages" : null;
}

/** "1 needs you", "4 need you". */
export function needWords(count: number): string {
  return `${count} ${count === 1 ? "needs" : "need"} you`;
}

/**
 * The rail's Pool lens (AJ-E1702, AJ-E2104): each item's pool, once you've
 * made one (`undefined` before: the lens waits and the rail shows places).
 * Only AI Juggler's own sessions are in pools; a session another app runs
 * is in none.
 */
export function railPoolOf(pools: PoolsInfo | null): ((item: { session: InstanceInfo | null }) => { id: string; label: string } | null) | undefined {
  if (!hasUserPools(pools)) return undefined;
  return (item) => {
    if (item.session === null) return null;
    const id = poolIdOf(pools, item.session);
    return { id, label: poolById(pools, id)?.name ?? "Its project's pool" };
  };
}

/** One line on what a pool of yours covers, when it mixes projects (D-33:
 * a project's default pool is that project alone), or null. */
export function scopeWords(pool: PoolInfo): string | null {
  if (pool.kind === "user" && pool.scopes > 1) return "This pool mixes projects: agents in it would see each other's work.";
  return null;
}

// --- The one copy of the pools ------------------------------------------------

/** The backend's last answer. */
let answered: PoolsInfo | null = null;
/** Places read alone, by session (sessions past the working set), the
 * newest last; a few at most. */
const alone = new Map<string, PoolMemberInfo>();
const ALONE_KEPT = 16;
/** The answer with the places read alone: what every screen reads. */
let current: PoolsInfo | null = null;
const listeners = new Set<() => void>();
let watching: (() => void) | null = null;

/** Told whenever the pools' answer changes (a pool made, deleted, a
 * session moved): the relation counts read again (AJ-E3104). */
export function onPoolsChanged(listener: () => void): () => void {
  return subscribe(listener);
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function publish(): void {
  if (answered === null) current = null;
  else {
    const named = new Set(answered.placements.map((row) => row.session_id));
    const extra = [...alone.values()].filter((row) => !named.has(row.session_id));
    current = extra.length === 0 ? answered : { ...answered, placements: [...answered.placements, ...extra] };
  }
  for (const listener of listeners) listener();
}

/** Reads one session's place alone and keeps it (a failed read keeps
 * what was there). */
async function readAlone(sessionId: string): Promise<void> {
  try {
    const place = await poolPlace(sessionId);
    alone.delete(sessionId);
    alone.set(sessionId, place);
    while (alone.size > ALONE_KEPT) alone.delete(alone.keys().next().value as string);
    publish();
  } catch {
    // Its project's default stands in until the next read.
  }
}

/** A new answer: everyone reading the pools sees it, and the places read
 * alone are read again (a move may have changed them). */
function answer(info: PoolsInfo): void {
  answered = info;
  publish();
  for (const sessionId of [...alone.keys()]) void readAlone(sessionId);
}

/** A change went through: everyone reading the pools sees it, and every
 * pool's member list shown reads again. */
export function setPools(info: PoolsInfo): void {
  answer(info);
  refreshPaged(POOL_MEMBERS);
}

/** Reads the pools again (a failed read keeps the last answer). */
export async function refreshPools(): Promise<void> {
  setPoolsFailure(undefined);
  try {
    answer(await poolsList());
  } catch (cause) {
    // Keep what was there: a pool list a moment old is still true enough
    // (never read, the Pools screen says so with Retry: AJ-E1552).
    setPoolsFailure(cause);
  }
}

/**
 * The pools and the places of the sessions the app holds, read once for
 * every screen that shows them, and again when the sessions change (a new
 * session has a place; a switched one keeps its own). `null` until the
 * first answer.
 */
export function usePools(): PoolsInfo | null {
  const info = useSyncExternalStore(subscribe, () => current);
  useEffect(() => {
    if (watching) return;
    watching = onSessionsUpdated(() => void refreshPools());
    // Not part of the first window: read once it has painted.
    const idle = (window as { requestIdleCallback?: (fn: () => void) => void }).requestIdleCallback;
    if (idle) idle(() => void refreshPools());
    else setTimeout(() => void refreshPools(), 0);
  }, []);
  return info;
}

/**
 * One session's pool and role, any session: read alone when it's shown
 * (one opened from History is past the working set the pools' answer
 * covers), and kept with the pools, so the rail's Pool lens has it too.
 * `null` until known.
 */
export function usePoolPlace(sessionId: string | null): PoolMemberInfo | null {
  const pools = usePools();
  useEffect(() => {
    if (sessionId) void readAlone(sessionId);
  }, [sessionId]);
  return sessionId ? (placed(pools, sessionId) ?? null) : null;
}

/** The key prefix of every pool's member list (`refreshPaged`). */
export const POOL_MEMBERS = "pool-members:";

/** A pool's members, a page at a time: its lead first, then the most
 * recently active. The pool page and the pool sheet share it. */
export function usePoolMembers(poolId: string | null): PagedList<PoolMemberRow> {
  return useWindowedPages(poolId === null ? null : `${POOL_MEMBERS}${poolId}`, (page) => poolMembers(poolId!, page), { keyOf: (row) => row.session.id });
}

/** X2: reads a pool's members and canvas ahead (`prefetchPool`, its code on first use) so its page paints at once. */
export const warmPool = (poolId: string): Promise<void> => import("../pages/pool/useCanvas").then((canvas) => canvas.prefetchPool(poolId)).catch(() => undefined);

/** Tests: forget the pools read so far. */
export function resetPools(): void {
  watching?.();
  watching = null;
  answered = null;
  current = null;
  setPoolsFailure(undefined);
  alone.clear();
  sheet = null;
}

// --- The pool sheet ----------------------------------------------------------

/** What the pool sheet is open on: making a pool (with a session to put
 * in it), or a session to move. A pool itself is changed on its canvas. */
export type PoolSheetTarget = { mode: "create"; sessionId?: string; projectId?: string | null } | { mode: "move"; sessionId: string };

let sheet: PoolSheetTarget | null = null;
const sheetListeners = new Set<() => void>();

/** Opens the pool sheet (`null` closes it), from anywhere. */
export function openPoolSheet(target: PoolSheetTarget | null): void {
  sheet = target;
  for (const listener of sheetListeners) listener();
}

export function usePoolSheet(): PoolSheetTarget | null {
  return useSyncExternalStore(
    (listener) => {
      sheetListeners.add(listener);
      return () => {
        sheetListeners.delete(listener);
      };
    },
    () => sheet,
  );
}

/** A pool's scope in words: "Every project", "ai-juggler", "3 projects". */
export function scopeLabel(pool: PoolInfo, projects: readonly ProjectInfo[]): string {
  if (pool.scope_all) return "Every project";
  const names = pool.scope.map((id) => (id === null ? "No project" : (projects.find((one) => one.id === id)?.name ?? "A project")));
  if (names.length === 0) return "Scope: not set";
  return names.length <= 2 ? names.join(", ") : `${names.length} projects`;
}

/** Where a pool you made works, for its header's Scope chip (AJ-E3104
 * R1; D-62.16: a 0.3 pool with no project now says "every project"; the
 * P9 walk found the header named only 0.3's one project). A project's own
 * pool says it in its title instead. */
export function scopeChipWords(pool: PoolInfo, projects: readonly ProjectInfo[]): string | null {
  if (pool.kind === "default") return null;
  if (pool.scope_all) return "every project";
  return pool.scope.length === 0 ? "not set" : scopeLabel(pool, projects);
}

/** A pool's name where a heading already says it's a project's own pool:
 * "web", not "web · all sessions" (design review #60). A name told apart
 * from another project's of the same name keeps what tells it apart:
 * "web (in lab)", from "web · all sessions (in lab)" (AJ-E3014 item 5). */
export function shortPoolName(pool: Pick<PoolInfo, "kind" | "name">): string {
  if (pool.kind !== "default") return pool.name;
  const at = pool.name.lastIndexOf(ALL_SESSIONS);
  if (at <= 0) return pool.name;
  const rest = pool.name.slice(at + ALL_SESSIONS.length);
  return rest === "" || /^ \(in .+\)$/.test(rest) ? pool.name.slice(0, at) + rest : pool.name;
}

export { doneNewPoolRequest, onNewPoolRequest, requestNewPool, takeNewPoolRequest, type NewPoolRequest } from "./new-pool-request";

/** D-95: where talk is set, the one thing it can't hold. Claude's own
 * channel is set per receiving session, not per pair, so only a sealed pool
 * changes it (refused). */
export const CLAUDE_CHANNEL_NOTE = "Claude's own messages between sessions aren't held by this.";

/** AJ-E3006 R2: what Continue in AI Juggler does to a Watched member, said
 * beside the button: a new process, the pool's tools, the same pool. */
export const CONTINUE_WATCHED = "Starts a new process here that resumes it, with the pool's tools. It stays in this pool.";

/** Said once Continue in AI Juggler has started its session. */
export const CONTINUED_HERE = "Continued in AI Juggler: a new process resumes it here.";
