/**
 * AJ-E1009 — Settings › Backup & restore. One file you can carry to a new
 * Mac (ADR-0016): AI Juggler's records, Launch settings, history,
 * lineage and parked packs, never sign-ins or this Mac's Fleet
 * identity. Export shows progress as it goes and ends by saying what it
 * wrote and what it withheld. Restore checks every file first and says
 * what it will do, including when the backup comes from another Mac
 * (its data, never its identity). Failures name the file and the reason.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { Button } from "./primitives";
import { Alert } from "./Alert";
import { Fact, FactPanel } from "./FactPanel";
import { LogoTile } from "./ToolLogo";
import { IconArchive, IconReplay } from "./icons-actions";
import { IconCheck } from "./icons-controls";
import { SettingRow } from "../screens/settings/parts";
import { backupExport, backupRestore, backupVerify, onBackupProgress, pickBackupDestination, pickBackupFile } from "../lib/ipc/backup";
import { errorText } from "../lib/bridge";
import type { BackupExportInfo } from "../types/generated/BackupExportInfo";
import type { RestorePlanInfo } from "../types/generated/RestorePlanInfo";
import type { RestoreResultInfo } from "../types/generated/RestoreResultInfo";
import { byteSize } from "../lib/compact";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

type Phase =
  | { kind: "idle" }
  | { kind: "exporting"; done: number; total: number }
  | { kind: "exported"; info: BackupExportInfo }
  | { kind: "verifying"; path: string }
  | { kind: "plan"; plan: RestorePlanInfo }
  | { kind: "restoring"; plan: RestorePlanInfo }
  | { kind: "restored"; result: RestoreResultInfo }
  | { kind: "failed"; title: string; message: string };

const COUNT_WORDS: Record<string, string> = {
  accounts: "apps",
  launch_settings: "Launch settings",
  projects: "projects",
  instances: "Sessions",
  history_events: "history events",
  switch_edges: "switches",
  epochs: "lineage steps",
};

function countLine(counts: Record<string, number>): string {
  return Object.entries(counts)
    .map(([key, value]) => `${value.toLocaleString()} ${COUNT_WORDS[key] ?? key}`)
    .join(" · ");
}

export function BackupRestoreCard(): JSX.Element {
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });
  const restoreRef = useRef<HTMLButtonElement | null>(null);
  useEffect(
    () =>
      onBackupProgress((done, total) =>
        setPhase((now) => (now.kind === "exporting" ? { kind: "exporting", done, total } : now)),
      ),
    [],
  );
  // AJ-E1205: a Cloud restore lands here, in the same confirm step.
  useEffect(() => {
    const onPlan = (event: Event) => {
      const plan = (event as CustomEvent<RestorePlanInfo>).detail;
      if (plan) setPhase({ kind: "plan", plan });
    };
    window.addEventListener("aij:restore-plan", onPlan);
    return () => window.removeEventListener("aij:restore-plan", onPlan);
  }, []);
  useEffect(() => {
    if (phase.kind !== "plan") return;
    restoreRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") setPhase({ kind: "idle" });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [phase.kind]);

  const exportNow = async () => {
    const dest = await pickBackupDestination();
    if (!dest) return;
    setPhase({ kind: "exporting", done: 0, total: 0 });
    try {
      setPhase({ kind: "exported", info: await backupExport(dest) });
    } catch (cause) {
      setPhase({ kind: "failed", title: "The backup was not written", message: errorText(cause) });
    }
  };
  const verify = async () => {
    const path = await pickBackupFile();
    if (!path) return;
    setPhase({ kind: "verifying", path });
    try {
      setPhase({ kind: "plan", plan: await backupVerify(path) });
    } catch (cause) {
      setPhase({ kind: "failed", title: "Nothing was restored", message: errorText(cause) });
    }
  };
  const restore = async (plan: RestorePlanInfo) => {
    setPhase({ kind: "restoring", plan });
    try {
      setPhase({ kind: "restored", result: await backupRestore(plan.path, plan.token) });
    } catch (cause) {
      setPhase({ kind: "failed", title: "The restore did not finish", message: errorText(cause) });
    }
  };
  const busy = phase.kind === "exporting" || phase.kind === "verifying" || phase.kind === "restoring";
  const percent = phase.kind === "exporting" && phase.total > 0 ? Math.floor((phase.done / phase.total) * 100) : 0;

  // AJ-E3619 rank 17 (D-126 batch 3): the pane's own rows (PaneSection
  // without its card, so no card in a card and no second title, CRD-2):
  // Back up and Restore each a row with its icon, one line of what it
  // does and its one action (the kit's filled secondary); progress and
  // outcomes under their row; a failure a broken Alert (ALR-1). The
  // restore confirm is the compact confirm: icon tile, what it brings
  // back and what it replaces on the "What happens" panel.
  return (
    <>
      <SettingRow
        icon={IconArchive}
        title="Back up now"
        description="One file of AI Juggler's records, launch settings and history. Never your sign-ins; it stays on your disk."
        testId="settings-backup"
        control={
          <Button size="sm" variant="secondary" disabled={busy} onClick={() => void exportNow()} data-testid="backup-export">
            Back up…
          </Button>
        }
      >
        <div aria-live="polite" data-testid="backup-status">
          {phase.kind === "exporting" && (
            <div className="mt-1.5 flex flex-col gap-1">
              <span className="text-meta text-ink">Writing the backup… {percent}%</span>
              <div role="progressbar" aria-label="Backup progress" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent} className="h-1.5 w-full overflow-hidden rounded-full bg-surface-3">
                <div className="h-full rounded-full bg-accent-fill" style={{ width: `${percent}%` }} />
              </div>
            </div>
          )}
          {phase.kind === "exported" && (
            <div className="mt-1 flex flex-col gap-0.5 text-meta" data-testid="backup-done">
              <span className="text-ink">
                <IconCheck aria-hidden="true" width={13} height={13} strokeWidth={2.5} className="mr-1 inline align-[-1px] text-success" />
                Backed up: {byteSize(phase.info.bytes)}, every file checksummed.
              </span>
              <span className="break-all font-mono text-label text-muted">{phase.info.path}</span>
              <span className="text-ink-2">{countLine(phase.info.manifest.counts)}</span>
              {phase.info.manifest.withheld.length > 0 && <span className="text-ink-2">Withheld (re-enter after a restore): {phase.info.manifest.withheld.join("; ")}</span>}
            </div>
          )}
        </div>
      </SettingRow>
      <SettingRow
        icon={IconReplay}
        title="Restore from a backup"
        description="Checks every file first, then shows what it brings back and what it replaces."
        control={
          <Button size="sm" variant="secondary" disabled={busy} onClick={() => void verify()} data-testid="backup-restore">
            Restore…
          </Button>
        }
      >
        {phase.kind === "verifying" && <span className="text-meta text-ink-2">Checking every file in the backup…</span>}
        {phase.kind === "restoring" && <span className="text-meta text-ink-2">Restoring…</span>}
        {phase.kind === "restored" && (
          <div className="mt-1 flex flex-col gap-0.5 text-meta text-ink" data-testid="restore-done">
            <span>Restored: {countLine(phase.result.counts)}, matching the backup.</span>
            <ul className="ml-4 list-disc text-ink-2">
              {phase.result.next_steps.map((step) => (
                <li key={step}>{step}</li>
              ))}
            </ul>
          </div>
        )}
      </SettingRow>
      {phase.kind === "failed" && (
        <li className="px-1.5 pb-1.5">
          <Alert level="broken" title={`${phase.title}.`} testId="backup-failed">
            <span className="break-all">{phase.message}</span>
          </Alert>
        </li>
      )}

      {(phase.kind === "plan" || phase.kind === "restoring") && (
        <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
          <DialogFrame
            role="alertdialog"
            aria-modal="true"
            aria-labelledby="restore-title"
            aria-describedby="restore-notes"
            data-testid="restore-plan"
            size="M"
            className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
            headerClassName="px-5 pt-5 pb-1"
            bodyClassName="flex flex-col gap-3 px-5 pt-3 pb-4"
            footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
            header={
              <div className="flex items-start gap-3">
                <LogoTile icon={IconReplay} size={40} />
                <div className="flex min-w-0 flex-col">
                  <h3 id="restore-title" className="type-section">
                    Restore this backup?
                  </h3>
                  <p className="type-help mt-0.5">
                    Made {new Date(phase.plan.manifest.created_at_ms).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })} on {phase.plan.manifest.origin.label} · every file checked
                  </p>
                </div>
              </div>
            }
            footer={
              <>
                <Button variant="ghost" disabled={phase.kind === "restoring"} onClick={() => setPhase({ kind: "idle" })}>
                  Cancel
                </Button>
                <Button ref={restoreRef} variant="primary" disabled={phase.kind === "restoring"} onClick={() => void restore(phase.plan)} data-testid="restore-go">
                  {phase.kind === "restoring" ? "Restoring…" : "Restore it"}
                </Button>
              </>
            }
          >
            {phase.plan.other_machine && (
              <Alert level="needs-you" title={`From ${phase.plan.manifest.origin.label}.`} testId="restore-other-machine" data-level={2}>
                It carries that computer's data, never its identity. This computer keeps its own and must pair again with your other computers.
              </Alert>
            )}
            <FactPanel label="What happens">
              <Fact icon={IconReplay} label="Brings back">
                {countLine(phase.plan.manifest.counts)}
              </Fact>
              <Fact icon={IconArchive} label="Replaces">
                AI Juggler's data on this computer; what's here now is kept beside it
              </Fact>
            </FactPanel>
            <ul id="restore-notes" className="ml-4 list-disc text-meta text-ink-2" data-testid="restore-notes">
              {phase.plan.notes
                .filter((note) => !note.includes("never its identity") && !note.startsWith("Restoring replaces"))
                .map((note) => (
                  <li key={note}>{note}</li>
                ))}
            </ul>
          </DialogFrame>
        </DialogOverlay>
      )}
    </>
  );
}
