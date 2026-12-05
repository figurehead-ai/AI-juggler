/**
 * ADR-0040 §7 (AJ-E3836 step 17) — a reference chip: the kind's icon and
 * a short name, carrying `{kind, id}` (never the record's text). The
 * approved mock: `AIJuggler-design-refs/bot-harness-054/` (1, 4).
 *
 * - **In the question box** it is the scope chip's look (D-136:
 *   accent-soft, a pill, × to remove), one per thing attached. The × is
 *   the chip's one stop in Tab order and says what it removes; ← → move
 *   between chips, Backspace or Delete removes the focused one (focus goes
 *   to the box), and Backspace in an empty box steps onto the last chip.
 * - **Above a sent question** the same chip, neutral: what it was asked
 *   about (no longer a choice being made).
 */
import type { JSX, KeyboardEvent, SVGProps } from "react";
import { IconClose } from "../icons-controls";
import { IconPool } from "../icons-actions";
import { IconProjects, IconTerminal } from "../icons";
import { IconPost, IconWindow } from "../icons-places";
import { IconBookmark, IconPerson, IconTaskBox } from "./bot-icons";
import { REF_NOUN, refKey, refLabel, type BotRef, type RefKind } from "../../lib/bot-refs";

type Icon = (props: SVGProps<SVGSVGElement>) => JSX.Element;

export const REF_ICON: Record<RefKind, Icon> = {
  feed_item: IconPost,
  session: IconTerminal,
  task: IconTaskBox,
  account: IconPerson,
  project: IconProjects,
  pool: IconPool,
  app: IconWindow,
  memory: IconBookmark,
};

function RefIcon({ kind, size = 13, className = "" }: { kind: RefKind; size?: number; className?: string }): JSX.Element {
  const Glyph = REF_ICON[kind];
  return <Glyph width={size} height={size} aria-hidden="true" className={"shrink-0 " + className} />;
}

/** Moves focus between the chips' × buttons in one row. */
function onChipKey(event: KeyboardEvent<HTMLButtonElement>, remove: () => void): void {
  const row = event.currentTarget.closest("[data-ref-row]");
  const all = row ? [...row.querySelectorAll<HTMLButtonElement>("[data-ref-x]")] : [];
  const at = all.indexOf(event.currentTarget);
  if (event.key === "ArrowLeft" && at > 0) {
    event.preventDefault();
    all[at - 1]?.focus();
  } else if (event.key === "ArrowRight") {
    event.preventDefault();
    if (at < all.length - 1) all[at + 1]?.focus();
    else row?.parentElement?.querySelector<HTMLTextAreaElement>("textarea")?.focus();
  } else if (event.key === "Backspace" || event.key === "Delete") {
    event.preventDefault();
    remove();
  }
}

/** A chip in the question box: removable, keyboard-reachable. */
function RefChipInput({ chip, onRemove }: { chip: BotRef; onRemove: () => void }): JSX.Element {
  return (
    <li className="inline-flex h-[26px] max-w-[220px] items-center gap-1.5 rounded-full bg-accent-soft pr-1 pl-2 text-meta font-medium whitespace-nowrap text-accent-hi" data-testid="bot-ref-chip" data-ref={refKey(chip)}>
      <RefIcon kind={chip.kind} />
      <span className="sr-only">{REF_NOUN[chip.kind]}: </span>
      <span className="truncate" title={chip.name}>
        {chip.name}
      </span>
      <button
        type="button"
        data-ref-x
        className="grid size-[18px] shrink-0 place-items-center rounded-full outline-none hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/60"
        aria-label={`Remove ${refLabel(chip)}`}
        title={`Remove ${refLabel(chip)}`}
        onClick={onRemove}
        onKeyDown={(event) => onChipKey(event, onRemove)}
        data-testid="bot-ref-x"
      >
        <IconClose width={12} height={12} aria-hidden="true" />
      </button>
    </li>
  );
}

/** The question box's chips. */
export function RefChipRow({ chips, onRemove }: { chips: readonly BotRef[]; onRemove: (chip: BotRef) => void }): JSX.Element | null {
  if (chips.length === 0) return null;
  return (
    <ul aria-label="Attached to your question" className="flex flex-wrap gap-1.5" data-ref-row data-testid="bot-ref-row">
      {chips.map((chip) => (
        <RefChipInput key={refKey(chip)} chip={chip} onRemove={() => onRemove(chip)} />
      ))}
    </ul>
  );
}

/** The chips a sent question was asked with, above its bubble. */
export function RefChipsSent({ chips }: { chips: readonly BotRef[] }): JSX.Element | null {
  if (chips.length === 0) return null;
  return (
    <ul aria-label="Asked about" className="flex max-w-[86%] flex-wrap justify-end gap-1.5 self-end" data-testid="bot-refs-sent">
      {chips.map((chip) => (
        <li key={refKey(chip)} className="inline-flex h-[24px] max-w-[220px] items-center gap-1.5 rounded-full bg-surface-2 px-2.5 text-label font-medium whitespace-nowrap text-ink-2" data-testid="bot-ref-sent">
          <RefIcon kind={chip.kind} size={12} className="text-muted" />
          <span className="sr-only">{REF_NOUN[chip.kind]}: </span>
          <span className="truncate" title={chip.name}>
            {chip.name}
          </span>
        </li>
      ))}
    </ul>
  );
}
