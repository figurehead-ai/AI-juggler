/**
 * The skeleton kit's blocks: a table's rows and a card, built from the
 * kit's bones at the real thing's padding and line heights.
 */
import type { JSX } from "react";
import { Bar, IconBone, TextBone } from "./Bones";

/** One column of a table skeleton: its share of the width and where its
 * figures sit (numbers right-aligned, as the real table's). */
export type SkeletonColumn = { width?: string; numeric?: boolean; bar?: boolean };

const WIDTHS = ["w-3/4", "w-1/2", "w-2/3", "w-2/5"];

/** A table's skeleton: the header's labels over a hairline, then `rows`
 * rows at the body's line height (`py` its rows' padding). */
export function TableSkeleton({ columns, rows = 5, header = true, py = "py-2", testId = "table-skeleton" }: { columns: SkeletonColumn[]; rows?: number; header?: boolean; py?: string; testId?: string }): JSX.Element {
  const cells = (row: number) =>
    columns.map((column, at) => (
      <span key={at} className={`flex min-w-0 items-center px-2 ${py} ${column.numeric ? "justify-end" : ""} ${column.width ?? "flex-1"}`}>
        {column.bar ? (
          <span className="flex w-full items-center gap-2">
            <Bar className="h-2.5 flex-1 rounded-full" style={{ maxWidth: `${85 - row * 11}%` }} />
            <Bar className="h-2.5 w-8" />
          </span>
        ) : (
          <TextBone size="body" width={column.numeric ? "w-12" : WIDTHS[(row + at) % WIDTHS.length]} className={column.numeric ? "justify-end" : "w-full"} />
        )}
      </span>
    ));
  return (
    <div aria-hidden="true" className="flex flex-col" data-testid={testId}>
      {header && (
        <span className="flex border-b border-hairline">
          {columns.map((column, at) => (
            <span key={at} className={`flex px-2 py-1.5 ${column.numeric ? "justify-end" : ""} ${column.width ?? "flex-1"}`}>
              <TextBone size="meta" width="w-14" />
            </span>
          ))}
        </span>
      )}
      {Array.from({ length: rows }, (_, row) => (
        <span key={row} className="flex">
          {cells(row)}
        </span>
      ))}
    </div>
  );
}

/** A list row: an icon, a name over a line, and a figure on the right. */
export function RowBones({ index = 0, icon = true, figure = true }: { index?: number; icon?: boolean; figure?: boolean }): JSX.Element {
  return (
    <span aria-hidden="true" className="flex items-center gap-3 py-2">
      {icon && <IconBone size="size-6" />}
      <span className="flex min-w-0 flex-1 flex-col">
        <TextBone size="body" width={index % 2 === 0 ? "w-2/5" : "w-1/3"} />
        <TextBone size="meta" width={index % 2 === 0 ? "w-3/5" : "w-1/2"} />
      </span>
      {figure && <Bar className="h-3 w-12" />}
    </span>
  );
}

/** A card: its title line, a few lines and a figure row, on the card
 * surface (the real card's padding and corners). */
export function CardSkeleton({ lines = 2, className = "" }: { lines?: number; className?: string }): JSX.Element {
  return (
    <div aria-hidden="true" className={`flex flex-col gap-2 rounded-card bg-surface p-card ${className}`} data-testid="card-skeleton">
      <span className="flex items-center gap-2.5">
        <IconBone size="size-[15px]" />
        <TextBone size="section" width="w-1/3" />
      </span>
      {Array.from({ length: lines }, (_, index) => (
        <TextBone key={index} size="body" width={index === lines - 1 ? "w-1/2" : "w-5/6"} />
      ))}
    </div>
  );
}
