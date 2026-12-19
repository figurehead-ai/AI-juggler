/**
 * AJ-E207 — the switch-back surface: one suggested card's review
 * (pass2/02 §6.1-6.2, D-05). The return RESUMES the original native
 * session and delivers the away work as exactly ONE "While you were
 * away" delta turn — never a copy-back. Both-sides-progressed
 * conflicts render as per-file radio trios (Keep original / Take
 * away / Keep both — away saved as an `…away-<date>` sibling);
 * nothing is merged silently, and the return cannot execute until
 * every conflict has a choice (S-F8 keeps the work forked). The
 * away instance gets the freeze-or-fork choice when still live
 * (resuming while it runs is legal — and said out loud). Focus is
 * trapped; Esc cancels; ⏎ confirms when armed; conflicts are
 * keyboard-completable end to end. AJ-E1541: after more than one hop
 * (A → B → Codex), the user picks where to go back to: the previous
 * account, or where the work started.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { switchBackPlan, switchBackExecute, type SwitchBackPlanData } from "../lib/ipc/switchBack";
import { errorText } from "../lib/bridge";
import { Radio } from "./controls";
import { Button } from "./primitives";
import { Alert } from "./Alert";
import { DialogFooter, DialogFrame, DialogHeading, DialogOverlay, wrapTab } from "./DialogFrame";
import { ButtonBone, TextBone, TextLines } from "./skeleton";

type Phase =
  | { kind: "plan" }
  | { kind: "review"; plan: SwitchBackPlanData }
  | { kind: "executing" }
  | { kind: "done"; sessionId: string }
  | { kind: "failed"; message: string };

const STAGES = ["Stop or keep away", "Apply choices", "Resume original", "Record"] as const;

const CHOICES = [
  { value: "keep-original", label: "Keep original" },
  { value: "take-away", label: "Take the away version" },
  { value: "keep-both", label: "Keep both (away saved as a dated sibling)" },
] as const;

export function SwitchBackFlow({
  sessionId,
  onClose,
  onSwitched,
}: {
  sessionId: string;
  onClose: () => void;
  onSwitched: (sessionId: string) => void;
}): JSX.Element {
  const [phase, setPhase] = useState<Phase>({ kind: "plan" });
  const [choices, setChoices] = useState<Record<string, string>>({});
  const [keepAwayRunning, setKeepAwayRunning] = useState(false);
  // AJ-E1541: undefined = the backend's choice (the nearest account).
  const [toEpoch, setToEpoch] = useState<string | undefined>(undefined);
  const dialogRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    let alive = true;
    setChoices({});
    setKeepAwayRunning(false);
    switchBackPlan(sessionId, toEpoch)
      .then((plan) => {
        if (alive) setPhase({ kind: "review", plan });
      })
      .catch((cause) => {
        if (alive) setPhase({ kind: "failed", message: errorText(cause) });
      });
    return () => {
      alive = false;
    };
  }, [sessionId, toEpoch]);

  const plan = phase.kind === "review" ? phase.plan : null;
  const unresolved = plan
    ? plan.conflicts.filter((conflict) => !choices[conflict.rel_path]).length
    : 0;
  const armed = phase.kind === "review" && unresolved === 0;

  // Focus trap + Esc/⏎ (2.1.2/2.1.1 — the dialog is the only
  // operable surface while open).
  useEffect(() => {
    const node = dialogRef.current;
    node?.querySelector<HTMLElement>("button, input")?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
        return;
      }
      if (event.key === "Enter" && armed) {
        event.preventDefault();
        void execute();
      }
      if (event.key === "Tab" && node) wrapTab(event, node, "button, input");
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase.kind, armed, onClose]);

  const execute = async () => {
    if (phase.kind !== "review") return;
    setPhase({ kind: "executing" });
    try {
      const result = await switchBackExecute(
        sessionId,
        Object.entries(choices).map(([rel_path, choice]) => ({ rel_path, choice })),
        keepAwayRunning,
        phase.plan.return_to,
      );
      setPhase({ kind: "done", sessionId: result.session_id });
    } catch (cause) {
      setPhase({ kind: "failed", message: errorText(cause) });
    }
  };

  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-label="Switch back"
        data-testid="switch-back-flow"
        className="w-full max-w-md rounded-xl border border-hairline bg-surface shadow-card"
        bodyClassName="p-5"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
      >
        {phase.kind === "plan" && (
          // The plan's review as it lands: its heading, its lines, its choice.
          <div className="flex flex-col gap-3" aria-busy="true" data-testid="switch-back-planning">
            <span className="sr-only">Reading the switch lineage</span>
            <TextBone size="body" width="w-2/3" />
            <TextLines lines={3} size="meta" />
            <span className="flex gap-2">
              <ButtonBone width="w-28" />
              <ButtonBone width="w-20" />
            </span>
          </div>
        )}

        {phase.kind === "review" && plan && (
          <div className="flex flex-col gap-3" data-testid="switch-back-review">
            <DialogHeading className="text-sm font-semibold">
              Switch back to {plan.original_account}
              <span className="ml-2 rounded bg-surface-2 px-1 text-label font-normal text-ink-2">
                {plan.original_alive ? "Continues, with what changed since" : "Handover notes"}
              </span>
            </DialogHeading>
            {/* Req.3 verbatim — suggested, never executed. */}
            <p className="text-label" data-testid="switch-back-suggestion">
              {plan.suggestion}
            </p>
            {plan.returns.length > 1 && (
              <fieldset className="flex flex-col gap-1.5" data-testid="switch-back-returns">
                <legend className="text-section font-semibold text-ink">Go back to</legend>
                {plan.returns.map((option) => (
                  <label key={option.epoch_id} className="flex items-center gap-2 text-xs">
                    <Radio
                     
                      name="return-to"
                      checked={plan.return_to === option.epoch_id}
                      onChange={() => {
                        setPhase({ kind: "plan" });
                        setToEpoch(option.epoch_id);
                      }}
                    />
                    {option.account}
                    {option.start && <span className="text-muted">(where it started)</span>}
                  </label>
                ))}
              </fieldset>
            )}
            {!plan.original_alive && (
              // AJ-E3614: what this return does when the original is gone is a
              // fact of the choice (a note, L1), never amber words in a box.
              <Alert level="info" live={null} testId="switch-back-sf7">
                {plan.sf7_copy}
                {plan.sf7_fallback.startsWith("nearest-epoch") &&
                  " — the nearest surviving conversation resumes instead."}
                {plan.sf7_fallback === "fresh-f0" &&
                  " — a fresh session starts from handover notes."}
              </Alert>
            )}
            <p className="text-label text-muted" data-testid="switch-back-divergence">
              {plan.divergence}
            </p>
            <div
              className="rounded border border-hairline bg-surface-2 px-2 py-1.5 text-label whitespace-pre-wrap"
              data-testid="switch-back-delta"
            >
              {plan.delta_preview}
            </div>

            {plan.conflicts.length > 0 && (
              <div className="flex flex-col gap-2" data-testid="switch-back-conflicts">
                <p className="text-section font-semibold text-ink">
                  Conflicts — nothing merges silently
                </p>
                {plan.conflicts.map((conflict) => (
                  <fieldset key={conflict.rel_path} className="flex flex-col gap-1 rounded border border-hairline px-2 py-1.5">
                    <legend className="text-label font-medium">{conflict.rel_path}</legend>
                    {CHOICES.map((option) => (
                      <label key={option.value} className="flex items-center gap-2 text-xs">
                        <Radio
                         
                          name={`conflict-${conflict.rel_path}`}
                          checked={choices[conflict.rel_path] === option.value}
                          onChange={() =>
                            setChoices((current) => ({
                              ...current,
                              [conflict.rel_path]: option.value,
                            }))
                          }
                        />
                        {option.label}
                      </label>
                    ))}
                  </fieldset>
                ))}
              </div>
            )}

            {plan.away_live && (
              <fieldset className="flex flex-col gap-1.5" data-testid="switch-back-freeze-or-fork">
                <legend className="text-section font-semibold text-ink">
                  The away session is still running
                </legend>
                <label className="flex items-center gap-2 text-xs">
                  <Radio
                   
                    name="away"
                    checked={!keepAwayRunning}
                    onChange={() => setKeepAwayRunning(false)}
                  />
                  Stop it, then return <span className="text-muted">(default)</span>
                </label>
                <label className="flex items-center gap-2 text-xs">
                  <Radio
                   
                    name="away"
                    checked={keepAwayRunning}
                    onChange={() => setKeepAwayRunning(true)}
                  />
                  Keep it running
                </label>
                {keepAwayRunning && (
                  <Alert level="info" live={null} testId="switch-back-both-live">
                    {plan.both_live_copy}
                  </Alert>
                )}
              </fieldset>
            )}

            <div className="flex items-center justify-between gap-2">
              <p className="text-label text-muted" data-testid="switch-back-unresolved">
                {unresolved > 0
                  ? `Choose for ${unresolved} conflict${unresolved === 1 ? "" : "s"} to continue — the work stays forked until you do.`
                  : plan.original_alive
                    ? "One click returns the work — the original conversation resumes."
                    : `One click carries the work back to ${plan.original_account} in a new session.`}
              </p>
            </div>
            {/* The way on and out, in the dialog's fixed footer (DLG-1). */}
            <DialogFooter>
              <Button variant="ghost" type="button" onClick={onClose} aria-keyshortcuts="Escape">
                Cancel
              </Button>
              {/* Faded while a conflict waits on a choice; the line above says which. */}
              <Button variant="primary" type="button" disabled={unresolved > 0} onClick={() => void execute()} data-testid="switch-back-confirm">
                Resume {plan.original_account} ▸ {armed && <span>(⏎)</span>}
              </Button>
            </DialogFooter>
          </div>
        )}

        {phase.kind === "executing" && (
          <div className="flex flex-col gap-2" aria-live="polite" data-testid="switch-back-executing">
            <DialogHeading className="text-sm font-semibold">Returning to the original conversation…</DialogHeading>
            <ol className="flex flex-col gap-1">
              {STAGES.map((stage) => (
                <li key={stage} className="text-label text-muted">
                  · {stage}
                </li>
              ))}
            </ol>
            <p className="text-label text-muted">
              The original transcript is never written — the away work arrives as one update turn.
            </p>
          </div>
        )}

        {phase.kind === "done" && (
          <div className="flex flex-col gap-3" data-testid="switch-back-done">
            <DialogHeading className="text-sm font-semibold">You returned to the original conversation</DialogHeading>
            <p className="text-label text-muted">
              It resumed exactly where it rested — the away work arrived as one
              “while you were away” update.
            </p>
            <DialogFooter>
              <Button variant="primary" type="button" data-autofocus onClick={() => onSwitched(phase.sessionId)}>
                Go to the session
              </Button>
            </DialogFooter>
          </div>
        )}

        {phase.kind === "failed" && (
          <div className="flex flex-col gap-3" data-testid="switch-back-failed">
            <DialogHeading className="text-sm font-semibold">Return didn’t complete</DialogHeading>
            {/* The failure's own words say what happened and what's next
                (both sides resumable, or the original gone): said once, as
                the broken Alert (L3, a failed switch; DESIGN-SYSTEM §8). */}
            <Alert level="broken" testId="switch-back-failed-words">
              {phase.message}
            </Alert>
            <DialogFooter>
              <Button variant="secondary" type="button" data-autofocus onClick={onClose}>
                Close
              </Button>
            </DialogFooter>
          </div>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
