/**
 * AJ-E2104 Req.3 — the rail's states in words, one wording for every row
 * that shows a session's state (moved out of `rail-items`, which
 * re-exports it, so that list stays within its size).
 */
import { asksWord } from "./attention";
import type { Need, RailState } from "./rail-items";
import type { StillRunningInfo } from "../types/generated/StillRunningInfo";

const WORDS: Record<RailState, string> = {
  asks_you: asksWord(false),
  working: "Working",
  working_background: "Working in background",
  idle: "Idle",
  done_review: "Done, review it",
  ended: "Ended",
};

/** The state in words: "Asks you", "Probably asks you" (H37: `asksWord`, every surface's). */
export function stateWord(state: RailState, probably = false): string {
  return state === "asks_you" ? asksWord(probably) : probably ? `Probably ${WORDS[state].toLowerCase()}` : WORDS[state];
}

/** The rail's states, as the legend explains them (AJ-E2104 Req.3). */
export const LEGEND_STATES: { state: RailState; probably?: boolean; meaning: string }[] = [
  { state: "asks_you", meaning: "waits on you: a question, a permission, its limit" },
  { state: "asks_you", probably: true, meaning: "looks like it waits on you (worked out, not said)" },
  { state: "working", meaning: "doing something now" },
  { state: "working_background", meaning: "its turn ended, and something it started is still running" },
  { state: "idle", meaning: "open, nothing happening" },
  { state: "done_review", meaning: "finished something for you to look at" },
  { state: "ended", meaning: "closed; History has it" },
];

/** A word that is one of the rail's states (a tool's own word, checked). */
export function isRailState(word: string): word is RailState {
  return word in WORDS;
}

const NEEDS = new Set<string>(["asks", "stuck", "limit", "resume", "failed", "review"]);

/** A word that is a session's need in Needs you (the backend's, checked). */
export function isNeed(word: string): word is Need {
  return NEEDS.has(word);
}

/** The word where a row is narrow (the rail's): the state's own, but for
 * the one too long for it. Its tooltip and its name say it whole. */
export function shortStateWord(word: string): string {
  return word === WORDS.working_background ? "In background" : word;
}

/** Something of it runs: a turn, or what it left at work in the
 * background. What a count of "working" sessions counts, and what leads a
 * list; a turn alone is `working` (0.5.16). */
export function atWork(state: RailState): boolean {
  return state === "working" || state === "working_background";
}

/** An open session with no turn running and nothing to say: still at work
 * in the background, by the backend's word, or idle. */
export function restState(still: StillRunningInfo | null | undefined): RailState {
  return still?.at_work ? "working_background" : "idle";
}

/** The same for a row's spoken name (", 1 command still running"). */
export function stillInName(item: { state: RailState; still?: StillRunningInfo | null }): string {
  const beside = stillBeside(item);
  return beside ? `, ${beside.note}` : "";
}

/** What still runs, said beside a state that doesn't say it: beside Done,
 * review it (never hidden behind it) and beside Idle (a server left on). */
export function stillBeside(item: { state: RailState; still?: StillRunningInfo | null }): StillRunningInfo | null {
  return item.still && (item.state === "done_review" || item.state === "idle") ? item.still : null;
}
