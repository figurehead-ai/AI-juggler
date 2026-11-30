/**
 * AJ-E1515 — New session on another Mac. With paired Macs, New session
 * shows "Runs on: This Mac · Studio Mac · …". Picking another Mac swaps
 * the sheet for that Mac's own choices: its projects (names only) and its
 * launch settings, as it shared them. Start goes over the link; that Mac
 * re-checks everything and answers in its own words, and the session it
 * started opens here as seen from this Mac. A Mac that can't start one
 * right now (not connected, view only) says why.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { Button } from "./primitives";
import { IconProjects, IconTerminal } from "./icons";
import { IconComputer, IconFolderOpen } from "./icons-actions";
import { Alert } from "./Alert";
import { Section } from "./Section";
import { LogoTile, ToolLogo } from "./ToolLogo";
import { Picker, PickRow, RadioCard, RadioCards, RowLead, Segmented } from "./controls";
import { tools } from "../lib/tools";
import { errorText } from "../lib/bridge";
import { appName } from "../lib/app-name";
import { fleetLaunchOptions, fleetLaunchStart, type LaunchMachineInfo } from "../lib/ipc/fleet-launch";
import { projectsList } from "../lib/ipc/project-folders";
import { workedAt } from "../lib/new-session-folder";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { RemoteProjectChoice } from "../types/generated/RemoteProjectChoice";
import type { RemoteRecipeOption } from "../types/generated/RemoteRecipeOption";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

export interface Where {
  machines: LaunchMachineInfo[];
  /** The paired Mac picked; `null` is this Mac. */
  machine: LaunchMachineInfo | null;
  pick: (machineId: string | null) => void;
}

/** The paired Macs New session can offer (none until any are paired). */
export function useWhere(): Where {
  const [machines, setMachines] = useState<LaunchMachineInfo[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  useEffect(() => {
    void fleetLaunchOptions().then(setMachines, () => setMachines([]));
  }, []);
  return { machines, machine: machines.find((m) => m.machine_id === picked) ?? null, pick: setPicked };
}

/** AJ-E3619 rank 13 (D-126 batch 2): "Runs on" as the one Segmented
 * look (its words a row's label, the Macs the segments), only with paired
 * Macs. A Mac that can't start one now stays a segment: choosing it says
 * why (the user can connect it, D-127). */
export function MachinePicker({ where }: { where: Where }): JSX.Element | null {
  if (where.machines.length === 0) return null;
  const segments = [{ value: "here", label: "This Mac" }, ...where.machines.map((m) => ({ value: m.machine_id, label: m.label }))];
  return (
    <div className="flex min-w-0 items-center gap-3" data-testid="machine-picker">
      <RowLead icon={IconComputer} on={where.machine !== null} />
      <span className="text-body text-ink-2">Runs on</span>
      <Segmented label="Runs on" value={where.machine?.machine_id ?? "here"} onChange={(value) => where.pick(value === "here" ? null : value)} segments={segments} />
    </div>
  );
}

/** A launch setting's tool id: the one the other Mac sends; from an
 * older peer that sends only the tool's name ("Claude Code"), the
 * catalog's id for that name (the logo's fallback). */
export function toolIdOf(recipe: RemoteRecipeOption & { tool_id?: string | null }): string {
  if (recipe.tool_id) return recipe.tool_id;
  const name = recipe.tool;
  return tools().find((tool) => tool.display_name === name || tool.short_name === name)?.id ?? name.toLowerCase().replace(/\s+/g, "-");
}

/** Past this many projects, Where is a picker, not cards (RC-1, PCK-1). */
const CARDS_UP_TO = 5;

/** The picker's Suggested: its launch settings' folder, then the other
 * Mac's projects by the name of one worked in here, newest first (a
 * project is often on both Macs). */
export function suggestedRemote(projects: readonly RemoteProjectChoice[], local: readonly Pick<ProjectInfo, "name" | "last_activity_ms" | "history_last_used_ms">[]): string[] {
  const worked = new Map<string, number>();
  for (const project of local) worked.set(project.name, Math.max(worked.get(project.name) ?? 0, workedAt(project)));
  const matched = projects
    .filter((project) => (worked.get(project.name) ?? 0) > 0)
    .sort((a, b) => (worked.get(b.name) ?? 0) - (worked.get(a.name) ?? 0))
    .slice(0, 4)
    .map((project) => project.id);
  return [DEFAULT_FOLDER, ...matched];
}

/** New session for a paired Mac: its projects and launch settings. */
export function RemoteSessionSheet({ where, onClose }: { where: Where; onClose: () => void }): JSX.Element {
  const machine = where.machine!;
  const [project, setProject] = useState<string>(machine.projects[0]?.id ?? DEFAULT_FOLDER);
  const [recipe, setRecipe] = useState<string | null>(machine.recipes[0]?.id ?? null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const sheet = useRef<HTMLDivElement | null>(null);
  const long = machine.projects.length > CARDS_UP_TO;
  const [local, setLocal] = useState<readonly ProjectInfo[]>([]);
  useEffect(() => {
    let live = true;
    if (long)
      projectsList().then(
        (rows) => live && setLocal(rows),
        () => undefined,
      );
    return () => {
      live = false;
    };
  }, [long]);
  // As New session does: opening moves focus into the sheet (WCAG 2.4.3).
  useEffect(() => sheet.current?.querySelector<HTMLElement>("[role=radio][aria-checked=true], input:checked")?.focus(), []);
  const start = async () => {
    if (!recipe) return;
    setBusy(true);
    setError(null);
    try {
      const outcome = await fleetLaunchStart(machine.machine_id, recipe, project === DEFAULT_FOLDER ? null : project);
      if (outcome.accepted) onClose();
      else setError(outcome.message);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };
  // AJ-E3619 rank 13 (D-126 batch 2): the dialog anatomy, Runs on as a
  // Segmented row, the folder and the App as RadioCards (the App's logo,
  // its launch settings under it; past 5 projects the folder is a picker,
  // Suggested first, then All, with search), the Mac's why-not as an
  // Alert, and one primary naming where it starts.
  return (
    <DialogOverlay
      ref={sheet}
      role="dialog"
      aria-modal="true"
      aria-label="New session"
      data-testid="remote-session-sheet"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      onKeyDown={(event) => event.key === "Escape" && onClose()}
    >
      <DialogFrame
        size="M-cards"
        className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="flex items-start gap-3 px-6 pt-5 pb-1"
        header={
          <>
            <LogoTile icon={IconTerminal} size={40} on />
            <div className="flex min-w-0 flex-col">
              <h3 className="type-section">New session on {machine.label}</h3>
              <p className="type-help mt-0.5">{machine.label} checks it again and starts it there; it opens here.</p>
            </div>
          </>
        }
        bodyClassName="flex flex-col gap-5 px-6 pt-4 pb-5"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-6 py-3"
        footer={
          <>
            <Button variant="ghost" onClick={onClose}>
              Cancel
            </Button>
            <Button variant="primary" onClick={() => void start()} disabled={busy || !!machine.why_not || !recipe} data-testid="remote-start">
              {busy ? "Starting…" : `Start on ${machine.label}`}
            </Button>
          </>
        }
      >
        <MachinePicker where={where} />
        {machine.why_not ? (
          <Alert level="info" testId="remote-why-not">
            {machine.why_not}.
          </Alert>
        ) : (
          <>
            <Section title="Where" help={`A project on ${machine.label}, by name`}>
              {long ? (
                <PickRow icon={IconProjects} on testId="remote-projects">
                  <span aria-hidden="true">Project</span>
                  <Picker
                    ariaLabel={`Where on ${machine.label}`}
                    search
                    searchLabel="Search projects"
                    allHeading="All projects"
                    groups={[{ label: "Suggested", values: suggestedRemote(machine.projects, local) }]}
                    value={project}
                    onChange={setProject}
                    testId="remote-project-picker"
                    options={[
                      { value: DEFAULT_FOLDER, label: "Its launch settings' folder", hint: "Where it starts by default", icon: IconFolderOpen },
                      ...machine.projects.map((p) => ({ value: p.id, label: p.name, icon: IconProjects })),
                    ]}
                  />
                </PickRow>
              ) : (
                <RadioCards label={`Where on ${machine.label}`} value={project} onChange={setProject} columns={2} testId="remote-projects">
                  {machine.projects.map((p) => (
                    <RadioCard key={p.id} value={p.id} logo={<LogoTile icon={IconProjects} size={32} on={project === p.id} />} title={p.name} />
                  ))}
                  <RadioCard value={DEFAULT_FOLDER} logo={<LogoTile icon={IconFolderOpen} size={32} on={project === DEFAULT_FOLDER} />} title="Its launch settings' folder" sub="Where it starts by default" />
                </RadioCards>
              )}
            </Section>
            <Section title="Which app" help={`As ${machine.label} shared them`}>
              <RadioCards label="Which app" value={recipe} onChange={setRecipe} testId="remote-recipes">
                {machine.recipes.map((r) => (
                  <RadioCard key={r.id} value={r.id} logo={<ToolLogo tool={toolIdOf(r)} kind="cli" size={40} />} title={appName(r.tool, r.account)} sub={`Launch settings: ${r.name}`} />
                ))}
              </RadioCards>
            </Section>
          </>
        )}
        {error && (
          <Alert level="broken" testId="remote-error">
            {error}
          </Alert>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}

/** The project choice that means "its launch settings' folder". */
const DEFAULT_FOLDER = "default-folder";
