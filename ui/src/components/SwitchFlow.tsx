/**
 * AJ-E205/E206 — the switch execution surface. The door (pass2/02 §8)
 * picks the shape at preflight: a proven move renders one confirm screen,
 * everything else the wizard, with ONLY the steps whose data is
 * non-trivial ("Step 2 of 3", never phantom steps). Nothing executes from
 * a preview the user hasn't seen: Switch lives on the last screen. The
 * stages are named (never a bare spinner); a failure keeps the original
 * safe and offers Retry; a one-click switch offers a 10-second undo.
 * Cancel on every step, × too (but while the copy runs Esc and × wait,
 * §4.9). 0.5.0 (D-142): rich mode under one fixed header (DESIGN-SYSTEM §8).
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { BackButton, CancelButton, ContinueButton, SwitchDialogFrame, useDialogKeys } from "./switch/SwitchDialogFrame";
import { StepMarks } from "./StepMarks";
import type { FreezeChoice } from "./SwitchFreezeChoice";
import { FailedStep, failureOf } from "./switch/FailedStep";
import { useSwitchInvoker } from "../lib/handover-focus";
import { useSwitchSetup } from "../lib/useSwitchSetup";
import { tooLittleSpace, useSwitchSpace } from "./switch/DiskSpace";
import { CarryChoice, useCarryChoice } from "./switch/CarryChoice";
import { showToast } from "./Toast";
import { ConfirmBody, SwitchPoolLines, useSealOwed } from "./switch/ConfirmBody";
import { CarriedStep } from "./switch/CarrySummary";
import { Checking, FlowHeader, flowTarget, useLastCheck } from "./switch/SwitchHeader";
import { DoneStep, familyOf, type FamilyMoved } from "./switch/DoneStep";
import { Executing, OtherStep, risky, TargetStep, useTargetRoom } from "./switch/StepBodies";
import { keysChoice, KeysQuestion, keysRequired, type KeysAnswer } from "./switch/KeysQuestion";
import { destinationOf, openedPage, switchLabel, type Destination } from "./switch/WhereChoice";
import { toolSpec } from "../lib/tools";
import { switchPreflight, switchDoorCount, switchUndo, type PreflightInfoData, type SwitchExecutedData } from "../lib/ipc/switch-preflight";
import { switchExecute } from "../lib/ipc/switchExecute";
import { useMoveFlow } from "./switch/MoveChoice";
import { redactionPolicySetGlobal } from "../lib/ipc/redaction";
import { errorText } from "../lib/bridge";
import { Button } from "./primitives";

type Phase =
  | { kind: "preflight" }
  | { kind: "confirm"; preflight: PreflightInfoData }
  | { kind: "executing"; startedAt: number; app: string | null }
  | { kind: "done"; sessionId: string; edgeId: string; preflight: PreflightInfoData; continuedIn: Destination; family?: FamilyMoved; executed?: SwitchExecutedData }
  // A failure keeps what it failed on: Retry runs the switch again from
  // there (or checks it again when the check itself failed).
  | { kind: "failed"; message: string; preflight: PreflightInfoData | null; cause?: unknown };

/** What a phase was checked with, when it holds it. */
const checkOf = (phase: Phase): PreflightInfoData | null => ("preflight" in phase ? phase.preflight : null);

export function SwitchFlow({
  sessionId,
  targetProfileId,
  targetLabel,
  targetPlaceId,
  onClose,
  onSwitched,
}: {
  sessionId: string;
  targetProfileId: string;
  targetLabel: string;
  /** AJ-E2317: the desktop App picked, by its place id: Move goes into it. */
  targetPlaceId?: string | null;
  onClose: () => void;
  onSwitched: (sessionId: string, undo: { edgeId: string } | null) => void;
}): JSX.Element {
  const [phase, setPhase] = useState<Phase>({ kind: "preflight" });
  const [attempt, setAttempt] = useState(0);
  const [freeze, setFreeze] = useState<FreezeChoice>("finish-turn");
  // AJ-E213: the App picked in the list decides where it continues: a
  // desktop App's row in that App, a CLI App's in a terminal.
  const destination: Destination = destinationOf(targetPlaceId);
  const [step, setStep] = useState(0);
  // The keys question: this switch's answer, whether to remember it, a
  // remembered choice being changed, and the ones shown anyway.
  const [answer, setAnswer] = useState<KeysAnswer | null>(null);
  const [remember, setRemember] = useState(false);
  const [changing, setChanging] = useState(false);
  const [unhide, setUnhide] = useState<Set<number>>(new Set());
  // §4.9: Esc (or ×) pressed while the copy runs: said, not obeyed.
  const [holding, setHolding] = useState(false);
  // AJ-E1542: what the target lacks, and what the user picked to set up.
  const setupCheck = useSwitchSetup(sessionId, targetProfileId);
  const { space, recheck: recheckSpace } = useSwitchSpace(sessionId, targetProfileId); // 0.3.9: the disk space it uses
  const carry = useCarryChoice(sessionId, targetProfileId); // D-76: the start left out, when asked
  const room = useTargetRoom(phase.kind === "confirm" ? phase.preflight.target_account : undefined, destination === "desktop", targetPlaceId); // its room, its own App's: the one runway (F1, AJ-E213)
  const { setup, picked, toggle: togglePicked } = setupCheck;
  const move = useMoveFlow(sessionId, targetProfileId, attempt, targetPlaceId); // ADR-0031 (D-93): Move, or Copy, into the App picked (AJ-E2317)
  const dialogRef = useRef<HTMLDivElement | null>(null);
  // AJ-E804 (WCAG 2.4.3): Cancel returns focus to what opened the switch
  // (a completed one hands it to the undo toast).
  const invokerRef = useSwitchInvoker();
  // One switch per confirm: a second ⏎ before the phase re-renders would
  // read the stale "confirm" and start another (review of #132).
  const started = useRef(false);
  const shownCheck = useLastCheck(checkOf(phase)); // the header keeps it while the switch runs
  // J36 (DLG-11): one name for the target: the title, the chip, the button.
  const named = flowTarget(move.offer, shownCheck, targetLabel, destination);
  const running = phase.kind === "executing" || move.running;
  // Set the moment the switch starts: an Esc before the next render is held too.
  const runningRef = useRef(false);
  runningRef.current = running || (runningRef.current && phase.kind !== "failed" && phase.kind !== "done" && !move.settled);
  const cancel = () => {
    if (runningRef.current) {
      setHolding(true);
      return;
    }
    const invoker = invokerRef.current;
    onClose();
    requestAnimationFrame(() => {
      if (invoker instanceof HTMLElement && invoker.isConnected) invoker.focus();
    });
  };

  // A new target starts with no answers.
  useEffect(() => {
    setAnswer(null);
    setRemember(false);
    setChanging(false);
    setUnhide(new Set());
  }, [sessionId, targetProfileId]);

  useEffect(() => {
    let alive = true;
    setPhase({ kind: "preflight" });
    switchPreflight(sessionId, targetProfileId, targetPlaceId ?? null)
      .then((preflight) => {
        if (alive) {
          setStep(0);
          setPhase({ kind: "confirm", preflight });
          // The door shown, counted once per opening (local only).
          if (attempt === 0) void switchDoorCount(preflight.door, preflight.wizard_steps).catch(() => undefined);
        }
      })
      .catch((cause) => {
        if (alive) setPhase({ kind: "failed", message: errorText(cause), preflight: null, cause });
      });
    return () => {
      alive = false;
    };
    // The door is counted for the first check only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionId, targetProfileId, targetPlaceId, attempt]);

  const steps = phase.kind === "confirm" && phase.preflight.door === "wizard" && !move.moving ? phase.preflight.wizard_steps : [];
  const keysPending = phase.kind === "confirm" && keysRequired(phase.preflight, answer, changing);
  // The Switch click lives on the one-click screen or the wizard's LAST
  // step only — never mid-wizard (deep/09 H-5).
  const executeArmed = phase.kind === "confirm" && (move.moving || ((phase.preflight.door === "one-click" || step === steps.length - 1) && !keysPending));

  // Focus, Tab, Esc and ⏎: the switch dialogs' shared rules (2.1.2/2.1.1
  // — the dialog is the only operable surface while open).
  useDialogKeys(dialogRef, `${phase.kind}:${step}:${move.how}`, cancel, executeArmed ? move.enter(() => void execute(phase.kind === "confirm" ? phase.preflight : null)) : undefined);

  const toggleUnhide = (index: number) =>
    setUnhide((current) => {
      const next = new Set(current);
      if (next.has(index)) next.delete(index);
      else next.add(index);
      return next;
    });

  const execute = async (preflight: PreflightInfoData | null) => {
    if (preflight === null || started.current) return;
    started.current = true;
    setHolding(false);
    // 0.5.7: the undo window for any original at rest, whichever app; one
    // still running in its app (not stoppable here) ends on the done step.
    const oneClick = preflight.door === "one-click" && !preflight.source_keeps_running;
    const choice = keysChoice(preflight, answer);
    runningRef.current = true;
    setPhase({ kind: "executing", startedAt: Date.now(), app: destination === "desktop" ? toolSpec(preflight.target_tool).desktop_app : null });
    try {
      // "Remember my choice": saved as the policy before the switch reads it.
      if (remember && answer !== null) await redactionPolicySetGlobal(answer);
      // AJ-E1542: what the user picked is set up first, so the target
      // starts with it.
      const applied = await setupCheck.applyPicked();
      const result = await switchExecute(sessionId, targetProfileId, freeze, choice, answer === "strip" ? [...unhide] : [], setupCheck.approved(), destination, carry.args, targetPlaceId ?? null);
      const continuedIn: Destination = result.continued_in === "desktop" ? "desktop" : "cli";
      const opened = openedPage(result, continuedIn, preflight); // its page: the Claude app's conversation (Starting till it says)
      if (oneClick && applied.length === 0 && continuedIn === "cli") {
        // The modal closes into the undo window (App renders the
        // toast); the graph keeps the edge as the undo handle.
        onSwitched(opened, { edgeId: result.edge_id });
        return;
      }
      setPhase({ kind: "done", sessionId: opened, edgeId: result.edge_id, preflight, continuedIn, family: familyOf(result), executed: result });
    } catch (cause) {
      started.current = false;
      runningRef.current = false;
      setPhase({ kind: "failed", message: errorText(cause), preflight, cause });
    }
  };

  const retry = (failed: PreflightInfoData | null) => {
    if (failed) void execute(failed);
    else setAttempt((n) => n + 1);
  };

  const keys = (preflight: PreflightInfoData) => (
    <KeysQuestion
      preflight={preflight}
      answer={answer}
      onAnswer={setAnswer}
      remember={remember}
      onRemember={setRemember}
      changing={changing}
      onChange={() => setChanging(true)}
      unhide={unhide}
      onToggle={toggleUnhide}
    />
  );
  const confirmBody = (preflight: PreflightInfoData) => (
    <ConfirmBody
      preflight={preflight}
      target={targetLabel} name={named.name}
      room={room}
      freeze={freeze}
      onFreeze={setFreeze}
      destination={destination}
      setup={setup}
      picked={picked}
      onToggle={togglePicked}
      onCheckAgain={setupCheck.recheck}
      targetFolder={targetProfileId}
      pools={<SwitchPoolLines sessionId={sessionId} targetProfileId={targetProfileId} destination={destination} />}
      space={space}
      onSpaceAgain={recheckSpace}
      carry={<CarryChoice state={carry} />}
      turnsLeftOut={carry.args ? (carry.info?.turns_left_out ?? 0) : 0}
      // One screen: the keys question (when it applies) is asked here.
      extra={preflight.door === "one-click" && preflight.secrets.asks ? keys(preflight) : undefined}
    />
  );
  const sealOwed = useSealOwed(sessionId, targetProfileId); // D-62: a sealed pool's tick
  const switchButton = (preflight: PreflightInfoData) => (
    <Button
      key="switch-now"
      variant="primary"
      disabled={keysPending || sealOwed || tooLittleSpace(space)}
      // Continue and Switch now sit in one place: the second click of a
      // double-click on Continue never starts the switch from a screen
      // the user hasn't seen (deep/09 H-5).
      onClick={(event) => event.detail < 2 && void execute(preflight)}
      data-testid="switch-confirm"
      aria-keyshortcuts="Enter"
    >
      {/* J36: the target the title names (DLG-11). */}
      {switchLabel(named.name, risky(room))}
    </Button>
  );
  const cancelButton = <CancelButton onClick={cancel} testId="switch-cancel" />;

  // A header (step marks, ×), a body that scrolls, a footer with the
  // buttons: the way on and out always on screen (any size, step, phase).
  const wizard = phase.kind === "confirm" && phase.preflight.door === "wizard" && !move.moving ? phase.preflight : null;
  const carriedPending = wizard !== null && steps[step] === "What's carried" && keysPending;

  // 0.5.0 (D-142): one header for every phase: "Continue on <App>" where
  // moving applies, else "Switch to <account>"; the step marks list ONLY
  // the rendered steps (§8).
  const marks = wizard && <StepMarks steps={steps} step={step} testId="switch-steps" />;
  const header = <FlowHeader move={move} marks={marks} target={targetLabel} preflight={shownCheck} destination={destination} />;

  const body = (() => {
    switch (phase.kind) {
      case "preflight":
        return <Checking target={targetLabel} />;
      case "confirm":
        if (move.moving) return move.screen(targetLabel, phase.preflight.source_account ?? "this account", phase.preflight.target_tool);
        if (phase.preflight.door === "one-click") {
          return (
            <div className="flex flex-col gap-5" data-testid="switch-oneclick">
              {move.choice(targetLabel, phase.preflight.source_account ?? "this account")}
              {confirmBody(phase.preflight)}
            </div>
          );
        }
        return (
          <div className="flex flex-col gap-5" data-testid="switch-wizard">
            {step === 0 && move.choice(targetLabel, phase.preflight.source_account ?? "this account")}
            {steps[step] === "Target" && <TargetStep preflight={phase.preflight} target={targetLabel} targetFolder={targetProfileId} room={room} placeId={targetPlaceId} />}
            {steps[step] === "What's carried" && <CarriedStep preflight={phase.preflight} target={targetLabel} tool={toolSpec(phase.preflight.target_tool).display_name} setup={setup} picked={picked} keys={keys(phase.preflight)} />}
            {(steps[step] === "Conflicts" || steps[step] === "Rules & diff") && <OtherStep step={steps[step] as "Conflicts" | "Rules & diff"} />}
            {steps[step] === "Confirm" && confirmBody(phase.preflight)}
          </div>
        );
      case "executing":
        return <Executing target={targetLabel} holding={holding} app={phase.app} />;
      case "done":
        return <DoneStep preflight={phase.preflight} target={targetLabel} edgeId={phase.edgeId} results={setupCheck.results} continuedIn={phase.continuedIn} family={phase.family} executed={phase.executed} />;
      case "failed":
        return <FailedStep target={targetLabel} message={phase.message} cause={phase.cause} results={setupCheck.results} />;
    }
  })();

  const footer = (() => {
    switch (phase.kind) {
      case "preflight":
        return cancelButton;
      case "confirm":
        if (phase.preflight.door === "one-click" || move.moving) {
          return (
            <>
              {cancelButton}
              {move.moving ? move.button(named.name) : switchButton(phase.preflight)}
            </>
          );
        }
        return (
          <>
            {carriedPending && (
              <p className="mr-auto text-meta text-ink" data-testid="switch-keys-pending">
                Choose what happens to the keys first.
              </p>
            )}
            {cancelButton}
            {step > 0 && <BackButton onClick={() => setStep((current) => Math.max(0, current - 1))} testId="switch-back" />}
            {step < steps.length - 1 ? (
              <ContinueButton ready={!carriedPending} next={steps[step + 1]} onClick={() => setStep((current) => current + 1)} testId="switch-continue" />
            ) : (
              switchButton(phase.preflight)
            )}
          </>
        );
      case "executing":
        return null;
      case "done":
        // Esc, × and Close close it; the primary goes to what it opened.
        return (
          <>
            <Button variant="ghost" type="button" onClick={cancel} data-testid="switch-done-close" aria-keyshortcuts="Escape">
              Close
            </Button>
            <Button variant="primary" type="button" data-autofocus onClick={() => onSwitched(phase.sessionId, null)} data-testid="switch-go">
              {phase.continuedIn === "desktop" ? "Open its page" : "Go to the new session"}
            </Button>
          </>
        );
      case "failed":
        return (
          <>
            {cancelButton}
            {/* 0.3.9: only when trying again can succeed. */}
            {failureOf(phase.cause).retryable && (
              <Button variant="primary" type="button" data-autofocus onClick={() => retry(phase.preflight)} data-testid="switch-retry">
                Retry
              </Button>
            )}
          </>
        );
    }
  })();

  const shown = move.frame({ body, footer }, targetLabel, holding, cancel, cancelButton, checkOf(phase)?.source_account ?? null); // once Move started, its own screens
  return (
    <SwitchDialogFrame dialogRef={dialogRef} label={named.title} testId="switch-flow" header={header} footer={shown.footer} onClose={running ? null : cancel}>
      {shown.body}
    </SwitchDialogFrame>
  );
}

/**
 * AJ-E206 §8.2 — the 10-second undo window after a 1-click switch:
 * "Switched — Undo" = stop the continuation instance + resume the
 * source's native session + record the compensating edge. After the
 * window closes the same actions remain available from the Switch
 * Graph (AJ-E209). Click-only: nothing auto-undoes. AJ-E1503: it is the
 * app's one toast; the switch dialog has just closed, so Undo takes the
 * focus that would otherwise fall to the page (WCAG 2.4.3).
 */
export function showSwitchUndoToast({
  edgeId,
  targetLabel,
  onUndone,
  onClose,
}: {
  edgeId: string;
  targetLabel: string;
  onUndone: (sessionId: string) => void;
  onClose?: () => void;
}): string {
  return showToast({
    id: "switch-undo",
    testId: "switch-undo",
    message: `Switched to ${targetLabel}.`,
    detail: "The original stays resumable.",
    focusWhenFree: true,
    onClose,
    undo: {
      seconds: 10,
      onUndo: async () => {
        const result = await switchUndo(edgeId);
        onUndone(result.session_id);
      },
      undoing: "Undoing — stopping the new session and going back to the original…",
      done: "Undone — back on the original session.",
      failed: (cause) => `${cause} — the new session keeps running; try again or stop it from its page.`,
    },
  });
}
