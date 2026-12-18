/**
 * One setup on first run's found step (and Accounts › Add an app's): its
 * tick, name, where it's used (chips), its sign-in and when it was used in
 * plain words, and where it is in bringing in. ▸ Details lists its folder,
 * each field with where it came from, and the scan's notes, verbatim. No
 * Found, Likely or Guessed words anywhere (AJ-E1545 F18; Add too, F29).
 */
import { useId, useState, type JSX } from "react";
import type { DiscoveredInfo } from "../types/generated/DiscoveredInfo";
import { Checkbox } from "../components/controls";
import { ToolLogo } from "../components/ToolLogo";
import { FoldChevron } from "../components/controls/FoldChevron";
import { Check } from "../components/StepCheck";
import type { DesktopProfile, Paired } from "./FirstRunToolGroup";
import { chooseAppFolder } from "../lib/choose-app-folder";
import { fieldRows, mayHaveExpired, rowConfidence, sourceWords } from "./first-run-confidence";
import { IconBone, TextBone } from "../components/skeleton";

export type RowProgress = { state: "pending" | "working" | "done" | "already" | "failed"; error?: string } | undefined;

/** The row's state at its right: the bring-in's progress (its sign-in is
 * in the status line). */
function RowState({ found, progress }: { found: DiscoveredInfo; progress: RowProgress }): JSX.Element {
  return (
    <span className="flex shrink-0 items-center justify-end gap-1.5 text-meta empty:hidden">
      {progress?.state === "working" ? (
        <span className="text-muted">Bringing in…</span>
      ) : progress?.state === "done" ? (
        <span className="flex items-center gap-1.5 text-ink"><Check className="text-success" />Brought in</span>
      ) : progress?.state === "already" ? (
        <span className="text-muted" title={progress.error}>Already in AI Juggler</span>
      ) : progress?.state === "failed" ? (
        <span className="text-ink-2">Couldn't bring in</span>
      ) : found.managed ? (
        <span className="text-muted">Already in AI Juggler</span>
      ) : null}
    </span>
  );
}

/** Where it's used: the desktop app and/or a terminal (AJ-E2327's pairing
 * joins a profile and its folder into one row). Every row has one (the
 * 0.5.1 walk's F1): a folder no desktop app is seen using is its tool's
 * terminal folder. */
function chipsOf(found: DiscoveredInfo, desktop: boolean): string[] {
  const open = found.in_use ?? [];
  const onDesktop = desktop || open.includes("desktop");
  const inTerminal = open.includes("terminal") || !onDesktop;
  return [onDesktop ? "Desktop" : null, inTerminal ? "Terminal" : null].filter((chip): chip is string => chip !== null);
}

/** Where it's used, in words ("Desktop app and terminal"; AJ-E3619: words in the help line, not chips). */
function whereWords(chips: string[]): string {
  const desktop = chips.includes("Desktop");
  const terminal = chips.includes("Terminal");
  return desktop && terminal ? "Desktop app and terminal" : desktop ? "Desktop app" : "Terminal";
}

/** An uncertain pairing asks, with the one thing to do about it (the
 * 0.5.1 walk's F2): "Choose its folder…" (AJ-E2327's), for an App already
 * added and for a profile not added yet alike. Before Add the pick is
 * kept with the profile and its Add links it (D-84: nothing is added
 * here); the row then follows the folder chosen. */
function PairingAsk({ paired }: { paired: Paired }): JSX.Element {
  const [done, setDone] = useState(false);
  if (done) return <span data-testid="first-run-unsure"> · Its folder was chosen</span>;
  return (
    <span data-testid="first-run-unsure">
      {" · Is this right? "}
      <button
        type="button"
        className="text-accent-hi hover:underline"
        onClick={(event) => {
          event.preventDefault();
          void chooseAppFolder(paired.id, paired.title, { added: paired.added }).then((chosen) => chosen && setDone(true));
        }}
      >
        Choose its folder…
      </button>
    </span>
  );
}

/** AJ-E3613: open or in use now, a still teal dot beside the row's own
 * muted words (D-117: never teal words, never a pulse). */
function LiveWords({ live, children }: { live: boolean; children: string }): JSX.Element {
  if (!live) return <span>{children}</span>;
  return (
    <span data-live="true">
      <span aria-hidden="true" className="mr-1 inline-block size-1.5 rounded-full bg-live align-[1px]" />
      {children}
    </span>
  );
}

/** Its sign-in, in plain words. */
function statusWords(found: DiscoveredInfo): string {
  if (found.login === "logged_in") return "Signed in";
  if (mayHaveExpired(found)) return "Its sign-in may have expired: you can sign in later";
  return "Not signed in: you can sign in later";
}

export function FoundRow({
  found,
  name,
  used,
  live,
  toolName,
  colour,
  paired,
  checked,
  disabled,
  progress,
  onCheck,
}: {
  found: DiscoveredInfo;
  name: string;
  used: string;
  /** Open or in use now (the used words show live). */
  live: boolean;
  toolName: string;
  colour: string;
  /** Its desktop profile, by AJ-E2327's evidence: one row for both. */
  paired?: Paired;
  checked: boolean;
  disabled: boolean;
  progress: RowProgress;
  onCheck: (checked: boolean) => void;
}): JSX.Element {
  const id = `first-run-${found.path}`;
  const detailsId = useId();
  const [open, setOpen] = useState(false);
  const confidence = rowConfidence(found);
  const source = sourceWords(found, toolName);
  return (
    // AJ-E3619 (D-126 batch 1, rank 5): a CheckRow's look. Its app's
    // logo leads (the desktop app's own icon, or a CLI's with the terminal
    // badge) where the colour dot was; the App's colour is the small dot
    // after its name; where it's used is words in the help line, not chips;
    // the tick sits at the right.
    <div className={"rounded-[10px] " + (found.managed ? "opacity-60" : "hover:bg-surface-2")} data-testid="first-run-row" data-confidence={confidence} data-kit="check-row">
      <div className="flex items-center gap-3 px-3 py-2">
        <label htmlFor={id} className={"flex min-w-0 flex-1 items-center gap-3 " + (found.managed ? "" : "cursor-pointer")}>
          <ToolLogo tool={found.harness} kind={paired ? "desktop" : "cli"} size={32} />
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="flex min-w-0 items-center gap-2">
              <span className="truncate text-body font-medium text-ink">{paired?.title ?? name}</span>
              <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={{ background: colour }} />
            </span>
            <span className="truncate text-meta text-muted" data-testid="first-run-status">
              {whereWords(chipsOf(found, paired !== undefined))} · {statusWords(found)} · <LiveWords live={live}>{used}</LiveWords>
              {paired && !paired.certain && <PairingAsk paired={paired} />}
            </span>
          </span>
          <RowState found={found} progress={progress} />
        </label>
        <button
          type="button"
          aria-expanded={open}
          aria-controls={detailsId}
          aria-label={`Details for ${name}`}
          onClick={() => setOpen((value) => !value)}
          className="flex shrink-0 items-center gap-1 rounded-md px-1.5 py-1 text-label text-muted outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
          data-testid="first-run-details-toggle"
        >
          <FoldChevron open={open} />
          Details
        </button>
        <Checkbox id={id} checked={checked} disabled={found.managed || disabled} onChange={(event) => onCheck(event.target.checked)} className="shrink-0" />
      </div>
      {open && (
        <div id={detailsId} className="flex flex-col gap-2 pb-3 pl-[56px] pr-5 text-label" data-testid="first-run-details">
          <p className="text-muted" data-testid="first-run-folder">
            Its folder: <span className="text-ink-2">{found.path.replace(/^\/Users\/[^/]+/, "~")}</span> · {source}
          </p>
          {/* AJ-E1545 (F18), F29: no Found/Likely/Guessed words, in the
              details either; where each came from says enough. */}
          <dl className="grid grid-cols-[auto_auto_1fr] items-baseline gap-x-3 gap-y-1">
            {fieldRows(found, { name, used }).map((row) => (
              <div key={row.field} className="contents" data-testid="first-run-field">
                <dt className="text-muted">{row.field}</dt>
                <dd className="text-ink">{row.value}</dd>
                <dd className="text-muted">from {row.source}</dd>
              </div>
            ))}
          </dl>
          {found.notes.length > 0 && (
            <ul className="flex flex-col gap-0.5 text-muted" data-testid="first-run-notes">
              {found.notes.map((note) => (
                <li key={note}>{note}</li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}

/** AJ-E1545 R2 (0.5.1 F35): a desktop profile with no folder row of its
 * own on the list (none found yet, or its folder is in AI Juggler
 * already), a row in its tool's group like the rest: its tick (never
 * ticked for the user: D-84), its name, the Desktop chip, whether it's
 * open, and the folder its sessions use when evidence names one. */
export function DesktopRow({
  profile,
  colour,
  checked,
  disabled,
  progress,
  onCheck,
}: {
  profile: DesktopProfile;
  colour: string;
  checked: boolean;
  disabled: boolean;
  progress: RowProgress;
  onCheck: (checked: boolean) => void;
}): JSX.Element {
  const id = `first-run-desktop-${profile.id}`;
  const settled = profile.added && progress === undefined;
  return (
    // AJ-E3619 (rank 5): as FoundRow, the desktop app's own icon leading.
    <div className={"rounded-[10px] " + (settled ? "opacity-60" : "hover:bg-surface-2")} data-testid="first-run-row" data-desktop={profile.id} data-kit="check-row">
      <label htmlFor={id} className={"flex min-w-0 items-center gap-3 px-3 py-2 " + (settled ? "" : "cursor-pointer")}>
        <ToolLogo tool={profile.tool} kind="desktop" size={32} />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex min-w-0 items-center gap-2">
            <span className="truncate text-body font-medium text-ink">{profile.title}</span>
            <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={{ background: colour }} />
          </span>
          <span className="truncate text-meta text-muted" data-testid="first-run-status">
            {"Desktop app · "}
            <LiveWords live={profile.running}>{profile.running ? "Open now" : "Not open now"}</LiveWords>
            {profile.folderName ? ` · its sessions' folder: ${profile.folderName}` : ""}
            {profile.folderName && !profile.certain && <PairingAsk paired={profile} />}
          </span>
        </span>
        <span className="flex shrink-0 items-center justify-end gap-1.5 text-meta empty:hidden">
          {progress?.state === "working" ? (
            <span className="text-muted">Bringing in…</span>
          ) : progress?.state === "done" ? (
            <span className="flex items-center gap-1.5 text-ink"><Check className="text-success" />Brought in</span>
          ) : progress?.state === "failed" ? (
            <span className="text-ink-2" title={progress.error}>Couldn't bring in</span>
          ) : settled ? (
            <span className="text-muted">Already in AI Juggler</span>
          ) : null}
        </span>
        <Checkbox id={id} checked={checked} disabled={settled || disabled} onChange={(event) => onCheck(event.target.checked)} className="shrink-0" />
      </label>
    </div>
  );
}

/** AJ-E3306 (pass2/03 §5 rule 3): a tool installed here with nothing set
 * up, offered as a fresh App beside the setups found: its tick (off until
 * the user ticks it; nothing is made without Bring in), the name it gets,
 * that it is installed but not set up, and that its sign-in comes after.
 * `installed` says the first part whole ("OpenCode 1.19.5 installed",
 * "Codex is installed"; F18: never "installed is installed"). */
export function FreshRow({
  tool,
  name,
  installed,
  colour,
  checked,
  disabled,
  progress,
  onCheck,
}: {
  tool: string;
  name: string;
  installed: string;
  colour: string;
  checked: boolean;
  disabled: boolean;
  progress: RowProgress;
  onCheck: (checked: boolean) => void;
}): JSX.Element {
  const id = `first-run-fresh-${tool}`;
  return (
    // AJ-E3619 (rank 5): the found rows' look: its tool's CLI logo, the
    // name and the App's colour, one help line, the tick at the right.
    <div className="rounded-[10px] hover:bg-surface-2" data-testid="first-run-fresh-row" data-tool={tool} data-kit="check-row">
      <label htmlFor={id} className="flex min-w-0 cursor-pointer items-center gap-3 px-3 py-2">
        <ToolLogo tool={tool} kind="cli" size={32} />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex min-w-0 items-center gap-2">
            <span className="truncate text-body font-medium text-ink">{name}</span>
            <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={{ background: colour }} />
          </span>
          <span className="truncate text-meta text-muted">{installed}, with nothing set up yet · AI Juggler sets it up in its own folder</span>
        </span>
        <span className="flex shrink-0 items-center justify-end gap-1.5 text-meta">
          {progress?.state === "working" ? (
            <span className="text-muted">Setting up…</span>
          ) : progress?.state === "done" ? (
            <span className="flex items-center gap-1.5 text-ink"><Check className="text-success" />Set up</span>
          ) : progress?.state === "failed" ? (
            <span className="text-ink-2" title={progress.error}>Couldn't set up</span>
          ) : (
            <span className="text-muted">Sign in after</span>
          )}
        </span>
        <Checkbox id={id} checked={checked} disabled={disabled} onChange={(event) => onCheck(event.target.checked)} className="shrink-0" />
      </label>
    </div>
  );
}

/** The scan step's hint, over the found apps' rows as they land (the
 * standing loading rule): the scan is the step itself, so its heading
 * says it at once (data-progress) and the rows are bones. */
export function ScanningHint({ hint }: { hint: string }): JSX.Element {
  return (
    <>
      <p className="text-sm text-ink-2">{hint}</p>
      <span aria-hidden="true" className="flex flex-col gap-2 pt-2">
        {[0, 1, 2].map((row) => (
          <span key={row} className="flex items-center gap-3 rounded-card bg-surface px-4 py-3">
            <IconBone size="size-8" />
            <span className="flex min-w-0 flex-1 flex-col">
              <TextBone size="body" width={row % 2 === 0 ? "w-1/3" : "w-2/5"} />
              <TextBone size="meta" width={row % 2 === 0 ? "w-1/2" : "w-3/5"} />
            </span>
          </span>
        ))}
      </span>
    </>
  );
}
