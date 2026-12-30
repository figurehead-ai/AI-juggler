/**
 * What a preview (or a spec) seeds for the Subagents views
 * (`__AIJ_FIXTURE__.subagents`, by conversation), and one seeded subagent
 * as the backend's row. Read by the tree (`subagents.ts`) and a
 * subagent's page (`subagent-detail.ts`). Preview only.
 */
import type { SubagentInfo } from "../types/generated/SubagentInfo";
import type { StartedSessionInfo } from "../types/generated/StartedSessionInfo";
import type { SubagentDetailInfo } from "../types/generated/SubagentDetailInfo";
import type { ConversationInfo } from "../types/generated/ConversationInfo";
import type { SeededTurn } from "./conversation-feed";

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
export type SeedStarted = Partial<StartedSessionInfo> & { conversation_id: string };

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

export type Fixture = { subagents?: Record<string, Seeded>; projectSubagents?: Record<string, string[]>; conversations?: ConversationInfo[] };

export function fixture(): Fixture {
  return window.__AIJ_FIXTURE__ ?? {};
}

export function info(seed: SeedAgent, live: boolean, all: SeedAgent[]): SubagentInfo {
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
