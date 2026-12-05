/**
 * 0.3 — a task on the Tasks screen's board: where it sits (its epic ›
 * story), its title, and under it its project (a link to the project's
 * page) and who has it, or what it waits on. A card opens the task beside
 * the board, where its actions are (Approve, Send back…, Free it, Cancel
 * task, Start a session for it…: the pool's own task view, never a copy).
 *
 * D-117 (AJ-E3606, Tasks, calm): a card is the surface's tone, no outline.
 * Only a need of yours on its task is loud (L2, once: the amber dot and
 * "Asks you"); in review is a note (✓ To review, its two answers quiet:
 * the view's one filled button is the open task's); blocked says what it
 * waits on in calm words; a priority is a plain fact.
 */
import { useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { showToast } from "../../components/Toast";
import { errorText } from "../../lib/bridge";
import { tasksApprove } from "../../lib/ipc/tasks";
import { taskLevel } from "../../pages/tasks/words";
import { PriorityWords } from "../../pages/tasks/TaskRow";
import type { TaskBoardRow } from "../../lib/ipc/tasks-across";
import { SELECTED_FILL } from "../../components/controls/selected";

/** A need of yours on a card's task: an agent's held change to it, or its
 * request for a session. */
export type CardNeed = "ask" | "launch";

/** What a need on a card says after "Asks you". */
const NEED_WORDS: Record<CardNeed, string> = { ask: "about a change", launch: "for a session" };

/** Who has it, in a few words: its holder and the App it works in
 * ("Builder · Claude Code · Work", AJ-E2806 R2), "Yours", or no one yet. */
export function holderLine(row: TaskBoardRow, app: string | null = null): string {
  const task = row.task;
  if (task.holder) return task.holder === "You" ? "Yours" : app ? `${task.holder} · ${app}` : task.holder;
  return task.status === "ready" ? "No one yet" : "No one";
}

/** What a blocked card waits on: the first blocker by its title, a link
 * to it (D-25: never its id); one that's gone says so. */
function WaitsOn({ row, onOpenTask }: { row: TaskBoardRow; onOpenTask: (id: string) => void }): JSX.Element | null {
  const first = row.task.waits_on[0];
  if (!first) return null;
  if (first.title === null) return <span className="truncate">Waits on a task that was removed</span>;
  const more = row.task.waits_on.length - 1;
  return (
    <span className="flex min-w-0 items-baseline gap-1">
      <span className="shrink-0">Waits on:</span>
      <button
        type="button"
        onClick={() => onOpenTask(first.id)}
        className="relative z-10 min-w-0 truncate rounded text-ink-2 underline decoration-hairline underline-offset-2 outline-none hover:text-ink hover:decoration-current focus-visible:ring-2 focus-visible:ring-accent/60"
        data-testid="task-card-waits-on"
      >
        {first.title}
      </button>
      {more > 0 && <span className="shrink-0">and {more} more</span>}
    </span>
  );
}

export function TaskCard({
  row,
  projectName,
  holderApp = null,
  selected,
  need = null,
  onOpen,
  onSendBack,
  onOpenTask,
  onOpenProject,
  rowKey,
}: {
  /** J20: its row's key in the column's window. */
  rowKey?: string;
  row: TaskBoardRow;
  projectName: string | null;
  holderApp?: string | null;
  selected: boolean;
  /** A need of yours on it (L2). */
  need?: CardNeed | null;
  onOpen: () => void;
  onSendBack?: () => void;
  onOpenTask: (id: string) => void;
  onOpenProject: (id: string) => void;
}): JSX.Element {
  const task = row.task;
  const [busy, setBusy] = useState(false);
  const approve = async () => {
    setBusy(true);
    try {
      await tasksApprove(task.id);
    } catch (cause) {
      showToast({ message: "Couldn't approve it", detail: errorText(cause), tone: "error" });
    } finally {
      setBusy(false);
    }
  };
  const urgent = task.priority === "urgent" || task.priority === "high";
  const review = task.status === "in_review";
  return (
    <li
      className={
        "relative flex min-w-0 flex-col gap-1 rounded-lg px-3 py-2.5 transition-colors focus-within:ring-2 focus-within:ring-accent/60 " +
        (selected ? SELECTED_FILL : "bg-surface hover:bg-surface-2")
      }
      data-row-key={rowKey}
      data-testid="task-card"
      data-status={task.status}
      data-level={taskLevel(task.status, need !== null)}
    >
      {row.path.length > 0 && <span className="truncate text-label text-muted">{row.path.join(" › ")}</span>}
      <button
        type="button"
        onClick={onOpen}
        aria-current={selected ? "true" : undefined}
        // A whole 24 px target (WCAG 2.5.8): at 19 px, a blocked card's
        // "Waits on:" link under it left it 22 px of spacing (axe, 1024).
        className="min-h-6 text-left text-body font-medium leading-snug text-ink outline-none after:absolute after:inset-0 after:content-['']"
        data-testid="task-card-open"
      >
        {task.title}
      </button>
      {/* 0.5.1 F63: one line, its parts joined only when there are two, the
          "·" travelling with who has it (or what it waits on): the place
          gives way (…) before them, so no line ends on a dangling "·". */}
      <span className="flex min-w-0 items-center gap-x-1.5 text-meta text-muted" data-testid="task-card-place">
        {projectName && row.project_id ? (
          <button
            type="button"
            onClick={() => onOpenProject(row.project_id!)}
            className="relative z-10 min-w-[3rem] shrink truncate rounded text-ink underline decoration-hairline underline-offset-2 outline-none hover:decoration-current focus-visible:ring-2 focus-visible:ring-accent/60"
            data-testid="task-card-project"
          >
            {projectName}
          </button>
        ) : (
          row.pool_name && <span className="min-w-[3rem] shrink truncate">{row.pool_name}</span>
        )}
        <span className="flex min-w-0 shrink-[4] items-center gap-x-1.5" data-testid="task-card-who">
          {(projectName && row.project_id) || row.pool_name ? <span aria-hidden="true">·</span> : null}
          {task.waits_on.length > 0 ? <WaitsOn row={row} onOpenTask={onOpenTask} /> : <span className="truncate">{holderLine(row, holderApp)}</span>}
        </span>
        {urgent && <PriorityWords priority={task.priority} />}
      </span>
      {need && (
        // The need's one loud copy on the board (D-117): its dot and word.
        <span className="flex min-w-0 items-baseline gap-1.5 text-meta" data-testid="task-card-need" data-need={need}>
          <span aria-hidden="true" className="level-mark relative top-[-1px]" data-level={2} />
          <span className="shrink-0 font-semibold text-warning">Asks you</span>
          <span className="truncate text-ink-2">{NEED_WORDS[need]}</span>
        </span>
      )}
      {review && (
        <span className="flex items-baseline gap-1.5 text-meta text-muted" data-testid="task-card-to-review">
          <span aria-hidden="true" className="leading-none text-success">✓</span>
          To review
        </span>
      )}
      {review && (
        // D-44's two answers, on the card (AJ-E2806 R2), on one line under
        // "To review" (beside it, the second wrapped alone in a narrow
        // column); above the card's own click, which opens it beside the board.
        <span className="relative z-10 flex flex-wrap items-center gap-1.5 pt-0.5" data-testid="task-card-review">
          <Button size="sm" variant="secondary" disabled={busy} onClick={() => void approve()} data-testid="task-card-approve">
            Approve<span className="sr-only"> {task.title}</span>
          </Button>
          {onSendBack && (
            <Button size="sm" variant="ghost" onClick={onSendBack} data-testid="task-card-send-back">
              Send back…<span className="sr-only"> {task.title}</span>
            </Button>
          )}
        </span>
      )}
    </li>
  );
}
