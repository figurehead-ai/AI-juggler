/**
 * AJ-E3619 (D-126, the d126 `addapp` mock): Add a fresh app's parts on
 * the kit. The tool card (its logo read at run time, what is installed,
 * Change tool where another tool is there to change to), the live
 * preview of the App being made (WIZ-8: it takes the form's values,
 * never a copy), and the page: a header with the tool's logo, the name
 * and the step marks "Name it · Sign in", the form beside its preview
 * (`FlowLayout`, the space under the preview left calm), and the foot
 * (`FlowFoot`: Cancel and the other ways in on the left, then Add, sign
 * in later and the one primary).
 */
import type { JSX, ReactNode } from "react";
import { ToolLogo } from "../components/ToolLogo";
import { FlowFoot, FlowLayout, type FlowAction } from "../components/FlowLayout";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "../components/FlowPreview";
import { StepMarks } from "../components/StepMarks";
import { Button } from "../components/primitives";
import { IconCopy, IconFolderOpen } from "../components/icons-actions";
import { IconProfiles } from "../components/icons";
import { IconLock } from "../components/bot/bot-icons";
import { ownSignIn } from "../lib/providers";
import { THIS_MACHINE_IN_TEXT } from "../lib/machine-words";
import type { ProviderInstallData } from "../lib/ipc/providers";
import type { SettingsChoice } from "../components/StartWithSettings";
import { Bone } from "../components/skeleton";

/** The steps of adding a fresh App, as its header marks them. */
export const FRESH_STEPS = ["Name it", "Sign in"] as const;

const kindOf = (install: ProviderInstallData | null) => (install?.kind === "desktop" ? "desktop" : "cli");

/** The tool the App is for: its logo, what is installed, Change tool. */
export function FreshToolCard({ provider, toolName, install, onChangeTool }: { provider: string; toolName: string; install: ProviderInstallData | null; onChangeTool?: () => void }): JSX.Element {
  const what = install?.kind === "desktop" ? "Desktop app" : "CLI";
  return (
    <div className="flex min-w-0 items-center gap-3.5 rounded-card bg-surface px-4 py-3.5 inset-ring-1 inset-ring-hairline" data-testid="fresh-tool">
      <ToolLogo tool={provider} kind={kindOf(install)} size={40} />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="text-body font-semibold text-ink">{toolName}</span>
        <span className="text-meta text-ink-2">
          {what} · installed on {THIS_MACHINE_IN_TEXT}
        </span>
      </span>
      {onChangeTool && (
        <button type="button" onClick={onChangeTool} className="shrink-0 rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="fresh-change-tool">
          Change tool
        </button>
      )}
    </div>
  );
}

/** What the preview says, from what the form holds. */
interface PreviewFacts {
  provider: string;
  toolName: string;
  install: ProviderInstallData | null;
  /** The name typed; empty, the one it will take shows quieter. */
  name: string;
  fallbackName: string;
  settings: SettingsChoice;
  /** An App of the same tool to copy from is offered. */
  offered: boolean;
  /** The settings row has focus: its line is lit. */
  editingSettings: boolean;
}

const settingsLine = (settings: SettingsChoice): { words: ReactNode; pending: boolean } => {
  if (!settings) return { words: "Starts with its own settings", pending: false };
  // While its settings are read, the line as it lands: the source named,
  // its count a bone (the standing loading rule).
  if (settings.pending)
    return {
      words: (
        <span className="inline-flex items-center gap-1.5" aria-busy="true">
          Settings from {settings.name}:<span className="sr-only">reading what it has</span>
          <Bone className="inline-block h-2.5 w-14 rounded align-middle" />
        </span>
      ),
      pending: true,
    };
  return { words: `Settings from ${settings.name}: ${settings.kinds === 1 ? "1 kind" : `${settings.kinds} kinds`}`, pending: false };
};

export function FreshPreview(facts: PreviewFacts): JSX.Element {
  const shown = facts.name.trim() || facts.fallbackName;
  const copied = settingsLine(facts.settings);
  return (
    <FlowPreview
      hero={{ logo: <ToolLogo tool={facts.provider} kind={kindOf(facts.install)} size={40} />, title: shown, sub: `${facts.toolName} · not signed in yet`, pending: !facts.name.trim() }}
      next="Next: sign in now, or later from Accounts"
      testId="fresh-preview"
    >
      <PreviewLine icon={IconFolderOpen}>Its own folder, apart from {facts.settings?.name ?? "what you use now"}</PreviewLine>
      {facts.offered && (
        <PreviewLine icon={IconCopy} on={facts.editingSettings} pending={copied.pending} testId="fresh-preview-settings">
          {copied.words}
        </PreviewLine>
      )}
      <PreviewLine icon={IconLock}>Signs in with {ownSignIn(facts.provider)}</PreviewLine>
      <PreviewLine icon={IconProfiles}>Shows in the rail and Accounts once made</PreviewLine>
    </FlowPreview>
  );
}

/** The preview folded, under 960 px. */
export function FreshStrip(facts: PreviewFacts): JSX.Element {
  return <FlowPreviewStrip hero={{ logo: <ToolLogo tool={facts.provider} kind={kindOf(facts.install)} size={24} />, title: facts.name.trim() || facts.fallbackName, pending: !facts.name.trim() }} summary={`${facts.toolName} · not signed in yet`} />;
}

/** The page: header, form and preview, foot. */
export function FreshPage({
  provider,
  install,
  preview,
  summary,
  cancel,
  links,
  secondary,
  primary,
  children,
}: {
  provider: string;
  install: ProviderInstallData | null;
  preview: ReactNode;
  summary: ReactNode;
  cancel: FlowAction;
  /** The other ways in (Import from a folder, Back, Look again). */
  links: readonly (FlowAction & { key: string })[];
  secondary?: FlowAction;
  primary: FlowAction;
  children: ReactNode;
}): JSX.Element {
  return (
    <div className="flex min-h-0 flex-1 flex-col" data-testid="first-run-fresh-page">
      <header data-tauri-drag-region className="grid h-[60px] shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-4 border-b border-divider px-6" data-dialog-part="header">
        <div className="flex min-w-0 items-center gap-3">
          <ToolLogo tool={provider} kind={kindOf(install)} size={24} />
          <h1 className="truncate type-section">Add a fresh app</h1>
        </div>
        <StepMarks steps={FRESH_STEPS} step={0} testId="fresh-steps" />
        <span />
      </header>
      <FlowLayout
        label="Add a fresh app"
        preview={preview}
        summary={summary}
        foot={
          <FlowFoot
            cancel={cancel}
            middle={
              <div className="flex min-w-0 flex-1 flex-wrap items-center gap-1">
                {links.map((link) => (
                  <Button key={link.key} variant="ghost" onClick={link.onClick} disabled={link.disabled} data-testid={link.testId}>
                    {link.label}
                  </Button>
                ))}
              </div>
            }
            secondary={secondary}
            primary={primary}
          />
        }
      >
        {children}
      </FlowLayout>
    </div>
  );
}
