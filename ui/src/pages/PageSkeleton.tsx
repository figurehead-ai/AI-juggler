/**
 * The standing loading rule (2026-12-18) for an object's page (an App,
 * an Account) while what it is about is read: the page as it lands, in
 * PageShell's frame — the crumbs, its mark and name with its chips, the
 * facts line, its tabs over a hairline, then rows of its first tab —
 * drawn with the skeleton kit, so nothing moves when the page comes.
 */
import type { JSX } from "react";
import { ButtonBone, IconBone, Pill, RowBones, SkeletonRegion, TextBone } from "../components/skeleton";

export function PageSkeleton({ label, testId, rows = 4 }: { label: string; testId?: string; rows?: number }): JSX.Element {
  return (
    <div className="mx-auto flex h-full w-full max-w-content flex-col">
      <SkeletonRegion label={label} testId={testId} className="flex flex-col gap-3">
        <span className="flex flex-col gap-1">
          <TextBone size="meta" width="w-40" />
          <span className="flex flex-wrap items-center gap-3">
            <IconBone size="size-8" />
            <TextBone size="title" width="w-56" />
            <Pill width="w-20" height="h-6" />
            <Pill width="w-16" height="h-6" />
          </span>
          <TextBone size="meta" width="w-80" />
        </span>
        <span className="flex gap-1 border-b border-hairline pb-2">
          {["w-20", "w-20", "w-16", "w-20"].map((width, at) => (
            <Pill key={at} width={width} height="h-7" />
          ))}
        </span>
        <span className="flex flex-col">
          {Array.from({ length: rows }, (_, index) => (
            <RowBones key={index} index={index} />
          ))}
        </span>
      </SkeletonRegion>
    </div>
  );
}

/** A pool's page as it lands: its name and line, its tabs, and the
 * canvas with its members' nodes. */
export function PoolPageSkeleton(): JSX.Element {
  return (
    <SkeletonRegion label="Reading the pool" testId="pool-page-loading" className="flex h-full flex-col gap-4">
      <span className="flex flex-col gap-1">
        <TextBone size="title" width="w-56" />
        <TextBone size="meta" width="w-80" />
      </span>
      <span className="flex gap-2">
        <Pill width="w-20" height="h-7" />
        <Pill width="w-16" height="h-7" />
        <Pill width="w-24" height="h-7" />
      </span>
      <span className="flex flex-1 items-center justify-center gap-10 rounded-card bg-surface p-8">
        {[0, 1, 2].map((node) => (
          <span key={node} className="flex w-44 flex-col gap-2 rounded-xl bg-surface-2 p-3">
            <span className="flex items-center gap-2">
              <IconBone />
              <TextBone size="body" width="w-3/5" />
            </span>
            <TextBone size="meta" width="w-4/5" />
          </span>
        ))}
      </span>
    </SkeletonRegion>
  );
}

/** Continue on's apps as they land (a session's page): an app's card
 * each, its icon, name and line, and its button. */
export function ContinueRowsSkeleton(): JSX.Element {
  return (
    <output className="flex flex-col gap-4" aria-label="Looking for room" aria-busy="true" data-testid="continue-loading">
      <span className="sr-only">Looking for room</span>
      {[0, 1].map((index) => (
        <span key={index} aria-hidden="true" className="flex items-center gap-3 rounded-card bg-surface-2 px-3 py-2.5">
          <IconBone size="size-6" />
          <span className="flex min-w-0 flex-1 flex-col">
            <TextBone size="body" width={index === 0 ? "w-2/5" : "w-1/3"} />
            <TextBone size="meta" width={index === 0 ? "w-3/5" : "w-1/2"} />
          </span>
          <ButtonBone width="w-24" />
        </span>
      ))}
    </output>
  );
}
