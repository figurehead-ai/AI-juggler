/**
 * 0.5.5 J18 — a turn its tool stopped at a limit, said as a state: "hit
 * its weekly limit (resets Thu 11:00 AM)". The stop is the adapter's
 * reading of the tool's own record (`TurnLimitInfo`: its window and
 * reset), never the limit's message, which is the tool's and never the
 * agent's reply. Its reset is written by the one rule every reset is
 * (`resetsWords`). Used by Home's feed and a conversation's page.
 */
import { resetsWords } from "./time-words";
import type { TurnLimitInfo } from "../types/generated/TurnLimitInfo";

/** Each window's limit by name; a record that names none, its usage limit. */
const LIMIT_NAMES: Readonly<Record<string, string>> = {
  five_hour: "5-hour limit",
  weekly: "weekly limit",
  monthly: "monthly limit",
};

/** "weekly limit", "5-hour limit", "usage limit". */
export function limitName(limit: Pick<TurnLimitInfo, "window">): string {
  return (limit.window ? LIMIT_NAMES[limit.window] : undefined) ?? "usage limit";
}

/** "hit its weekly limit (resets Thu 11:00 AM)"; "(it has reset since)"
 * once its reset passed; no reset when the record names none. */
export function limitStopWords(limit: TurnLimitInfo, now: number = Date.now()): string {
  const at = limit.resets_at_ms;
  const reset = at == null ? "" : at > now ? ` (${resetsWords(at, now)})` : " (it has reset since)";
  return `hit its ${limitName(limit)}${reset}`;
}

/** The stop as a sentence: "Stopped: hit its weekly limit (resets …)." */
export function limitStopSentence(limit: TurnLimitInfo, now: number = Date.now()): string {
  return `Stopped: ${limitStopWords(limit, now)}.`;
}
