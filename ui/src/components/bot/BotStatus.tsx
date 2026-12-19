/**
 * 0.5.5 J23 — the maintainer's rule: an answer is at most three rows.
 *
 * 1. The response (`BotTurn`'s Answer).
 * 2. **One small status line** (`BotStatusLine`) whose headline holds the
 *    most important parts ("✓ checked · 16 records · 5 steps · 21 s"; D-172:
 *    no AI mark, Bot's words are AI's by what Bot is). It is a button with
 *    `aria-expanded`; open, it holds everything that used to stack under an
 *    answer: the model as plain information (model, tokens, time),
 *    Checked against N records with the records it cites, a run's
 *    finished steps (read when opened, a page at a time), Looked at, the
 *    topic's totals (newest answer), "To find records yourself, use
 *    Search", then This is wrong, Copy and How this was made. While Bot
 *    works this row is the live step list (`BotWorkingLine`), which folds
 *    into the headline when the answer lands.
 * 3. **An action line only when there is something to do**
 *    (`BotActions`): Open the record the answer is about, Watch… it,
 *    narrow or widen the question, Search when nothing was found. An
 *    answer with nothing to do has two rows.
 *
 * Calm (no new colour): the headline is muted meta type; the inset is
 * the receipt's surface-2 with hairline dividers; ✓ is the success tone
 * it had. The mock: `AIJuggler-design-refs/bot-harness-054-j23/`.
 */
import { useCallback, useId, useState, type JSX, type ReactNode } from "react";
import { BotDetailsLine, BotSearchAction, BotSearchPointer } from "./BotAnswerParts";
import { BotUsedMemories } from "./BotMemoryParts";
import { BotUsageBar } from "./BotUsageBar";
import { BotCopyButton, BotMadeFold, BotWrongButton } from "./BotWritten";
import { opens, useBotNav } from "./bot-nav";
import { IconCheckCircle, IconEye, IconLines, IconSearch, IconSparkle, IconTaskBox } from "./bot-icons";
import { IconCheck } from "../icons-controls";
import { IconUpRight } from "../icons-places";
import { FoldChevron } from "../controls";
import { WORDS, lookedWords } from "../../lib/bot-words";
import { STATUS, byAi, checked, checkedCount, citedCount, elapsedWords, headlineParts, shownStep, stepWords } from "../../lib/bot-status-words";
import { ask, botState, expandBot, openBot, widenScope } from "../../lib/bot-store";
import { botRunSteps } from "../../lib/ipc/bot";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { WindowedList } from "../WindowedList";
import { useNowWhile } from "../../lib/ai-broker";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { BotStepLineInfo } from "../../types/generated/BotStepLineInfo";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import { Bone } from "../skeleton";

/** Row 3's first action (one fill step) and the rest (no fill). */
const ACTION_FIRST = "inline-flex h-8 items-center gap-1.5 rounded-lg bg-surface-2 px-3 text-meta font-medium text-ink outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60";
const ACTION = "inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60";

/** "This is wrong", said or not (`useWrong`). */
type Wrong = { said: boolean; mark: (wrong: boolean) => Promise<void> };

/** "What Bot remembers", from inside an answer: the page's tab (the
 * panel expands to the page first, as its menu does). */
function openBotMemories(): void {
  if (botState().mode !== "page") expandBot();
  window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0);
}

/** The headline's "·": seen, and read as a pause (a comma). */
function Sep(): JSX.Element {
  return (
    <>
      <span className="sr-only">,</span>{" "}
      <span aria-hidden="true" className="text-faint">
        ·
      </span>{" "}
    </>
  );
}

/** One line inside the status line: its icon, then its words. */
function Line({ icon, children, testId }: { icon: ReactNode; children: ReactNode; testId?: string }): JSX.Element {
  return (
    <div className="grid grid-cols-[16px_minmax(0,1fr)] items-start gap-x-2.5 px-3 py-2 text-meta leading-snug text-ink-2" data-testid={testId}>
      <span className="mt-px text-faint" aria-hidden="true">
        {icon}
      </span>
      <div className="flex min-w-0 flex-col gap-1.5">{children}</div>
    </div>
  );
}

/** The records a written answer rests on; each opens its record by id. */
function Cites({ rows }: { rows: readonly BotRowInfo[] }): JSX.Element {
  const nav = useBotNav();
  return (
    <ol className="flex flex-wrap gap-x-3 gap-y-1" aria-label={STATUS.cites} data-testid="bot-cites">
      {rows.map((row) => (
        <li key={`${row.kind}:${row.id}`} className="min-w-0">
          <button type="button" className="inline-flex max-w-full items-center gap-1.5 rounded-md text-left text-ink outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60 aria-disabled:text-muted aria-disabled:no-underline" aria-disabled={!opens(row) || undefined} onClick={() => opens(row) && nav.openRow(row)} data-testid="bot-cite">
            <span className="truncate">{row.name_hidden ? "A record with a hidden name" : row.title}</span>
            {row.gone && <span className="text-faint">· {WORDS.gone}</span>}
          </button>
        </li>
      ))}
    </ol>
  );
}

/** A run's finished steps, read when the status line opens (a page at a
 * time, never all at once). 0.5.5 J20: drawn through the shared windowed
 * list (only the steps in view mounted, at most 10 pages kept). */
function RunSteps({ run }: { run: string }): JSX.Element {
  const fetchPage = useCallback((request: PageRequest) => botRunSteps(run, request).then((page) => ({ ...page, items: page.items.filter(shownStep), total: null })), [run]);
  const list = useWindowedPages<BotStepLineInfo>(`bot-run-steps:${run}`, fetchPage, { keyOf: (step) => String(step.seq) });
  if (list.loading) {
    // Its steps as they land: one 22 px line each.
    return (
      <span className="flex flex-col" aria-busy="true" data-testid="bot-steps-loading">
        <span className="sr-only">{STATUS.stepsLoading}</span>
        {["w-3/5", "w-2/5", "w-1/2"].map((width) => (
          <span key={width} aria-hidden="true" className="flex h-[22px] items-center">
            <Bone className={`h-2 rounded ${width}`} />
          </span>
        ))}
      </span>
    );
  }
  return (
    <WindowedList
      list={list}
      keyOf={(step) => String(step.seq)}
      label={STATUS.stepsLabel}
      empty={null}
      rowHeight={22}
      maxHeight="min(20rem, 40vh)"
      bare
      testId="bot-steps"
      renderRow={(step) => (
        <span className="grid grid-cols-[14px_minmax(0,1fr)] items-start gap-x-2 py-0.5" data-testid="bot-step">
          <IconCheck width={12} height={12} strokeWidth={2.25} aria-hidden="true" className="mt-[3px] text-muted" />
          <span>{stepWords(step)}</span>
        </span>
      )}
    />
  );
}

/** The model that wrote the words, when the answer carries no details. */
function modelOf(turn: BotTurnInfo): string | null {
  return turn.written?.model_name ?? turn.general?.model_name ?? null;
}

/** The status line's headline: the expander, read as its name. */
function Headline({ turn, now, open, controls, onToggle }: { turn: BotTurnInfo; now: number; open: boolean; controls: string; onToggle: () => void }): JSX.Element {
  const passed = checked(turn);
  const parts = headlineParts(turn, now);
  return (
    <button type="button" className="inline-flex flex-wrap items-center gap-x-1 gap-y-0.5 self-start rounded-md text-left text-meta text-muted outline-none hover:text-ink-2 focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open} aria-controls={controls} onClick={onToggle} data-testid="bot-status-toggle">
      <FoldChevron open={open} />
      <span className="sr-only">{STATUS.about}</span>{" "}
      {passed && (
        <>
          <span className="inline-flex items-center gap-1 text-ink-2">
            <IconCheckCircle width={14} height={14} aria-hidden="true" className="text-success" />
            {STATUS.checked}
          </span>
        </>
      )}
      {parts.map((part, i) => (
        <span key={i} className="contents">
          {(i > 0 || passed) && <Sep />}
          <span className="tabular-nums">{part}</span>
        </span>
      ))}
    </button>
  );
}

/** The status line's foot: This is wrong, Copy, How this was made. */
function Footer({ turn, words, wrong }: { turn: BotTurnInfo; words: string; wrong: Wrong | null }): JSX.Element {
  const passed = checked(turn);
  return (
    <div className="flex flex-col gap-1.5 px-3 py-2">
      <div className="flex flex-wrap items-center gap-1.5">
        {passed && wrong && !wrong.said && <BotWrongButton onWrong={() => void wrong.mark(true)} />}
        <BotCopyButton text={words} />
      </div>
      {turn.written && passed && <BotMadeFold written={turn.written} rows={turn.rows.length} />}
    </div>
  );
}

/** Row 2: the one status line, folded to its headline. */
export function BotStatusLine({ turn, now, latest, wrong }: { turn: BotTurnInfo; now: number; latest: boolean; wrong: Wrong | null }): JSX.Element {
  const [open, setOpen] = useState(false);
  const inside = useId();
  const ai = byAi(turn);
  const passed = checked(turn);
  const run = turn.looked.reach === "run" ? turn.looked.run : null;
  const steps = turn.looked.steps ?? 0;
  const words = turn.written ? turn.written.parts.map((p) => p.text).join(" ") : (turn.general?.text ?? null);
  return (
    <div className="flex flex-col gap-1.5" data-testid="bot-status" data-open={open || undefined}>
      <Headline turn={turn} now={now} open={open} controls={inside} onToggle={() => setOpen((o) => !o)} />
      <div id={inside} hidden={!open}>
        {open && (
          <div className="flex flex-col rounded-xl bg-surface-2 py-0.5 [&>*+*]:border-t [&>*+*]:border-divider [[data-theme=dark]_&]:bg-surface-3" data-testid="bot-status-inside">
            {ai && (
              <Line icon={<IconSparkle width={15} height={15} />} testId="bot-model">
                <span>{turn.details ? <BotDetailsLine turn={turn} /> : modelOf(turn)}</span>
              </Line>
            )}
            {passed && (
              <Line icon={<IconCheckCircle width={15} height={15} />} testId="bot-checked">
                <span>
                  <b className="font-semibold text-ink">{STATUS.checkedAgainst(checkedCount(turn))}</b> {STATUS.checkedRest(citedCount(turn))}
                </span>
                {turn.rows.length > 0 && <Cites rows={turn.rows} />}
              </Line>
            )}
            {run && steps > 0 && (
              <Line icon={<IconTaskBox width={15} height={15} />} testId="bot-run-steps">
                <b className="font-semibold text-ink">{STATUS.steps(steps)}</b>
                <RunSteps run={run} />
              </Line>
            )}
            <Line icon={<IconEye width={15} height={15} />} testId="bot-looked">
              <span>
                <b className="font-semibold text-ink">{WORDS.looked}</b> {lookedWords(turn.looked, turn.at_ms, now)}
              </span>
              {turn.used.length > 0 && <BotUsedMemories turn={turn} />}
            </Line>
            {latest && <BotUsageBar onMemories={openBotMemories} renderRow={(bar) => <Line icon={<IconLines width={15} height={15} />}>{bar}</Line>} />}
            <Line icon={<IconSearch width={15} height={15} />}>
              <BotSearchPointer />
            </Line>
            {words !== null && <Footer turn={turn} words={words} wrong={wrong} />}
          </div>
        )}
      </div>
    </div>
  );
}

/** The record an answer is about: the chip's or the subject's, else its
 * one record. */
function subjectOf(turn: BotTurnInfo): BotRowInfo | null {
  const about = turn.scope ?? (turn.looked.reach === "subject" ? turn.looked.scope : null);
  const named = about ? turn.rows.find((row) => row.kind === about.kind && row.id === about.id) : undefined;
  const subject = named ?? (turn.rows.length === 1 ? turn.rows[0] : undefined);
  return subject && opens(subject) ? subject : null;
}

/** Ways to narrow or widen a look-up, each one more question. */
function refines(turn: BotTurnInfo): { label: string; run: () => void }[] {
  if (turn.scope || turn.rows.length < 2 || turn.outcome !== "rows") return [];
  const projects = new Map(turn.rows.filter((r) => r.project && r.project_id).map((r) => [r.project_id!, r.project!]));
  const out: { label: string; run: () => void }[] = [];
  if (projects.size >= 1) {
    const [id, name] = [...projects.entries()][0]!;
    out.push({ label: `Only ${name}`, run: () => { openBot({ kind: "project", id, name, sessions: [] }); void ask(turn.question); } });
  }
  if (!/today|morning|heute/i.test(turn.question)) out.push({ label: "Since this morning", run: () => void ask(`${turn.question.replace(/\?$/, "")} since this morning?`) });
  return out;
}

/** Row 3: only when there is something to do. */
export function BotActions({ turn, latest, said, onWatch }: { turn: BotTurnInfo; latest: boolean; said: boolean; onWatch?: (row: BotRowInfo) => void }): JSX.Element | null {
  const nav = useBotNav();
  const actions: JSX.Element[] = [];
  const style = () => (actions.length === 0 ? ACTION_FIRST : ACTION);
  const nothing = turn.rows.length === 0 && turn.total === 0;
  if (turn.outcome === "answered" && turn.written && !said) {
    const subject = subjectOf(turn);
    if (subject) {
      actions.push(
        <button key="open" type="button" className={style()} onClick={() => nav.openRow(subject)} data-testid="bot-action-open">
          <IconUpRight width={13} height={13} aria-hidden="true" />
          {STATUS.open(subject.title)}
        </button>,
      );
      if (subject.kind === "session" && onWatch) {
        actions.push(
          <button key="watch" type="button" className={style()} onClick={() => onWatch(subject)} data-testid="bot-action-watch">
            <IconEye width={13} height={13} aria-hidden="true" />
            {WORDS.watch}
          </button>,
        );
      }
    }
    if (nothing) actions.push(<BotSearchAction key="search" className={style()} />);
  } else if (turn.outcome === "dont_know") {
    const nearest = turn.rows[0];
    if (turn.unknown === "nothing_found" || !turn.unknown) actions.push(<BotSearchAction key="search" className={style()} />);
    else if (turn.unknown !== "unverified" && nearest?.kind === "session" && !nearest.gone) {
      actions.push(
        <button key="ask" type="button" className={style()} onClick={() => nav.openRow(nearest)} data-testid="bot-action-open">
          <IconUpRight width={13} height={13} aria-hidden="true" />
          {STATUS.openAsk(`“${nearest.title}”`)}
        </button>,
      );
    }
  } else if (turn.outcome === "rows" && latest) {
    for (const chip of refines(turn)) {
      actions.push(
        <button key={chip.label} type="button" className={style()} onClick={chip.run} data-testid="bot-action-refine">
          {chip.label}
        </button>,
      );
    }
  }
  // A look-up held to its chip: one click asks the same about everything.
  if (turn.looked.reach === "scope" && turn.question) {
    actions.push(
      <button
        key="widen"
        type="button"
        className={style()}
        onClick={() => {
          widenScope();
          void ask(turn.question);
        }}
        data-testid="bot-widen-looked"
      >
        {WORDS.widen}
      </button>,
    );
  }
  if (actions.length === 0) return null;
  return (
    <fieldset aria-label={STATUS.actions} className="flex min-w-0 flex-wrap items-center gap-1.5" data-testid="bot-actions">
      {actions}
    </fieldset>
  );
}

/** Row 2 while Bot works: "● Working · 9 s" over the live step (said
 * politely as it changes). It folds into the answer's headline when the
 * answer lands. `words` is the current step's line. */
export function BotWorkingLine({ words, since, waiting, steps = [] }: { words: string; since: number; waiting: boolean; steps?: readonly BotStepLineInfo[] }): JSX.Element {
  // The elapsed time, a second apart, only while Bot works.
  const now = useNowWhile(true, 1000);
  // ADR-0040 §10 (step 18): the steps done so far, code's words; the
  // live one last.
  const done = steps.filter(shownStep);
  return (
    <div className="flex flex-col gap-1.5" data-testid="bot-working">
      <span className="inline-flex items-center gap-1.5 text-meta text-muted">
        <span aria-hidden="true" className="dot-live size-1.5 rounded-full bg-live" />
        <span className="font-medium text-ink-2">{waiting ? STATUS.waiting : STATUS.working}</span>
        {done.length > 0 && (
          <>
            <Sep />
            <span className="tabular-nums" data-testid="bot-working-done">
              {STATUS.done(done.length)}
            </span>
          </>
        )}
        <Sep />
        <span className="tabular-nums" data-testid="bot-working-time">
          {elapsedWords(now - since)}
        </span>
      </span>
      <ol className="flex flex-col gap-1 pl-3" aria-label={STATUS.workingLabel}>
        {done.map((step) => (
          <li key={step.seq} className="grid grid-cols-[14px_minmax(0,1fr)] items-start gap-x-2 text-body text-ink-2" data-testid="bot-working-step">
            <IconCheck width={12} height={12} strokeWidth={2.25} aria-hidden="true" className="mt-[5px] text-muted" />
            <span>{stepWords(step)}</span>
          </li>
        ))}
        <li className="flex items-center gap-2 text-body text-ink-2">
          <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-live" />
          <output className="min-w-0" data-testid="bot-thinking">
            {words}
          </output>
        </li>
      </ol>
    </div>
  );
}
