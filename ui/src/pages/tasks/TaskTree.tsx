/**
 * E19 (AJ-E1903) — the plan behind a fold: each epic, its stories, and
 * their tasks, read a page at a time when a fold opens (never the whole
 * tree at once).
 * The same rows as the list, indented; a fold says how many are done.
 * AJ-E2806 R3 (amended): an outline list, each item with its level and
 * each fold with aria-expanded, moved as a treegrid is: ↑ ↓ move, →
 * unfolds or goes in, ← folds or goes to its parent (native lists, not
 * ARIA rows: the app's lint keeps new code on native elements).
 *
 * 0.5.5 J20 (W10): the tree is flattened to rows (as the Subagents tree)
 * and drawn through the shared window: only the rows around the view are
 * mounted, however many epics, stories and tasks are open. A fold's tasks
 * are read a page at a time when it opens (Show more under it reads on).
 */
import { useCallback, useEffect, useMemo, useRef, useState, type JSX, type KeyboardEvent } from "react";
import { Button } from "../../components/primitives";
import { tasksChildren, type TaskInfo } from "../../lib/ipc/tasks";
import { useListWindow } from "../../lib/use-list-window";
import { TaskRow } from "./TaskRow";

/** A fold's tasks read so far, and where the next page starts. */
type Under = { items: TaskInfo[]; next: string | null; loading: boolean };

type PlanLine =
  | { key: string; kind: "fold"; item: TaskInfo; depth: number; shown: boolean }
  | { key: string; kind: "task"; item: TaskInfo; depth: number }
  | { key: string; kind: "more"; item: TaskInfo; depth: number; loading: boolean };

/** The tree as rows, in the order drawn: each fold, then (open) its
 * stories, its tasks read so far, and Show more under it. Pure. */
function linesOf(roots: readonly TaskInfo[], plan: readonly TaskInfo[], shown: (id: string, depth: number) => boolean, under: ReadonlyMap<string, Under>): PlanLine[] {
  const lines: PlanLine[] = [];
  const walk = (item: TaskInfo, depth: number) => {
    const open = shown(item.id, depth);
    lines.push({ key: item.id, kind: "fold", item, depth, shown: open });
    if (!open) return;
    for (const story of plan.filter((p) => p.parent_id === item.id)) walk(story, depth + 1);
    const read = under.get(item.id);
    for (const task of read?.items.filter((one) => one.kind === "task") ?? []) lines.push({ key: `${item.id}/${task.id}`, kind: "task", item: task, depth });
    if (read?.next) lines.push({ key: `${item.id}/more`, kind: "more", item, depth, loading: read.loading });
  };
  for (const root of roots) walk(root, 0);
  return lines;
}

/** A row's height before it's drawn (px). */
const LINE_PX = 44;

/** The plan from the keyboard (WAI-ARIA treegrid): ↑ ↓ to the next row,
 * → unfolds a folded row or goes to its first item, ← folds an open one
 * or goes to its parent. */
function moveInPlan(event: KeyboardEvent<HTMLElement>): void {
  if (!["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(event.key)) return;
  const list = event.currentTarget.closest<HTMLElement>("[data-testid='task-tree']");
  if (!list) return;
  const rows = [...list.querySelectorAll<HTMLElement>(":scope > [data-plan-row]")];
  const row = event.target instanceof HTMLElement ? event.target.closest<HTMLElement>("[data-plan-row]") : null;
  const at = row ? rows.indexOf(row) : -1;
  if (at < 0 || !row) return;
  const level = Number(row.getAttribute("aria-level") ?? 1);
  const focusRow = (target: HTMLElement | undefined) => target?.querySelector<HTMLElement>("[data-testid='task-row'], [data-testid='tree-more']")?.focus();
  const fold = () => row.querySelector<HTMLButtonElement>("[data-testid='tree-fold']")?.click();
  event.preventDefault();
  if (event.key === "ArrowDown") focusRow(rows[at + 1]);
  else if (event.key === "ArrowUp") focusRow(rows[at - 1]);
  else if (event.key === "Home") focusRow(rows[0]);
  else if (event.key === "End") focusRow(rows[rows.length - 1]);
  else if (event.key === "ArrowRight") {
    if (row.dataset.folded === "true") fold();
    else if (row.dataset.folded === "false") focusRow(rows[at + 1]);
  } else if (row.dataset.folded === "false") fold();
  else focusRow(rows.slice(0, at).reverse().find((up) => Number(up.getAttribute("aria-level") ?? 1) < level));
}

export function TaskTree({ plan, poolId, open, now, onOpen }: { plan: TaskInfo[]; poolId: string; open: string | null; now: number; onOpen: (id: string) => void }): JSX.Element {
  const roots = plan.filter((item) => item.kind === "epic" || !plan.some((p) => p.id === item.parent_id));
  // Folds turned from how they open (an epic open, the rest folded).
  const [turned, setTurned] = useState<ReadonlySet<string>>(() => new Set());
  const [under, setUnder] = useState<ReadonlyMap<string, Under>>(() => new Map());
  const shown = useCallback((id: string, depth: number) => (depth === 0) !== turned.has(id), [turned]);
  const read = useCallback(
    (id: string, cursor: string | null) => {
      setUnder((was) => new Map(was).set(id, { items: was.get(id)?.items ?? [], next: cursor, loading: true }));
      void tasksChildren(poolId, id, { cursor, limit: null }).then(
        (page) => setUnder((was) => new Map(was).set(id, { items: [...(cursor === null ? [] : (was.get(id)?.items ?? [])), ...page.items], next: page.next_cursor, loading: false })),
        () => setUnder((was) => new Map(was).set(id, { items: was.get(id)?.items ?? [], next: null, loading: false })),
      );
    },
    [poolId],
  );
  const lines = linesOf(roots, plan, shown, under);
  // A fold shown whose tasks aren't read yet: its first page is read.
  const unread = lines.filter((line) => line.kind === "fold" && line.shown && !under.has(line.item.id)).map((line) => line.item.id).join(" ");
  useEffect(() => {
    for (const id of unread.split(" ").filter(Boolean)) read(id, null);
  }, [unread, read]);
  const toggle = (id: string) => setTurned((was) => (was.has(id) ? new Set([...was].filter((one) => one !== id)) : new Set([...was, id])));
  const list = useRef<HTMLUListElement | null>(null);
  const box = useRef<HTMLElement | null>(null);
  const joined = lines.map((line) => line.key).join("\u0000");
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const keys = useMemo(() => lines.map((line) => line.key), [joined]);
  const estimate = useCallback(() => LINE_PX, []);
  const win = useListWindow({ keys, estimate, gap: 2, edge: "top", box, own: false, list, keyAttr: "rowKey" });
  if (roots.length === 0) {
    return (
      <p className="rounded-lg border border-dashed border-hairline px-3 py-4 text-meta text-ink-2" data-testid="tree-empty">
        No epics or stories yet. Add an epic to plan bigger work, then its stories, then their tasks.
      </p>
    );
  }
  const drawn: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    const line = lines[index]!;
    if (line.kind === "fold") {
      drawn.push(
        <li key={line.key} data-row-key={line.key} aria-level={line.depth + 1} data-plan-row data-folded={line.shown ? "false" : "true"} className="flex">
          <div className="flex min-w-0 flex-1 items-start">
            <button
              type="button"
              aria-expanded={line.shown}
              aria-label={`${line.shown ? "Fold" : "Unfold"} ${line.item.title}`}
              onClick={() => toggle(line.item.id)}
              style={{ marginLeft: `${line.depth * 18}px` }}
              className="mt-2.5 flex size-6 shrink-0 items-center justify-center rounded-md text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
              data-testid="tree-fold"
            >
              <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
                <path d={line.shown ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6"} />
              </svg>
            </button>
            <div className="min-w-0 flex-1">
              <TaskRow bare task={line.item} now={now} selected={open === line.item.id} onOpen={() => onOpen(line.item.id)} onKeyDown={moveInPlan} />
            </div>
          </div>
        </li>,
      );
    } else if (line.kind === "task") {
      drawn.push(
        <li key={line.key} data-row-key={line.key} aria-level={line.depth + 2} data-plan-row style={{ marginLeft: `${(line.depth + 1) * 18 + 24}px` }}>
          <TaskRow bare task={line.item} now={now} selected={open === line.item.id} onOpen={() => onOpen(line.item.id)} onKeyDown={moveInPlan} />
        </li>,
      );
    } else {
      drawn.push(
        <li key={line.key} data-row-key={line.key} aria-level={line.depth + 2} data-plan-row style={{ marginLeft: `${(line.depth + 1) * 18 + 24}px` }}>
          <Button size="sm" variant="ghost" onClick={() => read(line.item.id, under.get(line.item.id)?.next ?? null)} disabled={line.loading} data-testid="tree-more">
            {line.loading ? "Reading more…" : `Show more under ${line.item.title}`}
          </Button>
        </li>,
      );
    }
  }
  return (
    <ul ref={list} aria-label="The plan" className="flex flex-col gap-0.5" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid="task-tree">
      {drawn}
    </ul>
  );
}
