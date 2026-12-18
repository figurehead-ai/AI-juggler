/**
 * ADR-0021 — the figures a page leads with: a stat tile (a label, a big
 * number, its change against the period before, a sparkline), the
 * sparkline itself, and a share bar (one item's part of a whole, split by
 * who did it).
 */
import type { JSX, ReactNode } from "react";
import { useLoadDeadline, type LoadState } from "../../lib/loading";
import { LoadingState } from "../LoadingState";
import { Bar, NumberBone, SparkSkeleton, TextBone } from "../skeleton";
import { change, exact, short, type Unit } from "./scale";

/** A tiny trend line: an area wash, a 2 px line, the newest point marked. */
export function Sparkline({ values, label, color = "var(--color-accent)", height = 36 }: { values: number[]; label: string; color?: string; height?: number }): JSX.Element {
  const w = 300;
  const max = Math.max(...values, 0);
  if (values.length < 2 || max <= 0) {
    return (
      <svg width="100%" height={height} viewBox={`0 0 ${w} ${height}`} preserveAspectRatio="none" role="img" aria-label={`${label}: nothing yet`}>
        <line x1={0} x2={w} y1={height - 2} y2={height - 2} stroke="var(--color-hairline)" strokeWidth={1} vectorEffect="non-scaling-stroke" />
      </svg>
    );
  }
  const dx = w / (values.length - 1);
  const points = values.map((value, i) => [i * dx, height - 3 - (Math.max(0, value) / max) * (height - 8)] as const);
  const line = points.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)},${y.toFixed(1)}`).join("");
  return (
    <svg width="100%" height={height} viewBox={`0 0 ${w} ${height}`} preserveAspectRatio="none" role="img" aria-label={label} data-testid="sparkline">
      <path d={`${line}L${w},${height}L0,${height}Z`} fill={color} opacity={0.14} />
      <path d={line} fill="none" stroke={color} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

/** Whether more is good news for this figure (cost: no; sessions: neutral). */
export type Better = "up" | "down" | "neither";

/** A figure's change on the period before: ▲/▼ and its words on the
 * neutral chip. D-117 (AJ-E3608, COL-4: a plain fact is never amber): a
 * change is a fact, not good or bad news in green or amber; the reader
 * judges it. `better` (which way is good news) is still taken, so the
 * tiles keep saying it, but no longer colours the chip. */
export function Delta({ now, before, period }: { now: number; before: number; better: Better; period: string }): JSX.Element {
  const { dir, words } = change(now, before);
  const tone = dir === "same" || dir === "new" ? "bg-surface-2 text-muted" : "bg-surface-2 text-ink-2";
  const arrow = dir === "up" ? "▲" : dir === "down" ? "▼" : "•";
  const said = dir === "same" ? `the same as ${period}` : dir === "new" ? `none ${period}` : `${dir} ${words} on ${period}`;
  return (
    <span className="flex flex-wrap items-center gap-x-2 gap-y-1" data-testid="stat-delta" data-dir={dir}>
      <span className={"inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-label font-semibold " + tone}>
        <span aria-hidden="true">{arrow}</span>
        <span className="sr-only">{said}</span>
        <span aria-hidden="true">{dir === "new" ? "New" : dir === "same" ? "Same" : words}</span>
      </span>
      <span className="text-label text-muted" aria-hidden="true">
        vs {period}
      </span>
    </span>
  );
}

export function StatTile({
  label,
  icon,
  value,
  unit,
  suffix,
  full = false,
  before,
  better = "neither",
  period,
  trend,
  note,
  words,
  atLeast = false,
  estimate = false,
  holdSpace = false,
  loading,
  onRetry,
  testId,
}: {
  label: string;
  icon?: ReactNode;
  value: number | null;
  unit: Unit;
  /** Words after the number ("h", "min ago"). */
  suffix?: string;
  /** The value in full ("$198.63"), where cents matter (prices). */
  full?: boolean;
  /** The period before's value, for the change. */
  before?: number | null;
  better?: Better;
  /** The period before, in words ("the 30 days before"). */
  period?: string;
  /** A value per bucket, for the sparkline. */
  trend?: number[];
  /** A line instead of (or under) the change. */
  note?: ReactNode;
  /** Said instead of a number that can't be known ("No list price"):
   * never a made-up 0 (§4.11). */
  words?: string;
  /** The number is a floor (some of it couldn't be counted): "at least
   * ~$12", in words (the 0.2 walk, F15: "≥ at least $53.2k"). */
  atLeast?: boolean;
  /** The number is an estimate (a cost at API prices): "~$12" (§10). */
  estimate?: boolean;
  /** Its first figures are on their way: the change line and the
   * sparkline keep their space meanwhile (0.3.4: the tiles grew a read
   * later, pushing the page down). */
  holdSpace?: boolean;
  /** Its owner's read is under way: the tile is its skeleton until the
   * read ends (its answer, or its error), with no deadline of its own
   * (the read has one). Overrides `holdSpace`. */
  loading?: boolean;
  /** AJ-E1552: reads its figures again; with it, figures past their
   * deadline are an error with Retry, without it the held space ends. */
  onRetry?: () => void;
  testId?: string;
}): JSX.Element {
  // AJ-E1552: the held space is a skeleton only while the figures come:
  // the owner's `loading` while its read runs, else `holdSpace` until its
  // deadline (then an error with Retry, or words: never a bare "—").
  const waiting = (loading ?? holdSpace) && value === null;
  const { slow, timedOut } = useLoadDeadline(waiting && loading === undefined, label);
  const hold: LoadState = !waiting ? "ready" : !timedOut ? "loading" : onRetry ? "error" : "empty";
  const frame = "flex min-w-0 flex-col gap-1.5 rounded-card border border-frame bg-surface px-5 pb-3.5 pt-4";
  const labelRow = (
    <span className="flex items-center gap-1.5 text-meta text-muted">
      {icon && <span aria-hidden="true">{icon}</span>}
      {label}
    </span>
  );
  if (hold === "loading" || hold === "error") {
    // The standing loading rule (2026-12-18): the tile as it will land,
    // its label real, its figure, change chip and trend as the kit's
    // bones, so nothing moves when the figures come.
    return (
      <div className={frame} aria-busy={hold === "loading" || undefined} data-testid={testId ?? "stat-tile"} data-state={hold}>
        {labelRow}
        <LoadingState
          state={hold}
          slow={slow}
          slowPlace="below"
          what={label.toLowerCase()}
          skeleton={
            <span className="flex flex-col gap-1.5" data-testid="stat-hold">
              <span className="sr-only">Loading {label.toLowerCase()}</span>
              <NumberBone width={WIDTHS[label.length % WIDTHS.length]} />
              <span className="flex items-center gap-2">
                <Bar className="h-[21px] w-14 rounded-md" />
                <TextBone size="label" width="w-24" />
              </span>
            </span>
          }
          empty={null}
          onRetry={onRetry ?? (() => undefined)}
        >
          {null}
        </LoadingState>
        {note && <span className="text-label text-muted">{note}</span>}
        <div className="mt-auto pt-1">
          <SparkSkeleton seed={label.length} />
        </div>
      </div>
    );
  }
  return (
    <div className={frame} data-testid={testId ?? "stat-tile"}>
      {labelRow}
      <span className={value === null ? "text-section font-semibold text-ink" : "text-stat text-ink"} title={value === null ? undefined : exact(value, unit)} data-testid="stat-value">
        {atLeast && value !== null && <span className="text-section font-medium text-muted">at least </span>}
        {estimate && value !== null ? "~" : ""}
        {value === null ? (words ?? NOT_MEASURED) : full ? exact(value, unit) : short(value, unit)}
        {suffix && value !== null && <span className="ml-1 text-section font-medium text-muted">{suffix}</span>}
      </span>
      {before != null && period && value !== null && <Delta now={value} before={before} better={better} period={period} />}
      {note && <span className="text-label text-muted">{note}</span>}
      {trend && trend.length > 1 ? (
        <div className="mt-auto pt-1">
          <Sparkline values={trend} label={`${label}, over the range`} />
        </div>
      ) : null}
    </div>
  );
}

/** A figure with no value and no words of its own (EMP-6: unknown is
 * said, never drawn as "—" or 0). */
const NOT_MEASURED = "Not measured yet";

/** The figure's bone width, varied a little by tile so a row of them
 * doesn't read as a barcode. */
const WIDTHS = ["w-24", "w-20", "w-28", "w-16"];

/** One part of a share bar. */
export type SharePart = { key: string; label: string; value: number; color: string };

/** An item's share of the whole, split by who did it: the bar's length is
 * the item against the list's biggest (`scale`, the total when absent),
 * each part in its colour; the percentage beside is of the total. */
export function ShareBar({ parts, total, scale, unit, label }: { parts: SharePart[]; total: number; scale?: number; unit: Unit; label: string }): JSX.Element {
  const sum = parts.reduce((acc, part) => acc + Math.max(0, part.value), 0);
  const share = total > 0 ? sum / total : 0;
  const pct = share * 100;
  return (
    <span className="flex min-w-[72px] items-center gap-2" data-testid="share-bar" data-chart>
      <span
        className="flex h-2.5 flex-1 gap-[2px] overflow-hidden rounded-full bg-surface-3"
        role="img"
        aria-label={`${label}: ${pct < 1 && pct > 0 ? "under 1" : Math.round(pct)}% of the total, ${parts.map((part) => `${part.label} ${short(part.value, unit)}`).join(", ")}`}
      >
        {parts
          .filter((part) => part.value > 0)
          .map((part) => (
            <span key={part.key} className="h-full" style={{ width: `${(part.value / Math.max(1, scale ?? total)) * 100}%`, background: part.color }} title={`${part.label}: ${exact(part.value, unit)}`} />
          ))}
      </span>
      <span className="w-10 text-right text-meta tabular-nums text-muted" aria-hidden="true">
        {pct > 0 && pct < 1 ? "<1%" : `${Math.round(pct)}%`}
      </span>
    </span>
  );
}
