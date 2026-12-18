/**
 * AJ-E3825 — the parts of an answer that aren't records:
 * - **General** (D-148): the model's own short answer, labelled "Bot's
 *   own answer · not from your records", never with record chips; for a
 *   question outside AI Juggler, one line saying what Bot is for. The
 *   places it names are links (AJ-E3872 R4, `BotPlaceText`).
 * - **Failed**: one plain line with its fix, and Try again; never a
 *   records-only answer in its place.
 * - **Search** (AJ-E3805 R4, D-144): when the look-ups found nothing,
 *   finding records yourself is Search's (⌘K), one click away.
 * - **Details** (0.5.5 J23: inside the answer's status line, its first
 *   line; D-172: no "Written by AI" label): the model, tokens in and out (the engine's own
 *   counts; an estimate says "≈ … est.") and how long it took; the
 *   records it rested on are the status line's own.
 */
import type { JSX } from "react";
import { ask, closeBot } from "../../lib/bot-store";
import { focusRailSearch } from "../../lib/rail-view";
import { keysOf } from "../../lib/shortcuts";
import { WORDS } from "../../lib/bot-words";
import { useBotNav } from "./bot-nav";
import { BotAnswerLines, answerLines } from "./BotAnswerLines";
import { IconSearch } from "./bot-icons";
import { GENERAL_LABEL, SCOPE_LINE, countWords, failureWords, modelName, secondsWords } from "../../lib/bot-engine-words";
import { useBotEngine } from "../../lib/bot-engine";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

export function BotGeneralAnswer({ turn }: { turn: BotTurnInfo }): JSX.Element | null {
  const general = turn.general;
  if (!general) return null;
  return (
    <section className="flex flex-col gap-1.5" aria-label={GENERAL_LABEL} data-testid="bot-general">
      <span className="text-label text-muted" data-testid="bot-general-label">{GENERAL_LABEL}</span>
      {/* AJ-E3872 R4: the places it names, as links; 0.5.11: the answer
          first, what follows it listed. */}
      <BotAnswerLines parts={answerLines(general.text)} className="text-body leading-normal text-ink" />
      {general.off_topic && <p className="text-meta text-muted" data-testid="bot-scope-line">{SCOPE_LINE}</p>}
    </section>
  );
}

export function BotFailedAnswer({ turn, model }: { turn: BotTurnInfo; model?: string }): JSX.Element {
  const nav = useBotNav();
  const engine = useBotEngine(false);
  const words = failureWords(turn.failure ?? "unknown", turn.details?.model_name ?? model ?? modelName(engine.status));
  return (
    <output className="flex flex-col gap-1.5" data-testid="bot-failed" data-failure={turn.failure ?? "unknown"}>
      <p className="text-body leading-normal text-ink-2">
        <b className="font-semibold text-ink">{words.line}</b> {words.fix}
      </p>
      <span className="flex gap-3 text-meta">
        <button type="button" className="rounded-md font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => void ask(turn.question)} data-testid="bot-try-again">
          Try again
        </button>
        <button type="button" className="rounded-md text-muted outline-none hover:text-ink hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => nav.openSettings("ai")}>
          Details
        </button>
      </span>
    </output>
  );
}

export function BotDetailsLine({ turn }: { turn: BotTurnInfo }): JSX.Element | null {
  const details = turn.details;
  if (!details) return null;
  const parts = [
    details.model_name,
    `${countWords(details.tokens_in)} in · ${countWords(details.tokens_out)} out`,
    secondsWords(details.ms),
  ];
  return (
    <span className="tabular-nums" data-testid="bot-details">
      {parts.join(" · ")}
    </span>
  );
}

/** Opens Search (⌘K's first step: the caret in the rail's search). Over
 * the narrow sheet, Bot closes first, so the search is in sight. */
function openSearch(): void {
  if (document.querySelector('[data-testid="bot-panel"][data-sheet="1"]')) {
    closeBot();
    // After closeBot's own focus (the Bot icon), so the search keeps it.
    window.requestAnimationFrame(() => window.requestAnimationFrame(focusRailSearch));
  } else {
    focusRailSearch();
  }
}

/** AJ-E3805 R4: finding records is Search's. 0.5.5 J23: a line inside
 * every answer's status line. */
export function BotSearchPointer(): JSX.Element {
  const keys = keysOf("palette")[0] ?? "⌘K";
  return (
    <span data-testid="bot-search-pointer">
      {WORDS.findYourself}{" "}
      <button type="button" className="rounded-md font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" aria-keyshortcuts="Meta+K" onClick={openSearch} data-testid="bot-open-search">
        {WORDS.searchButton(keys)}
      </button>
    </span>
  );
}

/** AJ-E3805 R4, 0.5.5 J23: when the look-ups found nothing, Search is
 * the answer's action (row 3), one click away. */
export function BotSearchAction({ className }: { className: string }): JSX.Element {
  const keys = keysOf("palette")[0] ?? "⌘K";
  return (
    <button type="button" className={className} aria-keyshortcuts="Meta+K" onClick={openSearch} data-testid="bot-search-action">
      <IconSearch width={13} height={13} aria-hidden="true" />
      {WORDS.searchButton(keys)}
    </button>
  );
}
