/**
 * 0.3 (the redesign, §3) — a project in a few facts, the same on the
 * Projects screen, a project's page header and its Overview: what needs
 * you there (from the backend's Needs you, D-49), its sessions (all of
 * them, and those open and working: AI Juggler's and other apps'), and
 * its open tasks.
 */
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ConversationInfo } from "./ipc/conversations";
import type { NoticeInfo } from "./ipc/notices";
import type { TaskCounts } from "./ipc/tasks";
import { ASKS_PROBABLY, asksWord, attentionLevel, highest, noticeLevel, stuckWord, type AttentionLevel } from "./attention";
import { isActiveStatus } from "../components/indicator";
import { appOfConversation, appOfSession } from "./app-of";
import { liveOutside, outside } from "./conversations";
import { conversationItem, sessionState } from "./rail-items";
import { atWork } from "./rail-state-words";
import { seenAt } from "./seen";

/** What waits on you in one project, by kind of need; `levels`: each
 * kind's highest level (D-117, `noticeLevel`: a need read without it
 * takes its kind's own). */
export type ProjectNeeds = { count: number; kinds: Map<string, number>; levels?: Map<string, AttentionLevel> };

/** What a need's row says that a project's needs read: its level's
 * facts, and whether its state was worked out (H36, H37: `probably`). */
type NeedRow = Pick<NoticeInfo, "kind" | "project_id" | "meter"> & { target: Pick<NoticeInfo["target"], "project_id">; facts?: (NonNullable<Parameters<typeof noticeLevel>[0]["facts"]> & { probably?: boolean | null }) | null };

/** H36: a stuck need its tool reported, apart from AI Juggler's guess
 * (the backend's `facts.probably`), so each is said in its own words. */
const STUCK_REPORTED = "stuck_reported";

/** The kind each said kind's level is read as (H36's reported stuck,
 * H37's inferred ask). */
const BASE_KIND: Record<string, string> = { [STUCK_REPORTED]: "stuck", [ASKS_PROBABLY]: "asks" };

/** The kind a project's needs count a row under. */
function needKind(row: NeedRow): string {
  if (row.kind === "asks" && row.facts?.probably === true) return ASKS_PROBABLY; // H37: an inferred ask
  return row.kind === "stuck" && row.facts?.probably !== true ? STUCK_REPORTED : row.kind;
}

/** The backend's Needs you, by project (one with none is left out). */
export function needsByProject(rows: readonly NeedRow[]): Map<string, ProjectNeeds> {
  const out = new Map<string, ProjectNeeds>();
  for (const row of rows) {
    const id = row.project_id ?? row.target.project_id;
    if (!id) continue;
    const levels = out.get(id)?.levels ?? new Map<string, AttentionLevel>();
    const entry: ProjectNeeds = out.get(id) ?? { count: 0, kinds: new Map(), levels };
    const kind = needKind(row);
    entry.count += 1;
    entry.kinds.set(kind, (entry.kinds.get(kind) ?? 0) + 1);
    levels.set(kind, highest([levels.get(kind) ?? 0, noticeLevel(row)]));
    out.set(id, entry);
  }
  return out;
}

/** Each kind of need in words: one and many ("1 asks you", "2 ask you");
 * an ask and a stuck one as the rail says it (H37 `asksWord`, H36
 * `stuckWord`): "1 probably asks you", "1 probably stuck" for AI
 * Juggler's guess, "1 asks you", "1 stuck" for one its tool reported. */
const NEED_WORDS: Record<string, [string, string]> = {
  asks: [asksWord(false).toLowerCase(), asksWord(false, true).toLowerCase()],
  [ASKS_PROBABLY]: [asksWord(true).toLowerCase(), asksWord(true, true).toLowerCase()],
  stuck: [stuckWord(true).toLowerCase(), stuckWord(true).toLowerCase()],
  [STUCK_REPORTED]: [stuckWord(false).toLowerCase(), stuckWord(false).toLowerCase()],
  limit: ["at its limit", "at their limit"],
  failed: ["failed", "failed"],
  review: ["to review", "to review"],
};

/** One kind of need in a project, in words, at its level. */
export type NeedPart = { key: string; words: string; level: AttentionLevel };

/** A project's needs, the most pressing first: by level (L3 before L2
 * before a note), then asks, limit, failed, stuck, review. A part's
 * `key` is the kind it counts (`stuck_reported`: H36's reported stuck;
 * `asks_probably`: H37's inferred ask). */
export function needChips(needs: ProjectNeeds | undefined): NeedPart[] {
  if (!needs) return [];
  const order = ["asks", ASKS_PROBABLY, "limit", "failed", "stuck", STUCK_REPORTED, "review"];
  const rank = (kind: string) => (order.includes(kind) ? order.indexOf(kind) : order.length);
  const levelOf = (kind: string): AttentionLevel => needs.levels?.get(kind) ?? attentionLevel({ need: BASE_KIND[kind] ?? kind });
  const kinds = [...needs.kinds].sort(([a], [b]) => levelOf(b) - levelOf(a) || rank(a) - rank(b));
  let other = 0;
  let otherLevel: AttentionLevel = 0;
  const parts: NeedPart[] = [];
  for (const [kind, n] of kinds) {
    const words = NEED_WORDS[kind];
    if (!words) {
      other += n;
      otherLevel = highest([otherLevel, levelOf(kind)]);
      continue;
    }
    parts.push({ key: kind, words: `${n} ${n === 1 ? words[0] : words[1]}`, level: levelOf(kind) });
  }
  if (other > 0) parts.push({ key: "other", words: `${other} more for you`, level: otherLevel });
  return parts.sort((a, b) => b.level - a.level);
}

/** A project's sessions now: open (AI Juggler's and other apps'),
 * working, and in how many apps. */
export type ProjectOpen = { open: number; working: number; apps: number };

/** Open sessions by project, from the app's working set and the other
 * apps' live conversations. */
export function openByProject(sessions: InstanceInfo[], conversations: ConversationInfo[]): Map<string, ProjectOpen> {
  const tally = new Map<string, { open: number; working: number; apps: Set<string> }>();
  const add = (projectId: string | null, working: boolean, app: string) => {
    if (!projectId) return;
    const entry = tally.get(projectId) ?? { open: 0, working: 0, apps: new Set<string>() };
    entry.open += 1;
    if (working) entry.working += 1;
    entry.apps.add(app);
    tally.set(projectId, entry);
  };
  for (const session of sessions) {
    if (isActiveStatus(session.status)) add(session.project_id, sessionWorking(session), appOfSession(session).appId ?? appOfSession(session).name);
  }
  for (const conversation of liveOutside(conversations)) {
    const app = appOfConversation(conversation);
    add(conversation.project_id, conversationWorking(conversation), app.appId ?? app.name);
  }
  return new Map([...tally].map(([id, entry]) => [id, { open: entry.open, working: entry.working, apps: entry.apps.size }]));
}

/** Working as the rail draws it (the 0.4 review: the count and the rows
 * agree): a session starting or running with nothing asking, another
 * app's conversation the rail says is working. */
export function sessionWorking(session: InstanceInfo): boolean {
  return atWork(sessionState(session).state);
}

export function conversationWorking(conversation: ConversationInfo): boolean {
  return conversation.live && atWork(conversationItem(conversation, () => null, seenAt(conversation)).state);
}

/** "3 sessions · 2 working", or "No sessions" (H12: never "open"). */
export function openWords(open: ProjectOpen | undefined): string {
  if (!open || open.open === 0) return "No sessions";
  const count = `${open.open} ${open.open === 1 ? "session" : "sessions"}`;
  return open.working > 0 ? `${count} · ${open.working} working` : count;
}

/** P6 (the R3 persona walk: "Sessions" counted only the open ones, its
 * tab all 14): every session of each project, as its Sessions tab counts
 * them in the design preview (AI Juggler's and other apps'); the app
 * reads the backend's count. */
export function sessionsByProject(sessions: InstanceInfo[], conversations: ConversationInfo[]): Map<string, number> {
  const out = new Map<string, number>();
  for (const { project_id: id } of [...sessions, ...outside(conversations)]) if (id) out.set(id, (out.get(id) ?? 0) + 1);
  return out;
}

/** A project's sessions, all of them, then how many are open: "14 · 3
 * open" (the dot says some work), "14", "2 working · 2 open" when all
 * are, "None yet"; while the count is read, what's open. */
export function sessionsWords(total: number | null, open: ProjectOpen | undefined): string {
  const now = open?.open ?? 0;
  if (total === null) return now > 0 ? openWords(open) : "…";
  const all = Math.max(total, now);
  if (all === 0) return "None yet";
  if (now === 0) return String(all);
  return now === all ? openWords(open) : `${all} · ${now} running`;
}

/** The same in full, for its tooltip: "14 sessions · 3 running · 2 working". */
export function sessionsTitle(total: number | null, open: ProjectOpen | undefined): string | undefined {
  if (total === null) return undefined;
  const all = Math.max(total, open?.open ?? 0);
  return `${all} ${all === 1 ? "session" : "sessions"} · ${(open?.open ?? 0) === 0 ? "none running" : `${open!.open} running${open!.working > 0 ? ` · ${open!.working} working` : ""}`}`;
}

/** The open work, counted: every open task, ready and in review. */
export function openTasks(counts: TaskCounts | null | undefined): { open: number; ready: number; review: number } | null {
  if (!counts) return null;
  return { open: counts.ready + counts.in_progress + counts.in_review + counts.blocked + counts.todo, ready: counts.ready, review: counts.in_review };
}

/** "4 ready · 1 in review", else "No open tasks". */
export function taskWords(counts: TaskCounts | null | undefined): string {
  const tasks = openTasks(counts);
  if (!tasks) return "…";
  if (tasks.open === 0) return "No open tasks";
  const parts = [tasks.ready > 0 && `${tasks.ready} ready`, tasks.review > 0 && `${tasks.review} in review`].filter(Boolean);
  return parts.length > 0 ? parts.join(" · ") : `${tasks.open} open`;
}
