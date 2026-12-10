/**
 * AJ-E1517 — Settings › General, under About & updates: Report a bug (the
 * sheet, AJ-E2911) and Export diagnostics. The diagnostics are shown first,
 * file by file, exactly as they'll be saved — scrubbed on this Mac, with
 * the settings left out named — and only then saved where the user picks.
 */
import { useState, type JSX } from "react";
import { Button } from "./primitives";
import { SettingRow } from "../screens/settings/parts";
import { IconShield } from "./icons";
import { IconArchive } from "./icons-actions";
import { IconBug } from "./icons-settings";
import { Status } from "./SettingsSections";
import { errorText } from "../lib/bridge";
import {
  appDiagnosticsExport,
  appDiagnosticsPreview,
  pickDiagnosticsDestination,
  type DiagnosticsPreviewInfo,
} from "../lib/ipc/app";
import { openReportBug } from "../lib/report-bug";
import { byteSize } from "../lib/compact";
import { Disclosure } from "./controls";
import { commandTimings, slowCalls, SLOW_MS, type CommandTiming, type SlowCall } from "../lib/ipc/timing";
import { THIS_MACHINE_IN_TEXT } from "../lib/machine-words";

const bytesOf = (text: string) => new TextEncoder().encode(text).length;

export function DiagnosticsCard(): JSX.Element {
  const [preview, setPreview] = useState<DiagnosticsPreviewInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const run = async (step: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await step();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };
  const show = () =>
    run(async () => {
      setStatus(null);
      setPreview(await appDiagnosticsPreview());
    });
  const save = (shown: DiagnosticsPreviewInfo) =>
    run(async () => {
      const dest = await pickDiagnosticsDestination(shown.file_name);
      if (!dest) return;
      const saved = await appDiagnosticsExport(shown.id, dest);
      setPreview(null);
      setStatus(`Saved to ${saved.path} (${byteSize(saved.bytes)}). Attach it to your report.`);
    });
  // AJ-E3619 rank 17 (D-126 batch 3): the pane's own rows (no card in a
  // card, no second title): Report a bug and Export diagnostics each a row
  // with its icon, one line and its action; the paragraph split between
  // them. The zip's contents open under the Export row on the inset tone,
  // each file closed until asked for (no raw JSON on the page), what was
  // left out as a note, and the preview's own Cancel and Save at its foot.
  return (
    <>
      <SettingRow
        icon={IconBug}
        title="Report a bug"
        description="Opens a public GitHub issue, filled with only the parts you pick and read first."
        control={
          <Button size="sm" variant="secondary" onClick={() => openReportBug()} data-testid="report-bug-open">
            Report a bug…
          </Button>
        }
      />
      <SettingRow
        icon={IconArchive}
        title="Export diagnostics"
        description={`Versions, settings, crash reports and AI Juggler's logs, with your name, paths and keys removed on ${THIS_MACHINE_IN_TEXT}. Never transcripts, terminal output or sign-ins.`}
        testId="settings-diagnostics"
        control={
          <Button size="sm" variant="secondary" onClick={() => void show()} disabled={busy || preview !== null} data-testid="diagnostics-show">
            Export…
          </Button>
        }
      >
        <Status status={status} error={error} />
      </SettingRow>
      {preview && (
        <li className="px-3 pb-2 pl-[54px]">
          <section
            className="flex flex-col gap-2 rounded-xl bg-surface-2 p-3"
            aria-labelledby="diagnostics-title"
            data-testid="diagnostics-preview"
            onKeyDown={(event) => {
              if (event.key === "Escape") setPreview(null);
            }}
          >
            <h4 id="diagnostics-title" className="section-label">
              What the zip holds
            </h4>
            <ul className="flex flex-col gap-1">
              {preview.files.map((file) => (
                <li key={file.name} data-testid="diagnostics-file">
                  <Disclosure
                    summary={
                      <span>
                        <span className="font-mono text-ink">{file.name}</span>
                        <span className="text-muted"> · {file.about} · {byteSize(bytesOf(file.text))}</span>
                      </span>
                    }
                  >
                    <pre className="mt-1 max-h-56 overflow-auto whitespace-pre-wrap break-all rounded-lg bg-surface p-2 font-mono text-label text-ink" aria-label={`${file.name} (read-only)`} tabIndex={0}>
                      {file.text}
                    </pre>
                  </Disclosure>
                </li>
              ))}
            </ul>
            {preview.left_out.length > 0 && (
              <p className="flex items-start gap-1.5 text-meta text-ink-2" data-testid="diagnostics-left-out">
                <IconShield aria-hidden="true" width={14} height={14} className="mt-0.5 shrink-0 text-success" />
                Left out: {preview.left_out.length} {preview.left_out.length === 1 ? "setting" : "settings"} that hold tokens, addresses or paths.
              </p>
            )}
            <div className="flex flex-wrap justify-end gap-2">
              <Button size="sm" variant="ghost" onClick={() => setPreview(null)} data-testid="diagnostics-cancel">
                Cancel
              </Button>
              <Button size="sm" variant="secondary" onClick={() => void save(preview)} disabled={busy} data-testid="diagnostics-save">
                Save the zip…
              </Button>
            </div>
          </section>
          </li>
      )}
      <li className="px-3 py-2">
        <ResponseTimes />
      </li>
    </>
  );
}


/** 0.3.2: how long the backend took, this run (`lib/ipc/timing`). Read
 * when opened, so it costs nothing while closed. */
function ResponseTimes(): JSX.Element {
  const [rows, setRows] = useState<CommandTiming[]>([]);
  const [slow, setSlow] = useState<SlowCall[]>([]);
  const read = () => (setRows(commandTimings().slice(0, 12)), setSlow(slowCalls().slice(0, 8)));
  return (
    <Disclosure summary="How fast AI Juggler answers" testId="diagnostics-timings" onToggle={(open) => open && read()}>
      <div className="mt-2 flex flex-col gap-2 text-label">
        <p className="text-ink-2">
          Since AI Juggler opened: how long each of its internal requests took, slowest and latest. Anything over {SLOW_MS} ms is listed as
          slow. Names and times only.
        </p>
        {rows.length === 0 ? (
          <p className="text-ink-2">No calls yet.</p>
        ) : (
          <table className="w-full text-left tabular-nums" data-testid="diagnostics-timings-table">
            <thead className="text-muted">
              <tr>
                <th className="py-1 font-medium">Call</th>
                <th className="py-1 text-right font-medium">Calls</th>
                <th className="py-1 text-right font-medium">Slowest</th>
                <th className="py-1 text-right font-medium">Latest</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={row.command} className="border-t border-hairline">
                  <td className="py-1 font-mono text-ink">{row.command}</td>
                  <td className="py-1 text-right text-ink">{row.calls}</td>
                  {/* AJ-E3612 (COL-4): a slow time is a figure, set apart by
                      weight; the Slow line under the table says it in words. */}
                  <td className={"py-1 text-right text-ink " + (row.slowestMs >= SLOW_MS ? "font-semibold" : "")}>{ms(row.slowestMs)}</td>
                  <td className="py-1 text-right text-ink">{ms(row.lastMs)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {slow.length > 0 && (
          <p className="text-ink-2" data-testid="diagnostics-slow">
            Slow: {slow.map((call) => `${call.command} ${ms(call.ms)}`).join(" · ")}
          </p>
        )}
        <Button size="sm" variant="ghost" className="w-fit" onClick={read}>
          Refresh
        </Button>
      </div>
    </Disclosure>
  );
}

function ms(value: number): string {
  return value >= 1000 ? `${(value / 1000).toFixed(1)} s` : `${Math.round(value)} ms`;
}
