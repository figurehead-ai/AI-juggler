/**
 * ADR-0037 §9 (as amended by D-136) — What Bot remembers, a tab of the Bot
 * page: only what the user told Bot, grouped (Names you use, What matters
 * to you, Your notes), each with where it came from, its age, how often
 * it was used, Edit and Forget (the sheet shows FORGET_AND_BACKUPS word
 * for word). Facts about sessions and usage are never kept here: Bot reads
 * them fresh each time. Watches are counted and kept while they run.
 */
import { takeMemoryFocus } from "../../lib/bot-memory-focus";
import { useCallback, useEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { WindowedRows } from "../WindowedRows";
import { useWindowedPages, type Page, type PageRequest } from "../../lib/paged";
import { previewPage } from "../../lib/preview-page";
import { LogoTile } from "../ToolLogo";
import { IconPool } from "../icons-actions";
import { IconBookmark, IconEdit, IconEye, IconFolder, IconLock, IconQuestion } from "./bot-icons";
import { memoryWords } from "./BotMemoryParts";
import { BotNoticed } from "./BotNoticed";
import { askForget, editMemory, useMemories } from "../../lib/bot-memory";
import { agoWords } from "../../lib/time-words";
import type { BotMemoryInfo } from "../../types/generated/BotMemoryInfo";
import { THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";
import { openWatches } from "../../lib/watches-open";
import { DOORS } from "../watches/watches-words";

const KIND_WORDS: Record<string, string> = { session: "Session", project: "Project", pool: "Pool", app: "App" };

function Row({ memory, now, focused, rowKey }: { memory: BotMemoryInfo; now: number; focused: boolean; rowKey: string }): JSX.Element {
  const icon = memory.about_kind === "pool" ? IconPool : memory.slot === "focus" ? IconFolder : IconBookmark;
  const meta = [memory.about_kind ? KIND_WORDS[memory.about_kind] : null, `you said, ${agoWords(memory.at_ms, now)}`, memory.used > 0 ? (memory.used === 1 ? "used once" : `used ${memory.used} times`) : null].filter((m): m is string => typeof m === "string" && m.length > 0);
  return (
    <li
      ref={(el) => {
        if (focused && el) el.scrollIntoView?.({ block: "nearest" });
      }}
      className={"grid grid-cols-[32px_minmax(0,1fr)_auto] items-center gap-x-3.5 px-3.5 py-3 [&+&]:border-t [&+&]:border-divider" + (focused ? " rounded-[10px] bg-selected" : "")}
      aria-current={focused || undefined}
      data-row-key={rowKey}
      data-testid="bot-memory-row"
    >
      <LogoTile icon={icon} size={32} />
      <div className="min-w-0">
        <div className="text-body leading-snug text-ink-2">{memory.slot === "note" ? memory.text : <span>{memoryWords(memory, true)}</span>}</div>
        <div className="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-meta text-muted">
          {meta.map((m, i) => (
            <span key={m} className="flex items-center gap-2.5">
              {i > 0 && <span aria-hidden="true" className="size-[3px] rounded-full bg-faint" />}
              {m}
            </span>
          ))}
        </div>
      </div>
      <div className="flex gap-0.5">
        <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => editMemory(memory)} aria-label={`Edit: ${memory.text}`}>
          <IconEdit width={13} height={13} aria-hidden="true" />
          Edit
        </button>
        <button type="button" className="inline-flex h-7 items-center rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => askForget(memory)} aria-label={`Forget: ${memory.text}`} data-testid="bot-memory-forget">
          Forget
        </button>
      </div>
    </li>
  );
}

/** Rows a page of a group holds. */
const MEMORIES_PAGE = 40;

/** The first `count` memories held, as a page (held here, so a door's
 * memory past 200 is in it too); the next pages from its cursor. */
function firstPage(items: BotMemoryInfo[], count: number): Page<BotMemoryInfo> {
  return { items: items.slice(0, count), next_cursor: items.length > count ? `m${count}` : null, total: items.length };
}

/** One group of memories: the ones in view drawn, a page at a time from
 * the memories held (0.5.5 J20, step 8 A9); a door's memory is kept and
 * brought into view. */
function Group({ title, items, now, focus }: { title: string; items: BotMemoryInfo[]; now: number; focus: string | null }): JSX.Element | null {
  // Every row up to the door's memory is kept at once, so it can be shown.
  const at = focus === null ? -1 : items.findIndex((m) => m.key === focus);
  const first = Math.max(MEMORIES_PAGE, at + 1);
  const fetchPage = useCallback((request: PageRequest) => Promise.resolve(request.cursor === null ? firstPage(items, Math.max(request.limit ?? first, first)) : previewPage(items, request, "m", MEMORIES_PAGE)), [items, first]);
  const list = useWindowedPages<BotMemoryInfo>(`bot-memories:${title}`, fetchPage, { pageSize: MEMORIES_PAGE, keyOf: (m) => m.key, seed: () => firstPage(items, first) });
  const { refresh } = list;
  // The memories read again (one forgotten, one edited): the kept pages again.
  const shownItems = useRef(items);
  useEffect(() => {
    if (shownItems.current === items) return;
    shownItems.current = items;
    refresh();
  }, [items, refresh]);
  if (items.length === 0) return null;
  return (
    <section className="flex flex-col gap-2.5" aria-label={title}>
      <div className="flex items-baseline gap-2.5">
        <h3 className="text-section font-semibold text-ink">{title}</h3>
        <span className="text-meta text-muted">{items.length}</span>
      </div>
      <WindowedRows
        list={list}
        keyOf={(m) => m.key}
        rowHeight={64}
        className="rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75"
        label={title}
        revealKey={at >= 0 ? focus : null}
        render={(m, rowKey) => <Row key={rowKey} rowKey={rowKey} memory={m} now={now} focused={m.key === focus} />}
      />
    </section>
  );
}

function Tile({ icon, title, help, aside }: { icon: typeof IconEye; title: string; help: string; aside?: ReactNode }): JSX.Element {
  return (
    <div className="flex grow basis-0 items-center gap-3 rounded-[14px] bg-surface px-3.5 py-3 inset-ring-1 inset-ring-hairline/75">
      <LogoTile icon={icon} size={32} />
      <div className="flex grow flex-col">
        <span className="text-body font-medium text-ink">{title}</span>
        <span className="text-meta text-muted">{help}</span>
      </div>
      {aside}
    </div>
  );
}

export function BotMemories(): JSX.Element {
  const { info, error } = useMemories();
  const [now] = useState(() => Date.now());
  const [chipKey] = useState(takeMemoryFocus);
  const items = info?.items ?? [];
  const names = items.filter((m) => m.slot === "alias");
  const focus = items.filter((m) => m.slot === "focus");
  const notes = items.filter((m) => m.slot === "note");
  return (
    <div className="min-h-0 flex-1 overflow-y-auto pb-6" data-testid="bot-memories">
      <p className="mb-3 max-w-[90ch] text-meta text-muted">
        Only what you told Bot. Facts about your sessions and usage are never stored here: Bot reads them fresh each time. All of it stays on {THIS_MACHINE_IN_TEXT}.
      </p>
      <div className="mb-[18px] flex items-center gap-3 rounded-xl bg-surface-2 px-3.5 py-2.5 text-meta text-ink-2">
        <IconLock width={15} height={15} aria-hidden="true" className="text-faint" />
        <span>On {THIS_MACHINE_IN_TEXT} only · never synced, never sent</span>
      </div>
      {/* ADR-0042: the learning switch, What Bot noticed, How Bot reports. */}
      <BotNoticed />
      {error && <p className="text-meta text-danger" role="alert">{error}</p>}
      {info && items.length === 0 && (
        <div className="rounded-[14px] bg-surface px-4 py-5 inset-ring-1 inset-ring-hairline/75" data-testid="bot-memories-empty">
          <p className="text-body font-medium text-ink">Nothing yet</p>
          <p className="text-meta text-muted">Say “Remember: call web the api agent” or “Remember: shop matters most” in the conversation, and it shows here.</p>
        </div>
      )}
      <div className="flex flex-col gap-5">
        <Group title="Names you use" items={names} now={now} focus={chipKey} />
        <div className="flex flex-wrap items-start gap-4">
          <div className="min-w-[280px] grow basis-0">
            <Group title="What matters to you" items={focus} now={now} focus={chipKey} />
          </div>
          <div className="min-w-[280px] grow basis-0">
            <Group title="Your notes" items={notes} now={now} focus={chipKey} />
          </div>
        </div>
        {info && (
          <div className="flex flex-wrap items-stretch gap-4">
            {/* AJ-E1548 #26: these are every watch, not Bot's memory: said so,
                with the door to them. */}
            <Tile
              icon={IconEye}
              title={`All your watches · ${info.watches}`}
              help="Set here or on the Watches page. They aren’t part of Bot’s memory, and stay when you clear the conversation."
              aside={
                <button type="button" onClick={() => openWatches()} className="shrink-0 rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="bot-memories-watches">
                  {DOORS.manage(info.watches).replace(/ · \d+$/, "")} <span aria-hidden="true">›</span>
                </button>
              }
            />
            <Tile icon={IconQuestion} title={`What you asked · ${info.questions}`} help={`Your questions, on ${THIS_MACHINE_IN_TEXT}. Clear them from the conversation’s ⋯ menu.`} />
          </div>
        )}
      </div>
    </div>
  );
}
