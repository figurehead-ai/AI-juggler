/**
 * E18 — whether a session has messages to or from it (its page shows a
 * Messages tab only then), and its pool. One small read when the page
 * opens, again when messages change. 0.3.4: the last answer per session
 * is kept, so a page opened again has its tab in its first frame (it's
 * read again behind it; a thread is never taken back, so a kept "has
 * some" stays true).
 */
import { messagesThreads, onMessagesChanged } from "../../lib/ipc/messages";
import { usePoolPlace } from "../../lib/pools";
import { useTabFact } from "../session/tab-facts";

const KEPT = "messages";

/** Whether a session has a thread: a page of one thread. */
const hasThread = (sessionId: string) => messagesThreads({ sessionId }, { cursor: null, limit: 1 }).then((page) => page.threads.items.length > 0);

/** The session's pool id when it has messages (`null` otherwise), and
 * whether that's known yet (read, or kept from before). */
export function useSessionMessagesFact(sessionId: string | null): { poolId: string | null; known: boolean } {
  // Read alone: the session may be past the working set (opened from
  // History); the rail's Pool lens gets its place from this read too.
  const poolId = usePoolPlace(sessionId)?.pool_id ?? null;
  const has = useTabFact(KEPT, sessionId, hasThread, onMessagesChanged);
  // Known once the read (or the kept answer) is here, and its pool too
  // when it has some (the tab needs both).
  return { poolId: has ? poolId : null, known: sessionId === null || has === false || (has === true && poolId !== null) };
}
