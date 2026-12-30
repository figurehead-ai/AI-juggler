/**
 * AJ-E3611 (D-117, the session pages, calm) — a session's level on its own
 * page, from the one rule the rail and Home read (`attentionLevel()`, via
 * the rail's own item): the head says it once, at that level. Pure, so
 * the head, its tests and the attention budget share it.
 */
import type { AttentionLevel } from "../../lib/attention";
import { itemLevel } from "../../lib/attention";
import type { ConversationInfo } from "../../lib/ipc/conversations";
import { conversationItem, sessionItem } from "../../lib/rail-items";
import { seenAt } from "../../lib/seen";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";

/** Its level, and whether that was worked out rather than recorded
 * ("Probably stuck": a hollow ring, never a filled dot). */
export type HeadLevel = { level: AttentionLevel; probably: boolean };

const NO_PROJECT = () => null;

/** One of AI Juggler's sessions, as its rail row reads it. */
export function instanceLevel(session: InstanceInfo): HeadLevel {
  const item = sessionItem(session, NO_PROJECT, false);
  return { level: itemLevel(item), probably: item.probably };
}

/** A session another app runs, as its rail row reads it. */
export function conversationLevel(conversation: ConversationInfo): HeadLevel {
  const item = conversationItem(conversation, NO_PROJECT, seenAt(conversation));
  return { level: itemLevel(item), probably: item.probably };
}
