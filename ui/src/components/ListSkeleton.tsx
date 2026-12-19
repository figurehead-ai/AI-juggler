/**
 * A list's skeleton while its first page is read, or while its code
 * loads (SK-8: a pool's Tasks opened on an empty body for seconds before
 * its code arrived). Instant and paged: never an empty box.
 */
import type { JSX } from "react";
import { Bone, IconBone, TextBone } from "./skeleton";

/** `rows` list rows, each at a row card's height (`height`, 64 px by
 * default): its icon, a name over a line, and its figure, on the
 * skeleton kit's bones; `flat` rows sit on the page (a list inside a
 * card), the rest on the card surface. */
export function ListSkeleton({ label, rows, height = "h-16", flat = false, icon = true, lines = 2, testId }: { label: string; rows: number; height?: string; flat?: boolean; icon?: boolean; lines?: 1 | 2; testId?: string }): JSX.Element {
  return (
    <output className={"flex flex-col " + (flat ? "gap-0.5" : "gap-2")} aria-label={label} aria-busy="true" data-skeleton="" data-testid={testId}>
      <span className="sr-only">{label}</span>
      {Array.from({ length: rows }, (_, n) => (
        <span key={n} aria-hidden="true" className={`flex shrink-0 items-center gap-3 rounded-lg ${height} ${flat ? "px-2" : "bg-surface px-4"}`}>
          {icon && <IconBone size={flat ? "size-5" : "size-7"} />}
          <span className="flex min-w-0 flex-1 flex-col">
            <TextBone size="body" width={n % 2 === 0 ? "w-2/5" : "w-1/3"} />
            {lines === 2 && <TextBone size="meta" width={n % 2 === 0 ? "w-3/5" : "w-1/2"} />}
          </span>
          <Bone className="h-3 w-14 rounded" />
        </span>
      ))}
    </output>
  );
}
