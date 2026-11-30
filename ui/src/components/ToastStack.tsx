/**
 * AJ-E2505 — the toasts as drawn (§2, the approved design of
 * 2026-10-27): bottom right, three at most, a time bar that stops while
 * hovered or focused, Undo or Retry when there is one, an error staying
 * until closed. The store and its rules are in Toast.tsx.
 */
import { keysOf } from "../lib/shortcuts";
import { FOCUS_WHEN_FREE } from "../lib/inert";
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type CSSProperties, type JSX, type RefObject } from "react";
import { ALERT_LEVELS } from "./Alert";
import { dismissToast, pauseToast, resumeToast, toastStore, undoToast, type ToastEntry, type ToastOptions } from "./Toast";

// Read through the store at call time (Toast.tsx re-exports this file).
const subscribe = (listener: () => void) => toastStore.subscribe(listener);
const snapshotEntries = () => toastStore.entries();
const snapshotAnnouncement = () => toastStore.announcement();
const remove = (id: string) => toastStore.remove(id);

/** The one place toasts appear: the bottom right, three at most. Mounted once, by App. */
export function ToastHost(): JSX.Element {
  const rows = useSyncExternalStore(subscribe, snapshotEntries, snapshotEntries);
  const said = useSyncExternalStore(subscribe, snapshotAnnouncement, snapshotAnnouncement);
  const bottom = useAboveFooters(rows.length > 0);
  return (
    <>
      {/* Always in the page, so a new message is read out (Req.5). */}
      <div role="status" aria-live="polite" aria-atomic="true" className="sr-only" data-testid="toast-announcer">
        {said}
      </div>
      {rows.length > 0 && (
        <div style={{ bottom }} className="pointer-events-none fixed right-4 z-50 flex w-[min(400px,calc(100vw-2rem))] flex-col items-stretch gap-2" data-testid="toast-stack">
          {rows.slice(-3).map((entry) => (
            <Toast key={entry.id} entry={entry} />
          ))}
        </div>
      )}
    </>
  );
}

/** Round 6 (Casey's walk: a note covered New pool's Next and Make pool):
 * the stack sits above a footer at the window's foot that holds a page's
 * main buttons (`data-toast-avoid`), never over it. */
function useAboveFooters(shown: boolean): number {
  const [bottom, setBottom] = useState(16);
  useLayoutEffect(() => {
    if (!shown) return () => undefined;
    const place = () => {
      const tops = [...document.querySelectorAll<HTMLElement>("[data-toast-avoid]")]
        .map((one) => one.getBoundingClientRect())
        .filter((box) => box.height > 0 && box.bottom >= window.innerHeight - 24)
        .map((box) => box.top);
      setBottom(tops.length > 0 ? Math.max(16, window.innerHeight - Math.min(...tops) + 8) : 16);
    };
    place();
    window.addEventListener("resize", place);
    return () => window.removeEventListener("resize", place);
  }, [shown]);
  return bottom;
}

function secondsUntil(at: number | null): number {
  return at === null ? 0 : Math.max(0, Math.ceil((at - Date.now()) / 1000));
}

/** AJ-E3614 (D-117): a toast is neutral unless something broke. Its mark
 * is the glyph alone in its quiet hue, never a fill behind it (amber is
 * never a fill, COL-5): a plain result's ✓ muted, a success's ✓ green, a
 * warning's ! amber; a failure (L3) the one loud toast, a red ✕ on the
 * toast's own red tint (TONE_BOX). */
const TONE_MARK: Record<NonNullable<ToastOptions["tone"]>, { glyph: string; className: string }> = {
  neutral: { glyph: "✓", className: "text-muted" },
  success: { glyph: "✓", className: "text-success" },
  warning: { glyph: "!", className: "text-warning" },
  error: { glyph: "✕", className: "text-danger" },
};

/** The toast's box: the floating layer's rim on every tone; a failure
 * drawn as the broken Alert is (its red tint and edge mark, D-126), never
 * a red outline round it (PAT-SURF). */
const TONE_BOX = (tone: NonNullable<ToastOptions["tone"]>) => (tone === "error" ? ALERT_LEVELS.broken.box : "bg-surface");

/** 0.5.1 F73: every toast action has one look, the kit's secondary (a
 * neutral control fill, no stroke, PAT-SURF-6): Undo, the one other
 * action ("Start another: …") and a failed Undo's Close alike. */
const BUTTON = "shrink-0 rounded-lg border border-frame bg-control px-3 py-1.5 text-meta font-medium text-ink hover:bg-control-hi";

/** A toast's words. Lines break between its " · " parts, never inside a
 * name ("Claude / Code", the 0.4 review); a sentence after a name (":
 * archived — nothing deleted.") wraps as words do: kept on the name's
 * line it ran out of the toast's text (rc31). One part (a sentence)
 * wraps as words do: kept on one line it ran over Undo (the rc8 walk). */
function ToastWords({ message }: { message: string }): JSX.Element {
  const parts = message.split(" · ");
  return (
    <p className="text-pretty text-body font-medium text-ink">
      {parts.map((part, index) => {
        const at = part.indexOf(": ");
        const [name, sentence] = at < 0 ? [part, ""] : [part.slice(0, at + 1), part.slice(at + 1)];
        return (
          <span key={index}>
            {index > 0 && " · "}
            <span className={parts.length > 1 ? "whitespace-nowrap" : undefined}>{name}</span>
            {sentence}
          </span>
        );
      })}
    </p>
  );
}

/** Undo, with the seconds left. `below`: under the words. */
function UndoButton({ id, left, below, testId, buttonRef, asks }: { id: string; left: number; below: boolean; testId: string | undefined; buttonRef: RefObject<HTMLButtonElement | null>; asks: boolean }): JSX.Element {
  return (
    <button type="button" ref={buttonRef} {...(asks ? { [FOCUS_WHEN_FREE]: "" } : {})} onClick={() => void undoToast(id)} data-testid={testId ?? "toast-undo"} title={`Undo (${keysOf("undo")[0]})`} className={BUTTON + (below ? " mt-2 mr-2" : "")}>
      Undo ({left}s)
    </button>
  );
}

/** Its one other action: runs, then the toast goes. `below`: under the
 * words (a long label), else beside them. */
function ToastAction({ id, action, below, buttonRef, asks }: { id: string; action: NonNullable<ToastOptions["action"]>; below: boolean; buttonRef: RefObject<HTMLButtonElement | null>; asks: boolean }): JSX.Element {
  return (
    <button
      type="button"
      ref={buttonRef}
      {...(asks ? { [FOCUS_WHEN_FREE]: "" } : {})}
      onClick={() => {
        void remove(id);
        void action.run();
      }}
      data-testid="toast-action"
      // A long label ("Start another: web-storefront-checkout") is cut
      // with an ellipsis; its whole is the title and the accessible name.
      title={action.label}
      className={BUTTON + " max-w-full" + (below ? " mt-2 self-start" : "")}
    >
      <span className="block truncate">{action.label}</span>
    </button>
  );
}

/** The time bar: it runs down over the toast's window and stops while
 * paused; with reduced motion it stands at the time left instead. */
function timeBar(entry: ToastEntry, paused: boolean): CSSProperties {
  const left = entry.pausedLeft ?? Math.max(0, (entry.expiresAt ?? 0) - Date.now());
  const reduce = typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduce) return { transform: `scaleX(${entry.total > 0 ? left / entry.total : 0})` };
  return { animation: `aij-toast-time ${entry.total}ms linear forwards`, animationDelay: `${left - entry.total}ms`, animationPlayState: paused ? "paused" : "running" };
}

/** One toast (the switch toast's look, AJ-E206, for every result). */
export function Toast({ entry }: { entry: ToastEntry }): JSX.Element {
  const { options, phase } = entry;
  const paused = entry.pausedLeft !== null;
  const [left, setLeft] = useState(() => secondsUntil(entry.expiresAt));
  useEffect(() => {
    setLeft(paused ? Math.ceil((entry.pausedLeft ?? 0) / 1000) : secondsUntil(entry.expiresAt));
    if (entry.expiresAt === null || paused) return;
    // display only: the countdown's seconds (the store owns the timing).
    const timer = window.setInterval(() => setLeft(secondsUntil(entry.expiresAt)), 1000);
    return () => window.clearInterval(timer);
  }, [entry.expiresAt, entry.pausedLeft, paused]);
  const undoRef = useRef<HTMLButtonElement | null>(null);
  const actionRef = useRef<HTMLButtonElement | null>(null);
  // Focus put on Undo for the user (a dialog just closed) is not their
  // pause: only a hover, or focus they moved there, holds the time.
  const placed = useRef(false);
  useEffect(() => {
    if (!options.focusWhenFree) return;
    const free = (element: Element | null) => !element || element === document.body || element.tagName === "MAIN";
    // Undo, else its one action (Start another, D-96 F).
    const target = undoRef.current ?? actionRef.current;
    // Free: on nothing, or resting on the page itself (a page opened
    // puts the keyboard on `<main>`, F11), never on a control.
    const active = document.activeElement;
    if (free(active)) {
      placed.current = true;
      target?.focus();
      placed.current = false;
    }
    // Its control is drawn asking for the focus (FOCUS_WHEN_FREE), so a
    // dialog that closes as it shows (a 1-click switch) hands it there, not
    // back to its opener, whichever runs first (lib/inert; the keyboard
    // flows found Undo or the opener by which did). It keeps asking only
    // while a dialog holds the focus, or while its own focus didn't take
    // (0.5.1 F49: a dialog removed in the same render leaves the toast
    // inert until lib/inert lets it go, which then hands focus here).
    if (!active?.closest('[aria-modal="true"]') && (document.activeElement === target || !free(document.activeElement))) target?.removeAttribute(FOCUS_WHEN_FREE);
  }, [options.focusWhenFree]);
  // Under the words, a control never covers them (the rc31 walk: Undo
  // over "…archived — nothing deleted.")
  const below = options.actionBelow === true;
  // Undo, then its one action: beside the words, or under them.
  const controls = (
    <>
      {options.undo && <UndoButton id={entry.id} left={left} below={below} testId={options.testId} buttonRef={undoRef} asks={options.focusWhenFree === true} />}
      {options.action && <ToastAction id={entry.id} action={options.action} below={below} buttonRef={actionRef} asks={options.focusWhenFree === true && !options.undo} />}
    </>
  );
  const tone = phase === "failed" ? "error" : (options.tone ?? "neutral");
  const mark = TONE_MARK[tone];
  const hold = () => pauseToast(entry.id);
  const go = () => resumeToast(entry.id);
  return (
    <div
      className={"pointer-events-auto relative overflow-hidden rounded-xl border border-hairline shadow-card " + TONE_BOX(tone)}
      role="group"
      aria-label={options.message}
      data-testid={options.testId ? `${options.testId}-toast` : "toast"}
      data-phase={phase}
      data-tone={tone}
      // Its level (the attention budget reads it): a failure L3, a warning L2, a result calm.
      data-level={tone === "error" ? 3 : tone === "warning" ? 2 : 0}
      onMouseEnter={hold}
      onMouseLeave={go}
      onFocus={(event) => !placed.current && !(event.target as HTMLElement).hasAttribute(FOCUS_WHEN_FREE) && hold()}
      onBlur={go}
    >
      <div className="flex items-start gap-3 px-4 py-3">
        <span aria-hidden="true" className={"mt-0.5 flex size-5 shrink-0 items-center justify-center text-label font-bold " + mark.className} data-testid="toast-mark">
          {mark.glyph}
        </span>
        {phase === "counting" && (
          <>
            <div className="min-w-0 flex-1">
              <ToastWords message={options.message} />
              {options.detail && <p className="text-meta text-ink-2">{options.detail}</p>}
              {/* A long label goes under the words, never squeezing them
                  ("Start another: payments-api", D-96 F). */}
              {below && controls}
            </div>
            {!below && controls}
            <button type="button" onClick={() => dismissToast(entry.id)} aria-label={options.onExpire ? "Do it now" : "Close"} title={options.onExpire ? "Do it now" : "Close"} className="shrink-0 rounded-lg px-2 py-1 text-meta text-muted hover:bg-surface-2 hover:text-ink">
              ✕
            </button>
          </>
        )}
        {phase === "undoing" && (
          <p className="flex-1 text-body" data-testid={options.testId ? `${options.testId}ing` : "toast-undoing"}>
            {options.undo?.undoing ?? "Undoing…"}
          </p>
        )}
        {phase === "undone" && (
          <p className="flex-1 text-body" data-testid="toast-undone">
            {options.undo?.done ?? "Undone."}
          </p>
        )}
        {phase === "failed" && (
          <>
            <div className="flex min-w-0 flex-1 flex-col">
              <p className="text-body font-medium text-ink">Undo didn’t complete</p>
              <p className="text-meta text-ink-2">{entry.failure}</p>
            </div>
            <button type="button" onClick={() => void remove(entry.id)} className={BUTTON}>
              Close
            </button>
          </>
        )}
      </div>
      {phase === "counting" && entry.expiresAt !== null && (
        // The time left, as a bar (decoration: the countdown is in words on Undo).
        <span aria-hidden="true" data-testid="toast-time" className="absolute bottom-0 left-0 h-0.5 w-full origin-left bg-muted/60" style={timeBar(entry, paused)} />
      )}
    </div>
  );
}
