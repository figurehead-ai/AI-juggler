/**
 * Home's feed while it can't draw its posts yet: its rows as bones.
 */
import type { JSX } from "react";
import { Bone } from "./skeleton";

/** The feed's rows while its first page is read. */
export function FeedSkeleton(): JSX.Element {
  return (
    <div aria-hidden="true" className="flex flex-col gap-1" data-testid="feed-skeleton">
      {Array.from({ length: 6 }, (_, at) => (
        <div key={at} className="flex gap-3 px-3 py-2.5">
          <Bone className="size-5 shrink-0 rounded-md" />
          <span className="flex flex-1 flex-col gap-1.5">
            <Bone className="h-3 w-40 rounded" />
            <Bone className="h-3.5 w-4/5 rounded" />
          </span>
        </div>
      ))}
    </div>
  );
}

/** 0.5.11: the feed (`children`), or while `held` its skeleton. Held
 * while what sits above it has no final size yet (Needs you now, until
 * the needs are in): drawn at once, the posts moved under the pointer
 * when that place settled, and a press on one of their buttons released
 * over another element (no click). The feed keeps reading meanwhile. */
export function FeedHold({ held, children }: { held: boolean; children: JSX.Element }): JSX.Element {
  if (!held) return children;
  return (
    <section aria-labelledby="activity-h" aria-busy="true" className="flex min-w-0 flex-col gap-3" data-testid="home-feed" data-held="yes">
      <h2 id="activity-h" className="sr-only">Activity</h2>
      <FeedSkeleton />
    </section>
  );
}
