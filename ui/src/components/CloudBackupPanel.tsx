/**
 * AJ-E1205 — Cloud backup inside Account & Cloud, once it's on and the
 * recovery code is saved: when the last backup ran (or why it failed),
 * the schedule (off / daily / weekly), Back up now, and Restore from
 * Cloud…. Restoring lists the account's backups, asks for the recovery
 * code when this Mac doesn't have the key, then hands the verified plan
 * to Backup & restore's dialog, so a cloud restore is confirmed exactly
 * like a local one.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { cloudBackupList, cloudBackupNow, cloudBackupPrepareRestore, cloudBackupSetSchedule, cloudBackupStatus } from "../lib/ipc/cloud-backup";
import { errorText } from "../lib/bridge";
import { vaultStatus } from "../lib/ipc/vault";
import type { CloudBackupInfo } from "../types/generated/CloudBackupInfo";
import type { CloudBackupStatusInfo } from "../types/generated/CloudBackupStatusInfo";
import { byteSize } from "../lib/compact";
import { Picker, PickRow, RowChip } from "./controls";
import { Button } from "./primitives";
import { WindowedList } from "./WindowedList";
import { useWindowedPages, type PageRequest } from "../lib/paged";
import { IconCloud, IconClock } from "./icons-menu";
import { THIS_MACHINE_IN_TEXT } from "../lib/machine-words";

function ago(ms: number): string {
  const minutes = Math.max(0, Math.round((Date.now() - ms) / 60_000));
  if (minutes < 1) return "just now";
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 48) return `${hours} h ago`;
  return `${Math.round(hours / 24)} days ago`;
}

export function CloudBackupPanel(): JSX.Element | null {
  const [status, setStatus] = useState<CloudBackupStatusInfo | null>(null);
  const [busy, setBusy] = useState<"uploading" | "opening" | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Restore from Cloud…'s list is open (its read counted, for a fresh one each time).
  const [opened, setOpened] = useState(0);
  const [listOpen, setListOpen] = useState(false);
  const [needsCode, setNeedsCode] = useState(false);
  const [code, setCode] = useState("");
  useEffect(() => {
    void cloudBackupStatus().then(setStatus);
    void vaultStatus().then((vault) => setNeedsCode(!vault.has_key));
  }, []);
  if (!status || !status.enabled || !status.code_saved) return null;
  const backUp = async () => {
    setBusy("uploading");
    setError(null);
    try {
      await cloudBackupNow();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(null);
      setStatus(await cloudBackupStatus());
    }
  };
  const openList = () => {
    setError(null);
    setOpened((n) => n + 1);
    setListOpen(true);
  };
  const restore = async (row: CloudBackupInfo) => {
    setBusy("opening");
    setError(null);
    try {
      const plan = await cloudBackupPrepareRestore(row.id, needsCode ? code : null);
      setListOpen(false);
      // The same confirm step as a local restore (Backup & restore).
      window.dispatchEvent(new CustomEvent("aij:restore-plan", { detail: plan }));
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(null);
    }
  };
  const last = status.last;
  // AJ-E3619 rank 17 (D-126 batch 3): an inset area by its tone, no
  // outline (PAT-SURF-1, CRD-2); a row with its icon chip, the last
  // backup as its line and its two actions (the kit's buttons, not
  // hand-made ones); the schedule a PickRow with the size note as help.
  return (
    <section aria-labelledby="cloud-backup-title" className="flex flex-col gap-0.5 rounded-xl bg-surface-2 p-1.5" data-testid="cloud-backup-panel">
      <div className="flex flex-wrap items-center gap-3 rounded-[10px] px-3 py-[9px]">
        <RowChip icon={IconCloud} on={last?.ok === true} />
        <span className="flex min-w-0 flex-1 flex-col">
          <span id="cloud-backup-title" className="text-body font-medium text-ink">
            Cloud backup
          </span>
          <span className="text-meta text-muted" aria-live="polite" data-testid="cloud-backup-last">
            {busy === "uploading"
              ? "Backing up… (encrypting on this computer, then uploading)"
              : last
                ? last.ok
                  ? `Last backup ${ago(last.at_ms)}${last.size_bytes ? ` · ${byteSize(last.size_bytes)}` : ""}`
                  : `The last backup didn't finish (${ago(last.at_ms)}): ${last.error ?? "unknown reason"}. Nothing on this computer was changed.`
                : "No backup yet."}
          </span>
        </span>
        <Button size="sm" variant="ghost" disabled={busy !== null} onClick={openList} data-testid="cloud-backup-restore">
          Restore from Cloud…
        </Button>
        <Button size="sm" variant="secondary" disabled={busy !== null} onClick={() => void backUp()} data-testid="cloud-backup-now">
          Back up now
        </Button>
      </div>
      <PickRow icon={IconClock} on={status.schedule !== "off"}>
        <span>Back up</span>
        <Picker choice
          size="sm"
          value={status.schedule}
          onChange={(value) => void cloudBackupSetSchedule(value).then(setStatus)}
          ariaLabel="Cloud backup schedule"
          testId="cloud-backup-schedule"
          options={[
            { value: "weekly", label: "every week" },
            { value: "daily", label: "every day" },
            { value: "off", label: "only when I ask" },
          ]}
        />
        <span className="basis-full text-meta text-muted">Up to {byteSize(status.limit_bytes)} each. Figurehead keeps a limited number, so don't rely on an old one being there.</span>
      </PickRow>
      {error && (
        <p role="alert" className="text-ink" data-testid="cloud-backup-error">
          {error}
        </p>
      )}
      {listOpen && <CloudBackupList read={opened} busy={busy} needsCode={needsCode} code={code} onCode={setCode} onRestore={(row) => void restore(row)} />}
    </section>
  );
}

/** Restore from Cloud…'s list: a page of backups at a time, the rows in
 * view drawn (0.5.5 J20, U8). `read` names this opening (a fresh read). */
function CloudBackupList({ read, busy, needsCode, code, onCode, onRestore }: { read: number; busy: string | null; needsCode: boolean; code: string; onCode: (code: string) => void; onRestore: (row: CloudBackupInfo) => void }): JSX.Element {
  const fetchPage = useCallback((request: PageRequest) => cloudBackupList(request), []);
  const list = useWindowedPages<CloudBackupInfo>(`cloud-backups:${read}`, fetchPage, { pageSize: 50, keyOf: (row) => row.id });
  return (
    <div className="flex flex-col gap-1.5 border-t border-hairline pt-2" data-testid="cloud-backup-list">
      {needsCode && list.items.length > 0 && (
        <label className="flex flex-col gap-1 text-ink">
          Enter your recovery code to open your backups on {THIS_MACHINE_IN_TEXT}.
          <input autoCorrect="off" autoCapitalize="off"
            value={code}
            onChange={(event) => onCode(event.target.value)}
            className="rounded border border-hairline bg-canvas px-2 py-1 font-mono text-label text-ink"
            aria-label="Recovery code"
            data-testid="cloud-backup-code"
            autoComplete="off"
            spellCheck={false}
          />
        </label>
      )}
      <WindowedList
        list={list}
        keyOf={(row) => row.id}
        label="Cloud backups"
        empty={<p className="text-ink-2">No backups on Figurehead yet.</p>}
        rowHeight={30}
        maxHeight="min(20rem, 50vh)"
        bare
        testId="cloud-backup-rows"
        renderRow={(row) => (
          <div className="flex items-center gap-2 pb-1" data-testid="cloud-backup-row">
            <span className="min-w-0 flex-1 truncate text-ink">
              {new Date(row.created_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}
              <span className="text-muted">
                {" "}
                · {byteSize(row.size_bytes)} · {row.this_mac ? "this computer" : (row.label ?? "another computer")}
              </span>
            </span>
            <button
              type="button"
              disabled={busy !== null || (needsCode && code.trim().length < 20)}
              onClick={() => onRestore(row)}
              className="rounded border border-hairline px-2 py-0.5 text-label text-ink disabled:text-muted"
              data-testid="cloud-backup-pick"
            >
              {busy === "opening" ? "Opening…" : "Restore…"}
            </button>
          </div>
        )}
      />
    </div>
  );
}
