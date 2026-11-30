/**
 * First run's and Add an app's "Bring in this folder?" step (AJ-E307,
 * moved out of FirstRun.tsx for AJ-E3619 rank 16): what's in the folder,
 * what AI Juggler copies and what it never touches, the name, and Bring
 * it in. The sign-in and anything else the import keeps back
 * (AJ-E1521) is listed under Never touched, never under Copied.
 */
import { useEffect, useState, type JSX, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Alert } from "../components/Alert";
import { CarryList } from "../components/FactPanel";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "../components/FlowPreview";
import { Button } from "../components/primitives";
import { Check } from "../components/StepCheck";
import { ToolLogo } from "../components/ToolLogo";
import { IconProfiles } from "../components/icons";
import { IconFolderOpen, IconKey, IconRename } from "../components/icons-actions";
import { accountImport, sourceInspect } from "../lib/ipc/account-import";
import { errorText, signedIn } from "../lib/bridge";
import { byteSize } from "../lib/compact";
import { funnelEvent, reasonCode } from "../lib/funnel";
import type { SourceInspectInfo } from "../types/generated/SourceInspectInfo";
import { colourAt } from "./FreshAccountStep";
import { countLogin } from "./FirstRunSigninStep";
import { folderOf } from "./FirstRunMore";
import { SYSTEM_NAME } from "../lib/machine-words";
import { stepWords } from "./FirstRunSteps";
import type { Signin } from "./FirstRun";

/** The setup wizard's slots: its foot, its end, its preview column and strip. */
type FolderSlots = { foot: HTMLElement | null; end: HTMLElement | null; preview: HTMLElement | null; summary: HTMLElement | null };

/** Where the system keeps a sign-in bound to its folder. */
const KEYCHAIN = `${SYSTEM_NAME} Keychain`;

/** A kept-back entry as the import says it ("name (why — more)"), shown
 * as its why first: "Your sign-in (.credentials.json)". */
export function keptBackWords(note: string): { name: string; words: string } {
  const match = /^(\S+) \((.+)\)$/.exec(note);
  if (!match) return { name: note, words: note };
  const why = match[2]!.split(" — ")[0]!;
  return { name: match[1]!, words: `${why.charAt(0).toUpperCase()}${why.slice(1)} (${match[1]!})` };
}

/** What the import copies and what it never touches. Copied: the
 * inspection's entries, the five largest, with their sizes, never one the
 * import keeps back. Never touched: the original folder, then each entry
 * the import keeps back (the inspection's `kept_back`, in the import
 * outcome's words), and a sign-in the Keychain holds for the original. */
export function carryOf(inspect: SourceInspectInfo): { copied: string[]; never: string[] } {
  const kept = "kept_back" in inspect && Array.isArray(inspect.kept_back) ? inspect.kept_back.filter((note): note is string => typeof note === "string").map(keptBackWords) : [];
  const keptNames = new Set(kept.map((entry) => entry.name.replace(/\/$/, "")));
  const copied = inspect.folders
    .filter((entry) => !keptNames.has(entry.name.replace(/\/$/, "")))
    .slice(0, 5)
    .map((entry) => `${entry.name} · ${byteSize(entry.bytes)}`);
  const never = ["The original folder", ...kept.map((entry) => entry.words), ...(inspect.keychain_bound ? [`Its sign-in, in the ${KEYCHAIN}`] : [])];
  return { copied, never };
}

/** The plain error for a failed import (duplicate, moved, or the rest). */
function importProblem(cause: unknown): { kind: "duplicate" | "moved" | "other"; text: string } {
  const text = errorText(cause);
  const code = typeof cause === "object" && cause !== null && "code" in cause ? cause.code : null;
  if (code === "already_imported" || text.includes("Already imported as")) {
    return { kind: "duplicate", text };
  }
  if (text.includes("not a directory") || text.includes("does not exist") || text.includes("may have moved")) {
    return { kind: "moved", text: "That folder moved or is gone. Pick it again." };
  }
  return { kind: "other", text };
}


export function FolderStep({
  path,
  provider,
  toolName,
  onBack,
  onPickAgain,
  onAddFresh,
  onImported,
  onDone,
  wizard = false,
  slots,
}: {
  /** The setup wizard's foot, its end, its preview column and strip. */
  slots?: FolderSlots;
  /** In the setup wizard: its step look (0.5.1 critique). */
  wizard?: boolean;
  path: string;
  provider: string;
  toolName: string;
  onBack: () => void;
  onPickAgain: () => void;
  onAddFresh: () => void;
  onImported: (signin: Signin | null) => void;
  onDone: () => void;
}): JSX.Element {
  // The check of this folder; a read for another folder counts as none.
  const key = `${provider}\n${path}`;
  const [read, setRead] = useState<{ key: string; inspect: SourceInspectInfo | null; error: string | null } | null>(null);
  const inspect = read?.key === key ? read.inspect : null;
  const inspectError = read?.key === key ? read.error : null;
  const folder = folderOf(path);
  const [label, setLabel] = useState(folder === ".claude" ? "Default" : folder.replace(/^\./, ""));
  useEffect(() => {
    let alive = true;
    const asked = `${provider}\n${path}`;
    void sourceInspect(provider, path).then(
      (found) => alive && setRead({ key: asked, inspect: found, error: null }),
      (cause) => alive && setRead({ key: asked, inspect: null, error: errorText(cause) }),
    );
    return () => {
      alive = false;
    };
  }, [provider, path]);
  const large = inspect !== null && inspect.total_bytes > inspect.ceiling_bytes;
  const { busy, problem, bringIn } = useBringIn(provider, path, label, onImported);
  const shortPath = path.replace(/^\/Users\/[^/]+/, "~");
  const usable = inspect !== null && inspect.is_config && !inspect.already_managed;
  // AJ-E3619 rank 16 (D-126 batch 3): the folder as one card led by its
  // tool's logo (RC-2), its size and sign-in as words; what is copied and
  // what is never touched as a CarryList (the raw file list's place), the
  // kept-back entries never under Copied; the Keychain note an info Alert;
  // the name a kit field with its help; a live preview of the app being
  // made (WIZ-8) in the wizard's preview column, folded to its strip under
  // 1180 px; the actions in the wizard's fixed foot, one primary at its
  // end (BTN-3, DLG-1).
  const name = label.trim() || folder;
  const canBringIn = usable && problem?.kind !== "moved" && problem?.kind !== "duplicate";
  return (
    <div className="flex flex-col gap-6" data-testid="first-run-folder">
      <div className="flex flex-col gap-2">
        <h1 className={stepWords(wizard).heading}>Bring in this folder?</h1>
        <p className={stepWords(wizard).lead}>AI Juggler makes its own copy. The folder itself isn't changed, and you can keep using it as before.</p>
      </div>
      <FolderCard path={path} shortPath={shortPath} provider={provider} toolName={toolName} inspect={inspect} checking={inspect === null && inspectError === null} />
      <FolderNotes inspect={inspect} inspectError={inspectError} toolName={toolName} large={large} />
      {usable && (
        <label className="flex max-w-md flex-col gap-1.5">
          <span className="text-meta font-medium text-ink">Name</span>
          <input
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            value={label}
            onChange={(event) => setLabel(event.target.value)}
            className="h-10 rounded-[10px] bg-control px-3 text-body text-ink outline-none inset-ring-1 inset-ring-frame focus:inset-ring-focus focus:ring-4 focus:ring-accent-soft"
            data-testid="first-run-folder-name"
          />
          <span className="text-meta text-muted">What it's for. Shown in the rail; change it any time.</span>
        </label>
      )}
      {usable && <CarryOf inspect={inspect} />}
      <ProblemAlert problem={problem} onDone={onDone} />
      {usable && <FolderPreview slots={slots} provider={provider} toolName={toolName} shortPath={shortPath} name={name} named={label.trim().length > 0} keychain={inspect.keychain_bound} />}
      <FolderFoot slots={slots} large={large} onBack={onBack} onPickAgain={onPickAgain} onAddFresh={onAddFresh}>
        {canBringIn ? (
          <Button variant="primary" disabled={busy || label.trim().length === 0} onClick={() => void bringIn(large)} data-testid="first-run-folder-bring-in">
            {busy ? "Bringing it in…" : large ? "Bring in settings only" : "Bring it in"}
          </Button>
        ) : null}
      </FolderFoot>
    </div>
  );
}

/** The folder as one card: its tool's logo, its path, and what's in it. */
function FolderCard({ path, shortPath, provider, toolName, inspect, checking }: { path: string; shortPath: string; provider: string; toolName: string; inspect: SourceInspectInfo | null; checking: boolean }): JSX.Element {
  return (
    <div className="flex items-center gap-3.5 rounded-card bg-surface px-4 py-3.5 inset-ring-1 inset-ring-frame" data-testid="first-run-folder-check">
      <ToolLogo tool={provider} kind="cli" size={40} />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="truncate font-mono text-body text-ink" title={path}>
          {shortPath}
        </span>
        {checking && <output className="text-meta text-muted">Checking what's in it…</output>}
        {inspect !== null && (
          <output className="flex flex-wrap items-center gap-x-1.5 text-meta text-ink-2">
            {toolName} · {inspect.file_count.toLocaleString()} files · {byteSize(inspect.total_bytes)}
            {inspect.truncated ? "+" : ""}
            {inspect.is_config &&
              (signedIn(inspect.login) ? (
                <span className="flex items-center gap-1">
                  · <Check className="text-success" />
                  Signed in
                </span>
              ) : (
                <span>· Needs sign-in</span>
              ))}
          </output>
        )}
      </span>
    </div>
  );
}

/** What stops or changes the bring-in, each an Alert at its level. */
function FolderNotes({ inspect, inspectError, toolName, large }: { inspect: SourceInspectInfo | null; inspectError: string | null; toolName: string; large: boolean }): JSX.Element {
  const usable = inspect !== null && inspect.is_config && !inspect.already_managed;
  return (
    <>
      {inspectError && (
        <Alert level="broken" title="Couldn't check this folder.">
          {inspectError}
        </Alert>
      )}
      {inspect !== null && inspect.keychain_bound && (
        <Alert level="info" testId="first-run-folder-keychain">
          You'll sign in once more after bringing it in: its sign-in is kept in the {KEYCHAIN} for the original folder.
        </Alert>
      )}
      {inspect !== null && !inspect.is_config && (
        <Alert level="broken" testId="source-not-config">
          This folder doesn't look like a {toolName} app's folder: no settings, sign-in or session history in it.
        </Alert>
      )}
      {inspect !== null && inspect.is_config && inspect.already_managed && (
        <Alert level="info" testId="first-run-folder-managed">
          This folder is already in AI Juggler.
        </Alert>
      )}
      {usable && large && (
        <Alert level="needs-you" testId="first-run-folder-large">
          Its session history is large ({byteSize(inspect.total_bytes)}). Bring in the settings only, or set up a new app instead.
        </Alert>
      )}
    </>
  );
}

/** The app being made, live, in the wizard's preview column and its strip. */
function FolderPreview({ slots, provider, toolName, shortPath, name, named, keychain }: { slots: FolderSlots | undefined; provider: string; toolName: string; shortPath: string; name: string; named: boolean; keychain: boolean }): JSX.Element {
  return (
    <>
      {slots?.preview &&
        createPortal(
          <FlowPreview
            hero={{ logo: <ToolLogo tool={provider} kind="cli" size={40} />, title: name, sub: `${toolName} · a copy of ${shortPath}`, pending: !named }}
            next={keychain ? "Next: sign in once more, then the rest of setup" : "Next: the rest of setup"}
            testId="first-run-folder-preview"
          >
            <PreviewLine icon={IconFolderOpen}>Its own folder, copied from {shortPath}</PreviewLine>
            <PreviewLine icon={IconRename} on>
              Named {name}
            </PreviewLine>
            <PreviewLine icon={IconKey} pending={keychain}>
              {keychain ? "Signs in once more, with its own page" : "Signed in already"}
            </PreviewLine>
            <PreviewLine icon={IconProfiles}>Shows in the rail and Accounts once made</PreviewLine>
          </FlowPreview>,
          slots.preview,
        )}
      {slots?.summary && createPortal(<FlowPreviewStrip hero={{ logo: <ToolLogo tool={provider} size={24} />, title: name }} summary={`a copy of ${shortPath}`} />, slots.summary)}
    </>
  );
}

/** Bring it in: the copy, its funnel events, and what stopped it. */
function useBringIn(provider: string, path: string, label: string, onImported: (signin: Signin | null) => void): { busy: boolean; problem: ReturnType<typeof importProblem> | null; bringIn: (degraded: boolean) => Promise<void> } {
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<ReturnType<typeof importProblem> | null>(null);
  const bringIn = async (degraded: boolean) => {
    setBusy(true);
    setProblem(null);
    funnelEvent("import_started");
    try {
      const result = await accountImport(provider, path, label.trim(), null, "manual", degraded);
      if (result.login === "expired") countLogin(provider, "expired");
      funnelEvent("import_completed", { degraded: result.degraded });
      onImported(
        signedIn(result.login)
          ? null
          : { accountId: result.account.id, label: result.account.label, loginNote: result.login_note, colour: colourAt(0), provider },
      );
    } catch (cause) {
      funnelEvent("import_failed", { reason_code: reasonCode(cause) });
      setProblem(importProblem(cause));
      setBusy(false);
    }
  };
  return { busy, problem, bringIn };
}

/** The step's way out and its one primary: in the wizard's fixed foot,
 * the primary at its end; elsewhere one row under the step. */
function FolderFoot({ slots, large, onBack, onPickAgain, onAddFresh, children }: { slots: FolderSlots | undefined; large: boolean; onBack: () => void; onPickAgain: () => void; onAddFresh: () => void; children: ReactNode }): JSX.Element {
  const actions = (
    <>
      <Button variant="ghost" onClick={onBack}>
        Back
      </Button>
      <Button variant="ghost" onClick={onPickAgain} data-testid="first-run-folder-again">
        Pick a different folder…
      </Button>
      {large && (
        <Button variant="ghost" onClick={onAddFresh}>
          Set up a new app instead
        </Button>
      )}
    </>
  );
  return slots?.foot && slots.end ? (
    <>
      {createPortal(<div className="flex flex-1 flex-wrap items-center gap-1">{actions}</div>, slots.foot)}
      {children && createPortal(children, slots.end)}
    </>
  ) : (
    <div className="flex flex-wrap items-center justify-between gap-4">
      <div className="flex flex-wrap items-center gap-1">{actions}</div>
      {children}
    </div>
  );
}

/** What stopped the bring-in, at its level (a duplicate is done already). */
function ProblemAlert({ problem, onDone }: { problem: ReturnType<typeof importProblem> | null; onDone: () => void }): JSX.Element | null {
  if (!problem) return null;
  return (
    <Alert
      level={problem.kind === "duplicate" ? "info" : "broken"}
      testId={`first-run-folder-${problem.kind}`}
      actions={
        problem.kind === "duplicate" ? (
          <Button size="sm" variant="secondary" onClick={onDone}>
            Done
          </Button>
        ) : undefined
      }
    >
      {problem.text}
    </Alert>
  );
}

/** What it copies and what it never touches. */
function CarryOf({ inspect }: { inspect: SourceInspectInfo }): JSX.Element | null {
  const carry = carryOf(inspect);
  if (carry.copied.length === 0) return null;
  return (
    <div className="rounded-card bg-surface px-4 py-3.5 inset-ring-1 inset-ring-frame" data-testid="source-breakdown">
      <CarryList label="What it copies" yes={{ label: "Copied", items: carry.copied }} no={{ label: "Never touched", items: carry.never }} />
    </div>
  );
}
