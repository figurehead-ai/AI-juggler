/**
 * Where the rail's lines sit (AJ-E1554): a line's offset from the top and
 * the lines in view, for the rail's virtual list. Split from rail-lines.ts
 * (what the lines are) to keep each file to one concern and under its size.
 */
import { LINE_HEIGHT, type Line, type LineHeights } from "./rail-lines";
import { windowOfHeights } from "./list-window";

/** Where a line starts, from the top of the list. */
export function offsetOf(lines: Line[], index: number, heights: LineHeights = LINE_HEIGHT): number {
  return lines.slice(0, index).reduce((sum, line) => sum + heights[line.kind], 0);
}

/** The lines in view: `[start, end)`, and the space above and below
 * (0.5.5 J20: the shared window math, `list-window.ts`). */
export function windowOf(lines: Line[], top: number, height: number, overscan = 240, heights: LineHeights = LINE_HEIGHT): { start: number; end: number; before: number; after: number } {
  return windowOfHeights(
    lines.map((line) => heights[line.kind]),
    top,
    height,
    overscan,
  );
}
