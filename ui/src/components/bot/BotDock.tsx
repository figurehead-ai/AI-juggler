/**
 * D-136 point 4 — the docked panel, the default: beside the page at 400
 * px, its left edge dragged between 340 and 560 (remembered; a double
 * click resets it), or floating over the page when the page would keep
 * under 900 px beside it (AJ-E3834; the pin picks either for good). A
 * labelled complementary region; Esc closes it and focus returns to the
 * icon; ⌘F finds in the conversation. One conversation with the Bot page.
 */
import { useEffect, useLayoutEffect, useRef, useState, type JSX, type PointerEvent as ReactPointerEvent } from "react";
import { BotConversation } from "./BotConversation";
import { BotComposer } from "./BotComposer";
import { BotEmpty, BotSetup } from "./BotEmpty";
import { BotFindBar, BotHead } from "./BotHead";
import { BotClearSheet, BotForgetHost } from "./BotSheets";
import { WORDS } from "../../lib/bot-words";
import { WIDTH_DEFAULT, closeBot, dockingFor, expandBot, openFind, setWidth, useBot } from "../../lib/bot-store";
import { BotDockingNow } from "./bot-docking";
import { isShown, useAiJob } from "../../lib/ai-availability";
import { useRunChanges } from "../../lib/bot-harness";
import { refreshEngine, useBotEngine } from "../../lib/bot-engine";
import { startingLine } from "../../lib/bot-engine-words";
import type { AiEngineStatusInfo } from "../../lib/ipc/ai-engine";

/** A status with only the model's name (the start's line before the
 * backend answered). */
const EMPTY_STATUS: AiEngineStatusInfo = {
  state: "starting",
  failure: null,
  model_id: null,
  model_name: null,
  short_name: null,
  engine: null,
  version: null,
  context_tokens: null,
  started_ms: null,
  answered_ms: null,
  today: { answers: 0, tokens_in: { n: 0, estimated: false }, tokens_out: { n: 0, estimated: false } },
};

function Grip({ width }: { width: number }): JSX.Element {
  const start = useRef<{ x: number; w: number } | null>(null);
  const [dragging, setDragging] = useState(false);
  const down = (event: ReactPointerEvent<HTMLDivElement>) => {
    start.current = { x: event.clientX, w: width };
    setDragging(true);
    event.currentTarget.setPointerCapture(event.pointerId);
  };
  const move = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!start.current) return;
    setWidth(start.current.w + (start.current.x - event.clientX));
  };
  const up = () => {
    start.current = null;
    setDragging(false);
  };
  return (
    <div
      // eslint-disable-next-line jsx-a11y/prefer-tag-over-role -- a window splitter (WAI-ARIA) is a focusable separator with a grip inside; <hr> holds neither
      role="separator"
      aria-orientation="vertical"
      aria-label="Bot’s width"
      aria-valuemin={340}
      aria-valuemax={560}
      aria-valuenow={width}
      tabIndex={0}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onDoubleClick={() => setWidth(WIDTH_DEFAULT)}
      onKeyDown={(event) => {
        if (event.key === "ArrowLeft") setWidth(width + 20);
        if (event.key === "ArrowRight") setWidth(width - 20);
      }}
      className="group absolute top-0 bottom-0 -left-[3px] z-[6] w-1.5 cursor-col-resize outline-none"
      data-testid="bot-grip"
    >
      <i className={"block h-full w-[3px] rounded-sm bg-accent transition-opacity " + (dragging ? "opacity-85" : "opacity-0 group-hover:opacity-85 group-focus-visible:opacity-85")} />
    </div>
  );
}

export function BotPanelBody({ onClear, onMemories }: { onClear: () => void; onMemories: () => void }): JSX.Element {
  const bot = useBot();
  const job = useAiJob("chat");
  const ready = isShown(job);
  const [now] = useState(() => Date.now());
  // AJ-E3825: the engine starts lazily when Bot opens with an AI chosen,
  // and is looked at again after each answer.
  const engine = useBotEngine(ready);
  // ADR-0040 §6.5: steps and jobs heard while Bot shows.
  useRunChanges(ready);
  const turns = bot.turns.length;
  useEffect(() => {
    if (ready && turns > 0) void refreshEngine();
  }, [ready, turns]);
  const starting = engine.starting || engine.status?.state === "starting";
  return (
    <>
      <BotHead job={job} onClear={onClear} onMemories={onMemories} setup={!ready} />
      {ready && bot.find && <BotFindBar />}
      {ready ? (
        <>
          {starting && (
            <output className="block shrink-0 px-4 pt-2 text-meta text-muted" data-testid="bot-starting">
              {startingLine(engine.status ?? (job?.model_name ? { ...EMPTY_STATUS, model_name: job.model_name } : null))}
            </output>
          )}
          <BotConversation now={now} empty={<BotEmpty />} />
          <BotComposer footnote={bot.turns.length === 0 ? WORDS.footnote : undefined} />
        </>
      ) : (
        <BotSetup />
      )}
    </>
  );
}

/** AJ-E3834: the room the page and Bot share (the dock's parent), followed. */
function useRoom(panel: { current: HTMLElement | null }, open: boolean): number {
  const [room, setRoom] = useState(() => (typeof window === "undefined" ? 1440 : window.innerWidth));
  // Before paint: a first frame guessed from the window drew Bot docked,
  // then floating (and missed the pin's hint).
  useLayoutEffect(() => {
    const parent = panel.current?.parentElement;
    if (!open || !parent) return undefined;
    const measure = () => setRoom(parent.clientWidth);
    measure();
    if (typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(measure);
    watch.observe(parent);
    return () => watch.disconnect();
  }, [panel, open]);
  return room;
}

export function BotDock(): JSX.Element | null {
  const bot = useBot();
  const [clearing, setClearing] = useState(false);
  const panel = useRef<HTMLElement | null>(null);
  const room = useRoom(panel, bot.mode === "panel");
  // AJ-E3834 R4: docked while the page keeps 900 px beside Bot, else over
  // it; the user's own pick (the pin) wins.
  const docking = dockingFor(bot.docking, room, bot.width);
  const floating = docking === "overlay";
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (bot.mode !== "panel" || document.querySelector('[aria-modal="true"]')) return;
      if (event.key === "Escape" && !bot.find) {
        closeBot();
      } else if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "f" && panel.current?.contains(document.activeElement)) {
        event.preventDefault();
        openFind();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [bot.mode, bot.find]);
  // R2: floating, a press outside Bot closes it (Bot's own icon toggles it).
  useEffect(() => {
    if (bot.mode !== "panel" || !floating) return undefined;
    const onDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node) || panel.current?.contains(target)) return;
      if (target instanceof Element && (target.closest("[data-testid='header-bot']") || target.closest('[role="dialog"], [role="menu"]'))) return;
      closeBot();
    };
    document.addEventListener("pointerdown", onDown, true);
    return () => document.removeEventListener("pointerdown", onDown, true);
  }, [bot.mode, floating]);
  if (bot.mode !== "panel") return null;
  return (
    <BotDockingNow.Provider value={docking}>
    {/* AJ-E3834 R2: floating, Bot sits over the page with a soft shadow and
        the page keeps its width under it (no dimming: it's not modal). */}
    <aside
      ref={panel}
      aria-label={WORDS.title}
      // R6: floating, a non-modal dialog (it doesn't hold focus or the page).
      role={floating ? "dialog" : undefined}
      aria-modal={floating ? false : undefined}
      className={
        "flex min-h-0 shrink-0 flex-col bg-surface " +
        (floating
          ? "absolute top-2 right-2 bottom-2 z-20 rounded-card shadow-[0_18px_48px_-12px_rgba(14,18,25,.28),0_2px_6px_rgba(14,18,25,.10)] inset-ring-1 inset-ring-hairline/60 [[data-theme=dark]_&]:bg-surface-2 [[data-theme=dark]_&]:shadow-[0_18px_48px_-12px_rgba(0,0,0,.6),0_2px_6px_rgba(0,0,0,.35)]"
          : "relative border-l border-divider")
      }
      style={{ width: bot.width }}
      data-testid="bot-panel"
      data-sheet={floating ? "1" : "0"}
      data-docking={docking}
    >
      {!floating && <Grip width={bot.width} />}
      <BotPanelBody onClear={() => setClearing(true)} onMemories={() => { expandBot(); window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0); }} />
      <BotForgetHost />
      {clearing && <BotClearSheet onClose={() => setClearing(false)} onMemories={() => { expandBot(); window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0); }} />}
    </aside>
    </BotDockingNow.Provider>
  );
}
