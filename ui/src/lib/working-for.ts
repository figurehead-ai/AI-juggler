/**
 * How many work for a session now, for its rail row: its own subagents,
 * the sessions it started that work, and theirs: what its page's "Working
 * now" counts. The backend's one count says it (every 2 s); while the
 * session's page is open, that page's own read does, so the two are the
 * same number at every moment.
 */
import { useMemo } from "react";
import { useFollowedSummary, type SubagentsSource } from "../pages/subagents/useSubagentRows";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { RailItem } from "./rail-items";

export type WorkingFor = { subagents: number; sessions: number };

type Row = Pick<RailItem, "session" | "conversation" | "subagents">;

/** As the backend's count last published it. */
export function workingFor(item: Row): WorkingFor {
  const started = item.session?.started_work ?? item.conversation?.started_work;
  return { subagents: item.subagents + (started?.subagents ?? 0), sessions: started?.sessions ?? 0 };
}

/** A session's own, where no rail item is at hand. */
export function workingForSession(session: InstanceInfo): WorkingFor {
  return workingFor({ session, conversation: null, subagents: session.subtask_count ?? 0 });
}

export function useWorkingFor(item: Row): WorkingFor {
  const profileId = item.session?.account_id ?? item.conversation?.account_id ?? null;
  const conversationId = item.session?.conversation_id ?? item.conversation?.id ?? null;
  const source = useMemo<SubagentsSource | null>(() => (profileId && conversationId ? { kind: "session", profileId, conversationId } : null), [profileId, conversationId]);
  const shown = useFollowedSummary(source);
  if (shown) return { subagents: shown.working - shown.sessions_working, sessions: shown.sessions_working };
  return workingFor(item);
}
