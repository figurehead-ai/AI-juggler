/**
 * AJ-E1520 (0.3) — the preview's (and the gallery's) Subagents: what a
 * seeded fixture (`__AIJ_FIXTURE__.subagents`, by conversation) answers,
 * in the backend's shapes and order — what is working now, then what has
 * finished by day (the newest open), each a tree of who started whom with
 * its lines, filtered, sorted and paged like `features/subagents/tree.rs`.
 * Preview only: the app asks the backend.
 */
import type { PageRequest } from "../types/generated/PageRequest";
import type { SubagentsInfo } from "../types/generated/SubagentsInfo";
import type { SubagentInfo } from "../types/generated/SubagentInfo";
import type { StartedSessionInfo } from "../types/generated/StartedSessionInfo";
import type { SubagentRowInfo } from "../types/generated/SubagentRowInfo";
import type { SubagentsQuery } from "../types/generated/SubagentsQuery";
import type { SubagentDetailInfo } from "../types/generated/SubagentDetailInfo";
import type { SeededTurn } from "./conversation-feed";
import type { ConversationInfo } from "../types/generated/ConversationInfo";
import { MOCK_SESSIONS } from "./fixtures";
import { shortName } from "../lib/session-titles";
import { conversationTitle } from "../lib/conversations";

/** A seeded subagent: the row's fields, and what its page shows. */
export type SeedAgent = Partial<SubagentInfo> & {
  id: string;
  /** The message its turn began with (its own page says it). */
  asked?: string | null;
  asked_ms?: number | null;
  prompt?: string | null;
  result?: string | null;
  failure?: string | null;
  files?: string[];
  detail?: Partial<SubagentDetailInfo>;
};

/** A seeded session another one started (its own subagents are seeded
 * under its conversation id). */
type SeedStarted = Partial<StartedSessionInfo> & { conversation_id: string };

/** What a preview (or a spec) seeds, by conversation id. */
export type Seeded = {
  /** Its title (a project's view names it). */
  title?: string;
  /** The sessions it started. */
  started?: SeedStarted[];
  state?: string;
  reason?: string | null;
  live?: boolean;
  reading?: boolean;
  conversations_note?: string | null;
  tool?: string;
  /** The session's own tokens (for the share). */
  session_tokens?: number;
  items: SeedAgent[];
  /** Each subagent's turns, by its id. */
  turns?: Record<string, SeededTurn[]>;
};

type Fixture = { subagents?: Record<string, Seeded>; projectSubagents?: Record<string, string[]>; conversations?: ConversationInfo[] };

function fixture(): Fixture {
  return (window as unknown as { __AIJ_FIXTURE__?: Fixture }).__AIJ_FIXTURE__ ?? {};
}

function info(seed: SeedAgent, live: boolean, all: SeedAgent[]): SubagentInfo {
  const children = all.filter((other) => other.parent === seed.id);
  const own = seed.own_tokens ?? seed.tokens ?? null;
  const below = (id: string): number => all.filter((o) => o.parent === id).reduce((sum, o) => sum + (o.own_tokens ?? o.tokens ?? 0) + below(o.id), 0);
  const status = seed.status ?? "done";
  return {
    kind: null,
    task: null,
    started_ms: null,
    ended_ms: null,
    duration_ms: null,
    last_activity_ms: null,
    parent: null,
    depth: 1,
    background: null,
    has_conversation: true,
    model: null,
    parent_unrecorded: (seed.depth ?? 1) > 1 && !all.some((other) => other.id === seed.parent),
    session: null,
    ...seed,
    status: (status === "running" || status === "left") && !live ? "unknown" : status,
    own_tokens: own,
    tokens: own === null ? null : own + below(seed.id),
    children: children.length,
  };
}

/** One session's part of the tree, as `features/subagents/tree.rs` has it. */
type Part = { session: StartedSessionInfo; seeded: Seeded | undefined; parent: number | null; own: boolean; counted: boolean; read: boolean };
type Item = {
  part: number;
  agent: (SubagentInfo & SeedAgent) | null;
  parent: Item | null;
  kids: Item[];
  section: StartedSessionInfo["standing"] | null;
  at: number | null;
  /** A started session's finished subagent: listed under it on asking. */
  tucked: boolean;
  matched: boolean;
  key: string;
};

/** The type filter's values that name no type (`tree.rs`). */
const NO_KIND = "-";
const SESSION_KIND = "+session";

function sessionOf(seed: SeedStarted, started: boolean): StartedSessionInfo {
  const live = seed.live ?? seed.state != null;
  // As the backend's for one with no rail row (`standing.rs`).
  const standing = live && seed.state === "working" ? "working" : live && seed.state === "asks_you" ? "waiting" : "finished";
  return { tool: "claude-code", account_id: "work", title: null, duration_ms: null, last_activity_ms: null, state: null, probably: false, live, inactive: false, tokens: null, standing, need: null, need_probably: false, snoozed: false, ...seed, started };
}

/** The roots, then every session they started, each after its parent. */
function partsOf(roots: { session: StartedSessionInfo; seeded: Seeded | undefined; own: boolean }[], query: SubagentsQuery, active: boolean): Part[] {
  const startedBy = (id: string): string | undefined => roots.find((root) => root.seeded?.started?.some((kid) => kid.conversation_id === id))?.session.conversation_id;
  const own = new Map(roots.map((root) => [root.session.conversation_id, root]));
  // One of a project's sessions started by another hangs under that one.
  const parts: Part[] = roots.filter((root) => startedBy(root.session.conversation_id) === undefined).map((root) => ({ ...root, parent: null, counted: true, read: true }));
  const seen = new Set(parts.map((part) => part.session.conversation_id));
  for (let at = 0; at < parts.length; at++) {
    for (const seed of parts[at]!.seeded?.started ?? []) {
      if (seen.has(seed.conversation_id)) continue;
      seen.add(seed.conversation_id);
      const session = sessionOf(seed, true);
      const read = session.live || active || query.open.includes(`s:${session.conversation_id}`);
      parts.push({ session, seeded: fixture().subagents?.[seed.conversation_id], parent: at, own: false, counted: own.has(seed.conversation_id), read: read || own.has(seed.conversation_id) });
    }
  }
  return parts;
}

function matches(item: Item, parts: Part[], query: SubagentsQuery): boolean {
  const { agent } = item;
  const session = parts[item.part]!.session;
  const attention = agent ? ["failed", "stopped", "unknown"].includes(agent.status) : session.standing === "waiting" && !session.snoozed;
  // Another session's failures need attention on its own page.
  if (query.view === "attention" && (!attention || item.tucked)) return false;
  const kind = agent ? (agent.kind ?? NO_KIND) : SESSION_KIND;
  if (query.kind && query.kind !== kind) return false;
  const files = (agent?.files ?? []).join("\n").toLowerCase();
  const hay = (agent ? [agent.task, agent.kind, agent.prompt, agent.result, agent.failure, files] : [session.title, "session"]).filter(Boolean).join("\n").toLowerCase();
  return (query.search ?? "")
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((term) => (term.startsWith("type:") ? (agent ? (agent.kind ?? "") : "session").toLowerCase().includes(term.slice(5)) : term.startsWith("file:") ? files.includes(term.slice(5)) : hay.includes(term)));
}

function itemsOf(parts: Part[], query: SubagentsQuery): Item[] {
  const items: Item[] = [];
  const heads: (Item | null)[] = [];
  parts.forEach((part, at) => {
    const { session, seeded } = part;
    let head: Item | null = null;
    if (!part.own) {
      const section = session.started ? session.standing : null;
      head = { part: at, agent: null, parent: part.parent === null ? null : heads[part.parent]!, kids: [], section, at: session.last_activity_ms, tucked: false, matched: false, key: `s:${session.conversation_id}` };
      items.push(head);
    }
    heads.push(head);
    if (!seeded || !part.read) return;
    const live = seeded.live ?? false;
    const byId = new Map<string, Item>();
    for (const seed of seeded.items) {
      const agent = { ...seed, ...info(seed, live, seeded.items) };
      if (!part.own) agent.session = { account_id: session.account_id ?? "", conversation_id: session.conversation_id, title: session.title };
      const standing = agent.status === "running" ? "working" : agent.status === "left" ? "left" : null;
      const tucked = !standing && !part.counted;
      byId.set(seed.id, { part: at, agent, parent: head, kids: [], section: standing ?? (tucked ? head!.section : "finished"), at: agent.ended_ms ?? agent.last_activity_ms ?? agent.started_ms, tucked, matched: false, key: part.own ? `a:${seed.id}` : `a:${session.conversation_id}/${seed.id}` });
    }
    for (const item of byId.values()) {
      const parent = item.agent!.parent ? byId.get(item.agent!.parent) : undefined;
      if (parent) item.parent = parent;
      items.push(item);
    }
  });
  for (const item of items) {
    item.parent?.kids.push(item);
    item.matched = item.section !== null && matches(item, parts, query);
  }
  return items;
}

function dayKey(at: number | null): string {
  if (at === null) return "day:none";
  const day = new Date(at);
  return `day:${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
}

function rowsOf(parts: Part[], items: Item[], query: SubagentsQuery, active: boolean): SubagentRowInfo[] {
  const sort = query.sort ?? "newest";
  const byTokens = sort === "tokens";
  const rank = (item: Item): number => {
    if (byTokens) return (item.agent ? item.agent.tokens : parts[item.part]!.session.tokens) ?? -1;
    if (sort === "longest") return (item.agent ?? parts[item.part]!.session).duration_ms ?? -1;
    if (item.section !== "working") return item.at ?? -Infinity;
    // What is working: the sessions first, then the latest started.
    return item.agent ? (item.agent.started_ms ?? -Infinity) : Infinity;
  };
  const order = (list: Item[]) => [...list].sort((a, b) => rank(b) - rank(a) || a.key.localeCompare(b.key));
  const isOpen = (key: string, first: boolean) => !query.closed.includes(key) && (first || active || query.open.includes(key));
  const isListed = (item: Item) => item.matched && (!item.tucked || active || isOpen(item.parent ? headOf(item).key : "", false));
  const headOf = (item: Item): Item => (item.agent && item.parent ? headOf(item.parent) : item);
  const counts = (item: Item) => item.matched && (!item.tucked || active);
  const rows: SubagentRowInfo[] = [];
  const blank = { section: null, agent: null, session: null, guides: [], last: false, context: false, open: null, by: null };
  const heading = (what: string, key: string, members: Item[], first: boolean, at: number | null = null): boolean => {
    const counted = members.filter(counts);
    const agents = counted.filter((item) => item.agent);
    const open = isOpen(key, first);
    const own = agents.filter((item) => parts[item.part]!.counted).map((item) => item.agent!.own_tokens).filter((n): n is number => n !== null);
    rows.push({
      ...blank, key: `g:${key}`, row: "section", open,
      section: { key, what, at_ms: at, count: counted.length, sessions: counted.length - agents.length, done: agents.filter((i) => i.agent!.status === "done").length, failed: agents.filter((i) => i.agent!.status === "failed").length, tokens: own.length ? own.reduce((a, b) => a + b, 0) : null, open },
    });
    return open;
  };
  const forest = (members: Item[], where: string, working: boolean) => {
    const shown = new Set(members.filter(isListed));
    // What a row hangs from: every session above it, and in Working now
    // every subagent too (dimmed when it isn't working itself).
    for (const item of [...shown]) for (let up = item.parent; up; up = up.parent) if (!up.agent || working) shown.add(up);
    const above = (item: Item): Item | null => {
      for (let up = item.parent; up; up = up.parent) if (shown.has(up)) return up;
      return null;
    };
    const kids = new Map<Item | null, Item[]>();
    for (const item of shown) kids.set(above(item), [...(kids.get(above(item)) ?? []), item]);
    const walk = (list: Item[], guides: boolean[]) =>
      order(list).forEach((item, n) => {
        const last = n === list.length - 1;
        const here = members.includes(item) && item.matched;
        // One of a project's own sessions is what its rows hang from, not
        // a row shown for another's sake.
        const context = !here && item.section !== null;
        const { agent, parent } = item;
        const part = parts[item.part]!;
        const tucks = !agent && part.session.started && !part.counted && (!part.read || item.kids.some((kid) => kid.tucked));
        const row = agent ? (({ asked: _a, asked_ms: _b, prompt: _c, result: _d, failure: _e, files: _f, detail: _g, ...rest }) => rest)(agent) : null;
        rows.push({ ...blank, key: here ? item.key : `${item.key}@${where}`, row: agent ? "agent" : "session", agent: row, session: agent ? null : part.session, guides, last, context, open: tucks ? isOpen(item.key, false) : null, by: parent?.agent && above(item) !== parent ? (parent.agent.task ?? parent.agent.kind) : null });
        walk(kids.get(item) ?? [], [...guides, !last]);
      });
    walk(kids.get(null) ?? [], []);
  };
  for (const what of ["working", "left", "waiting", "paused"] as const) {
    const members = items.filter((item) => item.section === what);
    if (members.some(isListed) && heading(what, what, members, true)) forest(members, what, true);
  }
  const finished = items.filter((item) => item.section === "finished");
  if (!finished.some(isListed) || !heading("finished", "finished", finished, true)) return rows;
  if (sort !== "newest") {
    forest(finished, "finished", false);
    return rows;
  }
  const days = new Map<string, Item[]>();
  for (const item of finished) {
    // What is tucked under a session is where that session is.
    const key = dayKey(item.tucked ? headOf(item).at : item.at);
    days.set(key, [...(days.get(key) ?? []), item]);
  }
  [...days.entries()]
    .filter(([, members]) => members.some(isListed))
    .sort(([a], [b]) => (a === "day:none" ? 1 : b === "day:none" ? -1 : b.localeCompare(a)))
    .forEach(([key, members], n) => {
      const at = members.reduce<number | null>((most, item) => (item.tucked || item.at === null ? most : Math.max(most ?? 0, item.at)), null);
      if (heading("day", key, members, n === 0, at)) forest(members, key, false);
    });
  return rows;
}

/** What is counted, whatever the query. */
function summaryOf(roots: Parameters<typeof partsOf>[0], parts: Part[], items: Item[]): SubagentsInfo["summary"] {
  const own = items.filter((item) => item.agent && parts[item.part]!.counted).map((item) => item.agent!);
  const started = items.filter((item) => !item.agent && parts[item.part]!.session.started);
  const stand = (what: string) => started.filter((item) => item.section === what).length;
  // Snoozed, it still waits: under its heading, and in no count.
  const waiting = started.filter((item) => item.section === "waiting" && !parts[item.part]!.session.snoozed).length;
  const count = (...words: string[]) => own.filter((a) => words.includes(a.status)).length;
  const tokens = own.reduce((sum, a) => sum + (a.own_tokens ?? 0), 0);
  const whole = roots.reduce((sum, root) => sum + (root.seeded?.session_tokens ?? 0), 0);
  const direct = started.filter((item) => parts[parts[item.part]!.parent!]!.parent === null).length;
  return {
    // Every subagent the headings list (a started session's finished ones
    // only under it, when opened), as `tree.rs`.
    total: items.filter((item) => item.agent && !item.tucked).length,
    running: count("running"),
    failed: count("failed"),
    stopped: count("stopped"),
    unknown: count("unknown"),
    attention: count("failed", "stopped", "unknown") + waiting,
    tokens: tokens || null,
    share_pct: tokens && whole ? (tokens / (tokens + whole)) * 100 : null,
    counted: tokens ? "in_session" : "none",
    working: items.filter((item) => item.section === "working" && !item.tucked).length,
    sessions: direct,
    sessions_further: started.length - direct,
    sessions_working: stand("working"),
    sessions_waiting: waiting,
  };
}

/** The types to filter by. As the backend: the ones with no type recorded,
 * then the sessions, last. */
function kindsOf(parts: Part[], items: Item[]): SubagentsInfo["kinds"] {
  const agents = items.filter((item) => item.agent);
  const kinds = new Map<string, number>();
  for (const { agent } of agents) if (agent!.kind) kinds.set(agent!.kind, (kinds.get(agent!.kind) ?? 0) + 1);
  const untyped = agents.filter((item) => !item.agent!.kind).length;
  const started = items.filter((item) => !item.agent && parts[item.part]!.session.started).length;
  return [
    ...[...kinds.entries()].map(([kind, n]) => ({ kind, count: n })).sort((a, b) => b.count - a.count),
    ...(kinds.size > 0 && untyped > 0 ? [{ kind: NO_KIND, count: untyped }] : []),
    ...(started > 0 ? [{ kind: SESSION_KIND, count: started }] : []),
  ];
}

function listed(roots: Parameters<typeof partsOf>[0], query: SubagentsQuery, page: PageRequest): SubagentsInfo {
  const seeking = !!query.kind || !!query.search?.trim();
  const parts = partsOf(roots, query, seeking);
  const items = itemsOf(parts, query);
  const rows = rowsOf(parts, items, query, seeking || (query.view ?? "all") !== "all");
  const summary = summaryOf(roots, parts, items);
  const { state = "listed", reason = null, live = false, conversations_note = null, tool = "Claude Code" } = roots[0]?.seeded ?? {};
  const start = page.cursor ? Number(page.cursor.replace("preview:", "")) : 0;
  const end = start + (page.limit ?? 50);
  return {
    state,
    reason,
    page: { items: rows.slice(start, end), next_cursor: end < rows.length ? `preview:${end}` : null, total: rows.length },
    summary,
    kinds: kindsOf(parts, items),
    matched: items.filter((item) => item.matched).length,
    running: summary.running,
    reading: roots.some((root) => root.seeded?.reading),
    live,
    conversations_note,
    tool,
  };
}

export function previewList(conversationId: string, query: SubagentsQuery, page: PageRequest): SubagentsInfo {
  return listed([{ session: sessionOf({ conversation_id: conversationId }, false), seeded: fixture().subagents?.[conversationId], own: true }], query, page);
}

export function previewProject(projectId: string, query: SubagentsQuery, page: PageRequest): SubagentsInfo {
  const roots = (fixture().projectSubagents?.[projectId] ?? []).flatMap((id) => {
    const seeded = fixture().subagents?.[id];
    if (!seeded) return [];
    const said = seeded.items.find((item) => item.session)?.session;
    // The row its rail row is made from, as the backend puts it on: the
    // session table's run of it, else the conversation index's.
    const instance = MOCK_SESSIONS.find((row) => row.conversation_id === id);
    const conversation = instance ? undefined : fixture().conversations?.find((row) => row.id === id);
    const title = seeded.title ?? said?.title ?? (instance ? shortName(instance) : conversation ? conversationTitle(conversation) : null);
    const account = said?.account_id ?? instance?.account_id ?? conversation?.account_id ?? "work";
    const live = seeded.live ?? (instance ? instance.open : (conversation?.live ?? false));
    return [{ session: sessionOf({ conversation_id: id, title, account_id: account, live, instance, conversation }, false), seeded, own: false }];
  });
  return listed(roots, query, page);
}

/** A subagent's page with nothing on it, from `tool`: what the backend
 * answers for one it doesn't know (specs build theirs on it too). */
export function blankDetail(tool: string): SubagentDetailInfo {
  return {
    state: "none", reason: null, agent: null, chain: [], prompt: null, result: null, failure: null, messages_off: false, asked: null, tools: null, lines: null,
    files: [], files_total: 0, children: [], children_total: 0, tokens: null, counted: "none", cost_usd: null, share_pct: null, processes: [], process_session: null,
    commands: 0, stop_hint: null, worktree: null, branch: null, stopped_by_user: null, tool,
  };
}

export function previewDetail(conversationId: string, subagentId: string): SubagentDetailInfo {
  const seeded = fixture().subagents?.[conversationId];
  const seed = seeded?.items.find((item) => item.id === subagentId);
  const empty = blankDetail(seeded?.tool ?? "Claude Code");
  if (!seeded || !seed) return empty;
  const live = seeded.live ?? false;
  const chain: SubagentDetailInfo["chain"] = [];
  for (let up = seed.parent; up; ) {
    const parent = seeded.items.find((item) => item.id === up);
    if (!parent) break;
    chain.unshift({ id: parent.id, title: parent.task ?? parent.kind ?? null });
    up = parent.parent ?? null;
  }
  let root: SeedAgent = seed;
  while (root.parent) root = seeded.items.find((item) => item.id === root.parent) ?? { ...root, parent: null };
  const kids = seeded.items.filter((item) => item.parent === seed.id).map((item) => info(item, live, seeded.items));
  return {
    ...empty,
    state: "shown",
    agent: info(seed, live, seeded.items),
    chain,
    prompt: seed.prompt ?? null,
    result: seed.result ?? null,
    failure: seed.failure ?? null,
    asked: root.asked ?? null,
    files: seed.files ?? [],
    files_total: seed.files?.length ?? 0,
    children: kids,
    children_total: kids.length,
    counted: seed.own_tokens ? "in_session" : "none",
    stop_hint: seeded.tool && seeded.tool !== "Claude Code" ? null : "In Claude Code: /tasks, select it, press x.",
    ...seed.detail,
  };
}

export function seededTurns(conversationId: string, subagentId: string): SeededTurn[] | undefined {
  return fixture().subagents?.[conversationId]?.turns?.[subagentId];
}
