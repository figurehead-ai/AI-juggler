/**
 * 0.5.6 finding 6 — This Mac's "Too big" list: the processes over 10 GB
 * (or 15% of this Mac's memory), or several cores busy for ten minutes,
 * whoever started them. Each says how big, where it runs (its session, or
 * the session it is likely from and how sure that is), and whether it
 * counts in "to clean up"; Clean up opens Needs attention, where each one's
 * Stop is (the user's click, checked). The backend says the words; this
 * list only lays them out, biggest first, at most the backend's twenty.
 */
import type { JSX } from "react";
import { Button } from "./primitives";
import { bytesWords } from "../lib/machine";
import { cpuWords } from "./this-mac-parts";
import type { OutsizedInfo } from "../types/generated/OutsizedInfo";

/** One outsized process: its name and what it uses, then why and where. */
function OutsizedRow({ row }: { row: OutsizedInfo }): JSX.Element {
  // Not counted: kept, or nothing AI Juggler can act on (it says why).
  const note = row.counted ? null : (row.stop_reason ?? "You chose to keep it");
  return (
    <li className="flex flex-wrap items-start gap-x-3 gap-y-0.5 py-1.5" data-testid="this-mac-outsized-row" data-counted={row.counted ? "true" : "false"}>
      <span className="flex min-w-0 flex-1 basis-40 flex-col gap-0.5">
        <span className="truncate text-body font-medium text-ink" title={`PID ${row.pid}`}>
          {row.name}
        </span>
        <span className="truncate text-meta text-ink-2" title={row.place}>
          {row.why} · {row.place}
        </span>
        {note && <span className="truncate text-meta text-muted">{note}</span>}
      </span>
      <span className="ml-auto flex shrink-0 flex-col items-end gap-0.5 tabular-nums">
        <span className={`text-body ${row.counted ? "font-semibold text-warning" : "text-ink"}`} data-level={row.counted ? 2 : undefined}>
          {bytesWords(row.rss_bytes)}
        </span>
        <span className="text-meta text-muted" title="As Activity Monitor counts it: 100% is one core busy">
          {cpuWords(row.cpu_pct)}
        </span>
      </span>
    </li>
  );
}

/** The list, with "and N more" when the backend held some back, and Clean
 * up when any of them counts. */
export function OutsizedList({ rows, total, onOpenCleanup }: { rows: OutsizedInfo[]; total: number; onOpenCleanup?: () => void }): JSX.Element {
  const more = Math.max(0, total - rows.length);
  const counted = rows.some((row) => row.counted);
  return (
    <div className="flex flex-col gap-2" data-level={counted ? 2 : 1}>
      <p className="text-meta text-ink-2">Over 10 GB, or more than 15% of this computer's memory, or several cores busy for ten minutes, whoever started it.</p>
      <ul className="flex flex-col divide-y divide-frame" aria-label="Too big">
        {rows.map((row) => (
          <OutsizedRow key={row.key} row={row} />
        ))}
      </ul>
      {(more > 0 || (counted && onOpenCleanup)) && (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          {more > 0 && (
            <span className="min-w-0 flex-1 basis-40 text-meta text-muted" data-testid="this-mac-outsized-more">
              and {more === 1 ? "1 more" : `${more.toLocaleString()} more`} in Clean up
            </span>
          )}
          {counted && onOpenCleanup && (
            <Button size="sm" variant="secondary" className="ml-auto" onClick={onOpenCleanup}>
              Clean up
            </Button>
          )}
        </div>
      )}
    </div>
  );
}
