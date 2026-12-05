/**
 * AJ-E3806, D-131 — a written answer's parts. 0.5.5 J23: the words are
 * row 1 (each sentence with its numbered citations, no card around
 * them); the model line, Copy, "How this was made" (the model, on this Mac,
 * the check) and This is wrong live inside the answer's one status line
 * (`BotStatus.tsx`). AJ-E1548 #2: marked wrong, the words collapse to one
 * line saying Bot won't use it, with Undo and Ask again (the same
 * question, saying the last answer was wrong). D-144: it is shown only
 * because every name, number and state in it was found in the records it
 * cites (the backend's check); the cited records are listed in the status
 * line.
 */
import { useState, type JSX } from "react";
import { showToast } from "../Toast";
import { IconCopy } from "../icons-actions";
import { IconChip, IconFlag } from "./bot-icons";
import { IconShield } from "../icons";
import { FoldChevron } from "../controls";
import { WORDS } from "../../lib/bot-words";
import { ask, markWrong } from "../../lib/bot-store";
import { botWrong } from "../../lib/ipc/bot";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import type { BotWritten } from "../../types/generated/BotWritten";

const QUIET_BUTTON = "inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-ink outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60";

/** Whether the user said "This is wrong" about the answer, and how to
 * say it (or take it back). Row 1 and the status line share it. */
export function useWrong(turn: BotTurnInfo): { said: boolean; mark: (wrong: boolean) => Promise<void> } {
  const [said, setSaid] = useState(turn.flagged);
  const mark = async (wrong: boolean) => {
    try {
      await botWrong(turn.id, wrong);
      markWrong(turn.id, wrong);
      setSaid(wrong);
    } catch {
      showToast({ id: "bot-wrong", message: "Couldn’t save that. Try again." });
    }
  };
  return { said, mark };
}

/** AJ-E1548 #2: an answer marked wrong, collapsed: what that does, Undo
 * and Ask again. */
function MarkedWrong({ turn, onUndo }: { turn: BotTurnInfo; onUndo: () => void }): JSX.Element {
  return (
    <section className="flex flex-wrap items-center gap-2 rounded-[14px] bg-surface-2 px-3.5 py-2" aria-label={WORDS.writtenLabel} data-testid="bot-written" data-wrong="">
      <IconFlag width={13} height={13} aria-hidden="true" className="shrink-0 text-faint" />
      <span className="text-meta text-ink-2" data-testid="bot-wrong-marked">
        {WORDS.wrongMarked}
      </span>
      <span className="grow" />
      <button type="button" className={QUIET_BUTTON} onClick={onUndo} data-testid="bot-wrong-undo">
        {WORDS.undo}
      </button>
      <button type="button" className={QUIET_BUTTON} title={WORDS.askAgainHint} onClick={() => void ask(turn.question, { turn: turn.id, scope: turn.scope })} data-testid="bot-ask-again">
        {WORDS.askAgain}
      </button>
    </section>
  );
}

/** Row 1 of a written answer: its sentences, each with its numbered
 * citations; marked wrong, the line saying what that does. */
export function BotWrittenText({ written, turn, said, onUndo }: { written: BotWritten; turn: BotTurnInfo; said: boolean; onUndo: () => void }): JSX.Element {
  if (said) return <MarkedWrong turn={turn} onUndo={onUndo} />;
  return (
    <section aria-label={WORDS.writtenLabel} data-testid="bot-written">
      <p className="text-body leading-relaxed text-ink">
        {written.parts.map((part, i) => (
          <span key={i}>
            {i > 0 ? " " : ""}
            {part.text}
            {part.cites.map((c) => (
              <span key={c} className="mx-px inline-grid h-[18px] min-w-[18px] place-items-center rounded-md bg-accent-soft px-1 align-[1px] text-label font-semibold text-accent-hi tabular-nums" aria-label={`record ${c}`}>
                {c}
              </span>
            ))}
          </span>
        ))}
      </p>
    </section>
  );
}

/** Copy the answer's words. */
export function BotCopyButton({ text }: { text: string }): JSX.Element {
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      showToast({ id: "bot-copied", message: "Copied the answer." });
    } catch {
      showToast({ id: "bot-copied", message: "Couldn’t copy the answer." });
    }
  };
  return (
    <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-3 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => void copy()} data-testid="bot-copy">
      <IconCopy width={13} height={13} aria-hidden="true" />
      {WORDS.copy}
    </button>
  );
}

/** "This is wrong", kept on this Mac only. */
export function BotWrongButton({ onWrong }: { onWrong: () => void }): JSX.Element {
  return (
    <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-3 px-2.5 text-meta font-medium text-ink outline-none hover:bg-surface focus-visible:ring-2 focus-visible:ring-accent/60" title={WORDS.wrongKept} onClick={onWrong} data-testid="bot-wrong">
      <IconFlag width={13} height={13} aria-hidden="true" />
      {WORDS.wrong}
    </button>
  );
}

/** "How this was made": the AI, where it ran, and the check. */
export function BotMadeFold({ written, rows }: { written: BotWritten; rows: number }): JSX.Element {
  const [open, setOpen] = useState(false);
  return (
    <div className="flex flex-col gap-1">
      <button type="button" className="inline-flex items-center gap-1.5 self-start rounded-md px-0.5 text-meta font-medium text-ink-2 outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open} onClick={() => setOpen((o) => !o)} data-testid="bot-how-made">
        <FoldChevron open={open} />
        {WORDS.howMade}
      </button>
      {open && (
        <div className="flex flex-col" data-testid="bot-made">
          <div className="flex items-start gap-2.5 py-1 text-meta leading-snug text-ink-2">
            <IconChip width={15} height={15} aria-hidden="true" className="mt-px shrink-0 text-faint" />
            <span>{WORDS.madeBy(written.model_name)}</span>
          </div>
          <div className="flex items-start gap-2.5 py-1 text-meta leading-snug text-ink-2">
            <IconShield width={15} height={15} aria-hidden="true" className="mt-px shrink-0 text-faint" />
            <span>{WORDS.madeCheck(rows)}</span>
          </div>
          <span className="pt-0.5 text-label text-faint">{WORDS.wrongKept}</span>
        </div>
      )}
    </div>
  );
}
