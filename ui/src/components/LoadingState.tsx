/**
 * AJ-E1552 — what a read shows in each of its states (lib/loading): its
 * skeleton only while it loads (built from the skeleton kit,
 * components/skeleton), with a quiet line laid inside it once it is slow
 * ("Still loading the sessions…", or the site's own words with real
 * context), so nothing moves;
 * an error in plain words with Retry; its own empty state; else what it
 * read. The one place a skeleton is drawn for a read, so none is drawn
 * because a list is empty or a value is null.
 */
import type { JSX, ReactNode } from "react";
import type { LoadState } from "../lib/loading";
import { Button } from "./primitives";
import { SlowNote } from "./skeleton";

export function LoadingState({
  state,
  slow = false,
  slowWords,
  slowPlace = "over",
  what,
  skeleton,
  empty,
  onRetry,
  failed,
  className = "",
  children,
}: {
  state: LoadState;
  /** Still loading after 3 s. */
  slow?: boolean;
  /** What is happening, said once it is slow, with real context where
   * the site has some ("Reading 13 apps' session files…"); default
   * "Still loading <what>…". */
  slowWords?: string;
  /** "over": laid over the skeleton's foot (no shift); "below": under a
   * skeleton too small to hold it (a chip's bar). */
  slowPlace?: "over" | "below";
  /** What is read, in words ("this account's apps"). */
  what: string;
  /** Drawn only while it loads. */
  skeleton: ReactNode;
  /** Drawn when the answer has nothing in it. */
  empty: ReactNode;
  /** Reads again (the error's Retry). */
  onRetry: () => void;
  /** The error's own sentence, when the read knows why it failed
   * (default "Couldn't load <what>."). */
  failed?: string;
  /** The loading area's own size, so its skeleton takes the place its
   * content will ("h-full" for a screen that fills the window). */
  className?: string;
  children: ReactNode;
}): JSX.Element {
  if (state === "loading") {
    return (
      <div className={`relative flex flex-col ${className}`} aria-busy="true" data-testid="loading-state" data-state="loading">
        {skeleton}
        {slow && <SlowNote place={slowPlace}>{slowWords ?? `Still loading ${what}…`}</SlowNote>}
      </div>
    );
  }
  if (state === "error") {
    return (
      <div className="flex flex-wrap items-center gap-2 px-2 py-1" role="alert" data-testid="loading-state" data-state="error">
        <p className="text-meta text-ink-2">{failed ?? `Couldn't load ${what}.`}</p>
        <Button size="sm" variant="secondary" onClick={onRetry} data-testid="loading-retry">
          Retry
        </Button>
      </div>
    );
  }
  if (state === "empty") return <>{empty}</>;
  return <>{children}</>;
}
