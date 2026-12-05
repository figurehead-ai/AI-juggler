/**
 * AJ-E2404 — the Processes page: every app, session and process on this
 * Mac that AI Juggler started or sees in a session another app runs, what
 * needs you first. It replaces Cleanup (its Needs attention view is what
 * was left behind); the top bar's count and This Mac lead here.
 *
 * On a wide window the automatic cleanup sits beside the table; below it
 * on a narrow one.
 */
import { useEffect, useState, type JSX } from "react";
import { Page } from "../../components/Page";
import { Button } from "../../components/primitives";
import { processesCounts, processesSnapshot, onProcessesChanged, type ProcessCountsInfo } from "../../lib/ipc/processes";
import { RemoteCleanup } from "../../components/RemoteCleanup";
import { BackupsCleanupRow } from "../../components/switch/MovesBackups";
import { RulesPanel } from "./RulesPanel";
import { ProcessesView } from "./ProcessesView";
import type { Choice, ViewId } from "./Toolbar";
import { levelTone, type AttentionLevel } from "../../lib/attention";
import { processState } from "../../lib/process-states";

/** A figure and what it counts. D-117 (AJ-E3610): figures in ink; only
 * a count at L2 or L3 that isn't zero is loud, once, on its label (its
 * level's mark and words); left behind is a note (L1), plain. */
function Tally({ value, label, level, testId }: { value: number; label: string; level: AttentionLevel; testId: string }): JSX.Element {
  const loud = value > 0 && level >= 2;
  return (
    <div className="flex min-w-[9rem] flex-col gap-0.5 rounded-card border border-frame bg-surface px-4 py-3" data-testid={testId} data-level={value > 0 ? level : 0}>
      <span className={`text-stat tabular-nums ${value === 0 ? "text-muted" : "text-ink"}`}>{value.toLocaleString("en-US")}</span>
      <span className={`flex items-center gap-1.5 text-meta ${loud ? `font-medium ${levelTone(level).text}` : "text-muted"}`}>
        {loud && <span aria-hidden="true" className="level-mark" data-level={level} />}
        {label}
      </span>
    </div>
  );
}

export function useProcessCounts(): ProcessCountsInfo | null {
  const [counts, setCounts] = useState<ProcessCountsInfo | null>(null);
  useEffect(() => {
    let alive = true;
    const read = () => void processesCounts().then((next) => alive && setCounts(next), () => undefined);
    read();
    const stop = onProcessesChanged((next) => alive && setCounts(next));
    return () => {
      alive = false;
      stop();
    };
  }, []);
  return counts;
}

export function ProcessesScreen({
  view,
  onOpenSession,
  onOpenConversation,
  accounts,
  projects,
}: {
  /** 0.4.2: the view a link named ("to clean up": Needs attention). */
  view?: ViewId;
  onOpenSession?: (id: string) => void;
  onOpenConversation?: (accountId: string, id: string) => void;
  accounts?: Choice[];
  projects?: Choice[];
}): JSX.Element {
  const counts = useProcessCounts();
  const [saved, setSaved] = useState<string | null>(null);
  const exportSnapshot = async () => {
    const snapshot = await processesSnapshot();
    const blob = new Blob([snapshot.json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = snapshot.file_name;
    anchor.click();
    URL.revokeObjectURL(url);
    setSaved(snapshot.file_name);
  };
  return (
    <Page
      title="Processes"
      subtitle="What your sessions and apps run, what they started, and what they left behind."
      actions={
        <Button variant="secondary" onClick={() => void exportSnapshot()} data-testid="processes-export" title="Names and hashed command lines only">
          Export snapshot
        </Button>
      }
      testId="processes-page"
    >
      {saved && (
        <p className="text-meta text-ink-2" role="status">
          Saved {saved}: names and hashed command lines only.
        </p>
      )}
      <div className="flex flex-wrap gap-3" data-testid="processes-tallies">
        <Tally value={counts?.to_clean ?? 0} label="to clean up" level={processState("left_behind").level} testId="tally-clean" />
        {/* 0.5.5 J25: what paused sessions keep for their work, apart from
            what to clean up, calm (nothing to do until their reset). */}
        {(counts?.paused ?? 0) > 0 && <Tally value={counts?.paused ?? 0} label={`kept for ${counts?.paused_sessions === 1 ? "1 paused session" : `${counts?.paused_sessions ?? 0} paused sessions`} (out of usage)`} level={0} testId="tally-paused" />}
        <Tally value={counts?.didnt_stop ?? 0} label="didn't stop" level={processState("didnt_stop").level} testId="tally-didnt-stop" />
        <Tally value={counts?.zombies ?? 0} label="waiting for their parent" level={0} testId="tally-zombies" />
        <Tally value={counts?.processes ?? 0} label={`running in ${counts?.sessions ?? 0} sessions`} level={0} testId="tally-running" />
      </div>
      {/* AJ-E2325: the move backups the top bar's count includes. */}
      <BackupsCleanupRow />
      <ProcessesView view={view} onOpenSession={onOpenSession} onOpenConversation={onOpenConversation} accounts={accounts} projects={projects} />
      <RulesPanel />
      {/* AJ-E707: what a paired Mac left behind, cleaned there (shows only
          with a paired Mac). */}
      <RemoteCleanup />
    </Page>
  );
}
