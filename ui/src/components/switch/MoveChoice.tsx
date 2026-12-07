/**
 * ADR-0031 (D-93): how a Claude → Claude switch happens, Move (the
 * default when it can) or Copy, and what Move does, in plain words:
 * what happens to the original, that both profiles restart, and that
 * anything running in them stops and must be started again.
 * D-178 (amends D-127): "How" shows Move and Copy on every switch, in the
 * same place. Move that can't run is shown disabled with the reason and
 * the step that clears it (or a plain "why not here"); a failed read says
 * so with Check again. Nothing appears or disappears by condition.
 */
import { useEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { askFirst, onMoveProgress, switchMoveExecute, switchMoveOffer, type MoveDoneInfo, type MoveOfferInfo, type MoveProgressInfo } from "../../lib/ipc/switch-move";
import { errorText } from "../../lib/bridge";
import { MoveDone } from "./MoveDone";
import { MoveFailed, Moving, leftPartWay, nextStep } from "./MoveRunning";
import { HowChoice, MoveBody, MoveHeader, canMove, type How, type MoveRead } from "./MoveScreen";
import { MoveAnywaySheet } from "./MoveAnyway";
import { Button } from "../primitives";

export type { How };
export { sentence } from "./MoveScreen";

/** A Move that can't run, for `why` (a move that stopped because this
 * setup can't move: Move stays shown, disabled, with the words). */
function blockedBy(why: string): MoveOfferInfo {
  return {
    applies: true,
    not_here: null,
    anyway: false,
    unverified: [],
    blocks: [{ kind: "setup", words: why }],
    holders: [],
    members: [],
    restarts: [],
    notes: [],
    notes_conflict: null,
    kept_outputs: 0,
    bytes: 0,
    app: false,
    prompts: [],
    prompts_app: null,
    carried: [],
    stays: [],
  };
}

/** What the move is doing, once the user clicked Move. */
type MovePhase =
  | { kind: "idle" }
  | { kind: "moving" }
  | { kind: "moved"; done: MoveDoneInfo }
  // A move that stopped part way names itself in its error, for Undo.
  | { kind: "failed"; message: string; cause: unknown; left: string | null };

/**
 * The switch screen's Move: the offer (null where moving doesn't apply),
 * Move or Copy (Move when it can), the notes' choice, and, once the user
 * clicked Move, the move's own screens (moving, moved with its outcomes
 * and Undo, failed), which the switch dialog shows in place of its own.
 * Read again with every check of the switch (`attempt`).
 */
export function useMoveFlow(sessionId: string, targetProfileId: string, attempt: number, targetPlaceId: string | null = null) {
  const [read, setRead] = useState<MoveRead>({ kind: "checking" });
  const [chosen, setHow] = useState<How | null>(null);
  const [takeNotes, setTakeNotes] = useState(false);
  /** D-179 / 1h: the "Move anyway" alert is open. */
  const [askAnyway, setAskAnyway] = useState(false);
  const [phase, setPhase] = useState<MovePhase>({ kind: "idle" });
  // 0.5.1 F93: Move's system prompts are being asked (nothing quit yet).
  const [asking, setAsking] = useState(false);
  // 0.4.9: what the running move told last (a long backup never looks frozen).
  const [progress, setProgress] = useState<MoveProgressInfo | null>(null);
  const [readKey, setReadKey] = useState<string | null>(null);
  // Bumped to read the offer again: a check again of the switch, or
  // Check again on a Move that can't happen yet (busy work finished).
  const [nonce, setNonce] = useState(0);
  const key = `${sessionId}|${targetProfileId}|${targetPlaceId ?? ""}|${attempt}`;
  if (readKey !== key) {
    // A new switch (or a check again): read the offer afresh.
    setReadKey(key);
    setRead({ kind: "checking" });
    setHow(null);
    setTakeNotes(false);
    setPhase({ kind: "idle" });
    setNonce((n) => n + 1);
  }
  useEffect(() => {
    let alive = true;
    if (nonce > 0)
      void switchMoveOffer(sessionId, targetProfileId, targetPlaceId).then(
        (offer) => {
          if (alive) setRead({ kind: "read", offer });
        },
        () => {
          if (alive) setRead({ kind: "failed" });
        },
      );
    return () => {
      alive = false;
    };
  }, [sessionId, targetProfileId, targetPlaceId, nonce]);
  const offer = read.kind === "read" ? read.offer : null;
  /** Move can run now (nothing in its way). */
  const ready = canMove(read);
  // Move when it can, else Copy; a Move the user picked that can't run
  // falls back to Copy (its card says why).
  const how: How = ready ? (chosen ?? "move") : "copy";
  const started = useRef(false);
  const start = async (anyway = false) => {
    if (started.current) return;
    started.current = true;
    setProgress(null);
    // 0.5.1 F93 (PAT-OSP): each system prompt the move can cause, its
    // sheet over this screen, before anything quits; answered (Not now
    // too), the move starts and asks nothing itself.
    setAsking(true);
    await askFirst(offer?.prompts, offer?.prompts_app);
    setAsking(false);
    setPhase({ kind: "moving" });
    const stop = onMoveProgress(setProgress);
    try {
      // AJ-E2317: into the App picked, by its id.
      setPhase({ kind: "moved", done: await switchMoveExecute(sessionId, targetProfileId, takeNotes, targetPlaceId, anyway) });
    } catch (cause) {
      started.current = false;
      // AJ-E2319: only a move left part way has an Undo, of that very move
      // (its id from the error, never the newest interrupted one).
      setPhase({ kind: "failed", message: errorText(cause), cause, left: leftPartWay(cause) });
    } finally {
      stop();
    }
  };
  /** Check again: back to Move, its offer read again (nothing quits). */
  const again = () => {
    started.current = false;
    setRead({ kind: "checking" });
    setHow(null);
    setProgress(null);
    setPhase({ kind: "idle" });
    setNonce((n) => n + 1);
  };
  /** AJ-E2319: this setup can't move: Move shown disabled with why, Copy
   * picked. */
  const copyInstead = (why: string) => {
    started.current = false;
    setProgress(null);
    setRead({ kind: "read", offer: blockedBy(why) });
    setHow("copy");
    setPhase({ kind: "idle" });
  };
  /** What the dialog shows: the move's own screens once it started, else
   * the switch's `shown` ones. */
  const frame = (
    shown: { body: JSX.Element | null; footer: JSX.Element | null },
    target: string,
    holding: boolean,
    close: () => void,
    cancelButton: JSX.Element,
    /** Where it moves from ("work"): Undo's end state says "Back on work". */
    source: string | null = null,
  ): { body: JSX.Element | null; footer: JSX.Element | null } => {
    if (phase.kind === "moving") return { body: <Moving target={target} holding={holding} progress={progress} />, footer: null };
    if (phase.kind === "moved") {
      return {
        body: <MoveDone done={phase.done} target={target} source={source} prompts={offer?.prompts} promptsApp={offer?.prompts_app} />,
        footer: (
          <Button variant="primary" type="button" data-autofocus onClick={close} data-testid="switch-moved-close">
            Done
          </Button>
        ),
      };
    }
    if (phase.kind === "failed") {
      // 0.4.9: Cancel, × and Esc close it (nothing stays busy). AJ-E2319:
      // the next step by the stop's class: Retry only where trying again
      // can help (each try quits and reopens both apps), Check again where
      // only the person can clear it, Copy where this setup can't move.
      const next = phase.left ? "none" : nextStep(phase.cause);
      return {
        body: <MoveFailed target={target} message={phase.message} cause={phase.cause} left={phase.left} source={source} />,
        footer: (
          <>
            {cancelButton}
            {next === "retry" && (
              <Button variant="primary" type="button" data-autofocus onClick={() => void start()} data-testid="switch-move-again">
                Retry
              </Button>
            )}
            {next === "check" && (
              <Button variant="primary" type="button" data-autofocus onClick={again} data-testid="switch-move-check">
                Check again
              </Button>
            )}
            {next === "copy" && (
              <Button variant="primary" type="button" data-autofocus onClick={() => copyInstead(phase.message)} data-testid="switch-move-copy">
                Copy instead
              </Button>
            )}
          </>
        ),
      };
    }
    return shown;
  };
  /** Move is chosen and can be: the confirm screen is Move's. */
  const moving = offer !== null && ready && how === "move";
  /** The header while Move is the switch: "Continue on <App>", from → to,
   * and a wizard's step marks under it; else just the marks. */
  const header = (marks: ReactNode, target: string, preflight: { source_account?: string | null; source_title?: string | null; target_tool: string } | null) =>
    offer && moving && preflight ? (
      <MoveHeader offer={offer} source={preflight.source_account ?? "this account"} target={target} title={preflight.source_title ?? null} tool={preflight.target_tool} marks={marks} />
    ) : (
      marks
    );
  /** D-178: "How", first in the body of every switch: Move and Copy, Move
   * disabled with its reason when it can't run. */
  const choice = (target: string, source: string) => (
    <>
      <HowChoice
        read={read}
        value={how}
        onChange={setHow}
        target={target}
        source={source}
        onCheckAgain={() => {
          setRead({ kind: "checking" });
          setNonce((n) => n + 1);
        }}
        onAnyway={() => setAskAnyway(true)}
      />
      {askAnyway && offer && (
        <MoveAnywaySheet
          offer={offer}
          target={target}
          onCancel={() => setAskAnyway(false)}
          onConfirm={() => {
            setAskAnyway(false);
            void start(true);
          }}
        />
      )}
    </>
  );
  /** Move's screen: the choice, then what it does. */
  const screen = (target: string, source: string, tool: string) =>
    offer && (
      <div className="flex flex-col gap-5" data-testid="switch-oneclick">
        {choice(target, source)}
        <MoveBody offer={offer} target={target} source={source} tool={tool} takeNotes={takeNotes} onTakeNotes={setTakeNotes} />
      </div>
    );
  const button = (target: string) => <MoveButton target={target} busy={asking} onMove={() => void start()} />;
  // Enter: Move when it's chosen, else what the switch does.
  const enter = (copy: () => void) => (moving ? () => void start() : copy);
  // Ended either way: the dialog is no longer busy (it closed on nothing
  // after a refusal, 0.4.9).
  const settled = phase.kind === "failed" || phase.kind === "moved";
  // The dialog names and heads a Move only while Move is the switch.
  return { offer: moving ? offer : null, how, moving, running: phase.kind === "moving" || asking, settled, start, frame, header, choice, screen, button, enter };
}

/** The last button with Move chosen. */
function MoveButton({ target, busy, onMove }: { target: string; busy: boolean; onMove: () => void }): JSX.Element {
  return (
    <Button variant="primary" key="move-now" type="button" disabled={busy} onClick={(event) => event.detail < 2 && onMove()} data-testid="switch-move-confirm" aria-keyshortcuts="Enter">
      Move to {target}
    </Button>
  );
}

