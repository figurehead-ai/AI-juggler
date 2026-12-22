/**
 * AJ-E1503 Req.4 / AJ-E1552: Home while its first load answers, in Home's
 * own shape (0.5.1 F64, D-103.6, AJ-E1551: the first frame holds the page
 * that lands, so nothing moves when the content arrives): D-118's two
 * columns (`lib/home-layout`; narrow, the right column's edge), edge to
 * edge with the heading inside the reading column (J33) — on
 * the left Needs you now's head, a need card and the feed's chips and
 * rows; on the right Your apps, a head over its card, each row an App
 * with its Account's runway under it. Cards by tone, no outlines (PAT-SURF-1). "Still loading…" after
 * 3 s. The shell's first read has its own deadline (shell/use-app-data);
 * when it misses, the read counts as done and the "service stopped
 * answering" banner, with its Retry, takes over, so this skeleton never
 * stays. With no account, the welcome is Home's empty state.
 */
import type { JSX, ReactNode } from "react";
import { LoadingState } from "../components/LoadingState";
import { Bar, Line } from "../components/Placeholder";
import { useLoadDeadline } from "../lib/loading";
import { COLUMNS, useHomeLayout } from "../lib/home-layout";
import { Bone } from "../components/skeleton";

/** A section's head (HomeSection's `min-h-7` row, its label's width).
 * `toggle`: the side column's first head, its toggle's icon first (the
 * label lands where it will, 30 px in). */
function Head({ width, toggle = false }: { width: string; toggle?: boolean }): JSX.Element {
  return (
    <span className="flex min-h-7 items-center">
      {toggle && <Bar className="mr-3.5 size-4 rounded" />}
      <Bar className={`h-2.5 ${width}`} />
    </span>
  );
}

/** The left column: Needs you now, one need card, the feed's filters and rows. */
function Left(): JSX.Element {
  return (
    <div className="flex w-full max-w-[720px] flex-col gap-5" data-testid="home-loading-left">
      <div className="flex flex-col gap-2">
        <Head width="w-28" />
        <div className="flex gap-3 rounded-xl bg-surface px-3.5 py-3" data-testid="home-loading-need">
          <Bone className="size-6 shrink-0 rounded-md" />
          <span className="flex min-w-0 flex-1 flex-col gap-1">
            <Line text="text-meta" className="h-2.5 w-2/5" />
            <Line text="text-body" className="h-3 w-3/5" />
            <span className="flex gap-2 pt-1">
              <Bar className="h-7 w-28 rounded-lg" />
              <Bar className="h-7 w-32 rounded-lg" />
            </span>
          </span>
        </div>
      </div>
      <div className="flex flex-col gap-3" data-testid="home-loading-feed">
        <Bar className="h-9 w-full max-w-[500px] rounded-[10px]" />
        <div className="flex flex-col gap-1">
          {[0, 1, 2, 3].map((index) => (
            <div key={index} className="flex gap-3 px-3 py-2.5">
              <Bone className="size-5 shrink-0 rounded-md" />
              <span className="flex flex-1 flex-col gap-1.5">
                <Bar className="h-3 w-40" />
                <Bar className={`h-3.5 ${index % 2 === 0 ? "w-4/5" : "w-3/5"}`} />
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

/** The right column: Your apps, each row an App (its icon, name, status
 * line and action) with its Account's runway under it (the thin bar and
 * one line), as the card lands (0.5.8: one card). */
function Right(): JSX.Element {
  return (
    <div className="flex min-w-0 flex-col gap-5" data-testid="home-loading-right">
      <div className="flex flex-col gap-2">
        <Head width="w-24" toggle />
        <div className="flex flex-col gap-1 rounded-xl bg-surface p-2" data-testid="home-loading-apps">
          {[0, 1, 2].map((index) => (
            <span key={index} className="flex items-start gap-3 px-2 py-1.5">
              <Bone className="size-5 shrink-0 rounded" />
              <span className="flex min-w-0 flex-1 flex-col gap-1">
                <Line text="text-body" className={`h-3 ${index % 2 === 0 ? "w-2/5" : "w-1/2"}`} />
                <Line text="text-label" className="h-2 w-1/3" />
                <span className="flex flex-col gap-1 pt-1">
                  <Bar className="h-1 w-full rounded-full" />
                  <Line text="text-label" className={`h-2 ${index % 2 === 0 ? "w-3/5" : "w-1/2"}`} />
                </span>
              </span>
              <Bar className="h-6 w-12 rounded-md" />
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}

/** The reading column (HomeColumns' shape): Home's heading ("5 need you
 * 6 sessions", its title's height) at its top, then the left column. */
function Reading(): JSX.Element {
  return (
    <div className="reading flex min-h-0 min-w-0 flex-col overflow-hidden" data-testid="home-loading-reading">
      <div className="shrink-0 px-8 pt-5">
        <span className="mx-auto flex h-[1lh] w-full max-w-[720px] items-center text-title">
          <Bar className="h-6 w-56" />
        </span>
      </div>
      <div className="min-w-0 px-8 pt-4">
        <div className="mx-auto w-full max-w-[720px]">
          <Left />
        </div>
      </div>
    </div>
  );
}

export function HomeLoading() {
  const { slow } = useLoadDeadline(true, "Home", { timeoutMs: Number.POSITIVE_INFINITY });
  const [layout, measure] = useHomeLayout();
  return (
    <LoadingState
      state="loading"
      slow={slow}
      what="Home"
      // The loaded Home fills the window: its reading column runs to the
      // bottom, so the skeleton's does too (no shift when Home lands).
      className="h-full min-h-0"
      skeleton={
        <output
          ref={measure}
          aria-label="Loading Home"
          aria-busy="true"
          // J33: Home's edge-to-edge shape, the heading inside the reading column.
          className="flex h-full min-h-0 w-full flex-col"
          data-testid="home-loading"
          data-layout={layout}
        >
          {layout === "narrow" ? (
            // AJ-E2114: narrow, the feed beside the right column's slim edge.
            <div aria-hidden="true" className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_auto]" data-testid="home-loading-narrow">
              <Reading />
              <div className="flex min-h-0 px-2 pt-3 pb-5">
                <Bar className="h-full w-10" />
              </div>
            </div>
          ) : (
            <div aria-hidden="true" className={"grid min-h-0 flex-1 " + COLUMNS} data-testid="home-loading-columns">
              <Reading />
              <div className="min-w-0 overflow-hidden px-5 pt-5">
                <Right />
              </div>
            </div>
          )}
        </output>
      }
      empty={null}
      // never asked for: the shell's banner has the Retry (see above)
      onRetry={() => undefined}
    >
      {null}
    </LoadingState>
  );
}

/** Home's heading (D-117: the title in ink; the pinned zone's count
 * carries the colour). Until the needs are known it is its bone (the
 * standing loading rule; never "All clear" before, D-103.6), its words
 * said to readers. */
export function HomeHeadline({ words, checking, children }: { words: string; checking: boolean; children?: ReactNode }): JSX.Element {
  return (
    <h1 className="text-title text-ink" data-testid="home-heading" aria-busy={checking || undefined}>
      {checking ? (
        <>
          <span className="sr-only">{words}</span>
          {/* 0.5.11: inline, with a text's baseline (a zero-width space
              drawn before it), so the counts beside it sit where they will
              beside the words (a block bone set them 2.8 px lower, and
              Home's posts moved up when the words came). */}
          <span aria-hidden="true" className="inline-flex h-[1lh] w-56 items-center align-baseline before:content-['\200b']">
            <Bar className="h-5 w-full" />
          </span>
        </>
      ) : (
        words
      )}
      {children}
    </h1>
  );
}

