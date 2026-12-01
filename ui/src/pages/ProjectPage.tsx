/**
 * AJ-E1533 — a project's page (wireframe 03): its header facts, its body
 * (every session there, AI Juggler's and the ones it didn't start, live
 * first) and its Overview (accounts, sessions ever, checkouts, which
 * account starts work here, how the work travelled).
 */
import { useCliRecipes } from "../lib/apps";
import { CliAppMark } from "../components/PlaceMarks";
import { useState } from "react";
import { createPortal } from "react-dom";
import { ProjectSyncSheet } from "../components/ProjectSyncSheet";
import { useConversations, outside } from "../lib/conversations";
import { useProjectGit, useProjectRules } from "./project/checkout";
import { useActionHost } from "../components/ItemMenu";
import { useProjectManage } from "../components/ManageWork";
import { ProjectDefaultAccount } from "../components/ProjectDefaultAccount";
import { Section } from "../components/charts/ChartCard";
import { IconGit, IconUser } from "../components/usage/controls";
import { ProjectOverviewView } from "./project/Overview";
import { ProjectAgentsCard } from "./project/AgentsCard";
import { homeRelative, projectStats } from "../lib/project-words";
import { isActiveStatus } from "../components/indicator";
import { IconTerminal } from "../components/icons";
import { Button, Card } from "../components/primitives";
import { signedIn } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { useSessionRows } from "./SessionsList";
import { RelatedList } from "../components/RelatedList";
import { launchSettingsName } from "../lib/account-words";
import { cliAppName } from "../lib/app-name";
import { openByProject } from "../lib/project-summary";
import { roomTone } from "../lib/attention";
import { DefaultAppDoor, Dot, MacsDoor } from "./session/HeaderDoors";
import { useRelationCounts } from "../lib/relation-counts";

export type ProjectPanelProps = {
  project: ProjectInfo;
  sessions: InstanceInfo[];
  accounts: AccountInfo[];
  profiles: LaunchRecipeInfo[];
  now: number;
  onOpenSession: (id: string) => void;
  onLaunch: (recipe: LaunchRecipeInfo, project: ProjectInfo) => void;
  /** Reads the app's lists again after a change made here. */
  onStopped: () => void;
};

/** A project's facts: where it is, its branch, how far from its upstream
 * and what isn't committed — read from its own root; until that answers
 * (or for a folder that isn't a git checkout), its sessions' branches. */
/** `folders`: for its default App's door (AJ-E3104 R1). */
export function ProjectFacts({ project, sessions, folders = [] }: { project: ProjectInfo; sessions: InstanceInfo[]; folders?: readonly AccountInfo[] }) {
  // The last answer at once (0.3.4), read again as the page opens.
  const git = useProjectGit(project.id) ?? null;
  const branches = git?.branch
    ? [git.branch]
    : [...new Set(sessions.filter((s) => s.project_id === project.id && s.git_branch).map((s) => s.git_branch!))];
  const ahead = git?.ahead ?? 0;
  const behind = git?.behind ?? 0;
  const uncommitted = git ? git.changed + git.untracked : 0;
  // The Macs its sessions ran on (the page's own relation counts).
  const related = useRelationCounts("project", project.id);
  return (
    <>
      <span className="font-mono text-label" title={project.root} data-testid="project-root">
        {homeRelative(project.root)}
      </span>
      {branches.length > 0 && <span data-testid="project-branch">· {branches.join(", ")}</span>}
      {ahead + behind > 0 && (
        <span data-testid="project-upstream">· {[ahead > 0 && `${ahead} ahead`, behind > 0 && `${behind} behind`].filter(Boolean).join(", ")}</span>
      )}
      {/* AJ-E3604 (D-117): files not committed are a note (L1), never
          amber: nothing is lost while they wait. */}
      {uncommitted > 0 && (
        <span className="text-ink-2" data-level={1} data-testid="project-uncommitted">
          · {uncommitted === 1 ? "1 file" : `${uncommitted} files`} not committed
        </span>
      )}
      <RulesLine project={project} />
      {project.default_account_id && <DefaultAppDoor folderId={project.default_account_id} folders={folders} lead={<Dot />} />}
      <MacsDoor count={related?.machines ?? 0} lead={<Dot />} />
    </>
  );
}

/** AJ-E1507: whether the project's rules files agree ("Rules in sync",
 * "1 rules file differs"), opening the sheet that compares them. Nothing
 * shows where there's nothing to compare. AJ-E3604 (D-117): rules that
 * differ are a note (L1), ink-2 words, never amber. */
function RulesLine({ project }: { project: ProjectInfo }) {
  // Kept per project (0.3.4); read again as the page opens and when the
  // rules sheet closes (it can also be opened from the project's menu).
  const summary = useProjectRules(project.id);
  const [open, setOpen] = useState(false);
  if (!summary) return null;
  return (
    <>
      <span>
        ·{" "}
        <button
          type="button"
          onClick={() => setOpen(true)}
          className={`underline decoration-dotted underline-offset-2 hover:text-ink ${summary.inSync ? "" : "text-ink-2"}`}
          data-level={summary.inSync ? 0 : 1}
          data-testid="project-rules"
        >
          {summary.words}
        </button>
      </span>
      {open &&
        createPortal(
          <ProjectSyncSheet
            project={project}
            onClose={() => setOpen(false)}
          />,
          document.body,
        )}
    </>
  );
}

/** A project's body: its sessions, AI Juggler's and the ones it didn't
 * start, live first. */
export function ProjectSessions(props: ProjectPanelProps) {
  const project = props.project;
  const host = useActionHost();
  const rows = useSessionRows(props.sessions, { projectId: project?.id ?? "" }, props.onOpenSession, props.now);
  const start = () => (host.newSessionIn ? host.newSessionIn(project) : window.dispatchEvent(new Event("aij:new-session")));
  // E31 (AJ-E3103): the one related list, a page at a time (0.1.5): the
  // backend's whole list, not the working set; empty, what was done here.
  return (
    <div className="flex flex-col gap-3">
      <MissingBanner project={project} onStopped={props.onStopped} />
      <RelatedList
        listKey={`project-sessions:${project.id}`}
        anchor={{ project_id: project.id }}
        local={() => rows}
        folders={props.accounts}
        projects={[project]}
        showProjects={false}
        teach={{ title: "No sessions in this project yet" }}
        emptyView={<EmptyProject project={project} now={props.now} onStart={start} />}
        onOpenSession={props.onOpenSession}
        searchLabel={`Search ${project.name}'s sessions`}
      />
    </div>
  );
}

/** A project with no session yet: what was done there, and a start. */
function EmptyProject({ project, now, onStart }: { project: ProjectInfo; now: number; onStart: () => void }) {
  return (
    <Card className="flex flex-col items-center gap-3 p-6 text-center" data-testid="project-empty">
      {/* 0.0.11 walk, Q2: a project known from the setups' history says
          what was done there — the rail row's own line. */}
      {project.history_sessions > 0 ? (
        <div className="flex flex-col items-center gap-1">
          <p className="text-body font-medium text-ink">Nothing started from AI Juggler here yet</p>
          <p className="text-meta text-ink-2" data-testid="project-history-line">
            {projectStats(project, now).join(" · ")}
          </p>
        </div>
      ) : (
        <div className="flex flex-col items-center gap-1">
          <p className="text-body font-medium text-ink">No sessions in this project yet</p>
          {/* E31 (AJ-E3103 Req.3): what would appear here. */}
          <p className="text-meta text-ink-2">Sessions started in this folder, here or in your other apps, show up here, what needs you first.</p>
        </div>
      )}
      <Button size="sm" variant="primary" onClick={onStart}>
        <IconTerminal width={13} height={13} />
        Start first session
      </Button>
    </Card>
  );
}

/** Project Overview (AJ-E1533; wireframe 03): what the project is beyond
 * its sessions (the body) — every account that touched it, how many
 * sessions it has had, its checkouts with a warning when two live
 * sessions share one, which account starts work here, and how the work
 * travelled. */
export function ProjectOverview(props: ProjectPanelProps) {
  const project = props.project;
  const { all: conversations } = useConversations();
  const rows = props.sessions.filter((s) => s.project_id === project.id);
  const sessionRows = useSessionRows(props.sessions, { projectId: project.id }, props.onOpenSession, props.now);
  const theirs = outside(conversations).filter((c) => c.project_id === project.id);
  const accountsUsed = [...new Set([...project.accounts_used, ...rows.map((r) => r.account_label), ...theirs.map((c) => c.account_label)])];
  // The checkouts its sessions worked in, and who's in each now.
  const checkouts = new Map<string, { branch: string | null; live: InstanceInfo[] }>();
  for (const row of rows) {
    const path = row.cwd;
    if (!path) continue;
    const entry = checkouts.get(path) ?? { branch: row.git_branch, live: [] };
    if (isActiveStatus(row.status)) entry.live.push(row);
    checkouts.set(path, entry);
  }
  // A CLI start, so a CLI App's launch settings only (the 0.4.6 RC walks
  // A8 and K4: a Claude app profile's folder read "Claude Code CLI · Work Max").
  const launchable = useCliRecipes(props.profiles) ?? [];
  const ranked = launchable
    .map((recipe) => {
      const worst = props.sessions
        .filter((s) => s.account_id === recipe.account_id && s.quota !== null)
        .reduce<number | null>((min, row) => {
          const left = 100 - row.quota!.used_percentage;
          return min === null ? left : Math.min(min, left);
        }, null);
      return { recipe, left: worst ?? Number.POSITIVE_INFINITY, usual: accountsUsed.includes(recipe.account_label) };
    })
    .sort((a, b) => b.left - a.left);
  const launch = (recipe: LaunchRecipeInfo) =>
    props.onLaunch(recipe, {
      id: project.id, root: project.root, name: project.name, last_activity_ms: null,
      active_instance: null, accounts_used: [], instance_count: 0, history_sessions: 0, history_last_used_ms: null, repo: null, missing: project.missing,
    });
  const sharedBy = Math.max(0, ...[...checkouts.values()].map((entry) => entry.live.length));
  // AJ-E3604 (D-117, AJ-E1550): an App's room in its level's words: amber
  // only while live work runs on it at 10 % or less, red once it's out.
  const liveOn = (accountId: string) => props.sessions.filter((s) => s.account_id === accountId && isActiveStatus(s.status)).length;
  const accountsCard = (
    <Section title="Apps" icon={<IconUser />} sub="who starts work here" testId="project-accounts">
      <ProjectDefaultAccount project={project} accounts={props.accounts} onChanged={props.onStopped} />
      {/* Ranked only by what's known (P21): no headroom read yet, no claim. */}
      {ranked.length > 0 && (
        <p className="text-meta text-ink-2">
          {ranked.some((entry) => Number.isFinite(entry.left)) ? "Or start one in another app, most room first" : "Or start one in another app"}
        </p>
      )}
      <ul className="flex flex-col gap-1.5">
        {ranked.map(({ recipe, usual, left }) => {
          const ready = signedIn(props.accounts.find((a) => a.id === recipe.account_id)?.login_state);
          return (
            <li key={recipe.id}>
              <button
                type="button"
                disabled={!ready}
                title={ready ? launchSettingsName(recipe.name) : "Needs sign-in first"}
                onClick={() => launch(recipe)}
                className="flex w-full items-center gap-2.5 rounded-lg bg-surface-2 px-3 py-2 text-left text-meta text-ink outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60 disabled:opacity-60"
              >
                <CliAppMark tool={recipe.provider} folderId={recipe.account_id} folder={recipe.account_label} size={20} ring="var(--color-surface-2)" />
                <span className="min-w-0 flex-1 truncate font-medium">
                  {cliAppName(recipe.provider, recipe.account_label)}
                  {/* An app with several launch settings: say which. */}
                  {ranked.filter((other) => other.recipe.account_id === recipe.account_id).length > 1 && <span className="font-normal text-muted"> · {launchSettingsName(recipe.name)}</span>}
                </span>
                {/* A fact (L0): the neutral tag, never the accent. */}
                {usual && <span className="rounded-md bg-surface-3 px-1.5 py-0.5 text-label font-medium text-ink-2" data-testid="project-launch-usual">Usual</span>}
                {Number.isFinite(left) && <RoomWords left={left} live={liveOn(recipe.account_id)} />}
              </button>
            </li>
          );
        })}
      </ul>
      {ranked.length === 0 && <p className="text-meta text-ink-2">No launch settings yet: add an app first.</p>}
    </Section>
  );
  const checkoutsCard =
    checkouts.size > 1 ? (
      <Section title="Checkouts" icon={<IconGit />} sub={`${checkouts.size} folders this project's sessions worked in`} className="@min-[700px]:col-span-2" testId="project-checkouts">
        <ul className="flex flex-col">
          {[...checkouts].map(([path, entry]) => (
            <li key={path} className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2 text-meta">
              <span className="font-mono text-ink" title={path}>
                {homeRelative(path)}
              </span>
              {entry.branch && <span className="text-muted">{entry.branch}</span>}
              <span className="ml-auto text-muted">{entry.live.length > 0 ? `${entry.live.length} running` : "nothing running"}</span>
            </li>
          ))}
        </ul>
      </Section>
    ) : null;
  return (
    <div className="flex w-full max-w-content flex-col gap-grid" data-testid="project-overview">
      <MissingBanner project={project} onStopped={props.onStopped} />
      <ProjectOverviewView
        project={project}
        rows={sessionRows}
        now={props.now}
        sharedBy={sharedBy}
        accounts={
          <>
            {accountsCard}
            {/* The 0.2 walk (F10): its Tasks and Messages, one click away. */}
            <ProjectAgentsCard project={project} />
          </>
        }
        checkouts={checkoutsCard}
        open={openByProject(props.sessions, conversations).get(project.id)}
        accountsUsed={accountsUsed}
        onOpenSession={props.onOpenSession}
        onAllSessions={() => document.getElementById("page-tab-sessions")?.click()}
      />
    </div>
  );
}

/** An App's room on a launch row, the level in its words (AJ-E1550):
 * muted while calm or a note, amber at L2, red and "Out" at L3. */
function RoomWords({ left, live }: { left: number; live: number }) {
  const tone = roomTone(left, live);
  return (
    <span className={"text-label tabular-nums " + (tone.level >= 2 ? `font-semibold ${tone.text}` : "text-muted")} data-level={tone.level} data-testid="project-launch-room">
      {left <= 0 ? "Out" : `${Math.round(left)}% left`}
    </span>
  );
}

/** A project whose folder moved, said first on whichever tab is open,
 * with Relocate… to point it at where it went (AJ-E1502). */
function MissingBanner({ project, onStopped }: { project: ProjectInfo; onStopped: () => void }) {
  const manage = useProjectManage(onStopped);
  if (!project.missing) return null;
  return (
    <>
      {/* 0.5.1 F84 (PAT-COLOR-2, PAT-SURF-1): a need card by tone with the
          broken level's red mark; the words in ink, no red fill or outline. */}
      <div className="flex items-center gap-3 rounded-xl bg-surface px-4 py-3" data-testid="project-missing-banner" role="alert">
        <span aria-hidden="true" className="level-mark" data-level={3} data-testid="project-missing-mark" />
        <span className="text-[12px] font-medium text-ink">Project folder is missing</span>
        <span className="min-w-0 flex-1 truncate font-mono text-label text-muted">{homeRelative(project.root)}</span>
        <Button size="sm" variant="secondary" onClick={() => void manage.actions.relocate(project)}>
          Relocate…
        </Button>
      </div>
      {manage.element}
    </>
  );
}
