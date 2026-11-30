/**
 * E19 — one task as a row, in the same shape as a thread's row and the
 * rail's: what it is first, where it is and who has it under it, its
 * status as a word and a mark (never colour alone).
 */
import type { JSX, KeyboardEvent } from "react";
import { ago } from "../../lib/time-words";
import type { TaskInfo } from "../../lib/ipc/tasks";
import { KIND_WORDS, PRIORITY_WORDS, STATUS_MARK, STATUS_WORDS, itemsWords, taskLevel, waitsOnWords } from "./words";
import { SELECTED } from "../../components/controls/selected";
import { IconClock } from "../../components/icons-menu";

/** D-117 (AJ-E3606): a status's quiet mark, never its tint: the rail's
 * static teal dot for work under way, ✓ in the done hue for work to
 * review (L1), a muted clock for work that waits on another task (L1). */
export function StatusMark({ status }: { status: string }): JSX.Element | null {
  const mark = STATUS_MARK[status];
  if (mark === "live") return <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-live" data-testid="task-status-mark" data-mark={mark} />;
  if (mark === "review") return <span aria-hidden="true" className="shrink-0 leading-none text-success" data-testid="task-status-mark" data-mark={mark}>✓</span>;
  if (mark === "waits") return <IconClock aria-hidden="true" width={11} height={11} className="shrink-0 text-muted" data-testid="task-status-mark" data-mark={mark} />;
  return null;
}

/** A task's status: one neutral tag, its quiet mark and its word (D-117:
 * the status is a fact; only a need of yours on a task is loud). */
export function TaskStatus({ status }: { status: string }): JSX.Element {
  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full border border-frame bg-surface-2 px-2 py-0.5 text-label font-medium text-ink-2" data-testid="task-status" data-level={taskLevel(status, false)}>
      <StatusMark status={status} />
      {STATUS_WORDS[status] ?? status}
    </span>
  );
}

/** "↑ High": a priority above normal, a plain fact (never amber, COL-4). */
export function PriorityWords({ priority }: { priority: string }): JSX.Element {
  return (
    <span className="shrink-0 text-label font-medium text-ink-2" data-testid="task-priority">
      <span aria-hidden="true">↑ </span>
      {PRIORITY_WORDS[priority] ?? priority}
    </span>
  );
}

export function TaskRow({ task, selected, now, onOpen, indent = 0, bare = false, onKeyDown }: { task: TaskInfo; selected: boolean; now: number; onOpen: () => void; indent?: number; /** Its button alone (an item of the plan's outline), no list item. */ bare?: boolean; onKeyDown?: (event: KeyboardEvent<HTMLButtonElement>) => void }): JSX.Element {
  const items = itemsWords(task.items, task.items_done);
  const urgent = task.priority === "urgent" || task.priority === "high";
  const waits = waitsOnWords(task.waits_on);
  const button = (
      <button
        type="button"
        onClick={onOpen}
        onKeyDown={onKeyDown}
        aria-current={selected ? "true" : undefined}
        style={indent ? { paddingLeft: `${12 + indent * 18}px` } : undefined}
        className={
          "flex w-full min-w-0 flex-col gap-1 rounded-lg px-3 py-2.5 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " +
          (selected ? SELECTED : "hover:bg-surface-2")
        }
        data-testid="task-row"
        data-status={task.status}
        data-kind={task.kind}
        data-level={taskLevel(task.status, false)}
      >
        <span className="flex min-w-0 items-baseline gap-2">
          {task.kind !== "task" && <span className="shrink-0 text-label font-semibold uppercase tracking-wider text-muted">{KIND_WORDS[task.kind]}</span>}
          <span className={"min-w-0 flex-1 truncate text-body text-ink " + (task.status === "done" || task.status === "cancelled" ? "text-muted line-through decoration-hairline" : "font-medium")}>{task.title}</span>
          <span className="shrink-0 text-label text-muted">{ago(task.updated_at_ms, now)}</span>
        </span>
        <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
          <TaskStatus status={task.status} />
          {task.holder ? (
            <span className="min-w-0 truncate text-meta text-muted">
              {task.holder === "You" ? "Yours" : task.holder}
            </span>
          ) : (
            task.status === "ready" && task.kind === "task" && <span className="text-meta text-muted">Anyone can take it</span>
          )}
          {/* D-25: what it waits on by its title, never its id. */}
          {waits && <span className="truncate text-meta text-muted">Waits on {waits}</span>}
          {items && <span className="text-meta text-muted">{items}</span>}
          {urgent && <PriorityWords priority={task.priority} />}
          {task.issue_label && <span className="truncate font-mono text-label text-muted">{task.issue_label}</span>}
        </span>
      </button>
  );
  return bare ? button : <li>{button}</li>;
}
