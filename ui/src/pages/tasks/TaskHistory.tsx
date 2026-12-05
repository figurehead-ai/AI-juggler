/**
 * 0.5.5 J20 (W13) — a task's history, newest first: the first page comes
 * with the task, the older ones read as the reader scrolls (the shared
 * windowed list: only the lines in view drawn, at most 10 pages kept).
 */
import { useCallback, useEffect, useRef, type JSX } from "react";
import { WindowedList } from "../../components/WindowedList";
import { useWindowedPages, type Page, type PageRequest } from "../../lib/paged";
import { ago } from "../../lib/time-words";
import { HISTORY_PAGE, tasksHistory } from "../../lib/ipc/tasks";
import type { TaskEventInfo } from "../../types/generated/TaskEventInfo";

export function TaskHistory({ taskId, first, now }: { taskId: string; first: Page<TaskEventInfo>; now: number }): JSX.Element {
  // The task's own read holds the first page (an action answers it anew):
  // the list reads it from there, and the older pages from the backend.
  const fetchPage = useCallback((request: PageRequest) => (request.cursor === null && (request.limit ?? HISTORY_PAGE) <= HISTORY_PAGE ? Promise.resolve(first) : tasksHistory(taskId, request)), [taskId, first]);
  const list = useWindowedPages<TaskEventInfo>(`task-history:${taskId}`, fetchPage, { pageSize: HISTORY_PAGE, keyOf: (event) => String(event.id), seed: () => first });
  const { refresh } = list;
  // A new first page (the task read again): the kept pages read again.
  const shownFirst = useRef(first);
  useEffect(() => {
    if (shownFirst.current === first) return;
    shownFirst.current = first;
    refresh();
  }, [first, refresh]);
  return (
    <WindowedList
      list={list}
      keyOf={(event) => String(event.id)}
      label="History"
      empty={null}
      rowHeight={22}
      maxHeight="min(24rem, 50vh)"
      testId="task-history-list"
      bare
      renderRow={(event) => (
        <div className="flex gap-2 pb-1 text-meta">
          <span className="w-16 shrink-0 text-muted">{ago(event.at_ms, now)}</span>
          <span className="min-w-0 flex-1 text-ink">
            <span className="font-medium">{event.who}</span> {event.what}
          </span>
        </div>
      )}
    />
  );
}
