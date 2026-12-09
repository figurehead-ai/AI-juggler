import { useEffect, useRef, useState } from "react";
import { Button } from "./primitives";
import { Disclosure, RadioCard, RadioCards, type ControlIcon } from "./controls";
import { Alert } from "./Alert";
import { Fact, FactPanel } from "./FactPanel";
import { Section } from "./Section";
import { LogoTile } from "./ToolLogo";
import { IconHelpers, IconShield, IconSubtasks } from "./icons";
import { IconStop } from "./icons-actions";
import { IconClock } from "./icons-menu";
import { errorText } from "../lib/bridge";
import { killDisplayName, probablyWords } from "../lib/process-words";
import { proofWords } from "../lib/process-states";
import { KillReport, sayStopped } from "./KillReport";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

/**
 * AJ-E507: the verify-before-kill sheet — the ONLY manual kill path
 * (pass2 §9.2/§9.3). Three steps, no one-click kill anywhere and no
 * "Don't ask again":
 *
 *   1. Verify (automatic on open): re-run the E503 identity check
 *      NOW, re-read exe/cmdline/cwd/ports, list the PGID collateral.
 *      Failed verification becomes the copy-exact explanation with
 *      the kill button REMOVED from the DOM — never
 *      disabled-with-tooltip (Req.2).
 *   2. Scope: this process only / process + helpers (PGID) / whole
 *      Instance tree — defaulting to the narrowest scope that covers
 *      the stated goal (`free :5173` ⇒ process-only).
 *   3. Confirm with a consequence-named button, then the visible
 *      grace countdown (cancellable, aria-live at 1 s), per-process
 *      exit ticks, and the honest outcome report (`already gone` is
 *      success; a still-held port is reported, never claimed freed).
 *
 * Keyboard: `Esc` cancels any step including mid-grace; `⌘⏎`
 * confirms only on the confirm step; focus returns to the
 * originating row on close (WCAG 2.4.3).
 */

export interface KillMemberInfo {
  pid: number;
  pgid: number | null;
  exe: string;
  cmdline: string;
  role_guess: string;
  unsaved_state_warning: string | null;
  from_ledger: boolean;
}

export interface KillVerifyData {
  /** AJ-E511: the machine that owns the target (`This Mac`
   * locally — every kill payload names its machine). */
  machine_id?: string;
  pid: number;
  session: string;
  verified: boolean;
  refusal: string | null;
  exe_path: string;
  cmdline: string;
  cwd: string;
  ports: number[];
  pgid: number | null;
  escaped_group: boolean;
  members: KillMemberInfo[];
  tree_pids: number[];
  platform: string;
  grace_secs: number;
  provider: string;
  account_id: string | null;
  project_id: string | null;
}

export interface StillHoldingInfo {
  port: number;
  pid: number;
  exe: string;
}

export interface KillMemberOutcomeInfo {
  pid: number;
  outcome: string;
}

export interface KillExecuteData {
  refusal: string | null;
  members: KillMemberOutcomeInfo[];
  cancelled: boolean;
  all_succeeded: boolean;
  still_holding: StillHoldingInfo[];
  reoffer_pid: number | null;
}

export type KillScope = "pid" | "pgid" | "tree";

/** AJ-E3619 rank 15 (D-126 batch 2): each scope's icon on its card. */
const SCOPE_ICONS: Record<KillScope, ControlIcon> = { pid: IconStop, pgid: IconHelpers, tree: IconSubtasks };

export interface KillBridge {
  verify: (session: string, pid: number) => Promise<KillVerifyData>;
  execute: (
    session: string,
    pid: number,
    scope: KillScope,
    attempt: string,
    goalPort: number | null,
  ) => Promise<KillExecuteData>;
  cancel: (attempt: string) => Promise<void>;
  liveness: (pids: number[]) => Promise<boolean[]>;
}

// Dynamic import (the vi.mock TDZ rule).
export const defaultKillBridge: KillBridge = {
  verify: (session, pid) =>
    import("../lib/ipc/kill").then((bridge) => bridge.killVerify(session, pid)),
  execute: (session, pid, scope, attempt, goalPort) =>
    import("../lib/ipc/kill").then((bridge) =>
      bridge.killExecute(session, pid, scope, attempt, goalPort),
    ),
  cancel: (attempt) =>
    import("../lib/ipc/kill").then((bridge) => bridge.killCancel(attempt)),
  liveness: (pids) =>
    import("../lib/ipc/kill").then((bridge) => bridge.killLiveness(pids)),
};

export const KILL_SCOPES: { id: KillScope; label: string; hint: string }[] = [
  { id: "pid", label: "This process only", hint: "The narrowest choice" },
  // ADR-0010: a helper not in the spawn ledger is never stopped.
  { id: "pgid", label: "This process and its helpers", hint: "The ones AI Juggler can verify" },
  { id: "tree", label: "Whole session tree", hint: "Every process of this session still running" },
];

// The short process name lives with the other process words (the
// shared row names its processes the same way).
export { killDisplayName } from "../lib/process-words";

type Phase = "verifying" | "ready" | "refused" | "running" | "report";

export function KillSheet(props: {
  session: string;
  /** Where the process is, in words ("web-app · Fix the login test · ended
   * 2 h ago"); never the session's id. */
  where?: string;
  pid: number;
  goalPort?: number | null;
  /** The originating row's element — focus returns here on close. */
  trigger?: HTMLElement | null;
  onClose: (refresh: boolean) => void;
  bridge?: KillBridge;
  /** The one scope there is, in words, when no choice is offered (D-41b:
   * another app's leftover is stopped alone). */
  onlyThisProcess?: string;
  /** Another app's leftover, checked through its sighting (the proof line
   * says so). */
  observed?: boolean;
  /** Its session has ended (the proof line says so). */
  sessionEnded?: boolean;
  /** Opens Cleanup history, where every stop is saved. */
  onShowHistory?: () => void;
}) {
  const bridge = props.bridge ?? defaultKillBridge;
  // R3: calls through a ref, so a parent's new bridge object on a re-render
  // never re-checks (after a stop it said "Won't stop it: already ended").
  const bridgeRef = useRef(bridge);
  useEffect(() => {
    bridgeRef.current = bridge;
  });
  const goalPort = props.goalPort ?? null;
  const [phase, setPhase] = useState<Phase>("verifying");
  const [verify, setVerify] = useState<KillVerifyData | null>(null);
  const [report, setReport] = useState<KillExecuteData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [scope, setScope] = useState<KillScope>("pid");
  const [countdown, setCountdown] = useState(0);
  const [aliveMap, setAliveMap] = useState<Record<number, boolean>>({});
  const attemptRef = useRef<string>("");
  const confirmRef = useRef<HTMLButtonElement>(null);

  // Step 1 — verify NOW (fresh on open and on every re-offer target).
  useEffect(() => {
    let alive = true;
    setPhase("verifying");
    setVerify(null);
    setReport(null);
    setError(null);
    bridgeRef.current
      .verify(props.session, props.pid)
      .then((result) => {
        if (!alive) return;
        setVerify(result);
        // The narrowest scope covering the stated goal: freeing a
        // port is a one-process job (pass2 §9.2 step 2).
        setScope("pid");
        setPhase(result.verified ? "ready" : "refused");
      })
      .catch((cause: unknown) => {
        if (alive) setError(errorText(cause));
      });
    return () => {
      alive = false;
    };
  }, [props.session, props.pid]);

  // The grace countdown: 1 s steps, announced politely (WCAG 2.2 —
  // not per-frame), while the ladder runs.
  useEffect(() => {
    if (phase !== "running" || verify === null) return;
    setCountdown(verify.grace_secs);
    const timer = setInterval(() => {
      setCountdown((left) => Math.max(0, left - 1));
    }, 1_000);
    return () => clearInterval(timer);
  }, [phase, verify]);

  // Per-process exit ticks: cheap liveness polls while the ladder
  // runs (the report stays the authority).
  useEffect(() => {
    if (phase !== "running" || verify === null) return;
    const memberPids =
      scope === "pid"
        ? [props.pid]
        : scope === "pgid"
          ? verify.members.filter((member) => member.from_ledger).map((member) => member.pid)
          : verify.tree_pids;
    let alive = true;
    const poll = () => {
      bridgeRef.current
        .liveness(memberPids)
        .then((flags) => {
          if (!alive) return;
          const next: Record<number, boolean> = {};
          memberPids.forEach((pid, index) => {
            next[pid] = flags[index] ?? false;
          });
          setAliveMap(next);
        })
        .catch(() => {
          /* a failed tick degrades to the last known state */
        });
    };
    poll();
    // poll: liveness ticks only while a stop runs; ends with the report
    const timer = setInterval(poll, 500);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [phase, verify, scope, props.pid]);

  // Esc cancels any step (incl. mid-grace); ⌘⏎ confirms ONLY the
  // confirm step. Focus lands INSIDE the sheet from mount (the root
  // container while verifying — otherwise a keyboard user cannot Esc
  // the loading step), then on the confirm button when ready.
  const rootRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    rootRef.current?.focus();
  }, []);
  useEffect(() => {
    if (phase === "ready") confirmRef.current?.focus();
  }, [phase]);

  const close = (refresh: boolean) => {
    props.onClose(refresh);
    if (props.trigger !== null && props.trigger !== undefined) {
      props.trigger.focus();
    }
  };

  const onKey = (event: React.KeyboardEvent) => {
    if (event.key === "Escape") {
      event.stopPropagation();
      if (phase === "running") {
        void bridge.cancel(attemptRef.current).finally(() => close(false));
      } else {
        close(phase === "report");
      }
      return;
    }
    // AJ-E804 (WCAG 2.1.2/2.4.3): Tab cycles inside the sheet — the
    // page behind it is inert while it is open.
    if (event.key === "Tab" && rootRef.current) {
      const focusables = Array.from(
        rootRef.current.querySelectorAll<HTMLElement>(
          "button:not(:disabled), a[href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])",
        ),
      );
      if (focusables.length === 0) {
        event.preventDefault();
        return;
      }
      const first = focusables[0]!;
      const last = focusables[focusables.length - 1]!;
      const at = document.activeElement;
      if (event.shiftKey && (at === first || at === rootRef.current)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (at === last || at === rootRef.current)) {
        event.preventDefault();
        first.focus();
      }
      return;
    }
    if (event.key === "Enter" && event.metaKey && phase === "ready") {
      event.preventDefault();
      event.stopPropagation();
      confirm();
    }
  };

  const confirm = () => {
    if (verify === null || phase !== "ready") return;
    const attempt = `kill-${props.pid}-${Date.now()}`;
    attemptRef.current = attempt;
    setPhase("running");
    setAliveMap({});
    bridge
      .execute(props.session, props.pid, scope, attempt, goalPort)
      .then((result) => {
        // R3: a plain success is a toast and the sheet goes.
        if (sayStopped(result, props.pid, killDisplayName(verify.cmdline, verify.exe_path), goalPort, props.onShowHistory)) return close(true);
        setReport(result);
        setPhase("report");
      })
      .catch((cause: unknown) => {
        setError(errorText(cause));
        setPhase("report");
      });
  };

  const cancelGrace = () => {
    void bridge.cancel(attemptRef.current);
    // The command resolves on its own with cancelled=true; the sheet
    // stays on the running phase (honest: TERM already went out)
    // until then.
  };

  const name = verify === null ? null : killDisplayName(verify.cmdline, verify.exe_path);
  const title =
    phase === "report"
      ? report === null || report.refusal !== null
        ? "Not stopped"
        : report.cancelled
          ? "Stop cancelled"
          : report.all_succeeded
            ? "Stopped"
            : "Didn't stop"
      : phase === "refused"
        ? "Won't stop it"
        : name === null
          ? "Stop this process?"
          : `Stop ${name}?`;
  // The target's own warning (an MCP server, a shell, a database): shown
  // whatever the scope and however many processes share its group.
  const targetWarning = verify?.members.find((member) => member.pid === verify.pid)?.unsaved_state_warning ?? null;
  // Never signalled, so not ticked: a group member not in the spawn ledger.
  const stopping = (data: KillVerifyData): number[] =>
    scope === "pid" ? [props.pid] : scope === "pgid" ? data.members.filter((member) => member.from_ledger).map((member) => member.pid) : data.tree_pids;

  return (
    <DialogOverlay
      ref={rootRef}
      tabIndex={-1}
      className="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 p-4 backdrop-blur-sm outline-none"
        onKeyDown={onKey}
        data-testid={`kill-sheet-${props.pid}`}
    >
      <DialogFrame
        role="dialog"
        aria-modal="true"
        aria-label={title}
        size="M"
        className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="flex items-start justify-between gap-4 px-5 pt-5 pb-1"
        header={
          <>
          {/* AJ-E3619 rank 15 (D-126 batch 2): rich-compact (DLG-2): the icon tile, title and where. */}
          <div className="flex min-w-0 items-start gap-3">
            <LogoTile icon={IconStop} size={40} />
            <div className="flex min-w-0 flex-col">
              <h2 className="type-section">{title}</h2>
              <p className="type-help mt-0.5" data-testid="sheet-where">
                {props.where ?? "In this session"}
              </p>
            </div>
          </div>
          <button
            onClick={() => close(phase === "report")}
            className="rounded-lg p-1 text-muted transition-colors hover:bg-surface-2 hover:text-ink"
            aria-label="Close"
            data-testid={`kill-close-${props.pid}`}
          >
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
              <path d="M6 6l12 12M18 6L6 18" />
            </svg>
          </button>
          </>
        }
        bodyClassName="px-5 pt-3 pb-4 text-meta text-muted"
        footerClassName="flex items-center justify-end gap-2 px-5 py-3"
        footer={
          <>
          {phase !== "running" && (
            <Button variant={phase === "report" ? "secondary" : "ghost"} onClick={() => close(phase === "report")}>
              {phase === "report" ? "Done" : "Cancel"}
            </Button>
          )}
          {/* Req.1/Req.2: the confirm exists ONLY behind a passed
              verification — the refused state renders no button at
              all (not disabled-with-tooltip). The kit's danger
              Button (PR-11), not a hand-made filled red one. */}
          {phase === "ready" && verify !== null && (
            <Button variant="danger" ref={confirmRef} onClick={confirm} data-testid={`kill-confirm-${props.pid}`}>
              Stop {name}
              {goalPort !== null ? ` and free :${goalPort}` : ""}
            </Button>
          )}
          </>
        }
      >
        {error !== null && (
          <p role="alert" className="mb-2 text-danger" data-testid={`kill-error-${props.pid}`}>
            {error}
          </p>
        )}

        {phase === "verifying" && (
          <p data-testid={`kill-verifying-${props.pid}`}>
            Checking it's still the same process…
          </p>
        )}

        {phase === "refused" && verify !== null && (
          <div data-testid={`kill-refused-${props.pid}`}>
            {/* A refusal is the check working: the inset tone, no red outline. */}
            <p className="rounded-lg bg-surface-2 p-2.5 text-ink">
              {verify.refusal}
            </p>
            <p className="mt-2">
              Nothing was stopped. What AI Juggler recorded:
            </p>
            <dl className="mt-1 grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 font-mono text-label">
              <dt className="text-muted">program</dt>
              <dd>{verify.exe_path}</dd>
              <dt className="text-muted">ports</dt>
              <dd>{verify.ports.length > 0 ? verify.ports.map((p) => `:${p}`).join(" ") : "—"}</dd>
            </dl>
          </div>
        )}

        {phase === "ready" && verify !== null && (() => {
          // AJ-E3619 rank 15 (D-126 batch 2): what is touched and what
          // isn't, on the "What happens" panel; unsaved state as one
          // needs-you Alert, only when the chosen scope stops what holds it
          // (ALR-1); the scopes as RadioCards with icons (RC-2).
          const stops = verify.members.filter((member) => stopping(verify).includes(member.pid));
          const left = verify.members.filter((member) => !member.from_ledger);
          const warning = targetWarning ?? stops.find((member) => member.unsaved_state_warning !== null)?.unsaved_state_warning ?? null;
          const stopsShown = stops.length > 0 ? stops : [{ pid: props.pid, exe: name ?? "it", role_guess: "" }];
          return (
            <div className="flex flex-col gap-4" data-testid={`kill-ready-${props.pid}`}>
              {warning !== null && (
                <Alert level="needs-you" title="Unsaved work may be lost." testId={`kill-unsaved-${props.pid}`}>
                  {warning}
                </Alert>
              )}
              <FactPanel label="What happens">
                <Fact icon={IconShield} label="Checked" tone="done">
                  <span data-testid={`kill-proof-${props.pid}`}>{proofWords({ observed: props.observed === true, sessionEnded: props.sessionEnded === true, ports: verify.ports }).replace(/^Checked: /, "")}</span>
                </Fact>
                <Fact icon={IconStop} label="Stops">
                  {stopsShown.map((member, index) => (
                    <span key={member.pid} data-testid={`kill-member-${member.pid}`}>
                      <span className="whitespace-nowrap">
                        <span className="font-mono">{member.exe}</span> <span className="text-ink-2">PID {member.pid}</span>
                      </span>
                      {probablyWords(member.role_guess) !== null && <span className="text-muted"> · {probablyWords(member.role_guess)}</span>}
                      {index < stopsShown.length - 1 && ", "}
                    </span>
                  ))}
                </Fact>
                {left.length > 0 && (
                  <Fact icon={IconShield} label="Leaves">
                    {left.map((member, index) => (
                      <span key={member.pid} data-testid={`kill-member-${member.pid}`}>
                        <span className="font-mono">{member.exe}</span> <span className="text-ink-2">PID {member.pid}</span>
                        <span className="text-muted"> · left running: not verified safe to stop</span>
                        {index < left.length - 1 && ", "}
                      </span>
                    ))}
                  </Fact>
                )}
                <Fact icon={IconClock} label="How">
                  <span data-testid={`kill-platform-${props.pid}`}>
                    {verify.platform === "TerminateProcess only"
                      ? "At once: this system has no waiting time to cancel in."
                      : `Asked to close first; after ${verify.grace_secs} s, what's left is stopped by force. You can cancel while it waits.`}
                  </span>
                </Fact>
              </FactPanel>

              {props.onlyThisProcess ? (
                <p className="text-meta text-muted" data-testid={`kill-only-${props.pid}`}>
                  {props.onlyThisProcess}
                </p>
              ) : (
                <Section title="What to stop">
                  <RadioCards label="What to stop" value={scope} onChange={(next) => setScope(KILL_SCOPES.find((entry) => entry.id === next)?.id ?? "pid")}>
                    {KILL_SCOPES.map((entry) => (
                      <RadioCard key={entry.id} value={entry.id} logo={<LogoTile icon={SCOPE_ICONS[entry.id]} size={32} on={scope === entry.id} />} title={entry.label} sub={entry.hint} testId={`kill-scope-${entry.id}-${props.pid}`} />
                    ))}
                  </RadioCards>
                </Section>
              )}

              <Disclosure testId={`kill-details-${props.pid}`} summary="Details">
                <dl className="mt-1 grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 font-mono text-label">
                  <dt className="text-muted">command</dt>
                  <dd className="break-all text-ink" data-testid={`kill-cmdline-${props.pid}`}>
                    {verify.cmdline}
                  </dd>
                  <dt className="text-muted">program</dt>
                  <dd className="break-all">{verify.exe_path || "—"}</dd>
                  <dt className="text-muted">folder</dt>
                  <dd className="break-all">{verify.cwd}</dd>
                  <dt className="text-muted">ports</dt>
                  <dd>{verify.ports.length > 0 ? verify.ports.map((p) => `:${p}`).join(" ") : "none"}</dd>
                  <dt className="text-muted">checked</dt>
                  <dd className="font-sans">
                    {props.observed === true
                      ? "AI Juggler saw it in the session; its start time, program and boot match the process running now."
                      : "AI Juggler recorded it when it started it; its start time and program match the process running now."}
                  </dd>
                </dl>
              </Disclosure>
            </div>
          );
        })()}

        {phase === "running" && verify !== null && (
          <div data-testid={`kill-running-${props.pid}`}>
            <p aria-live="polite" data-testid={`kill-countdown-${props.pid}`}>
              {countdown > 0
                ? `Waiting for it to close — ${countdown} s left`
                : "Stopping by force what didn't close"}
            </p>
            <ul className="mt-2 flex flex-col gap-1 font-mono text-label">
              {stopping(verify).map((pid) => (
                <li key={pid} className="flex items-center gap-2" data-testid={`kill-tick-${pid}`}>
                  <span aria-hidden="true">{aliveMap[pid] === false ? "✓" : "…"}</span>
                  <span>PID {pid}</span>
                  <span>{aliveMap[pid] === false ? "stopped" : "running"}</span>
                </li>
              ))}
            </ul>
            <Button size="sm" variant="secondary" className="mt-3" onClick={cancelGrace}>
              Cancel: don't force it
            </Button>
          </div>
        )}

        {phase === "report" && report !== null && (
          <KillReport
            report={report}
            pid={props.pid}
            goalPort={goalPort}
            onShowHistory={props.onShowHistory}
            onReoffer={(reoffer) => {
              // The pid-only re-offer: FRESH verification of the
              // escapee (never an automatic signal).
              setPhase("verifying");
              setVerify(null);
              setReport(null);
              bridgeRef.current
                .verify(props.session, reoffer)
                .then((next) => {
                  setVerify(next);
                  setScope("pid");
                  setPhase(next.verified ? "ready" : "refused");
                })
                .catch((cause: unknown) => setError(errorText(cause)));
            }}
          />
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}

