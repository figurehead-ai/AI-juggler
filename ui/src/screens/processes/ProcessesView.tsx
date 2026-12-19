/**
 * AJ-E2404 — the Processes view: the one component the Processes page and
 * a session's Processes tab both show (the tab with `sessionId`, for any
 * app's session). Its views, search and filters, the tree table, and the
 * sheets its actions open: the verify sheet for a stop (AI Juggler's own
 * through the ledger, another app's leftover through its sighting), and
 * "Clean up what this session left".
 */
import { useCallback, useEffect, useMemo, useState, type JSX } from "react";
import { KillSheet, type KillBridge } from "../../components/KillSheet";
import { killCancel, killLiveness } from "../../lib/ipc/kill";
import { conversationsGoTo } from "../../lib/ipc/conversations";
import {
  processesActivityMonitor,
  processesMark,
  processesObservedStop,
  processesObservedVerify,
  processesPorts,
  processesReveal,
  processQuery,
  type ProcessGraphRowInfo,
} from "../../lib/ipc/processes";
import { ZOMBIE_WORDS } from "../../lib/process-states";
import { PortInventoryList, type PortsBridge } from "../../components/PortMap";
import { CleanupStatus } from "./CleanupStatus";
import { GroupCleanupSheet } from "./GroupCleanupSheet";
import { HistoryView } from "./HistoryView";
import { ProcessTree } from "./ProcessTree";
import { clearProcess, onProcessAsk, openSubagents, peekProcess } from "../../lib/subagent-links";
import { RowActions, canStop, isSessionItself, type RowHandlers } from "./RowActions";
import { MACHINE_WORD } from "../../lib/machine-words";
import { FiltersButton, NO_FILTERS, SearchBox, ViewTabs, filterCount, type Choice, type Filters, type ViewId } from "./Toolbar";
import { useProcessRows } from "./useProcessRows";
import { LoadingState } from "../../components/LoadingState";
import { useReadState } from "../../lib/loading";
import { askRecount } from "../../lib/recount";
import { TableSkeleton } from "../../components/skeleton";

/** The Ports view reads the port inventory (the made-up one in the preview). */
const PORTS: PortsBridge = { load: processesPorts };
const VIEW_KEY = "aij.processes.view";

function savedView(): ViewId {
  try {
    const saved = localStorage.getItem(VIEW_KEY);
    return saved === "running" || saved === "ended" || saved === "ports" || saved === "history" ? saved : "attention";
  } catch {
    return "attention";
  }
}

/** The stop sheet's calls for another app's leftover (D-41b). */
function observedBridge(startTime: number | null): KillBridge {
  return {
    verify: (_session, pid) => processesObservedVerify(pid, startTime),
    execute: (_session, pid, _scope, attempt) => processesObservedStop(pid, startTime, attempt),
    cancel: (attempt) => killCancel(attempt),
    liveness: (pids) => killLiveness(pids),
  };
}

function useDebounced(value: string, ms: number): string {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(value), ms);
    return () => window.clearTimeout(timer);
  }, [value, ms]);
  return debounced;
}

export function ProcessesView({
  view: landed,
  sessionId = null,
  sessionIds,
  onOpenSession,
  onOpenConversation,
  accounts = [],
  projects = [],
  height,
  testId = "processes-view",
}: {
  /** 0.4.2: the view a link named; else the one last chosen. */
  view?: ViewId;
  /** Only this session (a session's Processes tab). */
  sessionId?: string | null;
  /** D-62: only these sessions (an App's Processes tab, its open ones). */
  sessionIds?: string[];
  onOpenSession?: (id: string) => void;
  onOpenConversation?: (accountId: string, id: string) => void;
  accounts?: Choice[];
  projects?: Choice[];
  height?: string;
  testId?: string;
}): JSX.Element {
  const embedded = sessionId !== null || sessionIds !== undefined;
  const scope = sessionIds?.join("\n") ?? "";
  const [view, setView] = useState<ViewId>(() => (embedded ? "running" : (landed ?? savedView())));
  const [search, setSearch] = useState("");
  /** An alert's "Show it": the process to focus once its row shows. */
  const [finding, setFinding] = useState<number | null>(null);
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [expanded, setExpanded] = useState<string[]>([]);
  const [collapsed, setCollapsed] = useState<string[]>([]);
  const [stopping, setStopping] = useState<{ row: ProcessGraphRowInfo; trigger: HTMLElement | null } | null>(null);
  const [cleaning, setCleaning] = useState<ProcessGraphRowInfo | null>(null);
  // AJ-E1520 (0.3): a subagent's process, asked for from its page.
  const [selected, setSelected] = useState<string | null>(() => (embedded ? peekProcess() : null));
  useEffect(() => {
    if (!embedded) return;
    return onProcessAsk(() => {
      setView("running");
      setSelected(peekProcess());
    });
  }, [embedded]);
  const clearSelected = useCallback(() => {
    clearProcess();
    setSelected(null);
  }, []);
  const words = useDebounced(search, 150);

  const query = useMemo(
    () =>
      processQuery({
        view: view === "history" || view === "ports" ? "attention" : view,
        session_id: sessionId,
        session_ids: scope ? scope.split("\n") : [],
        states: filters.states,
        app: filters.app,
        account_id: filters.account,
        project_id: filters.project,
        has_port: filters.hasPort,
        heavy: filters.heavy,
        show_internal: filters.showInternal,
        others: filters.others,
        search: words,
        expanded,
        collapsed,
      }),
    [view, sessionId, scope, filters, words, expanded, collapsed],
  );
  const { rows, total, counts, degraded, loading, current, error, hasMore, loadMore, refresh: reread, skipped, loadBefore } = useProcessRows(query);
  // AJ-E1552: the list's skeleton only while it loads; a read that fails
  // or runs past its deadline is an error with Retry (`round` restarts the
  // clock). The tree says its own empty words.
  const [round, setRound] = useState(0);
  const listRead = useReadState(loading || (error && rows.length === 0) ? null : rows, "the processes", { error: error ?? undefined, round, isEmpty: () => false });
  // SK48-14: what a stop, a clean-up or a mark changed, every count reads
  // with the list (the tile, the top bar's, Needs you), now and a tick on.
  const refresh = useCallback(() => {
    reread();
    askRecount();
  }, [reread]);

  const chooseView = (next: ViewId) => {
    setView(next);
    if (!embedded) {
      try {
        localStorage.setItem(VIEW_KEY, next);
      } catch {
        // A remembered tab is a nicety.
      }
    }
  };

  const apps: Choice[] = useMemo(() => rows.filter((row) => row.app).map((row) => ({ id: row.key, label: row.app!.name })), [rows]);
  const isOpen = useCallback((row: ProcessGraphRowInfo) => !row.session?.folded, []);
  const onToggle = useCallback((row: ProcessGraphRowInfo, open: boolean) => {
    if (row.kind !== "session") return;
    setExpanded((now) => (open ? [...now.filter((key) => key !== row.key), row.key] : now.filter((key) => key !== row.key)));
    setCollapsed((now) => (open ? now.filter((key) => key !== row.key) : [...now.filter((key) => key !== row.key), row.key]));
  }, []);

  const sessionOf = (row: ProcessGraphRowInfo) => rows.find((other) => other.key === row.session_key)?.session ?? row.session;
  // "Show it" takes the keyboard to the found row (its Enter is Stop…).
  useEffect(() => {
    // Once the search for it has been read (the view changes under it).
    if (finding === null || !current || words !== `pid:${finding}`) return;
    const row = document.querySelector<HTMLElement>(`[data-testid^="process-row-p:${finding}:"]`);
    if (!row) return;
    row.focus();
    setFinding(null);
  }, [finding, rows, current, words]);

  const handlers: RowHandlers = {
    onSessionPage: embedded,
    stop: (row) => setStopping({ row, trigger: document.activeElement as HTMLElement | null }),
    mark: (row, mark) => void processesMark(row.process!.pid, row.process!.start_time, mark, mark === "snooze" ? 60 : undefined).then(refresh),
    goToSession: (row) => {
      const session = sessionOf(row);
      if (session && row.origin === "ours") onOpenSession?.(session.session_id);
      else if (session?.account_id) onOpenConversation?.(session.account_id, session.session_id);
    },
    goToApp: (row) => {
      const session = sessionOf(row);
      if (session?.account_id) void conversationsGoTo(session.account_id, session.session_id, session.root_pid);
      else void processesActivityMonitor();
    },
    reveal: (row) => void processesReveal(row.session_key ?? row.key),
    activityMonitor: () => void processesActivityMonitor(),
    copyPid: (pid) => void navigator.clipboard?.writeText(String(pid)),
    cleanSession: (row) => setCleaning(row),
  };

  const stopRow = stopping?.row;
  const stopSession = stopRow ? sessionOf(stopRow) : null;
  // R3: one bridge per stop, not one per render.
  const observedStart = stopRow?.process?.stop === "observed" ? stopRow.process.start_time : undefined;
  const stopBridge = useMemo(() => (observedStart === undefined ? undefined : observedBridge(observedStart)), [observedStart]);
  // Explained when one shows (its row is listed), not when one is elsewhere.
  const zombies = rows.filter((row) => row.state === "zombie").length;
  const empty =
    view === "attention"
      ? `Nothing to look at: no process is left behind, stuck stopping, working your ${MACHINE_WORD} hard or waiting on its parent.`
      : filterCount(filters) > 0 || words
        ? "No process matches. Clear the search or the filters."
        : embedded
          ? "No sessions are running processes now."
          : // The page covers AI apps' own trees too (D1 on rc29), so it
            // says what it covers: the rest of the computer is a filter.
            "No AI session or AI app is running a process now. Filters › Include other apps shows the rest of this computer.";
  return (
    <div className="flex min-w-0 flex-col gap-3" data-testid={testId}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <ViewTabs view={view} counts={embedded ? null : counts} onView={chooseView} embedded={embedded} history={sessionIds === undefined} />
        {view !== "history" && view !== "ports" && (
          <div className="flex flex-wrap items-center gap-2">
            <SearchBox value={search} onChange={setSearch} />
            <FiltersButton filters={filters} onChange={setFilters} apps={apps} accounts={accounts} projects={projects} />
          </div>
        )}
      </div>
      {!embedded && (
        <CleanupStatus
          degraded={degraded}
          onFind={(pid) => {
            chooseView("running");
            setSearch(`pid:${pid}`);
            setFinding(pid);
          }}
        />
      )}
      {zombies > 0 && (view === "attention" || view === "running") && (
        <p className="text-meta text-ink-2" data-testid="zombie-words">
          <span className="font-medium text-ink">Waiting for its parent</span> means: {ZOMBIE_WORDS}
        </p>
      )}
      {view === "ports" ? (
        <section className="flex flex-col gap-2" aria-label="Ports on this computer" data-testid="processes-ports">
          <p className="text-meta text-ink-2">Every port open on this computer: what each is, and whether a session left it running.</p>
          <div className="rounded-card border border-frame bg-surface px-4 py-3">
            <PortInventoryList bridge={PORTS} />
          </div>
        </section>
      ) : view === "history" ? (
        <HistoryView sessionId={sessionId} projects={projects} />
      ) : listRead.state === "loading" || listRead.state === "error" ? (
        <LoadingState
          state={listRead.state}
          slow={listRead.slow}
          what="the processes"
          skeleton={
            // The process table as it lands: name and command, then its
            // memory, CPU and how long it has run, right-aligned.
            <output className="block rounded-card bg-surface p-2" aria-label="Loading the processes" aria-busy="true" data-testid="processes-loading">
              <span className="sr-only">Loading the processes</span>
              <TableSkeleton columns={[{}, { width: "w-24", numeric: true }, { width: "w-20", numeric: true }, { width: "w-28", numeric: true }]} rows={6} />
            </output>
          }
          empty={null}
          onRetry={() => {
            setRound((n) => n + 1);
            reread();
          }}
        >
          {null}
        </LoadingState>
      ) : (
        <ProcessTree
          rows={rows}
          total={total}
          label={view === "attention" ? "Processes to look at" : view === "ended" ? "Processes that ended" : "Processes running"}
          ended={view === "ended"}
          isOpen={isOpen}
          onToggle={onToggle}
          actions={(row, active) => <RowActions row={row} on={handlers} active={active} />}
          onActivate={(row) =>
            canStop(row) ? handlers.stop(row) : isSessionItself(row) && !embedded ? handlers.goToSession(row) : row.kind === "session" ? onToggle(row, !isOpen(row)) : undefined
          }
          hasMore={hasMore}
          onNearEnd={loadMore}
          skipped={skipped}
          onNearStart={loadBefore}
          height={height}
          empty={empty}
          onSubagent={embedded ? (id) => openSubagents({ subagent: id }) : undefined}
          select={embedded ? selected : null}
          onSelected={clearSelected}
        />
      )}
      {stopRow && stopRow.process && (
        <KillSheet
          session={stopSession?.session_id ?? ""}
          where={[stopSession?.title, stopSession?.folder_name, stopRow.owner_words].filter(Boolean).join(" · ")}
          pid={stopRow.process.pid}
          goalPort={stopRow.ports[0] ?? null}
          trigger={stopping.trigger ?? undefined}
          bridge={stopBridge}
          onlyThisProcess={stopRow.process.stop === "observed" ? "Only this process: the app's session and its other processes are never touched." : undefined}
          observed={stopRow.process.stop === "observed"}
          sessionEnded={stopRow.state === "left_behind" || stopRow.state === "left_behind_closed" || stopSession?.state === "ended"}
          onShowHistory={() => {
            setStopping(null);
            refresh();
            chooseView("history");
          }}
          onClose={() => {
            setStopping(null);
            refresh();
          }}
        />
      )}
      {cleaning && (
        <GroupCleanupSheet
          session={cleaning}
          onClose={() => {
            setCleaning(null);
            refresh();
          }}
        />
      )}
    </div>
  );
}
