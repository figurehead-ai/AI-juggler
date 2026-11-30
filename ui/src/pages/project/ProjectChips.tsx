/**
 * 0.3 — a project page's state beside its name, as the Projects screen
 * says it: what needs you there ("1 asks you") and what's working ("2
 * working").
 *
 * D-117 (AJ-E3604, Projects, calm): never coloured pills. What needs you
 * is one line (`NeedsLine`, the Projects row's too): the most pressing
 * need said once at its level — the amber dot and words at L2, the red ✕
 * and words at L3 — the others after it in quiet words; work to review
 * alone is a note (a quiet ✓, muted words). Working is a fact (L0): a
 * still teal dot and neutral words, never a pulse.
 */
import { useMemo, type JSX } from "react";
import { useBackendNeeds } from "../../lib/needs-you";
import { useConversations } from "../../lib/conversations";
import { needChips, needsByProject, openByProject, type ProjectNeeds } from "../../lib/project-summary";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";

/** A project's needs in one line, loud once (see above); nothing when
 * none waits. */
export function NeedsLine({ needs, testId }: { needs: ProjectNeeds | undefined; testId: string }): JSX.Element | null {
  const [top, ...rest] = needChips(needs);
  if (!top) return null;
  const loud = top.level === 3 ? "font-semibold text-danger" : top.level === 2 ? "font-semibold text-warning" : "text-muted";
  return (
    <span className="inline-flex min-w-0 flex-wrap items-baseline gap-x-1.5 text-body" data-level={top.level} data-testid={testId}>
      {top.level >= 2 ? (
        <span aria-hidden="true" className="level-mark relative top-[-1px]" data-level={top.level} data-testid="needs-mark" />
      ) : (
        <span aria-hidden="true" className="leading-none text-success" data-testid="needs-mark">
          ✓
        </span>
      )}
      <span className={loud}>{top.words}</span>
      {rest.map((part) => (
        <span key={part.key} className="text-muted">
          · {part.words}
        </span>
      ))}
    </span>
  );
}

/** Working there now: a still teal dot and neutral words (L0). */
export function WorkingWords({ working }: { working: number }): JSX.Element | null {
  if (working <= 0) return null;
  return (
    <span className="inline-flex items-baseline gap-1.5 text-body text-muted" data-testid="project-working">
      <span aria-hidden="true" className="relative top-[-1px] inline-block size-1.5 rounded-full bg-live" />
      {working} working
    </span>
  );
}

export function ProjectChips({ projectId, sessions }: { projectId: string; sessions: InstanceInfo[] }): JSX.Element {
  const needs = useBackendNeeds();
  const { all } = useConversations();
  const mine = useMemo(() => needsByProject(needs.rows), [needs.rows]).get(projectId);
  const open = useMemo(() => openByProject(sessions, all), [sessions, all]).get(projectId);
  return (
    <span className="flex flex-wrap items-baseline gap-x-3 gap-y-1" data-testid="project-chips">
      <NeedsLine needs={mine} testId="project-needs" />
      <WorkingWords working={open?.working ?? 0} />
    </span>
  );
}
