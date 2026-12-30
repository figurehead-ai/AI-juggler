/**
 * How a session of a tree of who works for whom stands and reads (the
 * Subagents tab, the Overview's list, a project's page). Nothing is
 * decided here: the backend puts on each the row its rail row is made
 * from and its need in Needs you, and the rail's own rules (`itemsOf`)
 * read them, so a session never says one thing there and another here.
 */
import type { StartedSessionInfo } from "../types/generated/StartedSessionInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ConversationInfo } from "../types/generated/ConversationInfo";
import { itemsOf, type Need, type RailItem } from "./rail-items";
import { isNeed, isRailState, stateWord } from "./rail-state-words";

type OfRail = Pick<StartedSessionInfo, "instance" | "conversation">;

/** Its key in the rail and in Needs you; `null`: not in this computer's
 * list of conversations yet. */
export function railKeyOf({ instance, conversation }: OfRail): string | null {
  return instance ? `s:${instance.id}` : conversation ? `c:${conversation.account_id}/${conversation.id}` : null;
}

/** Its rail row, as the rail makes it; `null` when there is none to make. */
export function railItemOf(session: OfRail & Pick<StartedSessionInfo, "need" | "need_probably" | "snoozed">): RailItem | null {
  const key = railKeyOf(session);
  if (key === null) return null;
  const { instance, conversation, need, need_probably, snoozed } = session;
  const said = new Map<string, Need>(need !== null && isNeed(need) ? [[key, need]] : []);
  const none = new Map<string, Need>();
  const needOf = Object.assign(snoozed ? none : said, { probably: new Set(need_probably ? [key] : []), snoozed: snoozed ? said : none });
  const rows = (sessions: InstanceInfo[], conversations: ConversationInfo[]) => itemsOf({ sessions, conversations, projects: [], seen: {}, needOf }).find((item) => item.key === key) ?? null;
  // The rail lists a run by its successor, and a conversation by the run
  // it has; here the row stands alone, so it is its own, as its page is.
  return rows(instance ? [instance] : [], conversation ? [conversation] : []) ?? (instance ? rows([{ ...instance, went_on_in: undefined }], []) : conversation ? rows([], [{ ...conversation, session_id: null }]) : null);
}

/** Whether it is working now. */
export function sessionWorks(session: Pick<StartedSessionInfo, "standing">): boolean {
  return session.standing === "working";
}

/** The state of one with no rail row to read, in the rail's words. */
export function standingWord({ state, live, probably, inactive }: Pick<StartedSessionInfo, "state" | "live" | "probably" | "inactive">): string {
  if (!live) return inactive ? "Inactive" : "Ended";
  return state !== null && isRailState(state) ? stateWord(state, probably) : stateWord("idle");
}
