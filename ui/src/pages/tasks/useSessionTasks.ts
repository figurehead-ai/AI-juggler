/**
 * E19 — whether a session holds or worked a task (its page shows a Tasks
 * tab only then). One small read (a page of one row) when the page
 * opens, again when tasks change. 0.3.4: the last answer per session is
 * kept, so a page opened again has its tab in its first frame (it's read
 * again behind it; a task a session worked stays in its record).
 */
import { onTasksChanged, tasksOfSession } from "../../lib/ipc/tasks";
import { useTabFact } from "../session/tab-facts";

const KEPT = "tasks";

/** Whether a session has a task: a page of one row. */
const hasTask = (sessionId: string) => tasksOfSession(sessionId, { cursor: null, limit: 1 }).then((page) => page.items.length > 0);

/** Whether the session has a task, and whether that's known yet (read,
 * or kept from before). */
export function useSessionTasksFact(sessionId: string | null): { has: boolean; known: boolean } {
  const has = useTabFact(KEPT, sessionId, hasTask, onTasksChanged);
  return { has: has === true, known: sessionId === null || has !== undefined };
}
