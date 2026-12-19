/**
 * AJ-E2405 — Cleanup history (7 days): every stop, by whom (you, you for
 * another app's session, or an automatic rule) and how it ended, newest
 * first, a page at a time; one session's or one project's on request.
 */
import { useCallback, useMemo, useRef, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { agoWords } from "../../lib/time-words";
import { actorWords, outcomeWords } from "../../lib/process-states";
import { processesHistory, type CleanupEventInfo } from "../../lib/ipc/processes";
import { cleanupAuditExport } from "../../lib/ipc/cleanup";
import { Picker } from "../../components/controls";
import { LoadingState } from "../../components/LoadingState";
import { usePagedState } from "../../lib/paged-state";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { useListWindow } from "../../lib/use-list-window";
import type { Choice } from "./Toolbar";
import { ListSkeleton } from "../../components/ListSkeleton";

/** A row's height before it's drawn (px). */
const ROW_PX = 40;

/** The filter's "every project" value. */
const ALL = "__all__";

/** Saves the audit (7 days; command lines hashed) as a file. */
async function exportAudit(): Promise<string> {
  const text = await cleanupAuditExport();
  const name = `juggler-cleanup-audit-${new Date().toISOString().slice(0, 10)}.jsonl`;
  const url = URL.createObjectURL(new Blob([text], { type: "application/x-ndjson" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  anchor.click();
  URL.revokeObjectURL(url);
  return name;
}

export function HistoryView({
  sessionId = null,
  projectId: fixedProject = null,
  projects = [],
}: {
  sessionId?: string | null;
  projectId?: string | null;
  /** AJ-E2405 R5: the projects to filter by (the whole history only). */
  projects?: readonly Choice[];
}): JSX.Element {
  const [picked, setPicked] = useState<string | null>(null);
  const projectId = fixedProject ?? picked;
  const [saved, setSaved] = useState<string | null>(null);
  // Its times are said against when it opened.
  const [now] = useState(() => Date.now());
  // 0.5.5 J20 (W15): a page at a time, at most 10 kept, only the rows in
  // view drawn (Show older reads the next).
  const fetchPage = useCallback((request: PageRequest) => processesHistory(sessionId, projectId, request), [sessionId, projectId]);
  const list = useWindowedPages<CleanupEventInfo>(`cleanup-history:${sessionId ?? ""}:${projectId ?? ""}`, fetchPage, { keyOf: (event) => String(event.id) });
  const read = usePagedState(list, "the history");
  const items = list.loading ? null : list.items;
  const body = useRef<HTMLTableSectionElement | null>(null);
  const box = useRef<HTMLElement | null>(null);
  const keys = useMemo(() => list.items.map((event) => String(event.id)), [list.items]);
  const estimate = useCallback(() => ROW_PX, []);
  const win = useListWindow({ keys, estimate, edge: "top", box, own: false, list: body, keyAttr: "rowKey", before: (list.skipped ?? 0) * ROW_PX });

  // The whole history (not one session's or project's) filters by project.
  const filter =
    !sessionId && !fixedProject && projects.length > 1 ? (
      <Picker
        choice
        size="sm"
        prefix="Project:"
        ariaLabel="Project"
        heading="Project"
        value={picked ?? ALL}
        options={[{ value: ALL, label: "All", hint: "Every project", pinned: true }, ...projects.map((project) => ({ value: project.id, label: project.label }))]}
        searchLabel="Search projects"
        onChange={(chosen) => setPicked(chosen === ALL ? null : chosen)}
        className="self-start"
        testId="cleanup-history-project"
      />
    ) : null;
  if (items === null || items.length === 0) {
    return (
      <div className="flex flex-col gap-3">
        {filter}
        <LoadingState
          state={read.state}
          slow={read.slow}
          what="the history"
          skeleton={<ListSkeleton label="Loading the history" rows={3} testId="cleanup-history-loading" />}
          empty={
            <p className="px-4 py-10 text-center text-body text-ink-2" data-testid="cleanup-history-empty">
              {picked ? "Nothing of this project's was stopped in the last 7 days." : "Nothing was stopped in the last 7 days."} What you or AI Juggler stops shows up here.
            </p>
          }
          onRetry={list.refresh}
        >
          {null}
        </LoadingState>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-3">
      {filter}
      <div className="overflow-x-auto rounded-card border border-frame bg-surface">
        <table className="w-full text-left" data-testid="cleanup-history">
          <thead className="bg-surface-2 text-meta text-muted">
            <tr>
              <th className="px-3 py-2 font-medium">When</th>
              <th className="px-3 py-2 font-medium">Process</th>
              <th className="px-3 py-2 font-medium">Session</th>
              <th className="px-3 py-2 font-medium">By</th>
              <th className="px-3 py-2 font-medium">How it ended</th>
              <th className="px-3 py-2 font-medium">Ports</th>
            </tr>
          </thead>
          <tbody ref={body} className="text-body">
            {win.padTop > 0 && <tr aria-hidden="true" style={{ height: win.padTop }} />}
            {items.slice(win.from, win.to).map((event) => (
              <tr key={event.id} data-row-key={String(event.id)} data-testid={`history-${event.id}`}>
                <td className="whitespace-nowrap px-3 py-2 text-muted">{agoWords(event.at_ms, now)}</td>
                <td className="px-3 py-2 text-ink">
                  {event.name} <span className="text-label text-muted">PID {event.pid}</span>
                </td>
                <td className="px-3 py-2 text-ink">{event.session_title ?? "A session"}</td>
                <td className="px-3 py-2 text-muted">{actorWords(event.actor)}</td>
                <td className="px-3 py-2 text-ink">{outcomeWords(event.outcome)}</td>
                <td className="px-3 py-2 tabular-nums text-muted">
                  {event.ports_before ? event.ports_before.split(",").map((port) => `:${port}`).join(", ") : "—"}
                  {event.ports_after ? <span className="text-ink-2"> (still held: {event.ports_after})</span> : null}
                </td>
              </tr>
            ))}
            {win.padBottom > 0 && <tr aria-hidden="true" style={{ height: win.padBottom }} />}
          </tbody>
        </table>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {(list.skipped ?? 0) > 0 && list.loadBefore && (
          <Button variant="ghost" size="sm" onClick={list.loadBefore} disabled={list.loadingBefore}>
            Show newer
          </Button>
        )}
        {list.hasMore && (
          <Button variant="secondary" size="sm" onClick={list.loadMore} disabled={list.loadingMore}>
            Show older
          </Button>
        )}
        <Button variant="ghost" size="sm" onClick={() => void exportAudit().then(setSaved)} data-testid="cleanup-history-export">
          Export the history
        </Button>
        {saved && (
          <span role="status" className="text-meta text-muted" data-testid="cleanup-history-exported">
            Saved {saved}: command lines hashed.
          </span>
        )}
      </div>
    </div>
  );
}
