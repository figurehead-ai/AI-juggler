/**
 * AJ-E1007 — Settings › Storage & retention: per Account, what AI
 * Juggler holds (Instances, history events, search index) and how big
 * the Provider's transcripts are (measured; AI Juggler never deletes
 * them), plus a retention policy — keep forever by default. A policy
 * never deletes on its own: "Review cleanup…" runs a dry run listing
 * every Instance it would remove and every one it keeps (and why), and
 * only that dry run can be applied.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { Button, Card } from "./primitives";
import { accountStorage, retentionApply, retentionPreview, retentionSet } from "../lib/ipc/session-history";
import { errorText } from "../lib/bridge";
import type { AccountStorageInfo } from "../types/generated/AccountStorageInfo";
import type { RetentionPreviewInfo } from "../types/generated/RetentionPreviewInfo";
import { CardTitle } from "./CardTitle";
import { byteSize } from "../lib/compact";
import { Picker, RowChip } from "./controls";
import { IconStorage } from "./icons-settings";
import { useFolderAppName } from "../lib/apps";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

const CHOICES: Array<{ value: string; label: string }> = [
  { value: "forever", label: "Forever" },
  { value: "365", label: "1 year" },
  { value: "180", label: "6 months" },
  { value: "90", label: "90 days" },
  { value: "30", label: "30 days" },
];

export function StorageRetentionCard(): JSX.Element {
  const folderAppName = useFolderAppName();
  const [rows, setRows] = useState<AccountStorageInfo[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [preview, setPreview] = useState<RetentionPreviewInfo | null>(null);
  const [status, setStatus] = useState("");
  const load = useCallback(() => {
    accountStorage()
      .then(setRows)
      .catch((cause) => setError(errorText(cause)));
  }, []);
  useEffect(load, [load]);
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-storage">
      <CardTitle>Storage &amp; retention</CardTitle>
      <p className="text-label text-muted">
        What AI Juggler keeps about each app's sessions. Picking a time removes nothing by itself: Review old records…
        shows what would go, and you confirm. Your tools' own transcripts are never touched.
      </p>
      {error && (
        <p role="alert" className="text-label text-ink">
          {error}
        </p>
      )}
      {rows?.length === 0 && <p className="text-label text-muted">No apps yet.</p>}
      <ul className="flex flex-col gap-2">
        {rows?.map((row) => (
          <li
            key={row.account_id}
            // 0.5.1 B3 (PAT-SURF-1): a row is a step of tone in its card, no outline.
            className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg bg-surface-2 px-3 py-2 text-label"
            data-testid="storage-row"
          >
            {/* AJ-E1558 (D-126): the row's chip, the accent's soft step once
                a retention is set. */}
            <RowChip icon={IconStorage} on={row.retention_days !== null} />
            <span className="min-w-0 flex-1 truncate text-body font-medium text-ink">{folderAppName(row.account_id, row.label)}</span>
            <span className="order-last w-full pl-[42px] text-muted" data-testid="storage-usage">
              {/* The 0.2 walk (F18): AI Juggler's own records, not the
                  sessions History lists from the tools' files. */}
              AI Juggler's records: {row.instances} {row.instances === 1 ? "session" : "sessions"} ·{" "}
              {row.history_events.toLocaleString("en-US")} status changes · {row.index_lines.toLocaleString()} search-index lines. Your
              tool's transcripts: {byteSize(row.transcript_bytes)}, never removed.
            </span>
            <div className="flex items-center gap-1.5 text-muted">
              Keep records for
              <Picker choice
                size="sm"
                value={row.retention_days === null ? "forever" : String(row.retention_days)}
                onChange={(value) => {
                  const days = value === "forever" ? null : Number(value);
                  void retentionSet(row.account_id, days)
                    .then(load)
                    .catch((cause) => setError(errorText(cause)));
                }}
                ariaLabel={`Retention for ${folderAppName(row.account_id, row.label)}`}
                testId="storage-retention"
                options={CHOICES}
              />
            </div>
            {/* The kit's secondary (a fill, no stroke), as every other row action. */}
            <Button
              size="sm"
              variant="secondary"
              disabled={row.retention_days === null}
              onClick={() =>
                void retentionPreview(row.account_id)
                  .then(setPreview)
                  .catch((cause) => setError(errorText(cause)))
              }
              data-testid="storage-review"
              title={row.retention_days === null ? "Pick how long to keep records first." : undefined}
            >
              Review old records…
            </Button>
          </li>
        ))}
      </ul>
      <p className="sr-only" aria-live="polite">
        {status}
      </p>
      {preview && (
        <RetentionDryRun
          preview={preview}
          label={folderAppName(preview.account_id, rows?.find((row) => row.account_id === preview.account_id)?.label ?? "")}
          onClose={(deleted) => {
            setPreview(null);
            if (deleted !== null) {
              setStatus(`Removed AI Juggler's records for ${deleted} ${deleted === 1 ? "session" : "sessions"}.`);
              load();
            }
          }}
        />
      )}
    </Card>
  );
}

function RetentionDryRun({
  preview,
  label,
  onClose,
}: {
  preview: RetentionPreviewInfo;
  label: string;
  onClose: (deleted: number | null) => void;
}): JSX.Element {
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);
  const n = preview.deletes.length;
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="dry-run-title"
        data-testid="retention-dry-run"
        className="w-full max-w-lg rounded-xl border border-hairline bg-surface shadow-card"
        headerClassName="px-5 pt-5"
        bodyClassName="flex flex-col gap-3 px-5 pt-3 pb-3"
        footerClassName="px-5 pt-3 pb-5"
        header={
          <h3 id="dry-run-title" className="type-section">
            Old records — {label}, inactive for {preview.retention_days}+ days
          </h3>
        }
        footer={
          <div className="flex justify-end gap-2">
            <Button size="sm" variant="ghost" autoFocus onClick={() => onClose(null)}>
              Cancel
            </Button>
            {preview.token && (
              <Button
                size="sm"
                variant="danger"
                onClick={() =>
                  void retentionApply(preview.account_id, preview.token!)
                    .then((deleted) => onClose(deleted))
                    .catch((cause) => setError(errorText(cause)))
                }
                data-testid="dry-run-apply"
              >
                Remove {n} {n === 1 ? "session's" : "sessions'"} records
              </Button>
            )}
          </div>
        }
      >
        {n === 0 ? (
          <p className="text-label text-ink" data-testid="dry-run-nothing">
            Nothing to remove: no ended session has been inactive for {preview.retention_days} days.
          </p>
        ) : (
          <div className="text-label text-ink">
            <p className="font-medium">
              Would permanently remove AI Juggler's records for {n} {n === 1 ? "session" : "sessions"}:
            </p>
            <ul className="ml-4 list-disc" data-testid="dry-run-deletes">
              {preview.deletes.map((row) => (
                <li key={row.session_id}>
                  {row.project ?? "No project"} · last active {new Date(row.last_active_ms).toLocaleDateString()}{" "}
                  <span className="font-mono text-label text-muted">{row.session_id}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
        {preview.kept.length > 0 && (
          <div className="text-label text-muted">
            <p className="font-medium text-ink">Old enough, but kept:</p>
            <ul className="ml-4 list-disc" data-testid="dry-run-kept">
              {preview.kept.map((row) => (
                <li key={row.session_id}>
                  {row.project ?? "No project"} — {row.kept_because}{" "}
                  <span className="font-mono text-label">{row.session_id}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
        {preview.keeps.length > 0 && <p className="text-label text-muted">Always kept: {preview.keeps.join(" · ")}.</p>}
        {error && (
          <p role="alert" className="text-label text-ink">
            {error}
          </p>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
