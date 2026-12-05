/**
 * D-136 — the panel's head: Bot (and its Beta pill while written answers
 * are on), New topic (its tip says what it does: a choice whose effect is
 * easy to misread), Search (⌘F), Expand to the Bot page, ⋯ and Close
 * (Esc). The find bar opens under it; the ⋯ menu holds Search, What Bot
 * remembers, the Bot page, the Beta switch (only where a model passes,
 * D-127), Clear the conversation… and Settings › AI.
 */
import { useContext, useEffect, useRef, useState, type JSX } from "react";
import { IconChevronDown, IconClose } from "../icons-controls";
import { IconMore } from "../icons-canvas";
import { IconPlus, IconTrash } from "../icons-actions";
import { IconBookmark, IconBot, IconExpand, IconEye, IconGrid, IconSearch, IconSparkle } from "./bot-icons";
import { useBotEngine } from "../../lib/bot-engine";
import { useBroker, useNowWhile } from "../../lib/ai-broker";
import { BotJobsChip } from "./BotJob";
import { botWaitingLine } from "../../lib/broker-words";
import { engineLabel, engineStateWords, failureWords, modelName } from "../../lib/bot-engine-words";
import { useBotNav } from "./bot-nav";
import { WORDS } from "../../lib/bot-words";
import { closeBot, closeFind, expandBot, findWords, newTopic, openFind, pinHintDue, pinHintSeen, setDocking, stepMatch, useBot } from "../../lib/bot-store";
import { BotDockingNow } from "./bot-docking";
import { IconPin } from "../icons";
import { aiBetaSet, type AiJobInfo } from "../../lib/ipc/ai";
import { botCount } from "../../lib/ipc/bot";
import { useMemories } from "../../lib/bot-memory";
import { useMenuCloses } from "../../lib/use-menu-closes";
import { belowEnd, useTip } from "../WhyTip";

const ICON_BUTTON = "grid size-[30px] place-items-center rounded-lg text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60";

/** Whether Bot's AI switch is offered: a model passes Bot's tests here
 * (D-157, amended: on by default; this is the user's off). */
function betaOffered(job: AiJobInfo | null): boolean {
  return job?.state === "ready" || job?.state === "waiting" || job?.state === "beta_off";
}

export function BotMenu({ job, onClose, onClear, onMemories, at = "right-2.5 top-[46px]", setup = false }: { job: AiJobInfo | null; onClose: () => void; onClear: () => void; onMemories: () => void; at?: string; setup?: boolean }): JSX.Element {
  const nav = useBotNav();
  const memories = useMemories();
  const ref = useRef<HTMLDivElement | null>(null);
  useMenuCloses(ref, onClose, "[role^=menuitem]");
  const item = "flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-meta text-ink outline-none hover:bg-surface-3/70 focus-visible:bg-accent-soft";
  const pick = (run: () => void) => () => {
    onClose();
    run();
  };
  const betaOn = job?.beta_on ?? false;
  return (
    <div ref={ref} role="menu" aria-label={WORDS.moreLabel} className={`absolute ${at} z-30 flex w-[300px] flex-col gap-px rounded-xl bg-surface p-1.5 shadow-[0_18px_48px_-12px_rgba(0,0,0,.45),0_2px_6px_rgba(0,0,0,.2)] inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-surface-2`} data-testid="bot-menu">
      {!setup && (
        <button type="button" role="menuitem" className={item} onClick={pick(openFind)}>
          <IconSearch width={15} height={15} aria-hidden="true" className="text-muted" />
          <span className="grow">{WORDS.searchLabel}</span>
          <span className="text-label text-faint">⌘F</span>
        </button>
      )}
      <button type="button" role="menuitem" className={item} onClick={pick(onMemories)}>
        <IconBookmark width={15} height={15} aria-hidden="true" className="text-muted" />
        <span className="grow">{WORDS.whatBotRemembers}</span>
        {memories.info && memories.info.items.length > 0 && <span className="text-label text-faint tabular-nums">{memories.info.items.length}</span>}
      </button>
      <button type="button" role="menuitem" className={item} onClick={pick(expandBot)}>
        <IconExpand width={15} height={15} aria-hidden="true" className="text-muted" />
        <span className="grow">{WORDS.openPage}</span>
      </button>
      {betaOffered(job) && (
        <>
          <hr className="mx-1.5 my-1 border-divider" />
          <button type="button" role="menuitemcheckbox" aria-checked={betaOn} className={item} onClick={() => void aiBetaSet("chat", !betaOn)} data-testid="bot-beta-switch">
            <IconSparkle width={15} height={15} aria-hidden="true" className="text-muted" />
            <span className="flex grow flex-col">
              <span>{WORDS.betaSwitch}</span>
              <span className="text-label text-muted">{betaOn ? WORDS.betaOn : WORDS.betaOff}</span>
            </span>
            <span aria-hidden="true" className={"relative h-5 w-[34px] shrink-0 rounded-full " + (betaOn ? "bg-accent-fill" : "bg-surface-3 inset-ring-1 inset-ring-hairline")}>
              <span className={"absolute top-[3px] size-3.5 rounded-full " + (betaOn ? "left-[17px] bg-white" : "left-[3px] bg-faint")} />
            </span>
          </button>
        </>
      )}
      <hr className="mx-1.5 my-1 border-divider" />
      {!setup && (
        <button type="button" role="menuitem" className={item + " text-danger"} onClick={pick(onClear)} data-testid="bot-menu-clear">
          <IconTrash width={15} height={15} aria-hidden="true" />
          <span className="flex grow flex-col">
            <span>{WORDS.clear}</span>
            <span className="text-label text-muted">{WORDS.clearHint}</span>
          </span>
        </button>
      )}
      <button type="button" role="menuitem" className={item} onClick={pick(() => nav.openSettings("ai"))}>
        <IconGrid width={15} height={15} aria-hidden="true" className="text-muted" />
        <span className="grow">{WORDS.settingsAi}</span>
      </button>
    </div>
  );
}

/** Find in the conversation: "login", "1 of 5", ↑ ↓, Done. */
export function BotFindBar(): JSX.Element | null {
  const bot = useBot();
  const [words, setWords] = useState(bot.find?.words ?? "");
  const box = useRef<HTMLInputElement | null>(null);
  useEffect(() => box.current?.focus(), []);
  useEffect(() => {
    const t = window.setTimeout(() => void findWords(words), 180);
    return () => window.clearTimeout(t);
  }, [words]);
  const find = bot.find;
  const n = find?.matches.length ?? 0;
  return (
    <search className="flex shrink-0 items-center gap-1.5 border-b border-divider py-2 pr-2.5 pl-3" data-testid="bot-find">
      <label className="flex h-8 grow items-center gap-2 rounded-[10px] bg-fill px-2.5 inset-ring-1 inset-ring-hairline/75 focus-within:inset-ring-[1.5px] focus-within:inset-ring-accent focus-within:ring-4 focus-within:ring-accent-soft">
        <IconSearch width={14} height={14} aria-hidden="true" className="text-faint" />
        <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
          ref={box}
          value={words}
          onChange={(event) => setWords(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") void stepMatch(event.shiftKey ? -1 : 1);
            if (event.key === "Escape") {
              event.stopPropagation();
              closeFind();
            }
          }}
          placeholder={WORDS.findPlaceholder}
          aria-label={WORDS.findPlaceholder}
          className="min-w-0 grow bg-transparent text-meta text-ink outline-none placeholder:text-faint focus-visible:outline-none!"
          data-testid="bot-find-input"
        />
      </label>
      <span className="px-1 text-meta whitespace-nowrap text-muted tabular-nums" aria-live="polite">
        {words.trim() ? WORDS.findCount(n === 0 ? 0 : (find?.at ?? 0) + 1, n) : ""}
      </span>
      <button type="button" className={ICON_BUTTON} aria-label={WORDS.findUp} disabled={n === 0} onClick={() => void stepMatch(-1)}>
        <IconChevronDown width={15} height={15} aria-hidden="true" className="rotate-180" />
      </button>
      <button type="button" className={ICON_BUTTON} aria-label={WORDS.findDown} disabled={n === 0} onClick={() => void stepMatch(1)}>
        <IconChevronDown width={15} height={15} aria-hidden="true" />
      </button>
      <button type="button" className="inline-flex h-7 items-center rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={closeFind} data-testid="bot-find-done">
        {WORDS.done}
      </button>
    </search>
  );
}

/** AJ-E1556: its tip is the app's one tip (`useTip`): drawn over the
 * page, under the button's right end, its words whole and wrapping (the
 * head's nowrap cut it to "Nothing is do…", and a count was drawn over it). */
function TopicButton(): JSX.Element {
  const words = (
    <>
      <b className="block font-semibold">{WORDS.newTopic}</b>
      <span className="block text-ink-2">{WORDS.newTopicTip}</span>
    </>
  );
  const { ref, show, hide, shown, tipId, tip } = useTip<HTMLButtonElement>(words, "bot-topic-tip", belowEnd);
  return (
    <>
      <button ref={ref} type="button" className="mr-0.5 inline-flex h-7 items-center gap-1.5 rounded-lg px-2 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" aria-describedby={shown ? tipId : undefined} onPointerEnter={show} onPointerLeave={hide} onFocus={show} onBlur={hide} onClick={() => void newTopic()} data-testid="bot-new-topic">
        <IconPlus width={13} height={13} aria-hidden="true" />
        <span className="whitespace-nowrap">{WORDS.newTopic}</span>
      </button>
      {tip}
    </>
  );
}

/** The watch count (the maintainer's call on the Watches view: here, not
 * in the top bar). */
function WatchCount(): JSX.Element | null {
  const [n, setN] = useState<number | null>(null);
  useEffect(() => {
    void botCount().then((c) => setN(c.watches)).catch(() => setN(null));
  }, []);
  if (!n) return null;
  const words = `${n} ${n === 1 ? "watch" : "watches"}`;
  return (
    <span className="mr-1 inline-flex h-7 items-center gap-1 rounded-full px-2 text-meta font-medium text-ink-2 inset-ring-1 inset-ring-hairline" title={`Watches · ${words}`} aria-label={words} data-testid="bot-watch-count">
      <IconEye width={15} height={15} aria-hidden="true" className="text-faint" />
      <span className="tabular-nums">{n}</span>
    </span>
  );
}

/** AJ-E3825 R5: the model in use and how it stands, calm and muted:
 * "Apple on-device · Running", "· Starting…", "· Idle", "· Failed: …"
 * (D-157, amended: no Beta pill). `under`: the panel's head draws it as
 * the line under "Bot" (0.5.2 G35: beside it, between "Bot" and the
 * head's buttons, it was cut to "Apple on-d…" at the panel's usual
 * width). AJ-E3835: while the question waits more than a second behind
 * other work, "· Waiting for the feed summary to finish". */
export function BotEngineBadge({ under = false }: { under?: boolean }): JSX.Element {
  const engine = useBotEngine(false);
  const asking = useBot().asking;
  const broker = useBroker();
  const queued = asking && broker.waiting.some((wait) => wait.job === "chat");
  const waitingFor = botWaitingLine(broker, asking, useNowWhile(queued));
  // The broker's reading too: while the model writes for another job, the
  // engine is "Running" for Bot, never "Answering…" (the R5 critique).
  const state = waitingFor ?? engineStateWords(engine.status, engine.starting, broker);
  const failed = engine.status?.state === "failed";
  const why = failed ? failureWords(engine.status?.failure ?? "unknown", modelName(engine.status)) : null;
  const whole = `${engineLabel(engine.status)}${state ? ` · ${state}` : ""}`;
  return (
    <span className={(under ? "pl-[26px] " : "ml-2 ") + "flex min-w-0 items-center gap-1.5 text-label text-muted"} title={why ? `${why.line} ${why.fix}` : under ? whole : undefined} data-testid="bot-engine">
      <span className="truncate">
        {engineLabel(engine.status)}
        {state && <span className={failed ? "text-danger" : undefined}> · {state}</span>}
      </span>
    </span>
  );
}

export function BotHead({ job, onClear, onMemories, setup = false }: { job: AiJobInfo | null; onClear: () => void; onMemories: () => void; setup?: boolean }): JSX.Element {
  const bot = useBot();
  const [menu, setMenu] = useState(false);
  const ready = job?.state === "ready" && !setup;
  const docking = useContext(BotDockingNow);
  // The first time Bot floats by itself (the room chose), a hint at the pin.
  const [due] = useState(pinHintDue);
  const [hintClosed, setHintClosed] = useState(false);
  const hint = due && !hintClosed && docking === "overlay" && bot.docking === null;
  useEffect(() => {
    if (hint) pinHintSeen();
  }, [hint]);
  return (
    <div className="relative grid min-h-12 shrink-0 grid-cols-[minmax(0,1fr)_auto] content-center items-center border-b border-divider pt-1 pr-2 pb-1.5 pl-4 whitespace-nowrap" data-testid="bot-head">
      {/* 0.5.2 G35: the model and its state on the line under "Bot"; Beta
          beside the title. G61 (RW1 R31): that line spans the head's whole
          width, under the buttons too, so a chip among them (the watch
          count) never cuts it ("Apple on-device · Runn…" at 1755 wide). */}
      <div className="flex min-w-0 items-center gap-2">
        <h2 className="flex items-center gap-2 text-section leading-5 font-semibold text-ink">
          <IconBot width={18} height={18} aria-hidden="true" className="text-accent-hi" />
          {WORDS.title}
        </h2>
      </div>
      <div className="flex items-center gap-0.5">
        {/* D-144: "Set up Bot" has no conversation to start, search or count in. */}
        {!setup && (
          <>
            <BotJobsChip />
            <WatchCount />
            <TopicButton />
            <button type="button" className={ICON_BUTTON + (bot.find ? " bg-surface-3 text-ink" : "")} title={`${WORDS.searchLabel} (⌘F)`} aria-label={WORDS.searchLabel} aria-pressed={bot.find !== null} onClick={() => (bot.find ? closeFind() : openFind())} data-testid="bot-search">
              <IconSearch width={16} height={16} aria-hidden="true" />
            </button>
          </>
        )}
        {/* AJ-E3834 R3: the pin keeps Bot beside the page (pressed) or lets
            it float over the page. */}
        {docking && (
          <button
            type="button"
            className={ICON_BUTTON + (docking === "docked" ? " text-ink" : "")}
            title={docking === "docked" ? WORDS.floatLabel : WORDS.dockLabel}
            aria-label={WORDS.pinLabel}
            aria-pressed={docking === "docked"}
            onClick={() => setDocking(docking === "docked" ? "overlay" : "docked")}
            data-testid="bot-pin"
          >
            <IconPin width={16} height={16} aria-hidden="true" className={docking === "docked" ? "" : "rotate-45"} />
          </button>
        )}
        <button type="button" className={ICON_BUTTON} title={WORDS.expandLabel} aria-label={WORDS.expandLabel} onClick={expandBot} data-testid="bot-expand">
          <IconExpand width={15} height={15} aria-hidden="true" />
        </button>
        <button type="button" className={ICON_BUTTON + (menu ? " bg-surface-3 text-ink" : "")} title={WORDS.moreLabel} aria-label={WORDS.moreLabel} aria-haspopup="menu" aria-expanded={menu} onClick={() => setMenu((m) => !m)} data-testid="bot-more">
          <IconMore width={16} height={16} aria-hidden="true" />
        </button>
        <button type="button" className={ICON_BUTTON} title={`${WORDS.closeLabel} (Esc)`} aria-label={WORDS.closeLabel} onClick={closeBot} data-testid="bot-close">
          <IconClose width={16} height={16} aria-hidden="true" />
        </button>
      </div>
      {ready && (
        <div className="col-span-2 -mt-1 min-w-0">
          <BotEngineBadge under />
        </div>
      )}
      {/* The R5 critique: the hint is a row of the head, in its flow, so it
          pushes the thread down and never covers a message. */}
      {docking === "overlay" && hint && (
        <span role="note" className="col-span-2 mt-1 flex items-center justify-end gap-2 justify-self-end rounded-lg bg-surface-3 py-1 pr-1.5 pl-3 text-meta text-ink whitespace-nowrap" data-testid="bot-pin-hint">
          {WORDS.pinHint}
          <button type="button" className="grid size-6 place-items-center rounded-md text-muted outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" aria-label={WORDS.pinHintClose} onClick={() => setHintClosed(true)}>
            <IconClose width={12} height={12} aria-hidden="true" />
          </button>
        </span>
      )}
      {menu && <BotMenu job={job} onClose={() => setMenu(false)} onClear={onClear} onMemories={onMemories} setup={setup} at="right-2.5 top-[calc(100%-2px)]" />}
    </div>
  );
}
