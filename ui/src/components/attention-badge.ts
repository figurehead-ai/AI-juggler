/**
 * I-10: a session's needs-attention badge and its suffix, from the need
 * the backend serves on its row (`sessions::need`), never worked out here.
 */
import { resetsWords } from "../lib/time-words";
import { pausedWord } from "../lib/left-behind";
import { asksWord, stuckWord } from "../lib/attention";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { waitingFor, type StateChipTone } from "./indicator";

/**
 * I-10 needs-attention badge. For the attention states the badge IS the
 * line-1 state indicator (icon + text + colour — the chip contract still
 * holds); `null` renders the plain I-04 chip instead. Exact copy:
 * the rail's words: `Asks you`, `Probably stuck`, `Limit reached`. The
 * need is the backend's one (`sessions::need`), never worked out here.
 */
export function attentionBadge(
  session: InstanceInfo,
): { text: string; tone: StateChipTone } | null {
  switch (session.need) {
    case "asks":
      return { text: asksWord(false), tone: "warning" };
    case "stuck":
      return { text: stuckWord(true), tone: "warning" };
    case "limit":
      return { text: "Limit reached", tone: "danger" };
    // AJ-E2312 1: its limit has reset; it waits to be resumed.
    case "resume":
      return { text: "Room again", tone: "warning" };
    case "failed":
      return { text: "Stopped with an error", tone: "danger" };
    default:
      break;
  }
  // Ended at its limit: it waits on no one, and says it stopped there
  // (and, once its limit reset, that it can go on), as another app's
  // ended row does.
  const rule = session.attention?.rule;
  if (rule === "quota_exit" || rule === "limit_reset") {
    const reset = rule === "limit_reset" ? (session.attention?.since_ms ?? null) : (session.quota?.resets_at_ms ?? null);
    return { text: pausedWord({ resets_at_ms: reset }), tone: "neutral" };
  }
  return null;
}

/** I-10 badge suffix: waiting duration or reset countdown, when known. */
export function attentionSuffix(
  session: InstanceInfo,
  nowMs: number = Date.now(),
): string | null {
  if (session.need === "asks") {
    return waitingFor(session.last_activity_ms, nowMs);
  }
  if (session.need === "limit" && session.quota?.resets_at_ms != null) {
    return resetsWords(session.quota.resets_at_ms, nowMs);
  }
  return null;
}
