/**
 * 0.5.5 J20 (docs/design/growing-lists.md S4, step 11) — a call's whole
 * output or diff after Show all: the lines in a box of their own height,
 * only the ones around its view mounted (a 50,000-line build log or a
 * 20,000-line diff drew every line before). A line wraps, so it's
 * measured once drawn. Pure lines in, colours already split by line.
 */
import { useCallback, useMemo, useRef, type JSX, type ReactNode } from "react";
import { useListWindow } from "../../lib/use-list-window";
import type { AnsiRun } from "../../lib/ansi";

/** A line's height before it's drawn: text-meta at 1.5 (px). */
const LINE_PX = 19.5;

/** `runs` split into lines, each run keeping its look across a line end
 * (a colour set on one line goes on to the next, as the terminal drew it). */
export function runsByLine(runs: readonly AnsiRun[]): AnsiRun[][] {
  const lines: AnsiRun[][] = [[]];
  for (const run of runs) {
    run.text.split("\n").forEach((part, at) => {
      if (at > 0) lines.push([]);
      if (part) lines[lines.length - 1]!.push({ ...run, text: part });
    });
  }
  return lines;
}

export function WindowedLines({ count, line, className, lineClass, testId }: { count: number; line: (index: number) => ReactNode; className: string; lineClass: (index: number) => string; testId?: string }): JSX.Element {
  const box = useRef<HTMLElement | null>(null);
  const list = useRef<HTMLSpanElement | null>(null);
  const keys = useMemo(() => Array.from({ length: count }, (_, index) => String(index)), [count]);
  const estimate = useCallback(() => LINE_PX, []);
  const win = useListWindow({ keys, estimate, edge: "top", box, own: true, list, keyAttr: "rowKey" });
  const drawn: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    drawn.push(
      <span key={index} data-row-key={index} className={lineClass(index)}>
        {line(index)}
      </span>,
    );
  }
  return (
    <code ref={box} onScroll={win.onScroll} className={className} data-testid={testId} data-lines={count}>
      <span ref={list} className="block" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }}>
        {drawn}
      </span>
    </code>
  );
}
