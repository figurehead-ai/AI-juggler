/**
 * AJ-E805 R3 (idle CPU, 0.5.3): a finished turn's summary and review are
 * asked for once per turn, however often its post is drawn, taken off the
 * page and put back (a feed read again, Home opened again, a post scrolled
 * out of the window and back). Each ask reads the turn from its session's
 * transcript; with ten sessions at work the feed's posts asked again and
 * again, and the command reads rose to 5 to 12 % of a core.
 *
 * Only a finished turn is kept (its end time names it): what a session's
 * last turn is moves while it works, so an ask without an end is never
 * kept. A failed ask isn't kept, nor an answer `keep` turns down (why
 * there is none yet: a switch off, the transcript not readable now): the
 * next ask asks again.
 */
import { whenForgotten } from "./shared-read";
import type { ReviewAsk } from "../types/generated/ReviewAsk";

/** The most turns kept for each kind of ask. */
export const TURNS_KEPT = 256;

const stores = new Set<Map<string, unknown>>();
whenForgotten(() => stores.forEach((store) => store.clear()));

/** The ask's turn, as a key; `null` when it names no finished turn. */
export function turnKey(ask: ReviewAsk): string | null {
  if (ask.until_ms === null || ask.until_ms === undefined) return null;
  return [ask.session_id, ask.account_id, ask.conversation_id, ask.until_ms, ask.ended].join("\u0000");
}

/** `read`, asked once for each finished turn; an ask that names none goes
 * through each time. `keep` says which answers are kept. */
export function onceByTurn<T>(read: (ask: ReviewAsk) => Promise<T>, keep: (answer: T) => boolean = () => true): (ask: ReviewAsk) => Promise<T> {
  const asked = new Map<string, Promise<T>>();
  stores.add(asked);
  return (ask) => {
    const key = turnKey(ask);
    if (key === null) return read(ask);
    const was = asked.get(key);
    if (was) {
      // Most recently used last, so the oldest goes first.
      asked.delete(key);
      asked.set(key, was);
      return was;
    }
    const answer = read(ask);
    asked.set(key, answer);
    const oldest = asked.keys().next();
    if (asked.size > TURNS_KEPT && !oldest.done) asked.delete(oldest.value);
    const forget = () => {
      if (asked.get(key) === answer) asked.delete(key);
    };
    answer.then((got) => keep(got) || forget(), forget);
    return answer;
  };
}
