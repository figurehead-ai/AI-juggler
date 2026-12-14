/**
 * AJ-E1010 — Settings › General › About & updates. The version and the
 * channel's label (Beta on the beta channel; Req.3) are always shown. Updates are announced, never installed
 * silently: a check shows the new version and what changed, and nothing
 * happens until Install. Install writes a backup first (the way back),
 * then downloads, verifies the signature and installs. A failure leaves
 * the running version untouched and says why in plain words, with Try
 * again (the technical reason is behind Details). "Restart to update"
 * is the user's call, offered only when safe — no session running, no
 * switch in flight, no bring-in under way; until then the card says
 * what it waits for. A development build says it does not update.
 */
import { UpdateProgress } from "./UpdateProgress";
import { useEffect, useRef, useState, type JSX } from "react";
import { Button, Card } from "./primitives";
import { ReleaseNotes } from "./ReleaseNotes";
import { CardTitle } from "./CardTitle";
import { ChannelChip, channelLabel, shownChannel } from "./ChannelChip";
import { errorText } from "../lib/bridge";
import { goingBackOptions, goingBackOpenReleases, goingBackPrepare, onUpdateStatus, updateCheck, updateInstall, updateRestart, updateSetChannel, updateSetCheckOnLaunch, updateStatus } from "../lib/ipc/updates";
import type { GoingBackInfo } from "../types/generated/GoingBackInfo";
import type { UpdateStatusInfo } from "../types/generated/UpdateStatusInfo";
import { Disclosure, RadioCard, RadioCards } from "./controls";
import { IconShield } from "./icons";
import { IconUpdate } from "./icons-menu";
import { SettingSwitch } from "./SettingSwitch";
import { CHANNELS, EDITION_NOTE, FAILED_TITLE, splitNotes } from "./update-words";
// AJ-E3619 rank 22 (D-126 batch 4): the kit pieces the card moves to.
import { Alert } from "./Alert";
import { Section } from "./Section";
import { LogoTile } from "./ToolLogo";
import { RecommendedTag } from "./Pill";
import { IconCheck } from "./icons-controls";

/** A refused step in plain words: the backend's "invalid <subject>:"
 * framing (and a thrown Error's prefix) dropped, the sentence capitalised. */
export function updateErrorText(cause: unknown): string {
  const text = errorText(cause)
    .replace(/^Error:\s*/, "")
    .replace(/^invalid [a-z][a-z ]*:\s*/, "");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function when(ms: number): string {
  return new Date(ms).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
}

/** AJ-E1010 Req.2: "Go back to an earlier version" — shown only when a
 * copy of the data from before an upgrade is kept. Each choice explains
 * what is lost (what changed since) and what is kept, then asks once,
 * inline: going back puts that copy in place and quits, so the earlier
 * version can be installed and opened. */
function GoingBack({ appName }: { appName: string }): JSX.Element | null {
  const [options, setOptions] = useState<GoingBackInfo[]>([]);
  const [chosen, setChosen] = useState<GoingBackInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const question = useRef<HTMLParagraphElement>(null);
  const returnTo = useRef<number | null>(null);
  useEffect(() => {
    void goingBackOptions().then(setOptions, () => setOptions([]));
  }, []);
  // Focus follows the choice: into the question, back to its button.
  useEffect(() => {
    if (chosen) question.current?.focus();
    else if (returnTo.current !== null)
      document.querySelector<HTMLElement>(`[data-testid='going-back-${returnTo.current}']`)?.focus();
  }, [chosen]);
  if (options.length === 0) return null;
  const name = (option: GoingBackInfo) => option.version ?? "the version before the update";
  const go = async (option: GoingBackInfo) => {
    setBusy(true);
    setError(null);
    try {
      await goingBackPrepare(option.schema);
    } catch (cause) {
      setError(updateErrorText(cause));
    } finally {
      setBusy(false);
    }
  };
  return (
    // The 0.4.6 rc2 walk (P9): the app's Disclosure, a button an
    // accessibility press opens; a native <summary> wasn't one.
    <Disclosure className="text-label" summary="Go back to an earlier version" testId="going-back">
      <div className="mt-2 flex flex-col gap-2">
        {options.map((option) =>
          chosen?.schema === option.schema ? (
            <div
              key={option.schema}
              className="flex flex-col gap-2 rounded-lg bg-surface-2 p-3"
              data-testid="going-back-confirm"
            >
              <p ref={question} tabIndex={-1} className="font-medium text-ink outline-none">
                Go back to {name(option)}?
              </p>
              <p className="text-ink-2">
                Your data goes back to how it was on {when(option.kept_at_ms)}. Accounts, sessions and settings added or
                changed since then won't be in it. A copy of today's data stays in the data folder, but Bot's memory and
                Bot conversations are deleted for good.
              </p>
              <p className="text-ink-2">
                {appName} then quits: install {name(option)} from the releases page and open it. Opening this version
                again instead upgrades that data again.
              </p>
              <p>
                <button
                  type="button"
                  onClick={() => void goingBackOpenReleases(option.version ?? null)}
                  className="text-accent-hi underline underline-offset-2 outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
                  data-testid="going-back-releases"
                >
                  Open the releases page
                </button>
              </p>
              {error && (
                <p role="alert" className="text-ink" data-testid="going-back-error">
                  {error}
                </p>
              )}
              <div className="flex flex-wrap gap-2">
                <Button size="sm" variant="secondary"
                  disabled={busy}
                  onClick={() => void go(option)}
                  data-testid="going-back-go"
                >
                  Go back and quit
                </Button>
                <Button size="sm" variant="ghost"
                  disabled={busy}
                  onClick={() => {
                    returnTo.current = option.schema;
                    setChosen(null);
                    setError(null);
                  }}
                  data-testid="going-back-cancel"
                >
                  Cancel
                </Button>
              </div>
            </div>
          ) : (
            <div key={option.schema} className="flex flex-wrap items-center gap-2">
              <span className="min-w-0 flex-1 text-muted">
                A copy of your data from before the update on {when(option.kept_at_ms)} is kept: {name(option)} can
                open it.
              </span>
              <Button size="sm" variant="ghost"
                onClick={() => setChosen(option)}
                data-testid={`going-back-${option.schema}`}
              >
                Prepare to go back to {name(option)}
              </Button>
            </div>
          ),
        )}
      </div>
    </Disclosure>
  );
}

export function UpdatesCard({ focus = false }: { focus?: boolean } = {}): JSX.Element {
  const [status, setStatus] = useState<UpdateStatusInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    void updateStatus().then(setStatus);
    return onUpdateStatus(setStatus);
  }, []);
  // Opened from an update prompt: bring the card into view, focus on it.
  const loaded = status !== null;
  useEffect(() => {
    if (!focus || !loaded) return;
    heading.current?.scrollIntoView?.({ block: "start" });
    heading.current?.focus({ preventScroll: true });
  }, [focus, loaded]);
  const run = async (step: () => Promise<UpdateStatusInfo | void>) => {
    setBusy(true);
    setError(null);
    try {
      const next = await step();
      if (next) setStatus(next);
    } catch (cause) {
      setError(updateErrorText(cause));
    } finally {
      setBusy(false);
    }
  };
  if (!status) return <Card className="p-5" data-testid="settings-updates" />;
  const working = busy || ["checking", "backing_up", "downloading"].includes(status.state);
  // AJ-E3619 rank 22 (D-126 batch 4): what the card holds, top to
  // bottom: the version (Check now its ghost action), the release when one
  // is out (its own area: the one primary, Install; the summary in view,
  // the notes behind a fold, the backup said as a fact), then the
  // channel as RadioCards and the launch check. A failure is a broken
  // Alert with Try again.
  const offered = status.available && ["available", "failed", "backing_up", "downloading"].includes(status.state) ? status.available : null;
  const notes = offered?.notes ? splitNotes(offered.notes) : null;
  const installFailed = status.state === "failed" && status.available !== null;
  const checkFailed = status.state === "failed" && !status.available;
  return (
    <Card className="flex flex-col gap-4 p-5" data-testid="settings-updates">
      <div className="flex flex-wrap items-center gap-2">
        <CardTitle ref={heading} tabIndex={-1} id="settings-updates-title" className="scroll-mt-4 outline-none">
          About &amp; updates
        </CardTitle>
        {/* The ruling on R22: one line, no chip ("AI Juggler 0.1.0 · Beta
            channel"); the offered release keeps its own chip. */}
        <p className="text-body text-ink" data-testid="update-version">
          {status.app_name} {status.current_version}{" "}
          <span className="text-ink-2">
            ·{" "}
            {status.edition === "dev" ? (
              <span data-testid="channel-label">built on this computer</span>
            ) : (
              <>
                <span data-testid="channel-label">{channelLabel(shownChannel(status))}</span> channel
              </>
            )}
          </span>
        </p>
        {status.configured && status.state !== "installed" && !offered && !checkFailed && (
          <Button variant="ghost" size="sm" className="ml-auto" disabled={working} onClick={() => void run(() => updateCheck())} data-testid="update-check">
            {status.state === "checking" ? "Checking…" : "Check now"}
          </Button>
        )}
      </div>
      {EDITION_NOTE[status.edition] && (
        <p className="text-meta text-ink-2" data-testid="update-edition-note">
          {EDITION_NOTE[status.edition]}
        </p>
      )}
      {!status.configured ? (
        status.edition === "dev" ? null : (
          <p className="text-meta text-ink-2" data-testid="update-unconfigured">
            This is a development build: it does not update itself and never checks. Releases are on GitHub.
          </p>
        )
      ) : (
        <>
          <div aria-live="polite" className="flex flex-col gap-3" data-testid="update-state">
            {status.state === "up_to_date" && (
              <p className="flex items-center gap-2 text-meta text-ink-2">
                <IconCheck aria-hidden="true" width={14} height={14} className="text-success" />
                Up to date{status.checked_at_ms ? ` · checked ${when(status.checked_at_ms)}` : ""}
              </p>
            )}
            {offered && (
              <div className="flex flex-col gap-3 rounded-card bg-surface-2 p-4" data-testid="update-available">
                <div className="flex flex-wrap items-center gap-3.5">
                  <LogoTile icon={IconUpdate} size={40} on />
                  <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p className="type-section">
                      {status.app_name} {offered.version} is available
                    </p>
                    <p className="flex flex-wrap items-center gap-2 text-meta text-ink-2">
                      {offered.date_ms ? `Released ${new Date(offered.date_ms).toLocaleDateString([], { dateStyle: "medium" })}` : "Ready to install"}
                      <ChannelChip channel={status.channel} testId="update-available-channel" />
                    </p>
                  </div>
                  {["available", "failed"].includes(status.state) && (
                    <Button variant="primary" disabled={working} onClick={() => void run(() => updateInstall())} data-testid="update-install">
                      {installFailed ? "Try again" : `Install ${offered.version}`}
                    </Button>
                  )}
                </div>
                {notes?.summary && <p className="text-body text-ink">{notes.summary}</p>}
                {!offered.notes && <p className="text-meta text-ink-2">No release notes were published with this version.</p>}
                {notes && notes.rest !== "" && (
                  <Disclosure summary={`What's new in ${offered.version}`} testId="update-notes-fold">
                    <div
                      className="mt-2 flex max-h-48 flex-col gap-1 overflow-y-auto rounded text-meta text-ink-2 focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
                      data-testid="update-notes"
                      role="region"
                      aria-label={`What's new in ${offered.version}`}
                      tabIndex={0}
                    >
                      <ReleaseNotes text={notes.rest} />
                    </div>
                  </Disclosure>
                )}
                <p className="flex items-center gap-2 text-meta text-ink-2">
                  <IconShield aria-hidden="true" width={14} height={14} className="shrink-0 text-faint" />
                  Backs up {status.app_name}'s data first, so you can go back to {status.current_version}
                </p>
                {status.state === "backing_up" && <p className="text-meta text-ink">Backing up {status.app_name}'s data first…</p>}
                {status.state === "downloading" && <UpdateProgress progress={status.progress} />}
              </div>
            )}
            {status.state === "installed" && (
              <Alert
                level="info"
                title={`${status.available?.version ?? "The update"} is installed.`}
                testId="update-installed"
                actions={
                  status.restart_wait ? undefined : (
                    <Button size="sm" variant="primary" disabled={working} onClick={() => void run(() => updateRestart())} data-testid="update-restart">
                      Restart to update
                    </Button>
                  )
                }
              >
                It starts the next time {status.app_name} starts.
                {status.restart_wait && <span data-testid="update-restart-wait"> {status.restart_wait} Nothing restarts by itself.</span>}
                {status.backup_path && <span className="mt-1 block break-all text-ink-2">Backup from before: {status.backup_path}</span>}
              </Alert>
            )}
            {status.state === "failed" && status.error && (
              <Alert
                level="broken"
                live="alert"
                title={status.available ? (FAILED_TITLE[status.error_kind ?? ""] ?? "The update didn't finish") : "Couldn't check for updates"}
                testId="update-failed"
                actions={
                  checkFailed ? (
                    <Button size="sm" variant="secondary" disabled={working} onClick={() => void run(() => updateCheck())} data-testid="update-check">
                      Try again
                    </Button>
                  ) : undefined
                }
                below={
                  status.error_detail ? (
                    <Disclosure className="text-muted" summary="Details" testId="update-failed-details">
                      <p className="mt-1 break-all font-mono text-label">{status.error_detail}</p>
                    </Disclosure>
                  ) : undefined
                }
              >
                {status.error}
              </Alert>
            )}
            {error && (
              <Alert level="broken" live="alert" testId="update-error">
                {error}
              </Alert>
            )}
          </div>
          {status.channels.length > 1 && (
            <Section title="Update channel" help="Moving to a steadier channel keeps this version until that channel has a newer one. It never installs an older version." testId="update-channel">
              <RadioCards label="Update channel" value={status.channel} onChange={(id) => {
                  const picked = CHANNELS.find((option) => option.id === id)?.id;
                  if (picked && !working) void run(() => updateSetChannel(picked));
                }} columns={2}>
                {CHANNELS.filter((option) => status.channels.includes(option.id)).map((option) => (
                  <RadioCard
                    key={option.id}
                    value={option.id}
                    logo={<LogoTile icon={option.icon} size={32} on={status.channel === option.id} />}
                    title={option.title}
                    sub={option.consequence}
                    disabled={working}
                    reason="Wait for the update in progress"
                    testId={`update-channel-${option.id}`}
                  >
                    {option.id === "stable" && (
                      <span className="mt-1.5 flex">
                        <RecommendedTag />
                      </span>
                    )}
                  </RadioCard>
                ))}
              </RadioCards>
            </Section>
          )}
          <SettingSwitch
            id="update-check-on-launch"
            icon={IconUpdate}
            label={`Check for updates while ${status.app_name} runs`}
            hint="Asks for a new version at start, about every 6 hours, and when your computer wakes. Nothing installs until you choose Install."
            checked={status.check_on_launch}
            testId="update-check-on-launch"
            onChange={(on) => void run(() => updateSetCheckOnLaunch(on))}
          />
        </>
      )}
      <GoingBack appName={status.app_name} />
    </Card>
  );
}
