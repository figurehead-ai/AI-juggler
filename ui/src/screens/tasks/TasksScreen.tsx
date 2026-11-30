/**
 * 0.3 (the redesign, §4) — Tasks: every project's and pool's tasks in one
 * place. Board (Ready · In progress · In review · Blocked) or Plan (each
 * pool's epics → stories → tasks), filtered by project, pool and holder
 * (anyone, no one yet, you, or an App: the tasks its sessions hold, where
 * the Floor's whiteboard leads, AJ-E3510), searched by title. A task opens beside the board with its own actions.
 *
 * D-44: agents write the tasks; you see and steer them here. Nothing here
 * makes or edits a task; the actions are the pool's own task view's
 * (Approve, Send back…, Free it, Cancel task, Start a session for it…).
 * A task in review stays in Needs you too.
 */
import { useEffect, useMemo, useState, type JSX } from "react";
import { Page } from "../../components/Page";
import { Picker, Segmented, type PickerOption } from "../../components/controls";
import { IconPool } from "../../components/icons-actions";
import { IconProfiles, IconProjects, IconTerminal } from "../../components/icons";
import { IconWindow } from "../../components/icons-places";
import { IconClock } from "../../components/icons-menu";
import { IconUser } from "../../components/usage/controls";
import { useActionHost } from "../../components/ItemMenu";
import { refreshPaged } from "../../lib/paged";
import { usePools } from "../../lib/pools";
import { poolPicker } from "./pool-picker";
import { onTasksChanged, type TaskCounts } from "../../lib/ipc/tasks";
import { tasksAcrossCounts, type TasksFilterInput } from "../../lib/ipc/tasks-across";
import { sharedReads, useSharedRead } from "../../lib/shared-read";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { recentProjects } from "../../lib/pickers";
import { useApps } from "../../lib/apps";
import { sessionAppName } from "../../lib/app-name";
import { TASKS_HOLDER_EVENT, takeTasksHolder } from "../../lib/tasks-holder";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import { TaskView } from "../../pages/tasks/TaskView";
import { Board, MORE_COLUMNS, Plan, type MoreColumn, type OpenTask } from "./TaskBoard";
import { STATUS_WORDS } from "../../pages/tasks/words";
import { SELECTED } from "../../components/controls/selected";
import { useTaskSearch } from "../../pages/tasks/useTaskSearch";

const VIEW_KEY = "aij.tasks.view";
const MORE_KEY = "aij.tasks.more";

/** The board's extra columns this Mac shows (To do, Done, Cancelled). */
function storedMore(): MoreColumn[] {
  try {
    const kept = JSON.parse(localStorage.getItem(MORE_KEY) ?? "[]") as unknown;
    return Array.isArray(kept) ? MORE_COLUMNS.filter((c) => kept.includes(c)) : [];
  } catch {
    return [];
  }
}

function storedView(): "board" | "plan" {
  try {
    return localStorage.getItem(VIEW_KEY) === "plan" ? "plan" : "board";
  } catch {
    return "board";
  }
}

/** Every column's count for a filter (its JSON), the last 16 filters kept. */
const countsOf = sharedReads<TaskCounts>((filterKey) => tasksAcrossCounts(JSON.parse(filterKey) as TasksFilterInput), 16);

/** "All" in a picker: no filter. */
const ALL = "all";
const HOLDERS: PickerOption[] = [
  { value: ALL, label: "Anyone", hint: "Whoever has it, or no one", icon: IconProfiles, pinned: true },
  { value: "nobody", label: "No one yet", hint: "Work no agent has taken", icon: IconClock },
  { value: "you", label: "You", hint: "Tasks an agent gave you", icon: IconUser },
];
const orAll = (value: string) => (value === ALL ? null : value);
/** The project filter's "No project": `""` to the backend (as the Sessions
 * list says it), this value to the picker. Always offered, last: a task
 * written with no project into a pool of several projects is under no
 * project, and this keeps every task reachable (0.4.1). */
const NO_PROJECT = "(none)";
const NO_PROJECT_OPTION: PickerOption = { value: NO_PROJECT, label: "No project", hint: "Tasks written outside any project", icon: IconProjects };
/** The project picker's value for the filter's project, and back. */
const projectPick = (projectId: string | null) => (projectId === "" ? NO_PROJECT : (projectId ?? ALL));
const projectOf = (pick: string) => (pick === NO_PROJECT ? "" : orAll(pick));
const NO_ACCOUNTS: AccountInfo[] = [];

export function TasksScreen({ projects, sessions, accounts = NO_ACCOUNTS, now }: { projects: ProjectInfo[]; sessions: InstanceInfo[]; accounts?: AccountInfo[]; now: number }): JSX.Element {
  const host = useActionHost();
  const pools = usePools()?.pools ?? [];
  const apps = useApps(accounts);
  // A door may open the screen on a holder (the Floor's whiteboard: an App).
  const [holder, setHolder] = useState<string | null>(takeTasksHolder);
  const [view, setView] = useState<"board" | "plan">(() => (holder ? "board" : storedView()));
  const [projectId, setProjectId] = useState<string | null>(null);
  const [poolId, setPoolId] = useState<string | null>(null);
  const [more, setMore] = useState<MoreColumn[]>(storedMore);
  const toggleMore = (column: MoreColumn) => {
    const next = more.includes(column) ? more.filter((c) => c !== column) : MORE_COLUMNS.filter((c) => c === column || more.includes(c));
    setMore(next);
    try {
      localStorage.setItem(MORE_KEY, JSON.stringify(next));
    } catch {
      // This visit only.
    }
  };
  useEffect(() => {
    const take = () => {
      const next = takeTasksHolder();
      if (next === null) return;
      setHolder(next);
      setView("board");
      setProjectId(null);
      setPoolId(null);
    };
    window.addEventListener(TASKS_HOLDER_EVENT, take);
    return () => window.removeEventListener(TASKS_HOLDER_EVENT, take);
  }, []);
  const [open, setOpen] = useState<OpenTask | null>(null);
  const { words, setWords, query } = useTaskSearch();
  // The plan's epics and stories have no holder: its filter is the board's.
  const holding = view === "board" ? holder : null;
  const filter = useMemo<TasksFilterInput>(
    () => ({ ...(projectId !== null && { project_id: projectId }), ...(poolId && { pool_id: poolId }), ...(holding && { holder: holding }), ...(query && { words: query }) }),
    [projectId, poolId, holding, query],
  );
  const filterKey = JSON.stringify(filter);
  // Every list shown reads again when tasks change (their keys start
  // with `tasks`), and so do the counts.
  useEffect(() => onTasksChanged(() => refreshPaged("tasks")), []);
  // The counts kept per filter (0.3.4): the last ones at once (the title
  // and the columns' size), read again on opening and when tasks change.
  const countsSource = countsOf(filterKey);
  const counts: TaskCounts | null = useSharedRead(countsSource) ?? null;
  useEffect(() => onTasksChanged(() => void countsSource.refresh()), [countsSource]);
  // Esc closes the open task (when nothing inside it took the key).
  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented || document.querySelector('[aria-modal="true"]')) return;
      setOpen(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  const names = useMemo(() => new Map(projects.map((project) => [project.id, project.name])), [projects]);
  const projectName = (id: string | null) => (id ? (names.get(id) ?? null) : null);
  // 0.3.2, the pickers rule: pools with members first, empty ones last
  // (the maintainer's 0.3.0 walk: dozens of empty project pools first).
  const { options: poolOptions, groups: poolGroups } = poolPicker(pools, projectId);
  const projectOptions: PickerOption[] = [{ value: ALL, label: "All", hint: "Every project", icon: IconProjects, pinned: true }, ...projects.map((project): PickerOption => ({ value: project.id, label: project.name, icon: IconProjects })), NO_PROJECT_OPTION];
  const projectGroups = [{ label: "Recent", values: recentProjects(projects) }];
  // Holders: the people first, then each App (its sessions' tasks).
  const appHolders = (apps ?? []).map((app): PickerOption => ({ value: `app:${app.id}`, label: app.name, hint: "The tasks its sessions hold", icon: app.kind === "desktop" ? IconWindow : IconTerminal }));
  if (holder?.startsWith("app:") && !appHolders.some((option) => option.value === holder)) appHolders.push({ value: holder, label: "This App", hint: "The tasks its sessions hold", icon: IconTerminal });
  const holderOptions = [...HOLDERS, ...appHolders];
  const holderGroups = [{ label: "People", values: ["nobody", "you"] }];
  const chooseView = (next: "board" | "plan") => {
    setView(next);
    try {
      localStorage.setItem(VIEW_KEY, next);
    } catch {
      // This visit only.
    }
  };
  const holderApp = (sessionId: string | null) => {
    const session = sessionId ? sessions.find((row) => row.id === sessionId) : undefined;
    return session ? sessionAppName(session) : null;
  };
  const shared = { filter, filterKey, open, projectName, holderApp, onOpen: setOpen, onOpenProject: (id: string) => host.openProjectById?.(id) };
  const defaultAccount = projects.find((project) => project.id === open?.projectId)?.default_account_id ?? null;
  const total = counts ? counts.ready + counts.in_progress + counts.in_review + counts.blocked : null;
  return (
    <Page
      title="Tasks"
      subtitle={total === null ? "What the agents are working on, in every project." : `${total} open ${total === 1 ? "task" : "tasks"} across your projects. The agents write them; you follow and review.`}
      testId="tasks-screen"
    >
      <div className="flex flex-wrap items-center gap-2" role="group" aria-label="Show">
        <Segmented
          label="View"
          segments={[
            { value: "board", label: "Board", title: "By state: ready, in progress, in review, blocked" },
            { value: "plan", label: "Plan", title: "Each pool's epics, stories and tasks" },
          ]}
          value={view}
          onChange={chooseView}
          testId="tasks-view"
          className="w-36 shrink-0"
        />
        <Picker size="sm" prefix="Project:" ariaLabel="Project" heading="Project" value={projectPick(projectId)} options={projectOptions} groups={projectGroups} searchLabel="Search projects" allHeading="All projects" onChange={(next) => (setProjectId(projectOf(next)), setPoolId(null))} testId="tasks-filter-project" />
        <Picker
          size="sm"
          prefix="Pool:"
          ariaLabel="Pool"
          heading="Pool"
          value={poolId ?? ALL}
          options={[{ value: ALL, label: "All", hint: projectId ? "Every pool of this project" : "Every pool", icon: IconPool, pinned: true }, ...poolOptions]}
          groups={poolGroups}
          searchLabel="Search pools"
          allHeading="All pools"
          onChange={(next) => setPoolId(orAll(next))}
          testId="tasks-filter-pool"
        />
        {view === "board" && <Picker size="sm" prefix="Holder:" ariaLabel="Holder" heading="Holder" value={holder ?? ALL} options={holderOptions} groups={holderGroups} searchLabel="Search Apps" allHeading="Apps" onChange={(next) => setHolder(orAll(next))} testId="tasks-filter-holder" />}
        {/* AJ-E3606 (T10): the search on the filters' line; the board's
            column toggles after it, so they take the next line, not the search. */}
        <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
          type="search"
          value={words}
          onChange={(event) => setWords(event.target.value)}
          placeholder="Search tasks"
          aria-label="Search tasks"
          className="ml-auto h-8 w-56 max-w-full rounded-lg border border-frame bg-control px-3 text-body text-ink placeholder:text-muted outline-none hover:bg-control-hi focus-visible:ring-2 focus-visible:ring-accent/60"
          data-testid="tasks-search"
        />
        {view === "board" && (
          // D-117: the board's extra columns as filled toggles (a control
          // fill at rest, the one selected look when on), not link words.
          <p className="flex flex-wrap items-center gap-1.5 text-label text-muted" data-testid="tasks-show-more">
            <span>Show:</span>
            {MORE_COLUMNS.map((column) => (
              <button
                key={column}
                type="button"
                aria-pressed={more.includes(column)}
                onClick={() => toggleMore(column)}
                data-testid={`tasks-show-${column}`}
                className={"inline-flex h-7 items-center gap-1 rounded-full px-2.5 outline-none transition-colors focus-visible:ring-2 focus-visible:ring-accent/60 " + (more.includes(column) ? SELECTED : "border border-frame bg-control font-medium text-ink-2 hover:bg-control-hi hover:text-ink")}
              >
                {STATUS_WORDS[column]}
                {counts && <span className="tabular-nums">{(counts as Record<string, number>)[column]}</span>}
              </button>
            ))}
          </p>
        )}
      </div>
      <div className={"grid min-w-0 items-start gap-5 " + (open ? "lg:grid-cols-[minmax(0,1fr)_minmax(340px,420px)]" : "")}>
        {view === "board" ? <Board counts={counts} narrow={open !== null} more={more} {...shared} /> : <Plan now={now} {...shared} />}
        {open && (
          <aside className="sticky top-0 min-w-0 rounded-xl bg-surface p-4 pr-10" aria-label="The open task" data-testid="tasks-open">
            <button type="button" onClick={() => setOpen(null)} aria-label="Close the task (Esc)" title="Close (Esc)" className="absolute right-2.5 top-2.5 rounded-lg p-1 text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="tasks-open-close">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
                  <path d="M6 6l12 12M18 6L6 18" />
                </svg>
            </button>
            <TaskView key={`${open.id}:${open.sendBack ? "back" : ""}`} taskId={open.id} sessions={sessions} defaultAccountId={defaultAccount} now={now} sendBack={open.sendBack} onOpenTask={(id) => setOpen({ id, projectId: open.projectId })} />
          </aside>
        )}
      </div>
    </Page>
  );
}

