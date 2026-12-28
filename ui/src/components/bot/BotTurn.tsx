/**
 * D-136, AJ-E3805 — one exchange: the question (with the scope it rode
 * on: "About api"), then what Bot found. The lead is code's, from each
 * row's own state; every answer says what it looked at; "I don't know"
 * says why and shows the nearest record or screen, labelled, never a
 * nearby answer. D-144: the answer is the AI's, above the numbered
 * records it cites; one it couldn't check is "I don't know" with the
 * records it checked, never the records alone as an answer. 0.5.5 J23: an
 * answer is at most three rows: the response, one expandable status
 * line, and an action line only when there is something to do
 * (`BotStatus.tsx`).
 */
import { BotWatchDraft } from "./BotWatchDraft";
import { useEffect, useState, type JSX, type SVGProps } from "react";
import { BotRows, BotRowsPaged } from "./BotRows";
import { BotWrittenText, useWrong } from "./BotWritten";
import { BotFailedAnswer, BotGeneralAnswer } from "./BotAnswerParts";
import { BotMemoryEcho, BotMemoryKept } from "./BotMemoryParts";
import { BotActions, BotStatusLine, BotWorkingLine } from "./BotStatus";
import { RefChipsSent } from "./BotRefChip";
import { BotJobRow, JOB } from "./BotJob";
import { BotReportCard } from "./BotReportCard";
import { botCardClosed } from "../../lib/ipc/bot";
import { BotSetupCard } from "./BotSetupCard";
import { BotForgetCard } from "./BotForgetCard";
import { BotSetupFoot } from "./BotSetupParts";
import { useHarness } from "../../lib/bot-harness";
import { Marked } from "./Marked";
import { useBotNav } from "./bot-nav";
import { IconArrowRight, IconBookmark, IconBot, IconCheckCircle, IconGauge, IconMessage } from "./bot-icons";
import { IconCalendar } from "../icons-controls";
import { IconTerminal } from "../icons";
import { LogoTile } from "../ToolLogo";
import { HELP, OUT_OF_SCOPE, SHORTCUTS, WORDS, foundLead, lead, nearestWords, unknownWords, type Piece } from "../../lib/bot-words";
import { clock, dayWords } from "../../lib/time-words";
import { ask, attachRef, openBot, type BotPending } from "../../lib/bot-store";
import { useBroker, useNowWhile } from "../../lib/ai-broker";
import { botWaitingLine } from "../../lib/broker-words";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { BotShortcut } from "../../types/generated/BotShortcut";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

const SHORTCUT_ICON: Record<BotShortcut, (p: SVGProps<SVGSVGElement>) => JSX.Element> = {
  needs_me: IconMessage,
  finished_today: IconCheckCircle,
  runway: IconGauge,
  running: IconTerminal,
  usage: IconGauge,
  memory: IconBookmark,
  how_reports: IconCalendar,
};

/** 0.5.6: the screens an answer about Bot itself links to under its
 * words (the words never say "see Memory"; the link does). */
const ABOUT_BOT: readonly BotShortcut[] = ["memory", "how_reports"];

function Lead({ pieces }: { pieces: readonly Piece[] }): JSX.Element {
  return (
    <p className="text-body leading-normal text-ink-2" data-testid="bot-lead">
      {pieces.map((p, i) => (p.strong ? <b key={i} className="font-semibold text-ink">{p.text}</b> : <span key={i}>{p.text}</span>))}
    </p>
  );
}

function Shortcut({ shortcut }: { shortcut: BotShortcut }): JSX.Element {
  const nav = useBotNav();
  const words = SHORTCUTS[shortcut];
  return (
    <button type="button" className="flex w-full items-center gap-3 rounded-xl bg-surface-2 px-3 py-2.5 text-left outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => nav.openShortcut(shortcut)} data-testid={`bot-shortcut-${shortcut}`}>
      <LogoTile icon={SHORTCUT_ICON[shortcut]} size={24} />
      <span className="flex min-w-0 grow flex-col">
        <span className="text-body font-medium text-ink">{words.title}</span>
        <span className="text-meta text-muted">{words.where}</span>
      </span>
      <IconArrowRight width={15} height={15} aria-hidden="true" className="text-faint" />
    </button>
  );
}

function Question({ turn, find, current }: { turn: Pick<BotTurnInfo, "question" | "scope" | "refs" | "at_ms" | "redacted">; find?: string; current: boolean }): JSX.Element {
  // ADR-0040 §7: the chips it was asked with, above the bubble; an older
  // turn's scope as its "About" line.
  const chips = turn.refs ?? [];
  return (
    <>
    <RefChipsSent chips={chips} />
    <div className="max-w-[86%] self-end rounded-[14px_14px_4px_14px] bg-surface-3 px-3 py-2 text-body leading-snug text-ink" data-testid="bot-question">
      {turn.scope && chips.length === 0 && (
        <span className="mb-1 flex items-center justify-end gap-1.5 text-label text-muted">
          <IconBot width={12} height={12} aria-hidden="true" />
          About <b className="font-semibold text-ink-2">{turn.scope.name}</b>
        </span>
      )}
      {turn.redacted ? <span className="text-muted italic">Forgotten</span> : <Marked text={turn.question} words={find} current={current} />}
      <span className="mt-0.5 block text-right text-label text-muted">{clock(turn.at_ms)}</span>
    </div>
    </>
  );
}

/** After this long, "Thinking…" says it is still going (a small model on
 * this Mac can take a while). */
const STILL_AFTER_MS = 10_000;

/** AJ-E3804 R3: the question being answered, shown at once, and Bot's
 * thinking under it: words, no endless animation (MOT-2); "Stopping…"
 * once Stop is pressed. Announced politely by its status role. 0.5.5
 * J23: it is the answer's row 2 while Bot works ("Working · 9 s" over
 * the live step), folding into the answer's headline when it lands. */
export function BotPendingTurn({ pending }: { pending: BotPending }): JSX.Element {
  // One per ask (the conversation keys it by the ask's id).
  const [still, setStill] = useState(false);
  useEffect(() => {
    const timer = window.setTimeout(() => setStill(true), STILL_AFTER_MS);
    return () => window.clearTimeout(timer);
  }, []);
  // The R5 critique: while Bot's header says its question waits for other
  // work, the thread says the same, never "Thinking…" beside it.
  const broker = useBroker();
  const queued = !pending.stopping && broker.waiting.some((wait) => wait.job === "chat");
  const waitingFor = botWaitingLine(broker, !pending.stopping, useNowWhile(queued));
  const words = pending.stopping ? WORDS.stopping : (waitingFor ?? (still ? WORDS.stillThinking : WORDS.thinking));
  // ADR-0040 §10 (step 18): the steps the run has ended so far, told by
  // the backend under this ask's id.
  const steps = useHarness().steps[pending.ask] ?? [];
  return (
    <div className="flex flex-col gap-[18px]" data-testid="bot-pending" data-stopping={pending.stopping ? "" : undefined}>
      <Question turn={{ ...pending, redacted: false }} current={false} />
      <BotWorkingLine words={words} since={pending.at_ms} waiting={waitingFor !== null} steps={steps} />
    </div>
  );
}

/** AJ-E3804 R3: an answer the user stopped: said so, nothing of it shown,
 * and one click asks the same question again (with its chip). */
function Stopped({ turn }: { turn: BotTurnInfo }): JSX.Element {
  return (
    <div className="flex flex-col gap-1.5" data-testid="bot-stopped">
      <p className="text-body leading-normal text-ink-2">
        <span aria-hidden="true" className="mr-1.5 text-muted">■</span>
        <b className="font-semibold text-ink">{WORDS.stopped}</b>
        {WORDS.stoppedRest}
      </p>
      <span className="text-meta">
        <button
          type="button"
          className="rounded-md font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60"
          onClick={() => {
            if (turn.scope) openBot(turn.scope);
            for (const chip of turn.refs ?? []) attachRef(chip);
            void ask(turn.question);
          }}
          data-testid="bot-ask-again"
        >
          {WORDS.askAgain}
        </button>
      </span>
    </div>
  );
}

function Unknown({ turn, now, find, onWatch }: { turn: BotTurnInfo; now: number; find?: string; onWatch?: (row: BotRowInfo) => void }): JSX.Element {
  if (turn.unknown === "unverified") {
    return (
      <div className="flex flex-col gap-2">
        <p className="text-body leading-normal text-ink-2" data-testid="bot-lead">
          {foundLead(turn.lang, turn.rows.length > 0)}
        </p>
        <BotRowsPaged rows={turn.rows} now={now} find={find} onWatch={onWatch} label="What Bot found" />
      </div>
    );
  }
  const words = unknownWords(turn.unknown ?? "nothing_found");
  const nearest = turn.rows[0];
  return (
    <div className="flex flex-col gap-2">
      <p className="text-body leading-normal text-ink-2" data-testid="bot-lead">
        <b className="font-semibold text-ink">{words.strong}</b>
        {words.rest}
      </p>
      {/* Nothing found: Search is row 3. */}
      {nearest && turn.unknown && turn.unknown !== "nothing_found" ? (
        <>
          <span className="text-meta text-muted">
            {nearestWords(turn.unknown, nearest).lead}
            <b className="font-medium text-ink-2">{nearestWords(turn.unknown, nearest).name}</b>
            {nearestWords(turn.unknown, nearest).tail}
          </span>
          <BotRows rows={[nearest]} now={now} find={find} onWatch={onWatch} label="The nearest record" />
        </>
      ) : (
        turn.unknown && turn.unknown !== "nothing_found" && turn.shortcut && <Shortcut shortcut={turn.shortcut} />
      )}
    </div>
  );
}

/** The names the user gave the rows (the memories this turn used), by `kind:id`. */
function aliasesOf(turn: BotTurnInfo): Map<string, string> {
  const out = new Map<string, string>();
  for (const m of turn.used) {
    const [slot, kind, id] = m.key.split(":");
    if (slot === "alias" && kind && id) out.set(`${kind}:${id}`, m.text);
  }
  return out;
}

/** Row 1, the response, of an answer with records or written words. */
function Response({ turn, now, latest, find, onWatch, said, onUndo }: { turn: BotTurnInfo; now: number; latest: boolean; find?: string; onWatch?: (row: BotRowInfo) => void; said: boolean; onUndo: () => void }): JSX.Element {
  const before = dayWords(turn.at_ms, now) !== "Today";
  // 0.5.6: a written answer's records are linked rows under its words
  // (the first five, then Show all); never numbered citations.
  if (turn.written) {
    return (
      <div className="flex flex-col gap-2">
        <BotWrittenText written={turn.written} turn={turn} said={said} onUndo={onUndo} />
        {!said && <BotRowsPaged rows={turn.rows} now={now} find={find} onWatch={onWatch} label="What the answer rests on" aliases={aliasesOf(turn)} />}
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2">
      {before && turn.rows.length > 0 && !latest ? (
        <span className="text-meta text-muted">{WORDS.askedBefore(turn.at_ms, now)}</span>
      ) : (
        <Lead pieces={lead(turn.rows, turn.lang, turn.scope, turn.tallies)} />
      )}
      <BotRowsPaged rows={turn.rows} now={now} find={find} onWatch={onWatch} label="What Bot found" aliases={aliasesOf(turn)} />
      {turn.total > turn.rows.length && <span className="pl-1 text-meta text-muted">{WORDS.more(turn.total - turn.rows.length)}</span>}
    </div>
  );
}

/** Row 3: the card a run drafted (ADR-0042 §6.2's report preferences,
 * AJ-E3871's setup step, on the newest answer, until it is saved or
 * closed), else the actions. */
function CardOrActions({ turn, latest, said, onWatch }: { turn: BotTurnInfo; latest: boolean; said: boolean; onWatch?: (row: BotRowInfo) => void }): JSX.Element | null {
  const [closed, setClosed] = useState(false);
  const card = turn.card?.card === "report_prefs" ? turn.card : null;
  if (card && latest && !closed) return <BotReportCard changes={card.changes} labels={card.labels} onClose={() => setClosed(true)} />;
  // AJ-E3871: a step of setting AI Juggler up with Bot.
  if (turn.card?.card === "setup" && latest && !closed) return <BotSetupCard card={turn.card} onClose={() => setClosed(true)} />;
  // 0.5.11: a forget asks first; nothing goes before the user's yes.
  // 0.5.11: closing the forget card is kept on the turn, so a later "ok"
  // can't answer a card the user already closed.
  if (turn.card?.card === "forget" && latest && !closed)
    return (
      <BotForgetCard
        keys={turn.card.keys}
        more={turn.card.more}
        onClose={async () => {
          await botCardClosed(turn.id);
          setClosed(true);
        }}
      />
    );
  return <BotActions turn={turn} latest={latest} said={said} onWatch={onWatch} />;
}

/** An answer in its three rows: the response, its status line, and its
 * actions when it has any. */
function ThreeRows({ turn, now, latest, find, onWatch }: { turn: BotTurnInfo; now: number; latest: boolean; find?: string; onWatch?: (row: BotRowInfo) => void }): JSX.Element {
  const wrong = useWrong(turn);
  // ADR-0040 §2.3: the run ran out of room on long work; row 3 offers
  // the background job (and shows it once started).
  const offersJob = turn.card?.card === "background_job";
  return (
    <div className="flex flex-col gap-2" data-testid="bot-answer">
      {offersJob ? (
        <p className="text-body leading-normal text-ink-2" data-testid="bot-lead">
          <b className="font-semibold text-ink">{JOB.offerLead}</b> {JOB.offerAsk}
        </p>
      ) : turn.outcome === "dont_know" ? (
        <Unknown turn={turn} now={now} find={find} onWatch={onWatch} />
      ) : turn.outcome === "general" ? (
        <BotGeneralAnswer turn={turn} />
      ) : (
        <Response turn={turn} now={now} latest={latest} find={find} onWatch={onWatch} said={wrong.said} onUndo={() => void wrong.mark(false)} />
      )}
      {!turn.unknown && turn.shortcut && ABOUT_BOT.includes(turn.shortcut) && <Shortcut shortcut={turn.shortcut} />}
      <BotMemoryKept turn={turn} />
      <BotStatusLine turn={turn} now={now} latest={latest} wrong={wrong} />
      {offersJob ? <BotJobRow turn={turn} latest={latest} /> : <CardOrActions turn={turn} latest={latest} said={wrong.said} onWatch={onWatch} />}
    </div>
  );
}

/** The answer part of an exchange. */
function Answer({ turn, now, latest, find, onWatch }: { turn: BotTurnInfo; now: number; latest: boolean; find?: string; onWatch?: (row: BotRowInfo) => void }): JSX.Element {
  if (turn.outcome === "help" || turn.outcome === "out_of_scope") {
    return <p className="text-body leading-normal text-ink-2" data-testid="bot-lead">{turn.outcome === "help" ? HELP : OUT_OF_SCOPE}</p>;
  }
  // A forgotten memory leaves nothing to show (the Bot review's H1): no
  // echo, no receipt, only that it was forgotten.
  if (turn.redacted && (turn.outcome === "remembered" || turn.outcome === "refused")) {
    return <p className="text-meta text-muted italic" data-testid="bot-forgotten">Forgotten.</p>;
  }
  if (turn.outcome === "remembered" || turn.outcome === "refused") return <BotMemoryEcho turn={turn} />;
  if (turn.outcome === "failed") return <BotFailedAnswer turn={turn} />;
  if (turn.outcome === "stopped") return <Stopped turn={turn} />;
  if (turn.outcome === "watch_draft") return <BotWatchDraft turn={turn} />;
  return <ThreeRows turn={turn} now={now} latest={latest} find={find} onWatch={onWatch} />;
}

/** One exchange. */
export function BotTurn({ turn, now, latest, find, current, onWatch }: { turn: BotTurnInfo; now: number; latest: boolean; find?: string; current?: boolean; onWatch?: (row: BotRowInfo) => void }): JSX.Element {
  return (
    <div className="flex flex-col gap-[18px]" data-testid="bot-turn" data-turn={turn.id} data-outcome={turn.outcome}>
      <Question turn={turn} find={find} current={current ?? false} />
      <Answer turn={turn} now={now} latest={latest} find={find} onWatch={onWatch} />
      {latest && <BotSetupFoot turn={turn} />}
    </div>
  );
}
