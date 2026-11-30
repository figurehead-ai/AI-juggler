/**
 * 0.1.5 — a project's Overview, its plain-words cards: the checkout's
 * state as a callout (what isn't committed, how far from upstream, rules
 * files that differ, each with what to do), and the sessions open there
 * now, each opening its page.
 *
 * D-117 (AJ-E3604, Projects, calm): the checkout's facts are notes (L1:
 * files not committed, sessions sharing the checkout, rules that differ;
 * nothing is lost while they wait): each a neutral tile with its quiet
 * glyph, its title in ink, the kit's secondary button; never an amber
 * mark or a green tile. The items stand apart by space, no rules.
 */
import { useState, type JSX } from "react";
import { createPortal } from "react-dom";
import { useActionHost } from "../../components/ItemMenu";
import { Button } from "../../components/primitives";
import { ProjectSyncSheet } from "../../components/ProjectSyncSheet";
import { Section } from "../../components/charts/ChartCard";
import { IconGit, IconPlay, IconRules } from "../../components/usage/controls";
import { useProjectGit, useProjectRules } from "./checkout";
import { homeRelative } from "../../lib/project-words";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { PagedSessions, type Row } from "../SessionsList";
import { sessionsQuery } from "../../lib/ipc/sessions";

/** One fact about the checkout: a note (L1) or as it should be (L0). */
function Item({ tone, icon, title, words, action, testId }: { tone: "note" | "ok"; icon: JSX.Element; title: string; words: string; action?: JSX.Element; testId?: string }): JSX.Element {
  return (
    <div className="flex flex-wrap items-start gap-3 py-2.5 first:pt-0" data-testid={testId} data-tone={tone} data-level={tone === "note" ? 1 : 0}>
      {/* AJ-E3604: the tile is the surface's tone with a quiet glyph (an
          L1 note's icon is quiet everywhere); the words say what to do. */}
      <span aria-hidden="true" className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-surface-2 text-muted" data-testid="callout-tile">
        {icon}
      </span>
      <span className="flex min-w-[12rem] flex-1 flex-col gap-0.5">
        <span className={"text-body text-ink " + (tone === "note" ? "font-semibold" : "font-medium")}>{title}</span>
        <span className="text-meta text-muted">{words}</span>
      </span>
      {action}
    </div>
  );
}

/** The checkout: git's state and the rules files, said plainly with what to do. */
export function CheckoutCallout({ project, sharedBy, className = "" }: { project: ProjectInfo; sharedBy: number; className?: string }): JSX.Element | null {
  const host = useActionHost();
  // The header's reads, kept per project (0.3.4): the last answer at
  // once, read again as the page opens and when the rules sheet closes.
  const git = useProjectGit(project.id);
  const rules = useProjectRules(project.id) ?? null;
  const [compare, setCompare] = useState(false);

  const uncommitted = git ? git.changed + git.untracked : 0;
  const ahead = git?.ahead ?? 0;
  const behind = git?.behind ?? 0;
  const upstream = [ahead > 0 && `${ahead} ${ahead === 1 ? "commit" : "commits"} ahead of its upstream`, behind > 0 && `${behind} behind`].filter(Boolean).join(", ");
  if (git === undefined && rules === null) return null;
  return (
    <Section title="The checkout" icon={<IconGit />} sub={git?.branch ? `on ${git.branch}` : homeRelative(project.root)} className={className} testId="project-checkout">
      <div className="flex flex-col">
        {git === null ? (
          <Item tone="ok" icon={<IconGit width={15} height={15} />} title="Not a git checkout" words="Nothing to commit here; AI Juggler reads git's state only where there is one." />
        ) : git ? (
          uncommitted > 0 ? (
            <Item
              tone="note"
              icon={<IconGit width={15} height={15} />}
              title={`${uncommitted.toLocaleString()} ${uncommitted === 1 ? "file" : "files"} not committed`}
              words={[`${git.changed} changed, ${git.untracked} new`, upstream].filter(Boolean).join(" · ")}
              action={
                host.openProjectIn ? (
                  <Button size="sm" variant="secondary" onClick={() => void host.openProjectIn!(project, "editor")}>
                    Open in editor
                  </Button>
                ) : (
                  <Button size="sm" variant="secondary" onClick={() => void (host.copyProjectPath ? host.copyProjectPath(project) : navigator.clipboard?.writeText(project.root))}>
                    Copy its path
                  </Button>
                )
              }
              testId="project-uncommitted-callout"
            />
          ) : (
            <Item tone="ok" icon={<IconGit width={15} height={15} />} title="Everything is committed" words={upstream || "Up to date with its upstream."} />
          )
        ) : null}
        {sharedBy > 1 && (
          <Item tone="note" icon={<IconPlay width={15} height={15} />} title={`${sharedBy} sessions share this checkout`} words="Their edits can collide. Give the next one its own worktree." testId="shared-checkout" />
        )}
        {rules && (
          <Item
            tone={rules.inSync ? "ok" : "note"}
            icon={<IconRules width={15} height={15} />}
            title={rules.words}
            words={rules.inSync ? "Every tool works from the same rules." : "One tool works from rules the others don't have."}
            action={
              <Button size="sm" variant="secondary" onClick={() => setCompare(true)} data-testid="project-rules-compare">
                {rules.inSync ? "Show rules" : "Compare…"}
              </Button>
            }
          />
        )}
      </div>
      {compare && createPortal(<ProjectSyncSheet project={project} onClose={() => setCompare(false)} />, document.body)}
    </Section>
  );
}

/** The sessions open in the project now, each opening its page: the
 * backend's open list, a page at a time (0.1.5); `rows` are the design
 * preview's and say when the last one ran. */
export function OpenSessions({ projectId, rows, onAll, onOpenSession, className = "" }: { projectId: string; rows: Row[]; onAll: () => void; onOpenSession: (id: string) => void; className?: string }): JSX.Element {
  const local = rows.filter((row) => row.live);
  const [open, setOpen] = useState<number | null>(null);
  const count = open ?? local.length;
  return (
    <Section
      title="Open sessions"
      icon={<IconPlay />}
      sub={count === 0 ? "no sessions now" : `${count} ${count === 1 ? "session" : "sessions"} now`}
      className={className}
      testId="project-open-sessions"
      actions={
        <button type="button" onClick={onAll} className="text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60">
          All sessions ›
        </button>
      }
    >
      <PagedSessions
        listKey={`project-open:${projectId}`}
        query={sessionsQuery({ project_id: projectId, which: "open" })}
        local={() => local}
        empty={`Nothing is open here now. ${rows.length > 0 ? `The last one ran ${rows[0]!.when}.` : "Start a session from the project's header."}`}
        onOpenSession={onOpenSession}
        onTotal={setOpen}
        counted
        ordered
      />
    </Section>
  );
}
