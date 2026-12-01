/**
 * Add a fresh app (AJ-E1023): a name, and AJ-E1508's "Start with the
 * same settings as …" an App of the same tool. The App is made in AI
 * Juggler's own folder; what couldn't be copied is said before sign-in.
 *
 * AJ-E3619 (D-126, the d126 `addapp` mock): on its own (Add an app) it is
 * a page of its own, `FreshPage`: the step marks in the header, "Step 1
 * of 2" over "A fresh <tool> app", the tool's card, the name, the
 * settings to start with as Copied · Never copied, and the live preview
 * beside them; the actions in the foot. Inside the setup wizard (whose
 * frame, steps and foot are its own) the same form, its actions under it.
 */
import { useMemo, useState, type JSX, type ReactNode } from "react";
import { Button } from "../components/primitives";
import { FlowHead } from "../components/FlowLayout";
import { IconArrowRight } from "../components/bot/bot-icons";
import { FreshPage, FreshPreview, FreshStrip, FreshToolCard } from "./FreshAppParts";
import { ProvidersTerms } from "./FirstRunSteps";
import type { ProviderInstallData } from "../lib/ipc/providers";
import { StartWithSettings, type SettingsChoice } from "../components/StartWithSettings";
import { SwitchSetupResults } from "../components/SwitchSetupList";
import { createAccount } from "../lib/ipc/accounts";
import { errorText, signedIn } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { accountSettingsApply } from "../lib/ipc/accountSettings";
import type { AppliedInfo } from "../lib/ipc/switchSetup";
import { ownSignIn } from "../lib/providers";
import type { Signin } from "./FirstRun";
import { appColor } from "../lib/marks";

/** A name for a new account that no account has yet ("Claude Code 2"). */
export function freeLabel(base: string, taken: string[]): string {
  const used = new Set(taken.map((label) => label.trim().toLowerCase()));
  if (!used.has(base.toLowerCase())) return base;
  for (let n = 2; ; n += 1) if (!used.has(`${base} ${n}`.toLowerCase())) return `${base} ${n}`;
}

/** The colour an App brought in at this place is expected to wear
 * (AJ-E3206): Apps take the least-used colour slot as they are stored,
 * ties to the lowest, so on a fresh install the nth brought in gets slot n.
 * The App's page shows the one it got. */
export const colourAt = (index: number) => appColor(index);

export function FreshAccountStep({
  toolName,
  provider,
  taken,
  accounts,
  canGoBack,
  onBack,
  onImportFolder,
  onLookAgain,
  onCreated,
  page = false,
  install = null,
  onCancel,
  onChangeTool,
}: {
  toolName: string;
  provider: string;
  taken: string[] | null;
  /** Every account, for AJ-E1508's "Start with the same settings as …". */
  accounts: AccountInfo[];
  canGoBack: boolean;
  onBack: () => void;
  onImportFolder: () => void;
  /** AJ-E2906: Add account found nothing new and came straight here; a
   * scan again, back to the found list when it finds something. */
  onLookAgain?: (() => void) | null;
  onCreated: (signin: Signin | null) => void;
  /** AJ-E3619: a page of its own (Add an app), not a step in the setup
   * wizard's frame. */
  page?: boolean;
  /** The tool's install, for its card's line. */
  install?: ProviderInstallData | null;
  /** The page's Cancel (Escape does the same). */
  onCancel?: () => void;
  /** Back to the tool chooser; only where another tool is there to choose. */
  onChangeTool?: () => void;
}): JSX.Element {
  const [label, setLabel] = useState<string | null>(null);
  const shown = label ?? (taken === null ? "" : freeLabel(toolName, taken));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [settings, setSettings] = useState<SettingsChoice>(null);
  // What couldn't be copied, shown before moving on.
  const [unfinished, setUnfinished] = useState<{ results: AppliedInfo[]; next: Signin | null; target: string } | null>(null);
  // The settings row has focus: the preview lights its line.
  const [editing, setEditing] = useState(false);
  const sources = useMemo(() => accounts.filter((account) => account.provider === provider), [accounts, provider]);
  // rc31 (P8, FL1): "Add, sign in later", as first run's Sign in later:
  // the App is added signed out (its card says "Not signed in · Sign
  // in"), e.g. a tool installed with no account for it yet.
  const create = async (later = false) => {
    setBusy(true);
    setError(null);
    try {
      const account = await createAccount(provider, shown.trim(), null);
      const next = later || signedIn(account.login_state)
        ? null
        : { accountId: account.id, label: account.label, loginNote: null, colour: colourAt(taken?.length ?? 0), provider };
      if (settings) {
        const results = await accountSettingsApply(account.id, settings.source, settings.picked).catch((cause) => [
          { offer: "", record: null, message: errorText(cause), note: null },
        ]);
        // What couldn't be copied, and what the user should know about
        // what was (a status line that runs a script from the other
        // account's folder), is said before moving on.
        if (results.some((result) => result.record === null || result.note !== null)) {
          setUnfinished({ results, next, target: account.label });
          setBusy(false);
          return;
        }
      }
      onCreated(next);
    } catch (cause) {
      setError(errorText(cause));
      setBusy(false);
    }
  };
  const blocked = busy || shown.trim().length === 0 || settings?.pending === true;
  if (unfinished) {
    const done = (
      <div className="flex flex-col gap-6" data-testid="first-run-fresh-settings">
        <FlowHead eyebrow="Step 1 of 2" title={`${unfinished.target} is ready.`} as="h2" testId="fresh-ready-head" />
        <SwitchSetupResults target={unfinished.target} results={unfinished.results} />
        {!page && (
          <div className="flex justify-end">
            <Button variant="primary" onClick={() => onCreated(unfinished.next)} data-autofocus>
              Continue
            </Button>
          </div>
        )}
      </div>
    );
    if (!page) return done;
    return (
      <FreshPage provider={provider} install={install} preview={null} summary={null} cancel={{ label: "Cancel", onClick: () => onCancel?.() }} links={[]} primary={{ label: "Continue", onClick: () => onCreated(unfinished.next), testId: "fresh-continue" }}>
        {done}
      </FreshPage>
    );
  }
  const submit = () => {
    // Enter waits for what the account offers, as the button does
    // (re-review of AJ-E1508: Enter copied nothing).
    if (!blocked) void create();
  };
  const facts = { provider, toolName, install, name: shown, fallbackName: toolName, settings, offered: sources.length > 0, editingSettings: editing };
  const later = { label: "Add, sign in later", onClick: () => void create(true), disabled: blocked, testId: "first-run-fresh-later" };
  const primary = {
    label: busy ? "Setting it up…" : (
      <>
        Create and sign in
        <IconArrowRight aria-hidden="true" width={16} height={16} />
      </>
    ),
    onClick: submit,
    disabled: blocked,
    testId: "first-run-fresh-create",
  };
  const links = [
    ...(canGoBack ? [{ key: "back", label: "Back", onClick: onBack }] : []),
    { key: "folder", label: "Import from a folder instead…", onClick: onImportFolder },
    ...(onLookAgain ? [{ key: "again", label: "Look again", onClick: onLookAgain, testId: "first-run-look-again" }] : []),
  ];
  const form: ReactNode = (
    <form
      className="flex flex-col gap-6"
      data-testid="first-run-fresh"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      <FlowHead eyebrow="Step 1 of 2" title={`A fresh ${toolName} app`} as="h2" testId="fresh-head">
        Its own folder, apart from what you use now. You sign in with {ownSignIn(provider)}; AI Juggler never sees your password.
      </FlowHead>
      <FreshToolCard provider={provider} toolName={toolName} install={install} onChangeTool={onChangeTool} />
      <div className="flex flex-col gap-2">
        <label htmlFor="first-run-fresh-name" className="text-meta font-medium text-ink">
          Name
        </label>
        <input
          id="first-run-fresh-name"
          aria-describedby="first-run-fresh-name-hint"
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
          autoFocus
          value={shown}
          onChange={(event) => setLabel(event.target.value)}
          placeholder="e.g. Work, Personal"
          className="h-11 w-full rounded-[10px] bg-surface px-3.5 text-body text-ink outline-none inset-ring-1 inset-ring-hairline/75 placeholder:text-muted focus-visible:inset-ring-[1.5px] focus-visible:inset-ring-accent focus-visible:ring-4 focus-visible:ring-accent-soft"
          data-testid="first-run-fresh-name"
        />
        <span id="first-run-fresh-name-hint" className="text-meta text-muted">
          What it's for. You can rename it later; its plan comes from the account it signs in to.
        </span>
      </div>
      <div onFocus={() => setEditing(true)} onBlur={() => setEditing(false)}>
        <StartWithSettings sources={sources} onChange={setSettings} />
      </div>
      {error && (
        <p className="text-meta text-danger" role="alert" data-testid="first-run-fresh-error">
          {error}
        </p>
      )}
      {!page && (
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex flex-wrap items-center gap-1">
            {links.map((link) => (
              <Button key={link.key} variant="ghost" type="button" onClick={link.onClick} data-testid={link.testId}>
                {link.label}
              </Button>
            ))}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Button variant="secondary" type="button" onClick={later.onClick} disabled={later.disabled} data-testid={later.testId}>
              {later.label}
            </Button>
            <Button variant="primary" type="submit" disabled={blocked} data-testid={primary.testId}>
              {primary.label}
            </Button>
          </div>
        </div>
      )}
      {/* AJ-E1548 R11: the providers' terms, closed (PAT-SER-7). */}
      <ProvidersTerms tools={[provider]} />
    </form>
  );
  if (!page) return form;
  return (
    <FreshPage provider={provider} install={install} preview={<FreshPreview {...facts} />} summary={<FreshStrip {...facts} />} cancel={{ label: "Cancel", onClick: () => onCancel?.(), testId: "fresh-cancel" }} links={links} secondary={later} primary={primary}>
      {form}
    </FreshPage>
  );
}
