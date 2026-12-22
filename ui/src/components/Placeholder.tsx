/**
 * AJ-E1503 Req.4 — while a list loads it shows placeholders shaped like
 * its rows, never blank space and never a false "nothing here". Each
 * shape follows the real row it stands in for: the rail's session row,
 * Home's row, an account card. Built from the skeleton kit's bones
 * (components/skeleton: the shared shimmer, still under reduced motion).
 */
import type { JSX } from "react";
import { Bar, Bone, Line } from "./skeleton";

export { Bar, Line };

export type PlaceholderShape = "rail" | "home" | "card";

function RailRow({ index }: { index: number }): JSX.Element {
  return (
    <div className="flex items-center gap-2.5 rounded-lg py-2 pl-2.5 pr-2">
      <span className="flex w-4 shrink-0 justify-center">
        <Bone className="size-2.5 rounded-full" />
      </span>
      <span className="flex min-w-0 flex-1 flex-col gap-1.5">
        <Bar className={`h-2.5 ${index % 2 === 0 ? "w-3/4" : "w-2/3"}`} />
        <Bar className={`h-2 ${index % 2 === 0 ? "w-1/2" : "w-2/5"}`} />
      </span>
    </div>
  );
}

function HomeRow({ index }: { index: number }): JSX.Element {
  return (
    <div className="flex items-center gap-4 rounded-card border border-hairline bg-surface px-4 py-3.5">
      <span className="flex min-w-0 flex-1 flex-col gap-2">
        <Bar className={`h-3 ${index % 2 === 0 ? "w-1/3" : "w-2/5"}`} />
        <Bar className={`h-2.5 ${index % 2 === 0 ? "w-2/3" : "w-1/2"}`} />
      </span>
      <Bar className="h-7 w-20 rounded-lg" />
    </div>
  );
}

function CardRow({ index }: { index: number }): JSX.Element {
  return (
    <div className="flex flex-col gap-3 rounded-card border border-hairline bg-surface p-4">
      <span className="flex items-center gap-2">
        <Bone className="size-7 rounded-lg" />
        <span className="flex flex-1 flex-col gap-1.5">
          <Bar className={`h-3 ${index % 2 === 0 ? "w-1/3" : "w-1/4"}`} />
          <Bar className="h-2 w-1/5" />
        </span>
      </span>
      <Bar className="h-1.5 w-1/2 rounded-full" />
    </div>
  );
}

const ROWS: Record<PlaceholderShape, (props: { index: number }) => JSX.Element> = { rail: RailRow, home: HomeRow, card: CardRow };

/** `rows` placeholders of one shape, announced once as loading. */
export function RowPlaceholders({
  shape,
  rows = 3,
  label,
}: {
  shape: PlaceholderShape;
  rows?: number;
  /** What is loading ("Loading sessions"). */
  label: string;
}): JSX.Element {
  const Row = ROWS[shape];
  return (
    <div
      role="status"
      aria-label={label}
      aria-busy="true"
      data-testid={`placeholder-${shape}`}
      className={"flex flex-col " + (shape === "rail" ? "gap-0.5 px-1.5" : "gap-2.5")}
    >
      <span className="sr-only">{label}</span>
      {Array.from({ length: rows }, (_, index) => (
        <div key={index} aria-hidden="true">
          <Row index={index} />
        </div>
      ))}
    </div>
  );
}

/** D-103.6: Home's Needs you while it loads, as large as the card: its
 * first need shaped as a session's need card is (`NeedCardOf`: its mark,
 * the who-and-where line, what it needs, its buttons; the same padding and
 * line heights, so on a first run, with no height kept, one need arriving
 * moves nothing; 0.5.11: the old first row was 31 px taller), the rest one
 * line each. `height`: the card's last height, so the same needs arriving
 * move nothing. */
export function NeedsPlaceholder({ rows, height, label }: { rows: number; height: number | null; label: string }): JSX.Element {
  return (
    <output aria-label={label} aria-busy="true" data-testid="placeholder-need" data-rows={rows} className="flex flex-col">
      <span className="sr-only">{label}</span>
      <div aria-hidden="true" className="flex min-w-0 flex-col overflow-hidden rounded-xl bg-surface" style={height ? { height } : undefined}>
        <span className="flex min-w-0 items-start gap-3 px-3.5 py-3">
          <Bone className="size-[22px] shrink-0 rounded-md" />
          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
            <Line text="text-meta" className="h-2.5 w-1/2" />
            <Line text="text-body" className="h-3 w-2/3" />
            <span className="mt-1.5 flex items-center gap-1">
              <Bar className="h-7 w-28 rounded-lg" />
              <Bar className="h-7 w-20 rounded-lg" />
            </span>
          </span>
        </span>
        {rows > 1 && (
          <span className="flex flex-col border-t border-hairline/60 px-3.5 pt-1">
            {Array.from({ length: rows - 1 }, (_, index) => (
              <span key={index} className="flex items-center gap-2.5 py-2">
                <Bone className="size-6 shrink-0 rounded-md" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <Line text="text-meta" className={`h-2.5 ${index % 2 === 0 ? "w-1/3" : "w-2/5"}`} />
                  <Line text="text-label" className="h-2 w-2/3" />
                </span>
                <Bar className="h-7 w-24 rounded-lg" />
              </span>
            ))}
          </span>
        )}
      </div>
    </output>
  );
}
