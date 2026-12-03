/**
 * AJ-E2104 Req.3 — the rail's states in words, one wording for every row
 * that shows a session's state (moved out of `rail-items`, which
 * re-exports it, so that list stays within its size).
 */
import { asksWord } from "./attention";
import type { RailState } from "./rail-items";

const WORDS: Record<RailState, string> = {
  asks_you: asksWord(false),
  working: "Working",
  idle: "Idle",
  done_review: "Done, review it",
  ended: "Ended",
};

/** The state in words: "Asks you", "Probably asks you" (H37: `asksWord`, every surface's). */
export function stateWord(state: RailState, probably = false): string {
  return state === "asks_you" ? asksWord(probably) : probably ? `Probably ${WORDS[state].toLowerCase()}` : WORDS[state];
}

/** A word that is one of the rail's states (a tool's own word, checked). */
export function isRailState(word: string): word is RailState {
  return word in WORDS;
}
