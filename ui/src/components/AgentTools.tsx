/**
 * AJ-E1704, D-30 — AI Juggler's agent tools in sessions opened with Open
 * or New session (added at launch; 0.5.8 delivers them through each CLI
 * app's own config, so every new session gets them).
 *
 * - The one-time question (TeamToolsQuestion, AJ-E3011 round 4: one
 *   component on the pool page, as New pool's step and here) until it's
 *   answered: never a pop-up.
 * - Settings › Agent access ({@link AgentToolsSettings}): the switch for
 *   every session, and behind a fold the switches per project and per
 *   profile, read only when the fold opens.
 */
import { useCallback, useState, type JSX } from "react";
import { accountsList } from "../lib/ipc/accounts";
import { errorText } from "../lib/bridge";
import { projectsPage } from "../lib/ipc/project-folders";
import { useWindowedPages, type PageRequest } from "../lib/paged";
import { WindowedList } from "./WindowedList";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { cliAppName } from "../lib/app-name";
import { agentBridgeAnswer, agentBridgeSet, useAgentBridge, type AgentBridgeInfo, type AgentToolsScope } from "../lib/ipc/agent-bridge";
import { unavailableLine } from "../lib/team-tools";
import { TeamToolsQuestion, useToolsSave } from "../pages/pool/setup/TeamTools";
import { Card } from "./primitives";
import { Disclosure } from "./controls";
import { SettingSwitch } from "./SettingSwitch";
import { IconProjects } from "./icons";
import { IconTools } from "./icons-settings";
import { ToolMark } from "./ToolMark";

/** Settings › Agent access: the question until it's answered, then the
 * switches. */
export function AgentToolsSettings(): JSX.Element {
  const info = useAgentBridge();
  const { error, busy, run } = useToolsSave();
  if (info === null) {
    return (
      <Card className="p-5 text-xs text-muted" data-testid="settings-agent-tools">
        Loading…
      </Card>
    );
  }
  // Unable to run here, there's nothing to ask: the switch says why.
  if (!info.asked && info.available) {
    return (
      <div data-testid="settings-agent-tools">
        {/* D-30's one question, the pool page's and New pool's own (round 4). */}
        <TeamToolsQuestion testId="settings-team-tools" heading={4} />
      </div>
    );
  }
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-agent-tools">
      <SettingSwitch icon={IconTools}
        id="agent-tools"
        label="Agent tools in sessions opened with Open or New session"
        hint="Who's in their pool, what each is doing, and their own status line. Added as the session starts; one already running gets them, or loses them, after it restarts. A desktop app's sessions get them through its connector (Settings › Desktop apps)."
        checked={info.on}
        // Never a way to turn on what can't run (AJ-E3013).
        disabled={busy || (!info.on && !info.available)}
        note={unavailableLine(info)}
        onChange={(on) => run(() => agentBridgeAnswer(on))}
      />
      {info.on && <OffWhere info={info} busy={busy} run={run} />}
      {error && (
        <p className="text-xs text-danger" role="alert">
          {error}
        </p>
      )}
    </Card>
  );
}

/** A project's or an App's line follows its switch (the rc19 walk: an
 * unchecked project still said its sessions get them). */
const projectLine = (on: boolean) => (on ? "Its sessions get the agent tools." : "Its sessions don't get the agent tools.");
const appLine = (on: boolean) => (on ? "Sessions in this app get the agent tools." : "Sessions in this app don't get the agent tools.");

/** The switches per project and profile, read when the fold opens. */
function OffWhere({ info, busy, run }: { info: AgentBridgeInfo; busy: boolean; run: (work: () => Promise<AgentBridgeInfo>) => void }): JSX.Element {
  const [rows, setRows] = useState<{ profiles: AccountInfo[] } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const off = info.off_projects.length + info.off_profiles.length;
  const load = (open: boolean) => {
    if (!open || rows !== null) return;
    accountsList().then(
      (profiles) => setRows({ profiles }),
      (cause) => setError(errorText(cause)),
    );
  };
  const toggle = (scope: AgentToolsScope, id: string, on: boolean) => run(() => agentBridgeSet(scope, id, on));
  return (
    <Disclosure
      className="ml-[54px] rounded-lg bg-surface-2 px-3 py-2"
      onToggle={load}
      summary={
        <span>
          <span className="font-medium text-ink">Where they're off</span> <span className="text-muted">· {off === 0 ? "None" : `${off} off`}</span>
        </span>
      }
      testId="agent-tools-where"
    >
      {error && (
        <p className="mt-2 text-xs text-danger" role="alert">
          {error}
        </p>
      )}
      {rows === null && !error && <p className="mt-2 text-xs text-ink-2">Loading…</p>}
      {rows !== null && (
        <div className="mt-2.5 flex flex-col gap-3">
          <ProjectSwitches info={info} busy={busy} toggle={toggle} />
          <Group title="Apps" empty="No apps yet.">
            {rows.profiles.map((profile) => (
              <SettingSwitch icon={<ToolMark tool={profile.provider} size={20} />}
                key={profile.id}
                id={`agent-tools-profile-${profile.id}`}
                label={cliAppName(profile.provider, profile.label)}
                hint={appLine(!info.off_profiles.includes(profile.id))}
                checked={!info.off_profiles.includes(profile.id)}
                disabled={busy}
                onChange={(on) => toggle("profile", profile.id, on)}
              />
            ))}
          </Group>
        </div>
      )}
    </Disclosure>
  );
}

/** Each project's switch, a page of projects at a time, the ones in view
 * drawn (0.5.5 J20, W20: hundreds of projects). */
function ProjectSwitches({ info, busy, toggle }: { info: AgentBridgeInfo; busy: boolean; toggle: (scope: AgentToolsScope, id: string, on: boolean) => void }): JSX.Element {
  const fetchPage = useCallback((request: PageRequest) => projectsPage(null, request), []);
  const list = useWindowedPages<ProjectInfo>("agent-tools-projects", fetchPage, { pageSize: 50, keyOf: (project) => project.id });
  return (
    // A group, as Apps' is (J20 made it a section, a region, and the
    // Projects switches left their group); the list says when it's empty.
    <Group title="Projects">
      <WindowedList
        list={list}
        keyOf={(project) => project.id}
        label="Projects"
        empty={<p className="text-xs text-ink-2">No projects yet.</p>}
        rowHeight={52}
        maxHeight="min(24rem, 50vh)"
        bare
        testId="agent-tools-projects"
        renderRow={(project) => (
          <SettingSwitch icon={IconProjects}
            id={`agent-tools-project-${project.id}`}
            label={project.name}
            hint={projectLine(!info.off_projects.includes(project.id))}
            checked={!info.off_projects.includes(project.id)}
            disabled={busy}
            onChange={(on) => toggle("project", project.id, on)}
          />
        )}
      />
    </Group>
  );
}

/** A titled group of switches; `empty` stands in for an empty list. */
function Group({ title, empty, children }: { title: string; empty?: string; children: JSX.Element | JSX.Element[] }): JSX.Element {
  return (
    <div className="flex flex-col gap-1.5" role="group" aria-label={title}>
      <p className="text-label font-medium uppercase tracking-wide text-faint">{title}</p>
      {Array.isArray(children) && children.length === 0 && empty ? <p className="text-xs text-ink-2">{empty}</p> : children}
    </div>
  );
}
