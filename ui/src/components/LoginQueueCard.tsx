import { useEffect, useRef, useState } from "react";
import { Button } from "./primitives";
import { IconTerminal } from "./icons";
import { Alert } from "./Alert";
import { Disclosure } from "./controls";
import { DialogFooter } from "./DialogFrame";
import { IconCopy } from "./icons-actions";
import { IconUpRight } from "./icons-places";
import { accountLoginCommand, accountLoginState, loginOpenWeb } from "../lib/ipc/accounts";
import { errorText, signedIn } from "../lib/bridge";
import { terminalSpawnLogin } from "../lib/ipc/terminal-io";

/**
 * AJ-E308 Req.2/3/4: the ONE login-queue card shared by all three
 * doors (wizard, ReadyHome, Profiles modal) — identical states,
 * copy, and error handling. No door uses `window.alert` or leaves a
 * rejection unhandled.
 *
 * While mounted it polls the account's login state every 2 s (never
 * stealing focus) and re-probes immediately when the login terminal
 * exits (`terminalEnded` flips true); [Re-check] stays as the
 * fallback, never the only path. The status line is aria-live so
 * screen readers hear "Signed in" the moment it lands.
 *
 * 0.5.1 F82: one status mark (its colour carries the state), the tool
 * named instead of "vendor", and a tonal panel (no outline, PAT-SURF-1).
 * AJ-E3619: the steps are the dialog's step marks; the actions sit in its
 * fixed foot (`DialogFooter`; outside a dialog, in a row of their own).
 */

/** Per-state headline + action copy (Req.1/4) — words, never codes. */
export function loginStateCopy(state: string | null | undefined): {
  headline: string;
  detail: string;
  reopenLabel?: string;
} {
  switch (state) {
    case "signed_in":
    case "logged_in":
      return { headline: "Signed in", detail: "Detected here. Ready to launch anytime." };
    case "partial":
      return {
        headline: "Sign-in didn't finish",
        detail: "The sign-in stopped halfway. Reopen it and finish the steps.",
        reopenLabel: "Reopen sign-in",
      };
    case "expired":
      return {
        headline: "Sign-in expired",
        detail: "The saved sign-in expired. Sign in once more and it stays fresh.",
        reopenLabel: "Sign in again",
      };
    case "sso_pending":
      return {
        headline: "Finish in your browser",
        detail: "Finish in your browser/IdP window, then return here — we detect it.",
      };
    case "api_key":
      return {
        headline: "API key account",
        detail: "This app runs on an API key, so it needs no sign-in.",
      };
    case "unknown":
      return {
        headline: "Can't check right now",
        detail: "The sign-in check couldn't run. Sign in when online; nothing was changed.",
      };
    // 0.5.11: the sign-in is kept in the system Keychain, and it couldn't be asked.
    case "keychain_unknown":
      return {
        headline: "Can't check right now",
        detail: "This computer's Keychain couldn't be asked about this sign-in (it may be locked). Unlock this computer and check again; nothing was changed.",
      };
    default:
      return { headline: "Waiting…", detail: "Not signed in yet. We detect it here once you finish." };
  }
}

export function LoginQueueCard({
  accountId,
  label,
  providerName,
  initialState,
  loginNote,
  terminalEnded = false,
  onSpawned,
  onReady,
  onSkip,
  onDone,
  onCancel,
  compact = false,
}: {
  /** The dialog's Cancel, in its foot (AJ-E3619). */
  onCancel?: () => void;
  accountId: string;
  label: string;
  providerName: string;
  initialState: string | null | undefined;
  loginNote?: string | null;
  /** Flips true when the login terminal exited — an immediate
   * re-probe beats the next poll tick (Req.2). */
  terminalEnded?: boolean;
  onSpawned?: (terminalId: string) => void;
  /** Fired when the poll auto-detects a ready state — the queue
   * advances without any click (Req.2's "we detect it"). */
  onReady?: () => void;
  onSkip?: () => void;
  onDone?: () => void;
  compact?: boolean;
}) {
  const [state, setState] = useState(initialState);
  const [command, setCommand] = useState("");
  const [copied, setCopied] = useState(false);
  const [spawnError, setSpawnError] = useState<string | null>(null);
  const alive = useRef(true);

  useEffect(() => {
    alive.current = true;
    void accountLoginCommand(accountId).then((found) => {
      if (alive.current) setCommand(found);
    });
    return () => {
      alive.current = false;
    };
  }, [accountId]);

  // The 2-second poll (Req.2): runs only while mounted, never
  // touches focus; stops itself once signed in.
  useEffect(() => {
    if (signedIn(state)) return;
    const tick = async () => {
      const next = await accountLoginState(accountId).catch(() => null);
      if (alive.current && next !== null) setState(next);
    };
    void tick();
    const timer = window.setInterval(() => void tick(), 2_000);
    return () => window.clearInterval(timer);
  }, [accountId, state]);

  // PTY-exit re-probe: the terminal ended — probe NOW.
  useEffect(() => {
    if (!terminalEnded) return;
    void accountLoginState(accountId).then((next) => {
      if (alive.current) setState(next);
    });
  }, [terminalEnded, accountId]);

  const ready = signedIn(state);
  const copy = loginStateCopy(state);

  // Auto-detect hands the moment to the queue (no click needed).
  useEffect(() => {
    if (ready) onReady?.();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready]);

  const spawn = async () => {
    setSpawnError(null);
    try {
      const terminal = await terminalSpawnLogin(accountId);
      onSpawned?.(terminal.id);
    } catch (cause) {
      // Handled inline — never an alert, never an unhandled
      // rejection (Req.3).
      setSpawnError(errorText(cause));
    }
  };

  // One mark before the headline; its colour carries the state: green
  // when ready, amber when the sign-in needs redoing, a quiet dot when
  // it can't be checked, the live breathing dot while we wait.
  const mark = ready
    ? "bg-success"
    : state === "expired" || state === "partial"
      ? "bg-warning"
      : state === "unknown" || state === "keychain_unknown"
        ? "bg-faint"
        : "bg-live animate-breathe";

  // AJ-E3619 (D-126 batch 1, rank 4): one status line on the inset
  // tone, a sign-in that needs redoing as a needs-you Alert, the other
  // ways behind one fold (the command quiet, not green), and the actions
  // in the dialog's fixed foot: Check now on the left, Cancel (or Skip
  // for now), then the one primary.
  const redo = state === "expired" || state === "partial";
  const open = !ready && state !== "api_key";
  // Not signed in yet: what Start sign-in does; any other state its own words.
  const waiting = !ready && !redo && !["api_key", "sso_pending", "unknown", "keychain_unknown"].includes(state ?? "");
  return (
    <div className="flex flex-col gap-4" data-testid="login-queue-card" data-state={state ?? "unknown"}>
      <LoginStatus redo={redo} waiting={waiting} mark={mark} headline={copy.headline} detail={copy.detail} label={label} providerName={providerName} loginNote={loginNote} />

      {open && !compact && (
        <Disclosure summary="Other ways to sign in" testId="login-other-ways">
          <div className="mt-3 flex flex-col gap-3 pl-5">
            <div className="flex flex-col gap-1.5">
              <span className="text-meta font-medium text-ink">In your own terminal</span>
              <div className="flex items-start gap-2">
                <code className="min-w-0 flex-1 rounded-[10px] bg-surface-2 px-3 py-2 font-mono text-label leading-relaxed text-ink-2 [overflow-wrap:anywhere]">
                  {command || "…"}
                </code>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={async () => {
                    await navigator.clipboard.writeText(command).catch(() => null);
                    setCopied(true);
                    window.setTimeout(() => setCopied(false), 1500);
                  }}
                >
                  <IconCopy width={14} height={14} />
                  {copied ? "Copied" : "Copy"}
                </Button>
              </div>
            </div>
            <button type="button" className="flex w-fit items-center gap-1 text-meta text-accent-hi hover:underline" onClick={() => void loginOpenWeb(providerName)}>
              Open {providerName}'s sign-in page
              <IconUpRight aria-hidden="true" width={13} height={13} />
            </button>
          </div>
        </Disclosure>
      )}

      {spawnError && (
        <Alert level="broken" title="Sign-in didn't open.">
          {spawnError}
        </Alert>
      )}

      <DialogFooter>
        {open ? (
          <>
            <Button variant="ghost" className="mr-auto" onClick={() => void accountLoginState(accountId).then((next) => setState(next))}>
              Check now
            </Button>
            {onSkip ? (
              <Button variant="secondary" onClick={onSkip} data-testid="signin-skip">
                Skip for now
              </Button>
            ) : (
              onCancel && (
                <Button variant="ghost" onClick={onCancel}>
                  Cancel
                </Button>
              )
            )}
            <Button variant="primary" onClick={() => void spawn()} data-autofocus>
              <IconTerminal width={16} height={16} />
              {copy.reopenLabel ?? "Start sign-in"}
            </Button>
          </>
        ) : (
          onDone && (
            <Button variant="primary" onClick={onDone}>
              Continue
            </Button>
          )
        )}
      </DialogFooter>
    </div>
  );
}

/** The card's status: a sign-in to redo as a needs-you Alert; otherwise
 * the state dot, the headline and one line, on the inset tone. */
function LoginStatus({ redo, waiting, mark, headline, detail, label, providerName, loginNote }: { redo: boolean; waiting: boolean; mark: string; headline: string; detail: string; label: string; providerName: string; loginNote?: string | null }) {
  if (redo)
    return (
      <Alert level="needs-you" title={<span aria-live="polite" data-testid="login-status">{headline}.</span>}>
        <span data-testid="login-detail">{detail}</span>
      </Alert>
    );
  return (
    <div className="flex items-start gap-3 rounded-xl bg-surface-2 px-4 py-3">
      <span aria-hidden="true" className={"mt-[7px] size-2 shrink-0 rounded-full " + mark} data-testid="login-mark" />
      <div className="flex min-w-0 flex-col gap-0.5">
        <p className="text-body font-medium text-ink" aria-live="polite" data-testid="login-status">
          {waiting ? `${label} isn't signed in yet` : headline}
        </p>
        <p className="text-meta text-ink-2" data-testid="login-detail">
          {waiting ? `Start sign-in opens ${providerName}'s own sign-in in a terminal. AI Juggler sees it finish and carries on by itself.` : detail}
          {loginNote ? ` ${loginNote}` : ""}
        </p>
      </div>
    </div>
  );
}
