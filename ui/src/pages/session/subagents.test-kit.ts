/**
 * The Subagents tab's test fixtures, shared by its test files.
 */
import type { SubagentDetailInfo, SubagentInfo, SubagentRowInfo, SubagentsInfo } from "../../lib/ipc/subagents";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";
import type { SubagentSectionInfo } from "../../types/generated/SubagentSectionInfo";
import type { SessionModel } from "./model";
import { blankDetail } from "../../preview/subagents";

export const NOW = 1_792_600_000_000;

export const model: SessionModel = {
  tool: "claude-code",
  profileId: "work",
  profileLabel: "Work",
  conversationId: "c1",
  switchSource: "conversation:work:c1",
  sessionId: null,
  live: true,
  state: { words: "Working", tone: "live", asks: false, working: true, since: 0 },
  places: [],
  viewedMs: null,
  cwd: "/w/app",
  model: null,
};

export const agent = (id: string, extra: Partial<SubagentInfo> = {}): SubagentInfo => ({
  id,
  kind: "general-purpose",
  task: `Task ${id}`,
  status: "done",
  started_ms: NOW - 600_000,
  ended_ms: NOW - 360_000,
  duration_ms: 240_000,
  last_activity_ms: null,
  parent: null,
  depth: 1,
  background: true,
  has_conversation: true,
  tokens: 12_000,
  own_tokens: 12_000,
  model: "claude-haiku-4-5",
  children: 0,
  parent_unrecorded: false,
  session: null,
  ...extra,
});

const blank = { section: null, agent: null, session: null, guides: [], last: false, context: false, open: null, by: null };

export const row = (a: SubagentInfo, guides: boolean[] = [], last = false, context = false): SubagentRowInfo => ({ ...blank, key: a.session ? `a:${a.session.conversation_id}/${a.id}` : `a:${a.id}`, row: "agent", agent: a, guides, last, context });

export const started = (id: string, extra: Partial<StartedSessionInfo> = {}): StartedSessionInfo => ({
  tool: "claude-code",
  conversation_id: id,
  account_id: "work",
  title: `Session ${id}`,
  duration_ms: 600_000,
  last_activity_ms: NOW - 240_000,
  state: "working",
  probably: false,
  live: true,
  inactive: false,
  started: true,
  standing: extra.state === undefined || extra.state === "working" ? "working" : extra.state === "asks_you" ? "waiting" : "finished",
  need: null,
  need_probably: false,
  snoozed: false,
  tokens: null,
  ...extra,
});

export const sessionRow = (session: StartedSessionInfo, last = false, open: boolean | null = null): SubagentRowInfo => ({ ...blank, key: `s:${session.conversation_id}`, row: "session", session, last, open });

/** A heading ("working", "waiting", "finished") or a day (`day:…`). */
export const section = (key: string, count: number, extra: Partial<SubagentSectionInfo> = {}): SubagentRowInfo => {
  const open = extra.open ?? true;
  return { ...blank, key: `g:${key}`, row: "section", open, section: { key, what: key.startsWith("day:") ? "day" : key, at_ms: key.startsWith("day:") ? NOW : null, count, sessions: 0, done: count, failed: 0, tokens: null, open, ...extra } };
};

export const listed = (items: SubagentRowInfo[], extra: Partial<SubagentsInfo> = {}): SubagentsInfo => {
  const agents = items.filter((r) => r.agent).map((r) => r.agent!);
  const sessions = items.filter((r) => r.session && !r.context).map((r) => r.session!);
  const own = agents.filter((a) => a.session === null);
  const running = own.filter((a) => a.status === "running").length;
  const failed = own.filter((a) => a.status === "failed").length;
  const works = sessions.filter((s) => s.state === "working").length;
  return {
    state: "listed",
    reason: null,
    page: { items, next_cursor: null, total: items.length },
    summary: {
      total: own.length, running, failed, stopped: 0, unknown: 0, attention: failed, tokens: own.length > 0 ? 36_000 : null, share_pct: own.length > 0 ? 41 : null, counted: "in_session",
      working: agents.filter((a) => a.status === "running").length + works, sessions: sessions.length, sessions_further: 0, sessions_working: works, sessions_waiting: 0,
    },
    kinds: [
      { kind: "general-purpose", count: 2 },
      { kind: "Explore", count: 1 },
    ],
    matched: agents.length + sessions.length,
    running,
    reading: false,
    live: true,
    conversations_note: null,
    tool: "Claude Code",
    ...extra,
  };
};

/** One working (it started one that failed), one done today, a day folded. */
export const TREE = [
  section("working", 1),
  row(agent("a1", { status: "running", ended_ms: null, task: "Audit the cart store", children: 1, tokens: 412_000, own_tokens: 390_000 }), [], true),
  section("finished", 43),
  section("day:2026-10-21", 2, { done: 1, failed: 1, tokens: 24_000 }),
  { ...row(agent("n1", { parent: "a1", depth: 2, kind: "Explore", background: false, status: "failed" })), by: "Audit the cart store" },
  row(agent("a2", { task: "Review the diff" }), [], true),
  section("day:2026-10-19", 41, { at_ms: NOW - 2 * 86_400_000, open: false }),
];

/** A subagent's page as the backend answers it: nothing recorded beyond
 * where it stands unless `extra` says. */
export const detailOf = (a: SubagentInfo, extra: Partial<SubagentDetailInfo> = {}): SubagentDetailInfo => ({
  ...blankDetail("Kit Tool"),
  state: "shown",
  agent: a,
  counted: "in_session",
  ...extra,
});
