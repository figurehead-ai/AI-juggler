/**
 * The skeleton kit's chart shapes: a chart's frame while its figures are
 * read, drawn to the real chart's geometry (charts/TimeChart, Donut,
 * Heatmap, StatTile) so the page doesn't move when they land. The axes
 * are the real chart's faint lines, still; only the ghost marks are
 * bones, so the shimmer runs across the data, not the frame.
 */
import type { CSSProperties, JSX } from "react";
import { Bar, Bone, Dot, NumberBone, TextBone } from "./Bones";

/** A calm, made-up series (0.2–0.85 of the plot): a slow wave with a
 * little variation, the same on every render. */
export function ghostValues(count: number, seed = 0): number[] {
  return Array.from({ length: count }, (_, i) => {
    const t = i + seed * 3.7;
    const wave = 0.5 + 0.32 * Math.sin(t * 0.55) + 0.14 * Math.sin(t * 1.9 + 1.3);
    return Math.min(0.7, Math.max(0.15, wave * 0.8));
  });
}

// TimeChart's frame: 10 px over the plot, 28 px for the time labels.
const PAD_TOP = 10;
const PAD_BOTTOM = 28;
const AXIS_W = 44;

/** A time chart's skeleton at its `height`: four faint grid lines, the
 * value labels on the left, the time labels below, and a ghost series:
 * `bars` (one per bucket, as TimeChart draws up to 60) or `area`. */
export function ChartSkeleton({ height, buckets = 24, mode = "bars", seed = 0 }: { height: number; buckets?: number; mode?: "bars" | "area"; seed?: number }): JSX.Element {
  const plot = height - PAD_TOP - PAD_BOTTOM;
  const values = ghostValues(mode === "bars" ? Math.min(Math.max(buckets, 6), 60) : 32, seed);
  const ticks = [0, 1, 2, 3];
  const area: CSSProperties = {
    clipPath: `polygon(0% 100%, ${values.map((v, i) => `${((i / (values.length - 1)) * 100).toFixed(2)}% ${((1 - v) * 100).toFixed(2)}%`).join(", ")}, 100% 100%)`,
  };
  return (
    <div aria-hidden="true" className="relative w-full" style={{ height }} data-testid="chart-skeleton" data-mode={mode}>
      {ticks.map((tick) => (
        <span key={tick} className="absolute right-0 flex items-center gap-2" style={{ left: 0, top: PAD_TOP + (plot * tick) / 3 - 4 }}>
          <Bar className="h-2 w-7 shrink-0 opacity-80" />
          <span className="h-px flex-1 bg-hairline" />
        </span>
      ))}
      <div className="absolute flex items-end" style={{ left: AXIS_W, right: 6, top: PAD_TOP, height: plot }}>
        {mode === "bars" ? (
          values.map((value, i) => (
            <span key={i} className="flex h-full flex-1 items-end justify-center">
              <Bone className="w-[66%] max-w-6 rounded-t-[3px] opacity-55" style={{ height: `${value * 100}%` }} />
            </span>
          ))
        ) : (
          <Bone className="h-full w-full opacity-50" style={area} />
        )}
      </div>
      <div className="absolute flex justify-between" style={{ left: AXIS_W, right: 6, bottom: 8 }}>
        {[0, 1, 2, 3, 4].map((tick) => (
          <Bar key={tick} className="h-2 w-9 opacity-80" />
        ))}
      </div>
    </div>
  );
}

/** A chart legend's row (ChartCard's Legend): swatches with names. */
export function LegendSkeleton({ items = 4 }: { items?: number }): JSX.Element {
  return (
    <span aria-hidden="true" className="flex h-[1lh] flex-wrap items-center gap-x-4 text-meta" data-testid="legend-skeleton">
      {Array.from({ length: items }, (_, index) => (
        <span key={index} className="flex items-center gap-1.5">
          <Dot square />
          <Bar className={`h-2.5 ${["w-20", "w-14", "w-24", "w-16"][index % 4]}`} />
        </span>
      ))}
    </span>
  );
}

/** A sparkline's ghost: a soft wave where the trend will draw. */
export function SparkSkeleton({ height = 36, seed = 0 }: { height?: number; seed?: number }): JSX.Element {
  const values = ghostValues(16, seed + 1).map((value) => 0.15 + value * 0.6);
  const clip = `polygon(0% 100%, ${values.map((v, i) => `${((i / (values.length - 1)) * 100).toFixed(2)}% ${((1 - v) * 100).toFixed(2)}%`).join(", ")}, 100% 100%)`;
  return (
    <div aria-hidden="true" className="w-full" style={{ height }} data-testid="spark-skeleton">
      <Bone className="h-full w-full opacity-50" style={{ clipPath: clip }} />
    </div>
  );
}

/** A ring of `thickness` (a donut's, a gauge's): a bone with its middle
 * masked out, so the shimmer runs round it. */
export function RingBone({ size, thickness }: { size: number; thickness: number }): JSX.Element {
  const hole = size / 2 - 1 - thickness;
  const mask = `radial-gradient(circle closest-side, transparent ${hole - 0.5}px, #000 ${hole + 0.5}px, #000 calc(100% - 1.5px), transparent calc(100% - 0.5px))`;
  return <Bone className="shrink-0 rounded-full" style={{ width: size, height: size, maskImage: mask, WebkitMaskImage: mask }} />;
}

/** A donut card's skeleton (charts/Donut's layout): the ring with its
 * centre figure, and the legend's rows (swatch, name, value, share). */
export function DonutSkeleton({ size = 168, rows = 4 }: { size?: number; rows?: number }): JSX.Element {
  return (
    <div aria-hidden="true" className="flex flex-wrap items-center justify-center gap-x-7 gap-y-4" data-testid="donut-skeleton">
      <div className="relative shrink-0" style={{ width: size, height: size }}>
        <RingBone size={size} thickness={18} />
        <span className="absolute inset-0 flex flex-col items-center justify-center gap-2">
          <Bar className="h-4 w-14 rounded-md" />
          <Bar className="h-2 w-16" />
        </span>
      </div>
      <div className="flex min-w-0 flex-[1_1_220px] flex-col">
        {Array.from({ length: rows }, (_, index) => (
          <span key={index} className="flex items-center gap-2.5 px-1.5 py-1 text-meta">
            <Dot square />
            <TextBone size="meta" width={["w-2/5", "w-1/3", "w-1/2", "w-1/4"][index % 4]} className="min-w-0 flex-1" />
            <Bar className="h-2.5 w-10" />
            <Bar className="h-2.5 w-8" />
          </span>
        ))}
      </div>
    </div>
  );
}

/** A weekday × hour heatmap's skeleton: the hour labels over the grid,
 * the day labels beside it, the cells in two quiet tones, then the
 * ramp's key; `height` the chart's own. */
export function HeatmapSkeleton({ height, columns = 24 }: { height: number; columns?: number }): JSX.Element {
  const shades = ghostValues(7 * columns, 2);
  return (
    <div aria-hidden="true" className="flex w-full flex-col gap-2" data-testid="heatmap-skeleton">
      <div className="flex flex-col gap-[3px]" style={{ height: height - 26 }}>
        <span className="flex h-[19px] items-center justify-between pl-10 pr-2">
          {[0, 1, 2, 3, 4, 5, 6, 7].map((tick) => (
            <Bar key={tick} className="h-2 w-4 opacity-80" />
          ))}
        </span>
        {Array.from({ length: 7 }, (_, row) => (
          <span key={row} className="flex min-h-0 flex-1 items-center gap-[3px]">
            <span className="flex w-[37px] shrink-0">
              <Bar className="h-2 w-6 opacity-80" />
            </span>
            {Array.from({ length: columns }, (_cell, col) => (
              <Bone key={col} className="h-full flex-1 rounded-[3px]" style={{ opacity: 0.35 + shades[row * columns + col]! * 0.55 }} />
            ))}
          </span>
        ))}
      </div>
      <span className="flex h-[17px] items-center gap-1.5">
        <Bar className="h-2 w-10" />
        {[0, 1, 2, 3, 4].map((step) => (
          <Bone key={step} className="size-3 rounded-[3px]" />
        ))}
        <Bar className="h-2 w-28" />
      </span>
    </div>
  );
}

/** A day-by-day lanes chart's skeleton (charts/Timeline: a 40 px lane
 * per app, its name on the left, the days' marks along it, the time
 * labels below). */
export function LanesSkeleton({ lanes = 2, days = 30 }: { lanes?: number; days?: number }): JSX.Element {
  return (
    <div aria-hidden="true" className="flex flex-col pt-1.5" data-testid="lanes-skeleton">
      {Array.from({ length: lanes }, (_, lane) => {
        const marks = ghostValues(days, lane + 4);
        return (
          <span key={lane} className="flex h-10 items-center gap-3">
            <span className="flex w-[clamp(110px,16%,180px)] shrink-0 items-center gap-2">
              <Dot />
              <Bar className={`h-2.5 ${lane % 2 === 0 ? "w-20" : "w-16"}`} />
            </span>
            <span className="flex h-full flex-1 items-center gap-[2px]">
              {marks.map((value, day) => (
                <Bone key={day} className="h-3 flex-1 rounded-[2px]" style={{ opacity: value > 0.45 ? 0.35 + value * 0.6 : 0.18 }} />
              ))}
            </span>
          </span>
        );
      })}
      <span className="flex h-[26px] items-center justify-between pl-[clamp(122px,calc(16%+12px),192px)]">
        {[0, 1, 2, 3, 4].map((tick) => (
          <Bar key={tick} className="h-2 w-9 opacity-80" />
        ))}
      </span>
    </div>
  );
}

/** A limit gauge (charts/Gauge): its ring, the window's name and the
 * line under it. */
export function GaugeBones({ size = 60 }: { size?: number }): JSX.Element {
  return (
    <span aria-hidden="true" className="flex min-w-0 items-center gap-3" data-testid="gauge-skeleton">
      <RingBone size={size} thickness={7} />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <TextBone size="body" width="w-3/4" />
        <TextBone size="label" width="w-1/2" />
      </span>
    </span>
  );
}

/** A stat tile's inside (charts/StatTile): the label line with its
 * icon, the figure, its change chip, and the sparkline's ghost. */
export function StatTileBones({ label = true, seed = 0 }: { label?: boolean; seed?: number }): JSX.Element {
  return (
    <>
      {label && (
        <span className="flex items-center gap-1.5 text-meta">
          <Dot size="size-[15px]" square />
          <TextBone size="meta" width="w-20" />
        </span>
      )}
      <NumberBone width={["w-24", "w-20", "w-16", "w-14"][seed % 4]} />
      <span className="flex items-center gap-2">
        <Bar className="h-[19px] w-12 rounded-md" />
        <TextBone size="label" width="w-24" />
      </span>
      <div className="mt-auto pt-1">
        <SparkSkeleton seed={seed} />
      </div>
    </>
  );
}
