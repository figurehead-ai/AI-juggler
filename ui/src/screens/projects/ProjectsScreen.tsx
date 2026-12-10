/**
 * 0.3 (the redesign, §3) — Projects: every project the same way, the
 * most recently worked first — its name and folder, what needs you there,
 * its sessions (all, then working and open), its open tasks (ready, in
 * review) and this week's tokens. Searchable by name or folder; a page at
 * a time.
 * Each row opens the project's page; New project (⌘⇧N) is on the title,
 * the view's one filled button (D-117, AJ-E3604); the rows stand apart by
 * space, no rules.
 *
 * Instant: the projects the window already holds draw at once; the needs
 * (Needs you's own list), the tasks and the sessions' counts (one call
 * each for the page shown) and the tokens (this week's usage summary,
 * read once) fill in as they come.
 */
import { OtherDiskNote } from "../../components/FolderAccess";
import { useCallback, useEffect, useMemo, useRef, useState, type JSX, type KeyboardEvent } from "react";
import { Page } from "../../components/Page";
import { LoadingState } from "../../components/LoadingState";
import { useLoadDeadline } from "../../lib/loading";
import { Button } from "../../components/primitives";
import { IconPlus } from "../../components/icons-actions";
import { useActionHost } from "../../components/ItemMenu";
import { useUsageHistory } from "../../components/usage/useUsage";
import { useBackendNeeds } from "../../lib/needs-you";
import { useConversations } from "../../lib/conversations";
import { lastWorked } from "../../lib/project-words";
import { needsByProject, openByProject, sessionsByProject } from "../../lib/project-summary";
import { useProjectsRelationCounts } from "../../lib/relation-counts";
import { hasLiveBackend } from "../../lib/bridge";
import { onTasksChanged, type TaskCounts } from "../../lib/ipc/tasks";
import { tasksProjectCounts } from "../../lib/ipc/tasks-across";
import { keysOf } from "../../lib/palette-commands";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { ProjectRow, ProjectRowsHead, ProjectRowSkeleton } from "./ProjectRow";
import { WindowedRows } from "../../components/WindowedRows";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { previewPage } from "../../lib/preview-page";

/** Rows a page holds (0.5.5 J20, W20: the shared window draws the ones
 * in view, read a page at a time from the projects the window holds). */
export const PROJECTS_PAGE = 40;


/** The projects that match what's typed, the most recently worked first. */
export function projectsShown(projects: ProjectInfo[], words: string): ProjectInfo[] {
  const needle = words.trim().toLowerCase();
  return projects
    .filter((project) => !needle || project.name.toLowerCase().includes(needle) || project.root.toLowerCase().includes(needle))
    .sort((a, b) => lastWorked(b) - lastWorked(a) || a.name.localeCompare(b.name));
}

/** The page's tasks, read in one call, again when tasks change. */
function useProjectTasks(ids: string[]): Map<string, TaskCounts> {
  const [counts, setCounts] = useState<Map<string, TaskCounts>>(new Map());
  const key = ids.join("\n");
  useEffect(() => {
    if (!key) return;
    let alive = true;
    const read = () =>
      void tasksProjectCounts(key.split("\n")).then(
        (rows) => alive && setCounts((was) => new Map([...was, ...rows.map((row) => [row.project_id, row.counts] as const)])),
        () => undefined,
      );
    read();
    const off = onTasksChanged(read);
    return () => {
      alive = false;
      off();
    };
  }, [key]);
  return counts;
}

export function ProjectsScreen({ projects, sessions, loading, now, onNewProject }: { projects: ProjectInfo[]; sessions: InstanceInfo[]; loading: boolean; now: number; onNewProject: () => void }): JSX.Element {
  const host = useActionHost();
  const [words, setWords] = useState("");
  const listRef = useRef<HTMLElement | null>(null);
  const shown = useMemo(() => projectsShown(projects, words), [projects, words]);
  const fetchPage = useCallback((request: PageRequest) => Promise.resolve(previewPage(shown, request, "h", PROJECTS_PAGE)), [shown]);
  const list = useWindowedPages<ProjectInfo>(`projects-screen:${words}`, fetchPage, { pageSize: PROJECTS_PAGE, keyOf: (project) => project.id, seed: (size) => previewPage(shown, { cursor: null, limit: size }, "h", PROJECTS_PAGE) });
  const { refresh } = list;
  // The held projects changed (a new one, a mark): the kept pages again.
  const shownBefore = useRef(shown);
  useEffect(() => {
    if (shownBefore.current === shown) return;
    shownBefore.current = shown;
    refresh();
  }, [shown, refresh]);
  const page = list.items;
  const tasks = useProjectTasks(page.map((project) => project.id));
  const needs = useBackendNeeds();
  const { all: conversations } = useConversations();
  const byNeeds = useMemo(() => needsByProject(needs.rows), [needs.rows]);
  const byOpen = useMemo(() => openByProject(sessions, conversations), [sessions, conversations]);
  // P6: all of each one's sessions, as its Sessions tab counts them (the
  // backend's counts; the design preview counts what it holds).
  const counted = useProjectsRelationCounts(page.map((project) => project.id));
  const held = useMemo(() => (hasLiveBackend() ? null : sessionsByProject(sessions, conversations)), [sessions, conversations]);
  const totalOf = (id: string): number | null => (held ? (held.get(id) ?? 0) : counted ? (counted.get(id)?.sessions.all ?? 0) : null);
  const week = useUsageHistory("7d", "profile", {}, 0);
  const tokens = useMemo(() => new Map((week.data?.by_project ?? []).map((share) => [share.key, share.io])), [week.data]);
  const firstLoad = loading && projects.length === 0;
  const { slow: firstLoadSlow } = useLoadDeadline(firstLoad, "your projects", { timeoutMs: Number.POSITIVE_INFINITY });

  // ↑ and ↓ move between rows; Home and End to the first and last.
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const rows = [...(listRef.current?.querySelectorAll<HTMLElement>("[data-project-row]") ?? [])];
    const at = rows.indexOf(document.activeElement as HTMLElement);
    if (at < 0) return;
    const next = event.key === "ArrowDown" ? at + 1 : event.key === "ArrowUp" ? at - 1 : event.key === "Home" ? 0 : event.key === "End" ? rows.length - 1 : null;
    if (next === null) return;
    event.preventDefault();
    rows[Math.max(0, Math.min(rows.length - 1, next))]?.focus();
  };

  const count = projects.length;
  return (
    <Page
      title="Projects"
      subtitle={count === 0 ? "Each folder you work in with an AI tool is a project." : `${count} ${count === 1 ? "project" : "projects"}, the most recently worked first.`}
      testId="projects-screen"
      actions={
        <>
          <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
            type="search"
            value={words}
            onChange={(event) => setWords(event.target.value)}
            placeholder="Search projects by name or folder"
            aria-label="Search projects"
            className="h-9 w-72 max-w-full rounded-lg border border-hairline bg-surface px-3 text-body text-ink placeholder:text-muted outline-none focus:border-accent/60"
            data-testid="projects-search"
          />
          <Button size="sm" variant="primary" onClick={onNewProject} title={`New project (${keysOf("new-project")})`} data-testid="projects-new">
            <IconPlus width={14} height={14} aria-hidden="true" />
            New project
          </Button>
        </>
      }
    >
      {/* 0.5.8 RC: projects on another disk wait for their explanation:
          what's missing, and Read them… (or the fix after a no). */}
      <div className="mb-3 empty:hidden">
        <OtherDiskNote />
      </div>
      <div className="@container flex flex-col">
        <ProjectRowsHead />
        {/* AJ-E1552: rows shaped like the list while the shell's first read
            loads ("Still loading…" after 3 s). That read has its own
            deadline (shell/use-app-data): when it misses, the read counts
            as done and the "service stopped answering" banner, with its
            Retry, takes over. */}
        <LoadingState
          state={firstLoad ? "loading" : shown.length === 0 ? "empty" : "ready"}
          slow={firstLoadSlow}
          what="your projects"
          skeleton={
            <ul className="flex flex-col" aria-label="Loading projects" aria-busy="true" data-testid="projects-loading">
              {Array.from({ length: 5 }, (_, n) => (
                <ProjectRowSkeleton key={n} />
              ))}
            </ul>
          }
          empty={
            // AJ-E3604 (D-117): the empty line without a box (no dashed borders).
            <div className="flex flex-col items-center gap-3 px-4 py-6 text-center text-body text-ink-2" data-testid="projects-empty">
              <p>{words.trim() ? `No project matches “${words.trim()}”.` : "No projects yet. A project appears when a session runs in its folder."}</p>
              {!words.trim() && (
                <Button size="sm" variant="secondary" onClick={onNewProject} title={`New project (${keysOf("new-project")})`} data-testid="projects-empty-new">
                  <IconPlus width={14} height={14} aria-hidden="true" />
                  New project…
                </Button>
              )}
            </div>
          }
          // never asked for: the shell's banner has the Retry (see above)
          onRetry={() => undefined}
        >
          {/* J20 (W20): only the rows around the view are drawn, at most 10 pages kept. */}
          <section ref={listRef} aria-label="Projects" onKeyDown={onKeyDown}>
            <WindowedRows
              list={list}
              keyOf={(project) => project.id}
              rowHeight={56}
              className="flex flex-col"
              label="Projects"
              testId="projects-list"
              render={(project, rowKey) => (
                <ProjectRow
                  key={rowKey}
                  rowKey={rowKey}
                  project={project}
                  now={now}
                  needs={byNeeds.get(project.id)}
                  open={byOpen.get(project.id)}
                  total={totalOf(project.id)}
                  tasks={tasks.get(project.id) ?? null}
                  tokens={week.data ? (tokens.get(project.id) ?? 0) : null}
                  onOpen={() => host.openProjectById?.(project.id)}
                />
              )}
            />
          </section>
        </LoadingState>
      </div>
    </Page>
  );
}
