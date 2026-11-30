/**
 * E19 — tasks in plain words: a status, a kind, a priority, a link, how a
 * session came to a task. One vocabulary for the pool's Tasks tab, a
 * session's tasks, Needs you and the switch history.
 */
import { attentionLevel, type AttentionLevel } from "../../lib/attention";

export const STATUS_WORDS: Record<string, string> = {
  ready: "Ready",
  in_progress: "In progress",
  in_review: "In review",
  blocked: "Blocked",
  todo: "To do",
  done: "Done",
  cancelled: "Cancelled",
};

/** The statuses in the order a list shows them: ready work first. */
export const STATUSES = ["ready", "in_progress", "in_review", "blocked", "todo", "done", "cancelled"] as const;

/**
 * D-117 (AJ-E3606, Tasks, calm): a task's attention level, from the one
 * source (`attentionLevel`). A need of yours on it (an agent's held change
 * to it, or its request for a session) is L2; in review (work to review)
 * and blocked (it waits on another task) are notes, L1: a quiet glyph
 * beside calm words; the rest are the calm running picture, L0.
 */
export function taskLevel(status: string, needed: boolean): AttentionLevel {
  if (needed) return attentionLevel({ need: "task" });
  if (status === "in_review") return attentionLevel({ need: "review" });
  if (status === "blocked") return attentionLevel({ need: "blocked" });
  return attentionLevel({});
}

/** A status's quiet mark beside its word, never a tint (D-117): working
 * work the rail's static teal dot, work to review the done hue's ✓, work
 * that waits a muted clock; the rest none. */
export const STATUS_MARK: Record<string, "live" | "review" | "waits"> = { in_progress: "live", in_review: "review", blocked: "waits" };

export const KIND_WORDS: Record<string, string> = { epic: "Epic", story: "Story", task: "Task" };

export const PRIORITY_WORDS: Record<string, string> = { urgent: "Urgent", high: "High", normal: "Normal", low: "Low" };
export const PRIORITIES = ["urgent", "high", "normal", "low"] as const;

export const LINK_WORDS: Record<string, string> = {
  blocks: "Blocks",
  blocked_by: "Waits on",
  relates_to: "Relates to",
  duplicates: "Duplicates",
  duplicated_by: "Duplicated by",
};

export const HOW_WORDS: Record<string, string> = {
  claimed: "took it",
  started_for: "started for it",
  assigned: "was given it",
  worked: "worked on it",
  // AJ-E1904: a switch carried it to this session.
  switched: "continued it after a switch",
};

/** Where a task is, for a sentence ("in progress with Builder"). */
export function holderWords(status: string, holder: string | null): string {
  const word = (STATUS_WORDS[status] ?? status).toLowerCase();
  if (!holder) return status === "ready" ? "ready for anyone" : word;
  return `${word} · ${holder === "You" ? "yours" : holder}`;
}

/** How many items under an epic or story are done. */
export function itemsWords(items: number, done: number): string | null {
  if (items === 0) return null;
  return `${done} of ${items} done`;
}

/** What a task waits on, by title, never by id (D-25): "Refresh-token
 * retries", "Refresh-token retries and 2 more", or a task that was
 * removed. `null` when it waits on nothing. */
export function waitsOnWords(waits: { id: string; title: string | null }[] | undefined): string | null {
  if (!waits || waits.length === 0) return null;
  const first = waits[0]!.title ?? "a task that was removed";
  return waits.length === 1 ? first : `${first} and ${waits.length - 1} more`;
}
