/**
 * D-136 — the question box: the chips (ADR-0040 §7: each a record by kind
 * and id, × removes it), the question, + (Remember this…, Watch a
 * session…, New topic) and Ask. ↩ asks; ⇧↩ is a new line. `＠` opens the
 * entity picker (`BotRefPicker`): the name goes into the sentence as
 * plain words and the chip carries the record. The box stays even with
 * no model on this Mac (ADR-0034 §6.8 as amended): look-ups need none.
 */
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type JSX } from "react";
import { IconPlus, IconStop } from "../icons-actions";
import { IconBookmark, IconEye, IconLock, IconUp } from "./bot-icons";
import { RefChipRow } from "./BotRefChip";
import { BotRefPicker, PICKER, chipOf, useMentions } from "./BotRefPicker";
import { WORDS } from "../../lib/bot-words";
import { ask, attachRef, newTopic, removeRef, setDraft, startDraft, stopAnswer, useBot } from "../../lib/bot-store";
import { refKey } from "../../lib/bot-refs";
import type { BotMentionInfo } from "../../lib/ipc/bot-jobs";

/** The `＠` being typed before the caret, and where it starts ("…in
 * ＠we" → "we"). Either at sign opens it. */
function mentionAt(text: string, caret: number): { start: number; query: string } | null {
  const before = text.slice(0, caret);
  const m = /(^|\s)([@＠])([^\s@＠]{0,40})$/.exec(before);
  if (!m) return null;
  return { start: before.length - m[3]!.length - 1, query: m[3]! };
}
import { useMenuCloses } from "../../lib/use-menu-closes";

function PlusMenu({ onClose }: { onClose: () => void }): JSX.Element {
  const ref = useRef<HTMLDivElement | null>(null);
  useMenuCloses(ref, onClose, "[role=menuitem]");
  const item = "flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-meta text-ink outline-none hover:bg-accent-soft focus-visible:bg-accent-soft";
  const pick = (run: () => void) => () => {
    onClose();
    run();
  };
  return (
    <div ref={ref} role="menu" aria-label={WORDS.plusLabel} className="absolute bottom-[calc(100%+6px)] left-0 z-20 flex w-[268px] flex-col gap-px rounded-xl bg-surface p-1.5 shadow-[0_18px_48px_-12px_rgba(0,0,0,.45),0_2px_6px_rgba(0,0,0,.2)] inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-surface-2" data-testid="bot-plus-menu">
      <button type="button" role="menuitem" className={item} onClick={pick(() => startDraft("Remember: "))}>
        <IconBookmark width={15} height={15} aria-hidden="true" className="shrink-0 text-muted" />
        <span className="flex flex-col">
          <span>{WORDS.remember}</span>
          <span className="text-label text-muted">{WORDS.rememberHint}</span>
        </span>
      </button>
      <button type="button" role="menuitem" className={item} onClick={pick(() => void ask("What changed today?"))}>
        <IconEye width={15} height={15} aria-hidden="true" className="shrink-0 text-muted" />
        <span className="flex flex-col">
          <span>{WORDS.watchSession}</span>
          <span className="text-label text-muted">{WORDS.watchHint}</span>
        </span>
      </button>
      <hr className="mx-1.5 my-1 border-divider" />
      <button type="button" role="menuitem" className={item} onClick={pick(() => void newTopic())}>
        <IconPlus width={15} height={15} aria-hidden="true" className="shrink-0 text-muted" />
        <span>{WORDS.newTopic}</span>
      </button>
    </div>
  );
}

export function BotComposer({ footnote }: { footnote?: string }): JSX.Element {
  const bot = useBot();
  const box = useRef<HTMLTextAreaElement | null>(null);
  const [plus, setPlus] = useState(false);
  useEffect(() => {
    const el = box.current;
    if (bot.focusKey === 0 || !el) return;
    el.focus();
    // After what's already there ("Remember: "), not before it.
    el.setSelectionRange(el.value.length, el.value.length);
  }, [bot.focusKey]);
  // AJ-E3804 R3: Esc while an answer runs stops it (and only that: the
  // next Esc closes the panel). Taken before the panel's own Esc, and only
  // from inside Bot, so an Esc meant for another screen stays its own.
  const running = bot.pending !== null;
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!running || event.key !== "Escape" || document.querySelector('[aria-modal="true"]')) return;
      const region = box.current?.closest("[data-testid=bot-panel], [data-testid=bot-page]");
      const at = document.activeElement;
      if (!region?.contains(at) && at !== document.body) return;
      event.preventDefault();
      event.stopPropagation();
      stopAnswer();
    };
    window.addEventListener("keydown", onKey, { capture: true });
    return () => window.removeEventListener("keydown", onKey, { capture: true });
  }, [running]);
  const typed = bot.draft.trim().length > 0;
  const lead = bot.refs[0];
  const placeholder = bot.refs.length > 1 ? WORDS.placeholderThese : lead ? (lead.kind === "feed_item" ? WORDS.placeholderPost : WORDS.placeholderAbout(lead.name)) : WORDS.placeholder;
  // ADR-0040 §7: ＠ and its picker.
  const pickerId = useId();
  const hintId = useId();
  const [mention, setMention] = useState<{ start: number; query: string } | null>(null);
  const [active, setActive] = useState<string | null>(null);
  const taken = useMemo(() => new Set(bot.refs.map(refKey)), [bot.refs]);
  const found = useMentions(mention?.query ?? null, taken);
  const activeLine = found.lines.find((l) => l.key === active) ?? found.lines[0] ?? null;
  // The caret after the picked name, in the same paint as the new words.
  const [caret, setCaret] = useState<number | null>(null);
  useLayoutEffect(() => {
    const el = box.current;
    if (caret === null || !el) return;
    el.focus();
    el.setSelectionRange(caret, caret);
    setCaret(null);
  }, [caret]);
  const pick = (line: BotMentionInfo) => {
    if (!mention) return;
    // The name stays in the sentence as plain words; the chip carries the id.
    const end = mention.start + 1 + mention.query.length;
    setDraft(`${bot.draft.slice(0, mention.start)}${line.name} ${bot.draft.slice(end)}`);
    attachRef(chipOf(line, mention.start));
    setMention(null);
    setActive(null);
    setCaret(mention.start + line.name.length + 1);
  };
  return (
    <div className="relative shrink-0 px-3 pt-2 pb-3">
      <span id={hintId} className="sr-only">
        {PICKER.hint}
      </span>
      <div className="relative flex flex-col gap-2 rounded-[14px] bg-fill py-[11px] pr-2.5 pl-3.5 inset-ring-1 inset-ring-hairline/75 focus-within:inset-ring-accent/70" data-testid="bot-composer">
        {mention && found.ready && <BotRefPicker id={pickerId} query={mention.query} lines={found.lines} more={found.more} active={activeLine?.key ?? null} onPick={pick} onHover={setActive} />}
        <RefChipRow chips={bot.refs} onRemove={removeRef} />
        <textarea
          ref={box}
          rows={1}
          value={bot.draft}
          placeholder={placeholder}
          aria-label={placeholder}
          aria-describedby={hintId}
          aria-controls={mention ? pickerId : undefined}
          onChange={(event) => {
            setDraft(event.target.value);
            setMention(mentionAt(event.target.value, event.target.selectionStart ?? event.target.value.length));
            setActive(null);
          }}
          onKeyDown={(event) => {
            if (mention) {
              const lines = found.lines;
              if ((event.key === "ArrowDown" || event.key === "ArrowUp") && lines.length > 0) {
                event.preventDefault();
                const at = lines.findIndex((l) => l.key === activeLine?.key);
                const next = lines[(at + (event.key === "ArrowDown" ? 1 : -1) + lines.length) % lines.length];
                if (next) setActive(next.key);
                return;
              }
              if ((event.key === "Enter" || event.key === "Tab") && activeLine) {
                event.preventDefault();
                pick(activeLine.line);
                return;
              }
              if (event.key === "Escape") {
                event.preventDefault();
                event.stopPropagation();
                setMention(null);
                return;
              }
            }
            // Backspace in an empty box steps onto the last chip.
            if (event.key === "Backspace" && bot.draft === "" && bot.refs.length > 0) {
              event.preventDefault();
              const xs = event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>("[data-ref-x]");
              xs?.[xs.length - 1]?.focus();
              return;
            }
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void ask();
            }
          }}
          className="max-h-32 min-h-5 resize-none bg-transparent text-body leading-snug text-ink outline-none placeholder:text-faint field-sizing-content focus-visible:outline-none!"
          data-testid="bot-input"
        />
        <div className="flex items-center gap-1.5">
          <span className="relative">
            <button type="button" className={"grid size-7 place-items-center rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-accent/60 " + (plus ? "bg-surface-3 text-ink" : "text-muted hover:bg-surface-2 hover:text-ink")} title={WORDS.plusLabel} aria-label={WORDS.plusLabel} aria-haspopup="menu" aria-expanded={plus} onClick={() => setPlus((p) => !p)} data-testid="bot-plus">
              <IconPlus width={15} height={15} aria-hidden="true" />
            </button>
            {plus && <PlusMenu onClose={() => setPlus(false)} />}
          </span>
          <span className="grow" />
          {bot.pending ? (
            // AJ-E3804 R3: while an answer runs, Ask is its Stop (Esc too);
            // once pressed it waits for the answer to end, a second press
            // doing nothing (BTN-6).
            <button type="button" disabled={bot.pending.stopping} className="grid size-[30px] place-items-center rounded-[9px] bg-surface-3 text-ink outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60 disabled:text-faint" title={WORDS.stopTip} aria-label={bot.pending.stopping ? WORDS.stopping : WORDS.stopLabel} onClick={stopAnswer} data-testid="bot-stop">
              <IconStop width={16} height={16} aria-hidden="true" />
            </button>
          ) : (
            <button type="button" disabled={!typed || bot.asking} className={"grid size-[30px] place-items-center rounded-[9px] outline-none focus-visible:ring-2 focus-visible:ring-accent/60 " + (typed ? "bg-accent-fill text-white" : "bg-surface-3 text-faint")} aria-label={WORDS.askLabel} onClick={() => void ask()} data-testid="bot-send">
              <IconUp width={15} height={15} aria-hidden="true" />
            </button>
          )}
        </div>
      </div>
      {footnote && (
        <div className="mt-2 flex items-center justify-center gap-1.5 text-label text-faint">
          <IconLock width={12} height={12} aria-hidden="true" />
          {footnote}
        </div>
      )}
    </div>
  );
}
