/**
 * How a session stands, for every place that lists the sessions another
 * one started (the Subagents tree, the Overview's list, the rail's count).
 * The one place its state field is read for them: the state itself is the
 * backend's, its words the rail's, nothing is worked out here.
 */
import { isRailState, stateWord } from "./rail-state-words";

/** The states that count as working now. A session whose reply ended but
 * whose command or watcher still runs ("Working in background") counts
 * too: its state is one more word in this list. */
const WORKING_STATES: ReadonlySet<string> = new Set(["working"]);

export type Stood = { state: string | null; live: boolean; probably?: boolean; inactive?: boolean };

/** Whether it is working now. */
export function sessionWorks(session: Pick<Stood, "state" | "live">): boolean {
  return session.live && session.state !== null && WORKING_STATES.has(session.state);
}

/** Its state in the rail's words. */
export function standingWord({ state, live, probably = false, inactive = false }: Stood): string {
  if (!live) return inactive ? "Inactive" : "Ended";
  return state !== null && isRailState(state) ? stateWord(state, probably) : stateWord("idle");
}
