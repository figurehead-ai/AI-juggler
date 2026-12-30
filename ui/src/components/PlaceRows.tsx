/**
 * AJ-E2104 — the new rail's rows and place headers.
 *
 * - A **Needs you** row (D-117; AJ-E1558, the 0.5.1 Nightly: no
 *   bullet-like dot before a row): the title in bold, why it needs you in
 *   ink-2 after its level's mark, then "project · app · profile" (the
 *   App named there, not as a dot); its ↗ on hover, focus or when
 *   selected.
 * - An **Open now** row, under its place: indented, a state mark, the
 *   title and the state word on one line (a need's in ink beside its
 *   amber mark, D-117); "project · viewed N min ago" in its tooltip and
 *   name (D-118's mock, round 3). Runway shows only when low.
 * - A **place header**: a fold chevron, the app's icon and name, the
 *   profile's badge and name, and a count (a click opens the profile's page here), and
 *   its ↗ (Open), which brings the running app forward (never launches it).
 * - D-47: in Your order, a row and a place show a drag handle on hover
 *   and focus (⌥⌘↑ and ⌥⌘↓ are its twin); a row shows its pin there too.
 *   A row that needs you stays in its place (D-117: its word in ink by
 *   its level's mark; the loud copy is its Needs you row).
 * - E31 (AJ-E3103): an Open now row is the one session row
 *   (`row/SessionRow`, the rail's densities), the same as on Home and
 *   every page's lists; its shell and parts are `row/`.
 *
 * The maintainer's review of 0.1.4: everything here is a way into AI
 * Juggler. A row's click or ↩ opens the session's page; its project's
 * name opens the project's page; its ↗ (or ⌘↩) is the one way out, to
 * the app and profile it runs in. Right-click, ⋯ or ⇧F10 open its menu,
 * which repeats these. Labels lead with the state (screen readers hear
 * "Asks you, …" first). Message text never shows here (D-37).
 */
import type { JSX } from "react";
import { itemLevel } from "../lib/attention";
import { RowShell, ShellTools } from "./row/RowShell";
import { RowProject } from "./row/RowParts";

export { PlaceHeader } from "./PlaceHeader";
export type { Arrangeable } from "./RowTools";
export { usePrimary } from "./row/RowShell";
export { RowProject } from "./row/RowParts";
import { placeWords, type RailItem } from "../lib/rail-items";
import { needWord } from "../lib/rail-items";
import { stillBeside } from "../lib/rail-state-words";
export { needWord } from "../lib/rail-items";

/** Where it is, in words: "project · Claude Code · Work · in Terminal". */
export function whereWords(item: RailItem): string {
  return [item.project, ...placeWords(item.place)].filter(Boolean).join(" · ");
}

interface RowProps {
  item: RailItem;
  selected: boolean;
  onSelect: (id: string) => void;
  now: number;
  /** Settings › Appearance › Density is Compact (AJ-E403): fewer lines,
   * the same words in its name. */
  compact?: boolean;
  /** 0.3.9: how deep it sits under the session it was started from. */
  depth?: number;
  /** That session's title, for a screen reader. */
  parent?: string | null;
}

/** A Needs you row (D-117): its gutter left empty (AJ-E1558: no App dot
 * before the row, the maintainer's "no bullet-like dots"; the gutter
 * keeps every title where the rail's other rows start theirs), the title
 * in semibold ink, why in ink-2 after its level's mark — an amber dot at L2 (a hollow ring before a
 * guess), a red ✕ at L3 — or a review's ✓ and muted words (L1), then
 * where (AJ-E3603 R5: the colour on the mark alone). One
 * quiet mark per need (D-118's mock, the 0.5 review's "loud blocks"): no
 * row is tinted in the rail, so five needs never stack five coloured
 * blocks; the ✕ and the word tell L3 from L2 by shape, never by a fill.
 * Its ↗ shows on hover, focus or when selected. */
export function NeedRow({ compact = false, ...props }: RowProps): JSX.Element {
  const { item } = props;
  const word = needWord(item);
  const still = stillBeside(item);
  const said = still ? `${word}, ${still.note}` : word;
  const where = whereWords(item);
  const level = itemLevel(item);
  // AJ-E3603 R5: one quiet mark per need, on every page: the level's
  // colour is on its small mark alone (an amber dot, a ring for a guess,
  // a red ✕), the words beside it in calm ink, so five needs never make
  // five loud lines.
  const why = (
    <span aria-hidden="true" className={"flex min-w-0 flex-1 items-center gap-1.5 truncate text-label leading-4 " + (level >= 2 ? "font-medium text-ink-2" : "text-muted")} data-testid="need-word" data-level={level}>
      {/* The marks are decoration (the row's name says its word). */}
      {level >= 2 && <span aria-hidden="true" className="level-mark" data-level={level} data-probably={level === 2 && item.probably ? "true" : undefined} />}
      {level < 2 && item.need === "review" && <span aria-hidden="true" className="shrink-0 text-success">✓</span>}
      <span className="truncate">{word}</span>
      {still?.short && <span className="shrink-0 whitespace-nowrap" data-testid="need-still" title={still.hint}>· {still.short}</span>}
      {/* Compact has no place line: its App, named after why. */}
      {compact && item.place.app && <span className="truncate font-normal text-muted">· {item.place.app}</span>}
    </span>
  );
  // 0.5.1 F42: its tools at the end of this line (why it needs you, short),
  // not in a box beside every line: the title and where keep the row's width.
  const whyLine = (
    <span className="flex min-w-0 items-center gap-1">
      {why}
      <ShellTools />
    </span>
  );
  const data = { "data-level": String(level), "data-need": item.need ?? undefined, "data-state": item.state };
  if (compact) {
    // Two lines: what, and why it needs you (where is in its name).
    return (
      <RowShell {...props} data={data} label={`${said}, ${item.title}, ${where}`} shape="rounded-lg" className="h-[44px] items-center gap-1.5 pl-0.5" toolsInline>
        <span className="flex min-w-0 flex-1 flex-col">
          <span aria-hidden="true" className="truncate text-meta font-semibold leading-[18px] text-ink">
            {item.title}
          </span>
          {whyLine}
        </span>
      </RowShell>
    );
  }
  return (
    <RowShell {...props} data={data} label={`${said}, ${item.title}, ${where}`} shape="rounded-lg" className="h-[62px] items-start gap-1.5 pb-2.5 pl-0.5 pt-2" toolsInline>
      {/* Three lines, each its own width (the review of 0.1.4: the state
          beside the place cut both to "ai-jug… · T…"): what, why it
          needs you, where. */}
      <span className="flex min-w-0 flex-1 flex-col">
        <span aria-hidden="true" className="truncate text-meta font-semibold leading-[18px] text-ink">
          {item.title}
        </span>
        {whyLine}
        <RowProject item={item} rest={placeWords(item.place).join(" · ")} />
      </span>
    </RowShell>
  );
}
