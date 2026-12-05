/**
 * ADR-0040 §7 (AJ-E3836 step 17) — `＠` in the question box opens the
 * entity picker, the pickers rule (PCK-1, PCK-2): **Suggested** first
 * (the chips already in this topic, then the sessions that need you or
 * are working), then **All**; the words typed after `＠` are its search,
 * so focus never leaves the box: ↑↓ move the active line, which is said
 * politely as it changes (its name, kind and place), ↩ or Tab attach it,
 * Esc closes. Each line is also a button for the pointer. The lines come from the backend a
 * page at a time (`bot_mention`); "N more: type to find them" says what
 * the page doesn't hold. Session lines show the App's own logo read at
 * run time with the CLI badge (the approved mock's build notes); other
 * kinds their glyph. The menu's own look (RowMenu's overlay, rim and
 * popover shadow). The mock: `AIJuggler-design-refs/bot-harness-054/` (2, 3).
 */
import { useEffect, useState, type JSX } from "react";
import { ToolLogo } from "../ToolLogo";
import { REF_ICON } from "./BotRefChip";
import { REF_NOUN, refKey, type BotRef } from "../../lib/bot-refs";
import { botMention, MENTION_PAGE, type BotMentionInfo } from "../../lib/ipc/bot-jobs";

export const PICKER = {
  label: "Attach to your question",
  suggested: "Suggested",
  all: "All",
  matching: (q: string) => `Matching “${q}”`,
  more: (n: number) => `${n} more: type to find them`,
  none: (q: string) => `Nothing matches “${q}”`,
  hint: "Type ＠ to attach a session, task, project, pool, account or app.",
  keys: ["↑↓ choose", "↩ attach", "esc close"],
} as const;

interface MentionLine {
  line: BotMentionInfo;
  key: string;
  /** The option's element id (aria-activedescendant). */
  id: string;
}

const optionId = (key: string) => `bot-ref-opt-${key.replace(/[^a-z0-9-]/gi, "-")}`;

/** A picked line as the chip it attaches (its place in the question). */
export function chipOf(line: BotMentionInfo, at: number): BotRef {
  return { kind: line.kind, id: line.id, name: line.name, at };
}

/** The picker's lines for `query`, read as it changes (the chips already
 * in the box left out), with how many more the page doesn't hold. */
export function useMentions(query: string | null, taken: ReadonlySet<string>): { lines: MentionLine[]; more: number; ready: boolean } {
  const [read, setRead] = useState<{ query: string; items: BotMentionInfo[]; total: number } | null>(null);
  useEffect(() => {
    if (query === null) return undefined;
    let live = true;
    // One page, a little over what's drawn, so lines already attached
    // still leave a full list.
    void botMention(query, { cursor: null, limit: MENTION_PAGE + taken.size }).then(
      (page) => live && setRead({ query, items: page.items, total: page.total ?? page.items.length }),
      () => live && setRead({ query, items: [], total: 0 }),
    );
    return () => {
      live = false;
    };
    // `taken` only widens the page; a new chip doesn't need a new read.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query]);
  if (query === null || read === null) return { lines: [], more: 0, ready: false };
  const free = read.items.filter((line) => !taken.has(refKey(line)));
  const shown = free.slice(0, MENTION_PAGE);
  return {
    lines: shown.map((line) => ({ line, key: refKey(line), id: optionId(refKey(line)) })),
    more: Math.max(0, read.total - read.items.length) + (free.length - shown.length),
    ready: read.query === query,
  };
}

function LineIcon({ line }: { line: BotMentionInfo }): JSX.Element {
  if (line.kind === "session" && line.provider) {
    return <ToolLogo tool={line.provider} kind={line.desktop ? "desktop" : "cli"} appId={line.app_id ?? undefined} size={24} />;
  }
  const Glyph = REF_ICON[line.kind];
  return (
    <span aria-hidden="true" className="grid size-6 shrink-0 place-items-center text-muted">
      <Glyph width={15} height={15} />
    </span>
  );
}

function Option({ item, active, onPick, onHover }: { item: MentionLine; active: boolean; onPick: () => void; onHover: () => void }): JSX.Element {
  const { line } = item;
  return (
    <li id={item.id}>
      <button
        type="button"
        tabIndex={-1}
        aria-current={active || undefined}
        className={"flex w-full cursor-default items-center gap-2.5 rounded-lg px-2 py-1 text-left text-meta text-ink outline-none " + (active ? "bg-selected" : "hover:bg-hover")}
        onMouseDown={(event) => event.preventDefault()}
        onMouseEnter={onHover}
        onClick={onPick}
        data-testid="bot-ref-option"
        data-ref={item.key}
      >
      <LineIcon line={line} />
      <span className="truncate">{line.name}</span>
      <span className="min-w-0 truncate text-label text-muted">
        {REF_NOUN[line.kind]}
        {line.place ? ` · ${line.place}` : ""}
      </span>
      </button>
    </li>
  );
}

export function BotRefPicker({ id, query, lines, more, active, onPick, onHover }: {
  id: string;
  query: string;
  lines: readonly MentionLine[];
  more: number;
  /** The active line's key. */
  active: string | null;
  onPick: (line: BotMentionInfo) => void;
  onHover: (key: string) => void;
}): JSX.Element {
  const current = lines.find((l) => l.key === active) ?? null;
  const suggested = query ? [] : lines.filter((l) => l.line.suggested);
  const rest = query ? lines : lines.filter((l) => !l.line.suggested);
  const groups = [
    { label: query ? null : PICKER.suggested, items: suggested },
    { label: query ? null : PICKER.all, items: rest },
  ].filter((g) => g.items.length > 0);
  return (
    <div className="absolute right-0 bottom-[calc(100%+6px)] left-0 z-20 flex max-h-[440px] flex-col gap-0.5 rounded-xl border border-hairline bg-overlay p-1.5 shadow-popover" data-testid="bot-ref-picker">
      {query && <span className="truncate px-2 pt-0.5 pb-1 text-label font-semibold text-muted">{PICKER.matching(query)}</span>}
      <output aria-live="polite" className="sr-only" data-testid="bot-ref-active">
        {current ? `${current.line.name}, ${REF_NOUN[current.line.kind]}${current.line.place ? `, ${current.line.place}` : ""}` : ""}
      </output>
      <ul id={id} aria-label={PICKER.label} className="flex min-h-0 flex-col gap-0.5 overflow-y-auto">
        {groups.map((group, at) => (
          <li key={group.label ?? at} className="flex flex-col gap-0.5">
            {at > 0 && <div role="presentation" className="mx-1 my-1 border-t border-hairline" />}
            {group.label && (
              <span aria-hidden="true" className="px-2 pt-0.5 text-label font-semibold text-muted">
                {group.label}
              </span>
            )}
            <ul aria-label={group.label ?? PICKER.matching(query)} className="flex flex-col gap-0.5">
              {group.items.map((item) => (
                <Option key={item.key} item={item} active={item.key === active} onPick={() => onPick(item.line)} onHover={() => onHover(item.key)} />
              ))}
            </ul>
          </li>
        ))}
        {more > 0 && (
          <li className="px-2 py-1 text-label text-muted">
            {PICKER.more(more)}
          </li>
        )}
        {lines.length === 0 && (
          <li className="px-2 py-1 text-meta text-muted">
            {PICKER.none(query)}
          </li>
        )}
      </ul>
      <span aria-hidden="true" className="mt-1 flex gap-3 border-t border-hairline px-2 pt-1.5 text-label text-faint">
        {PICKER.keys.map((k) => (
          <span key={k}>{k}</span>
        ))}
      </span>
    </div>
  );
}
