/**
 * 0.5.5 J25 — why processes were left behind, in words, so the user can
 * decide: keep them for work that will go on, or clean them up. The
 * reason is the backend's (`processes::model::left_why`, from facts it
 * already holds: the session's stop at a usage limit, how it ended, their
 * parent); the words and the suggestion are here, for every surface
 * (Processes' session rows, Clean up's confirm, a session's tab).
 *
 * A session paused at its usage limit reads "Paused: out of usage, resets
 * …" wherever its state shows (the rail, its page, Processes), never
 * "Ended" (with J18's typed stop): `pausedWord`.
 */
import { clock, pastDay, resetsWords, whenWords } from "./time-words";
import type { PausedInfo } from "../types/generated/PausedInfo";
import type { ConversationInfo } from "./ipc/conversations";

/** The backend's reasons (`LeftWhy::word`). */
type LeftWhy = "paused" | "stopped" | "crashed" | "orphaned" | "ended";

/** What the reason suggests: keep them, clean them up, or nothing either way. */
export type LeftSuggestion = "keep" | "clean_up" | null;

const LABELS: Record<LeftWhy, string> = {
  paused: "Paused, out of usage",
  stopped: "Stopped by you",
  crashed: "Crashed",
  orphaned: "Orphaned",
  ended: "Ended",
};

const SENTENCES: Record<Exclude<LeftWhy, "paused">, string> = {
  stopped: "You stopped the session; these weren't stopped with it.",
  crashed: "The session crashed or ended on an error; these weren't stopped with it.",
  orphaned: "Their parent is gone; nothing will use them.",
  ended: "The session finished; these weren't stopped.",
};

const SUGGESTIONS: Record<LeftWhy, LeftSuggestion> = {
  paused: "keep",
  stopped: "clean_up",
  crashed: "clean_up",
  orphaned: "clean_up",
  ended: null,
};

function known(why: string | null | undefined): why is LeftWhy {
  return why != null && why in LABELS;
}

/** The reason's name ("Paused, out of usage", "Orphaned"); `null` for none. */
export function leftWhyLabel(why: string | null | undefined): string | null {
  return known(why) ? LABELS[why] : null;
}

/** What the reason suggests; `null` when it suggests neither. */
export function leftSuggestion(why: string | null | undefined): LeftSuggestion {
  return known(why) ? SUGGESTIONS[why] : null;
}

/** When its account ran out, by the one rule past times are written by:
 * "at 7:41 PM" today, "Sat 7:41 PM" another day (as a past limit hit is). */
function ranOutWhen(at: number, now: number): string {
  const day = pastDay(at, now);
  return day === clock(at) ? `at ${day}` : `${day} ${clock(at)}`;
}

/** The pause, said in full: "Its account ran out at 7:41 PM; the work
 * stopped mid-task and can continue after the reset (Fri 7:00 AM). Keep
 * these if you'll continue it." */
export function pausedSentence(paused: PausedInfo | null | undefined, now: number = Date.now()): string {
  const ran = paused?.at_ms != null ? `Its account ran out ${ranOutWhen(paused.at_ms, now)}` : "Its account ran out of usage";
  const reset = paused?.resets_at_ms;
  const after = reset == null ? "after the reset" : reset > now ? `after the reset (${whenWords(reset, now)})` : "now: its limit has reset";
  return `${ran}; the work stopped mid-task and can continue ${after}. Keep these if you'll continue it.`;
}

/** Why they still run, in a sentence; `null` for no known reason. */
export function leftWhySentence(why: string | null | undefined, paused: PausedInfo | null | undefined, now: number = Date.now()): string | null {
  if (!known(why)) return null;
  return why === "paused" ? pausedSentence(paused, now) : SENTENCES[why];
}

/** A paused session's state, wherever it shows: "Paused: out of usage,
 * resets Fri 7:00 AM"; once the reset passed, "…, reset since"; with no
 * reset known, "Paused: out of usage". */
export function pausedWord(paused: Pick<PausedInfo, "resets_at_ms">, now: number = Date.now()): string {
  const reset = paused.resets_at_ms;
  if (reset == null) return "Paused: out of usage";
  return reset > now ? `Paused: out of usage, ${resetsWords(reset, now)}` : "Paused: out of usage, reset since";
}

/** A conversation's pause as its rows read it: none while it works or
 * asks (a newer turn went on), else its stop at a usage limit. */
export function pausedOf(c: Pick<ConversationInfo, "state" | "paused">): PausedInfo | null {
  return c.state === "asks_you" || c.state === "working" ? null : (c.paused ?? null);
}
