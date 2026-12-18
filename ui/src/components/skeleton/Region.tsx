/**
 * The skeleton kit's region: what a loading area says, once. It is busy
 * (`aria-busy`), a status whose one visually hidden line says what is
 * loading ("Loading usage"), and its bones are hidden from assistive
 * tech. When the read is slow (lib/loading's 3 s) a quiet line fades in
 * inside the skeleton saying what is happening ("Reading 13 apps'
 * session files…"), laid over it so nothing below moves: never a spinner
 * and never a wall of them.
 */
import type { JSX, ReactNode } from "react";
import { useLoadDeadline } from "../../lib/loading";

/** The slow line: a small pill laid over the skeleton's foot, centred.
 * `place` "over" lays it over (no layout shift); "below" puts it under a
 * skeleton too small to hold it (a chip's bar). */
export function SlowNote({ children, place = "over" }: { children: ReactNode; place?: "over" | "below" }): JSX.Element {
  const pill = (
    <output className="skeleton-note inline-flex max-w-full items-center gap-2 rounded-full bg-surface px-3 py-1 text-label text-ink-2 shadow-edge" data-testid="loading-slow">
      {children}
    </output>
  );
  if (place === "below") return <span className="flex pt-1.5">{pill}</span>;
  return <span className="pointer-events-none absolute inset-x-0 bottom-3 z-[1] flex justify-center px-3">{pill}</span>;
}

/** The one hidden status line of an area whose frame is real and whose
 * bodies are skeletons (a dashboard): put it in the busy area. */
export function BusyLine({ label }: { label: string }): JSX.Element {
  return (
    <span role="status" className="sr-only" data-testid="busy-line">
      {label}
    </span>
  );
}

/** A loading area: busy, one hidden status line, its bones, and the slow
 * line once 3 s have passed (`slow` overrides the area's own clock when
 * its read keeps one). `label`: what is loading, in words ("Loading
 * usage"). `slowWords`: what is happening, with real context where
 * there is some; "Still loading…" without. */
export function SkeletonRegion({
  label,
  slowWords,
  slow,
  className = "",
  testId,
  children,
}: {
  label: string;
  slowWords?: string;
  slow?: boolean;
  className?: string;
  testId?: string;
  children: ReactNode;
}): JSX.Element {
  const clock = useLoadDeadline(slow === undefined, label, { timeoutMs: Number.POSITIVE_INFINITY });
  const late = slow ?? clock.slow;
  return (
    <div role="status" aria-label={label} aria-busy="true" className={`relative ${className}`} data-testid={testId} data-skeleton="">
      <span className="sr-only">{label}</span>
      <div aria-hidden="true" className="contents">
        {children}
      </div>
      {late && <SlowNote>{slowWords ?? "Still loading…"}</SlowNote>}
    </div>
  );
}
