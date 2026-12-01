import { useFolderDrop } from "../lib/use-folder-drop";
import { homeRelative } from "../lib/project-words";
import { useEscapeCloses } from "../lib/use-escape-closes";
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { Button } from "../components/primitives";
import { IconClose } from "../components/icons-controls";
import { IconFolderOpen } from "../components/icons-actions";
import { Alert } from "../components/Alert";
import { Section } from "../components/Section";
import { LogoTile } from "../components/ToolLogo";
import { funnelStep } from "../lib/funnel";
import { FirstRun } from "./FirstRun";
import { launchRecipesList } from "../lib/ipc/launch";
import { pickDirectory } from "../lib/ipc/project-folders";
import { agoWords } from "../lib/time-words";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import { pickLaunch } from "../lib/launch-pick";
import { DialogFrame, DialogOverlay } from "../components/DialogFrame";
// AJ-E3619 rank 24 (D-126 batch 4): the choice as RadioCards, a live
// preview of the project, the one primary.
import { Picker, RadioCard, RadioCards } from "../components/controls";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "../components/FlowPreview";
import { IconGitBranch, IconProjects, IconSessions, IconTerminal } from "../components/icons";
import { IconArrowRight } from "../components/bot/bot-icons";

/**
 * AJ-E305 flow (b): a new project in ≤ 3 clicks and zero typed paths.
 *
 * 0.5.1 F68: on D-142's dialog frame (size M: an icon tile, the title and
 * one help line in the fixed header, the body the choice, Cancel in the
 * footer), and it chooses only what is its own: where. A recent folder,
 * the folder picker or a folder dropped on it opens New session on that
 * folder, which chooses the App as it always does (its stated choice with
 * its why, ⌘↩ or Start): one way to pick an App, never a second, older
 * one here (the critique: a bare App row, "quota unknown", the primary
 * mid-body). With no App yet, the add-an-app detour opens over this sheet
 * and, once an App is there, carries on to New session on the same
 * folder (Req.7).
 */

/** The preselect rule (Req.6, AJ-E1501): `lib/launch-pick`, the one
 * New session uses (a pick of yours, else the most room by the one order
 * by room). */
export function pickRecipe(
  recipes: LaunchRecipeInfo[],
  project: ProjectInfo | null,
  quotas: QuotaDisplayData[],
  accounts: AccountInfo[] = [],
): LaunchRecipeInfo | null {
  return pickLaunch(recipes, project, quotas, accounts)?.recipe ?? null;
}

/** A recent folder's line: the App last used there and when. */
function lastUsed(row: ProjectInfo, now: number): string {
  const app = row.accounts_used[row.accounts_used.length - 1];
  const when = row.last_activity_ms ? agoWords(row.last_activity_ms, now) : "";
  if (app) return when ? `Last used with ${app} · ${when}` : `Last used with ${app}`;
  return when ? `Worked in ${when}` : "Not worked in yet";
}

export function NewProjectSheet({
  projects,
  initialDirectory,
  onClose,
  onFolder,
  openLoginTerminal,
  onAccountsChanged,
}: {
  projects: ProjectInfo[];
  accounts: AccountInfo[];
  initialDirectory: string | null;
  onClose: () => void;
  /** F68: the folder chosen: New session opens on it. */
  onFolder: (directory: string) => void;
  openLoginTerminal: (id: string, title: string, options?: { select?: boolean; account?: string }) => void;
  onAccountsChanged: () => void;
}): JSX.Element {
  // AJ-E3619 rank 24 (D-126 batch 4): the folder is chosen, then
  // continued (one primary), so the sheet can show what it is making
  // before New session opens. The most recent folder starts chosen
  // (PAT-PD: the likely choice made, Return continues): tile, then
  // Continue, then New session's Start keeps flow (b) at 3 clicks.
  const sorted = useMemo(() => [...projects].sort((a, b) => (b.last_activity_ms ?? 0) - (a.last_activity_ms ?? 0)), [projects]);
  const [directory, setDirectory] = useState<string | null>(initialDirectory ?? sorted[0]?.root ?? null);
  const [recipes, setRecipes] = useState<LaunchRecipeInfo[] | null>(null);
  const [detour, setDetour] = useState(false);
  const [now] = useState(() => Date.now());
  // Esc closes it wherever focus is, even right after ⌘⇧N (as New session, #198).
  // While the add-app detour is open its own Escape leaves it and returns
  // here, the folder still chosen (Req.7): this sheet's listener, added
  // first, must not close the sheet under it.
  useEscapeCloses(() => {
    if (!detour) onClose();
  });
  const cardsRef = useRef<HTMLDivElement | null>(null);

  const reload = () => {
    void launchRecipesList().then(setRecipes);
  };
  useEffect(() => {
    funnelStep("b-new-project", "open");
    void launchRecipesList().then(setRecipes);
  }, []);

  // DLG-7: the keyboard starts on the chosen folder (never on ×).
  useEffect(() => {
    cardsRef.current?.querySelector<HTMLInputElement>("input[type='radio']:checked")?.focus();
  }, []);

  const chooseDirectory = (dir: string) => {
    funnelStep("b-new-project", "pick-dir");
    setDirectory(dir);
  };
  const { dragging, zone } = useFolderDrop(chooseDirectory); // wf03: a dropped folder

  // Past 5, a list of choices becomes a picker: four recent folders as
  // cards, the rest behind "Another project", its suggested ones first.
  const cards = sorted.length > 5 ? sorted.slice(0, 4) : sorted;
  const rest = sorted.length > 5 ? sorted.slice(4) : [];
  const known = sorted.find((row) => row.root === directory) ?? null;
  // A folder picked or dropped that isn't a card yet: its own card, first.
  const shown = directory !== null && !cards.some((row) => row.root === directory) ? [known ?? { root: directory, name: directory.split("/").pop() ?? directory }, ...cards] : cards;
  const name = directory?.split("/").pop() ?? null;
  const noApp = recipes !== null && recipes.length === 0;
  const go = () => {
    if (directory === null || noApp) return;
    // AJ-E305's funnel (open → pick-dir → launch): since the newest folder
    // starts chosen (AJ-E3619), Continue on it is where the folder is
    // picked; a step already logged by a change of folder isn't repeated.
    funnelStep("b-new-project", "pick-dir");
    onFolder(directory);
  };
  // Req.7: once the detour has added an App, New session opens on the
  // folder chosen, as before.
  const [resume, setResume] = useState(false);
  useEffect(() => {
    if (resume && !detour && directory !== null && recipes !== null && recipes.length > 0) onFolder(directory);
  }, [resume, detour, directory, recipes, onFolder]);

  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        size="L"
        className="rounded-card border border-hairline bg-surface shadow-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-project-title"
        headerClassName="flex items-start gap-3 px-6 pt-5 pb-4"
        header={
          <>
            <LogoTile icon={IconProjects} size={40} on />
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
              <h2 id="new-project-title" className="type-section">
                New project
              </h2>
              <p className="type-help">Choose its folder. New session then picks the app, as it always does.</p>
            </div>
            <Button variant="ghost" size="sm" type="button" onClick={onClose} aria-label="Close" title="Close (Esc)" className="-mr-2 -mt-1 size-7 shrink-0 px-0 text-ink-2">
              <IconClose aria-hidden="true" width={24} height={24} strokeWidth={2} className="shrink-0" />
            </Button>
          </>
        }
        bodyClassName={"px-6 pt-1 pb-6 " + (dragging ? "bg-accent-soft/40" : "")}
        bodyTestId="new-project-drop"
        bodyProps={zone}
        footerClassName="flex flex-wrap items-center justify-end gap-2 border-t border-hairline px-6 py-3"
        footer={
          <>
            <span className="mr-auto flex items-center gap-2 text-meta text-muted" data-testid="new-project-where">
              <IconFolderOpen aria-hidden="true" width={14} height={14} className="shrink-0" />
              Or drop a folder anywhere on this window.
            </span>
            <Button variant="ghost" type="button" onClick={onClose} aria-keyshortcuts="Escape">
              Cancel
            </Button>
            {!noApp && (
              <Button variant="primary" type="button" disabled={directory === null || recipes === null} onClick={go} data-testid="new-project-continue">
                {name ? `Continue with ${name}` : "Continue"}
                <IconArrowRight aria-hidden="true" width={16} height={16} />
              </Button>
            )}
          </>
        }
      >
        {/* A narrow window (390 wide): the fixed preview column overlaid the
            choice, Add an app under it unreachable (the a11y gate on #264).
            As FlowLayout does (DESIGN-SYSTEM, Making screens), under its room
            the preview folds into a summary strip above the choice. */}
        <div className="@container">
          <div className="grid grid-cols-[minmax(0,1fr)_17rem] items-start gap-6 @max-[600px]:grid-cols-1">
            <div className="flex min-w-0 flex-col gap-4">
              <div className="hidden @max-[600px]:block">
                <ProjectStrip directory={directory} />
              </div>
              {noApp && !detour && (
                <Alert
                  level="needs-you"
                  title="No app set up yet"
                  testId="no-account-detour"
                  actions={
                    <Button
                      size="sm"
                      variant="primary"
                      type="button"
                      onClick={() => {
                        setResume(true);
                        setDetour(true);
                      }}
                    >
                      Add an app
                    </Button>
                  }
                >
                  Add one, and {name ?? "the folder"} opens in New session with it, the folder kept.
                </Alert>
              )}
              <Section title="Where it lives" help={sorted.length > 0 ? "A recent folder, or another one" : undefined} testId="project-where">
                <div
                  ref={cardsRef}
                  className="flex flex-col gap-2.5"
                  onKeyDown={(event) => {
                    if (event.key === "Enter" && event.target instanceof HTMLInputElement && event.target.type === "radio") {
                      event.preventDefault();
                      go();
                    }
                  }}
                >
                  <RadioCards label="Where it lives" value={directory} onChange={chooseDirectory} testId="project-tiles">
                    {shown.map((row) => (
                      <RadioCard
                        key={row.root}
                        value={row.root}
                        logo={<LogoTile icon={IconProjects} size={32} on={directory === row.root} />}
                        title={row.name}
                        sub={"id" in row ? lastUsed(row, now) : homeRelative(row.root)}
                      />
                    ))}
                  </RadioCards>
                  <div className="flex flex-wrap items-center gap-2">
                    <Button
                      variant="secondary"
                      type="button"
                      onClick={() => void pickDirectory().then((picked) => picked && chooseDirectory(picked))}
                    >
                      <IconFolderOpen aria-hidden="true" width={16} height={16} />
                      Choose folder…
                    </Button>
                    {rest.length > 0 && (
                      <Picker
                        value={null}
                        placeholder="Another project…"
                        ariaLabel="Another project"
                        groups={[{ label: "Suggested", values: rest.slice(0, 3).map((row) => row.root) }]}
                        searchLabel="Search projects"
                        allHeading="All projects"
                        onChange={chooseDirectory}
                        options={rest.map((row) => ({ value: row.root, label: row.name, hint: lastUsed(row, now) }))}
                      />
                    )}
                  </div>
                </div>
              </Section>
            </div>
            <div className="min-w-0 @max-[600px]:hidden">
              <ProjectPreview directory={directory} known={known} />
            </div>
          </div>
        </div>
      </DialogFrame>

      {/* The inline flow (d) detour: once an app is there, New session
          opens on the folder chosen (Req.7). */}
      {detour && (
        <FirstRun
          mode="add"
          onDone={() => setDetour(false)}
          onAccountsChanged={() => {
            onAccountsChanged();
            reload();
          }}
          openLoginTerminal={openLoginTerminal}
        />
      )}
    </DialogOverlay>
  );
}

/** The preview folded (a narrow window): the project's name and folder. */
function ProjectStrip({ directory }: { directory: string | null }): JSX.Element {
  const name = directory?.split("/").pop() ?? null;
  return (
    <FlowPreviewStrip
      hero={{ logo: <LogoTile icon={IconProjects} size={24} on />, title: name ?? "No folder yet", pending: name === null }}
      summary={directory ? homeRelative(directory) : "Choose one below"}
      testId="new-project-preview-strip"
    />
  );
}

/** The project as it will be (WIZ-8): its folder, its repo, the App it
 * starts with, and its past sessions. */
function ProjectPreview({ directory, known }: { directory: string | null; known: ProjectInfo | null }): JSX.Element {
  const name = directory?.split("/").pop() ?? null;
  const app = known?.accounts_used[known.accounts_used.length - 1] ?? null;
  return (
    <FlowPreview
      label="Preview"
      hero={{
        logo: <LogoTile icon={IconProjects} size={40} on />,
        title: name ?? "No folder yet",
        sub: directory ? homeRelative(directory) : "Choose one on the left",
        pending: name === null,
      }}
      next="Next: New session, to start it"
      testId="new-project-preview"
    >
      <PreviewLine icon={IconFolderOpen}>Its folder as it is: nothing is moved or copied</PreviewLine>
      {known?.repo && <PreviewLine icon={IconGitBranch}>{known.repo}</PreviewLine>}
      <PreviewLine icon={IconTerminal} on>
        {app ? `Starts with ${app}, last used here` : "Starts with the app that has the most room"}
      </PreviewLine>
      <PreviewLine icon={IconSessions} pending={!known}>
        {known && known.history_sessions > 0 ? `${known.history_sessions} past sessions in History` : "Shows in Projects once it starts"}
      </PreviewLine>
    </FlowPreview>
  );
}
