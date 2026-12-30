/**
 * AJ-E2404 — one row's cells in the Processes tree table: the process
 * (indented, with its role in words and what started it), its state (an
 * icon and a word), CPU with its line, memory, ports, age and whose. App
 * and session rows sum their processes ("6 processes · 1.2 GB · 4 %").
 */
import type { JSX } from "react";
import { AppIcon, OWN_APP_ID } from "../../components/AppIcon";
import { IconComputer } from "../../components/icons-actions";
import { memorySize } from "../../lib/compact";
import { ageWords, cpuWords, portWords, processState, roleWords, sessionState, ZOMBIE_WORDS, type ProcessTone } from "../../lib/process-states";
import type { ProcessGraphRowInfo } from "../../lib/ipc/processes";
import { untitledName } from "../../lib/session-titles";
import { leftWhyLabel, leftWhySentence, pausedWord } from "../../lib/left-behind";
import { IconPause } from "../../components/icons-controls";
import type { PausedInfo } from "../../types/generated/PausedInfo";

/** The table's columns: Process, State, CPU, Memory, Ports, Age, Owner,
 * and the row's actions. The table is a container: Age and CPU's line
 * show once it's 56rem wide, Owner at 72rem (whatever the window and the
 * rail) — 0.3.2: at 1024 px the row's Stop… was cut off on the right. */
export const COLUMNS =
  "gap-2 grid-cols-[minmax(10rem,1fr)_8.5rem_3.5rem_4.75rem_4.5rem_7.5rem] @min-[56rem]:grid-cols-[minmax(12rem,1fr)_11rem_6rem_5rem_4.5rem_3.5rem_8rem] @min-[72rem]:gap-3 @min-[72rem]:grid-cols-[minmax(18rem,1fr)_11.5rem_7.5rem_6rem_6rem_4.5rem_12rem_9rem]";

/** The Age column and CPU's line: from a 56rem table. */
export const AGE_CELL = "hidden @min-[56rem]:block";

/** The Owner column: only in a wide table. */
export const OWNER_CELL = "hidden @min-[72rem]:block";

/** A state glyph's hue (D-117, AJ-E3610: a state is a neutral word, its
 * hue on its glyph, as a subagent's is; the accent never marks one). */
const TONE: Record<ProcessTone, string> = {
  neutral: "text-muted",
  live: "text-live",
  danger: "text-danger",
};

/** A state as an icon and a word, with what it means on hover (its
 * words too: a narrow table ends a long one with "…"). Every row says its
 * state, so no row's words are loud: the page's tallies say what needs
 * you, once. */
export function StateChip({ word, session = false, paused }: { word: string; session?: boolean; paused?: PausedInfo | null }): JSX.Element {
  // 0.5.5 J25: a session paused at its usage limit says so, never "Ended":
  // a calm word (it waits for its reset, nothing to do now). One with
  // commands still at work says that, as its row and its page do.
  const stopped = session && !word.startsWith("working") ? paused : null;
  const state = stopped ? { label: "Paused: out of usage", hint: `${pausedWord(stopped)}.`, Icon: IconPause, tone: "neutral" as const, level: 0 } : session ? sessionState(word) : processState(word);
  const Icon = state.Icon;
  return (
    <span className="inline-flex min-w-0 max-w-full items-center gap-1.5 text-meta font-medium text-ink-2" title={`${state.label}: ${state.hint}`} data-testid="process-state" data-state={stopped ? "paused" : word} data-level={state.level}>
      <Icon width={14} height={14} aria-hidden="true" className={`shrink-0 ${TONE[state.tone]}`} />
      <span className="truncate">{state.label}</span>
    </span>
  );
}

/** The last minute of CPU as a small line (the number beside it says it). */
export function CpuLine({ samples }: { samples: readonly number[] }): JSX.Element | null {
  if (samples.length < 2) return null;
  const width = 44;
  const height = 16;
  const top = Math.max(...samples, 5);
  const step = width / (samples.length - 1);
  const points = samples.map((value, at) => `${(at * step).toFixed(1)},${(height - 1 - (value / top) * (height - 3)).toFixed(1)}`).join(" ");
  return (
    <svg width={width} height={height} aria-hidden="true" focusable="false" className="shrink-0 text-live">
      <polyline points={points} fill="none" stroke="currentColor" strokeWidth={1.4} strokeLinejoin="round" strokeLinecap="round" />
    </svg>
  );
}

/** A session row's name: its title; the app's own processes, which its
 * sessions share, as "The app itself"; an untitled session by its folder
 * and when it started (the 0.2 walk, F5: three rows read "Untitled
 * session"). */
export function sessionTitle(row: ProcessGraphRowInfo, now = Date.now()): string {
  const session = row.session;
  if (!session) return "session";
  if (session.app_itself || session.shared_by > 0) return session.title || "The app itself";
  if (session.title) return session.title;
  // Its App is the row it sits under: its folder and when it started.
  if (session.started_ms != null) return untitledName({ folder: session.folder_name, startedMs: session.started_ms }, now);
  return session.folder_name ? `${session.folder_name} · no title yet` : "A session with no title yet";
}

/** "6 processes · 1.2 GB · 4 %". */
export function rollupWords(row: ProcessGraphRowInfo): string {
  const rollup = row.rollup;
  if (!rollup) return "";
  const parts = [`${rollup.processes} ${rollup.processes === 1 ? "process" : "processes"}`];
  if (rollup.rss_bytes > 0) parts.push(memorySize(rollup.rss_bytes));
  parts.push(cpuWords(rollup.cpu_pct));
  return parts.join(" · ");
}

function Chevron({ row, open, onToggle }: { row: ProcessGraphRowInfo; open: boolean; onToggle: () => void }): JSX.Element {
  if (!row.has_children) return <span className="inline-block w-5 shrink-0" aria-hidden="true" />;
  return (
    <button
      type="button"
      tabIndex={-1}
      onClick={(event) => {
        event.stopPropagation();
        onToggle();
      }}
      aria-label={open ? "Fold" : "Unfold"}
      className="inline-flex size-5 shrink-0 items-center justify-center rounded text-muted hover:bg-surface-3 hover:text-ink"
    >
      <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" className={`transition-transform ${open ? "rotate-90" : ""}`}>
        <path d="M3 1.5 6.5 5 3 8.5" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    </button>
  );
}

/** The first cell: indented, a chevron for what it holds, then the name
 * and its second line. */
export function NameCell({
  row,
  open,
  onToggle,
  onSubagent,
}: {
  row: ProcessGraphRowInfo;
  open: boolean;
  onToggle: () => void;
  /** AJ-E1520 (0.3): opens the subagent that probably started it (a
   * session's own Processes tab; elsewhere it is only said). */
  onSubagent?: (id: string) => void;
}): JSX.Element {
  const indent = { paddingLeft: `${Math.min(row.depth, 8) * 16}px` };
  if (row.kind === "program" && row.app) {
    const count = row.rollup?.processes ?? 1;
    return (
      <div role="gridcell" className="flex min-w-0 items-center gap-2" style={indent}>
        <Chevron row={row} open={open} onToggle={onToggle} />
        <span className="flex min-w-0 flex-col leading-tight">
          <span className="truncate text-body text-ink">{row.app.name}</span>
          <span className="truncate text-label text-muted">{count === 1 ? "1 process" : `${count} processes`}</span>
        </span>
      </div>
    );
  }
  if (row.app?.kind === "other") {
    const rollup = row.rollup;
    return (
      <div role="gridcell" aria-colspan={2} className="col-span-2 flex min-w-0 items-center gap-2" style={indent}>
        <Chevron row={row} open={open} onToggle={onToggle} />
        <IconComputer width={20} height={20} aria-hidden="true" className="shrink-0 text-muted" />
        <span className="shrink-0 text-body font-semibold text-ink">{row.app.name}</span>
        <span className="min-w-0 truncate text-meta text-muted">
          {rollup ? `${rollup.processes} processes · ${memorySize(rollup.rss_bytes)} · names and memory only` : ""}
        </span>
      </div>
    );
  }
  if (row.app) {
    return (
      <div role="gridcell" aria-colspan={2} className="col-span-2 flex min-w-0 items-center gap-2" style={indent}>
        <Chevron row={row} open={open} onToggle={onToggle} />
        {/* 0.5.6 finding 6: processes no session holds have no app icon. */}
        {row.app.kind === "outside" ? (
          <IconComputer width={20} height={20} aria-hidden="true" className="shrink-0 text-muted" />
        ) : (
          <AppIcon appId={row.app.ours ? OWN_APP_ID : row.app.app_id} appPid={row.app.pid} name={row.app.name} size={20} />
        )}
        <span className="shrink-0 text-body font-semibold text-ink">{row.app.name}</span>
        <span className="min-w-0 truncate text-meta text-muted">
          {row.app.kind === "outside" ? rollupWords(row) : `${row.app.sessions} ${row.app.sessions === 1 ? "session" : "sessions"} · ${rollupWords(row)}`}
        </span>
      </div>
    );
  }
  if (row.session) {
    const session = row.session;
    const shared = session.shared_by > 0;
    const itself = !shared && session.app_itself;
    const own = !shared && session.alive && (row.rollup?.processes ?? 0) === 0 ? "nothing of its own running" : rollupWords(row);
    // 0.5.5 J25: why what it left still runs, first: the news.
    const why = leftWhyLabel(session.left_why);
    const second = shared
      ? [`Shared by its ${session.shared_by} sessions`, rollupWords(row)].join(" · ")
      : itself
        ? // An AI app's own tree no session holds (D1 on rc29).
          ["Not in any session", rollupWords(row)].join(" · ")
        : // 0.5.6 finding 6: a group outside every session says how sure its tie is.
          [session.likely ?? null, why ? `Left behind: ${why}` : null, session.title ? session.folder_name : null, own].filter(Boolean).join(" · ");
    return (
      <div role="gridcell" className="flex min-w-0 items-center gap-2" style={indent}>
        <Chevron row={row} open={open} onToggle={onToggle} />
        <span className="flex min-w-0 flex-col leading-tight">
          <span className="truncate text-body font-medium text-ink" data-testid="process-session-title">{sessionTitle(row)}</span>
          <span className="truncate text-label text-muted" title={leftWhySentence(session.left_why, session.paused) ?? undefined} data-testid={why ? "process-left-why" : undefined} data-why={session.left_why ?? undefined}>
            {second}
          </span>
        </span>
      </div>
    );
  }
  const proc = row.process!;
  const zombie = row.state === "zombie";
  const second = zombie
    ? `Finished; only ${proc.waits_for_name ?? "its parent"}${proc.waits_for_pid ? ` (${proc.waits_for_pid})` : ""} can clear it`
    : // 0.3: the useful part first (what failed, what started it), the
      // guess at its role last: a narrow column cuts the end, not the news.
      // 0.5.6 finding 6: too big comes first of all.
      [proc.outsized, proc.failed, proc.subagent_title ? null : proc.label, roleWords(proc.role, proc.role_words, proc.role_sure)].filter(Boolean).join(" · ");
  const by = proc.subagent_title && proc.subagent_id ? { id: proc.subagent_id, words: `probably started by subagent ‘${proc.subagent_title}’` } : null;
  return (
    <div role="gridcell" className="flex min-w-0 items-center gap-2" style={indent}>
      <Chevron row={row} open={open} onToggle={onToggle} />
      <span className="flex min-w-0 flex-col leading-tight">
        <span className="truncate text-body text-ink" title={`PID ${proc.pid}`}>
          {proc.name}
        </span>
        <span className="flex min-w-0 items-baseline gap-1 text-label text-muted" title={zombie ? ZOMBIE_WORDS : [by?.words, second].filter(Boolean).join(" · ")}>
          {by &&
            (onSubagent ? (
              <button
                type="button"
                onClick={(event) => {
                  event.stopPropagation();
                  onSubagent(by.id);
                }}
                className="min-w-0 max-w-[60%] shrink truncate rounded text-accent-hi hover:underline"
                data-testid="process-subagent"
              >
                {by.words} ›
              </button>
            ) : (
              <span className="min-w-0 max-w-[60%] shrink truncate" data-testid="process-subagent">
                {by.words}
              </span>
            ))}
          {by && second && <span aria-hidden="true">·</span>}
          <span className="min-w-0 truncate">{second}</span>
        </span>
      </span>
    </div>
  );
}

/** The number cells after the state: CPU, memory, ports, age, whose. */
export function NumberCells({ row }: { row: ProcessGraphRowInfo }): JSX.Element {
  const proc = row.process;
  const age = proc?.age_ms ?? 0;
  const ended = row.state === "ended";
  return (
    <>
      <div role="gridcell" className="flex items-center gap-2 text-body tabular-nums text-ink">
        <span className="w-12 text-right">{row.kind === "app" || row.kind === "program" || ended ? "" : cpuWords(row.cpu_pct)}</span>
        {proc && !ended && (
          <span className="hidden @min-[56rem]:inline-flex">
            <CpuLine samples={proc.spark} />
          </span>
        )}
      </div>
      {ended ? (
        <div role="gridcell" className="text-right text-body tabular-nums text-muted" title={proc && proc.peak_rss > 0 ? "The most it used" : undefined}>
          {proc && proc.peak_rss > 0 ? memorySize(proc.peak_rss) : ""}
        </div>
      ) : (
        <div role="gridcell" className="text-right text-body tabular-nums text-ink" title={proc && proc.peak_rss > row.rss_bytes ? `At most ${memorySize(proc.peak_rss)}` : undefined}>
          {row.kind === "app" || (row.rss_bytes === 0 && row.state === "zombie") ? "" : row.rss_bytes > 0 ? memorySize(row.rss_bytes) : "—"}
        </div>
      )}
      <div role="gridcell" className="truncate pl-2 text-body tabular-nums text-ink">
        {row.kind === "process" ? portWords(row.ports) : ""}
      </div>
      <div role="gridcell" className={`${AGE_CELL} text-right text-body tabular-nums text-muted`} title={ended && age > 0 ? `Ran for ${ageWords(age)}` : undefined}>
        {proc && age > 0 ? ageWords(age) : ""}
      </div>
      <div role="gridcell" className={`${OWNER_CELL} truncate text-meta text-muted`} title={row.owner_words}>
        {row.kind === "app" ? "" : row.owner_words}
      </div>
    </>
  );
}
