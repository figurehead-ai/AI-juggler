/**
 * 0.5.6 — the memory screen's list: where it came from (segments with
 * counts), Find in memory, then what Bot keeps, newest use first, 20 a
 * page in the shared window (`useWindowedPages` + `WindowedRows`). A row
 * opens in place (its detail read only then); a door from the
 * conversation opens its memory on top. The list is the map's text
 * alternative: every node a map can show is a row here.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { WindowedRows } from "../../WindowedRows";
import { ListSkeleton } from "../../ListSkeleton";
import { LoadingState } from "../../LoadingState";
import { Segmented } from "../../controls";
import { LogoTile } from "../../ToolLogo";
import { IconPool } from "../../icons-actions";
import { IconBookmark, IconEdit, IconFolder, IconLines, IconQuestion, IconSearch, IconSparkle } from "../bot-icons";
import { memoryWords } from "../BotMemoryParts";
import { useWindowedPages, type PageRequest } from "../../../lib/paged";
import { usePagedState } from "../../../lib/paged-state";
import { askForget, editMemory, MEMORY_LIST } from "../../../lib/bot-memory";
import { learningForget } from "../../../lib/ipc/learning";
import { agoWords } from "../../../lib/time-words";
import { memoryDetail, memoryPage, type BotMemoryDetailInfo, type BotMemoryItemInfo, type BotMemorySummaryInfo, type MemoryFilter, type MemorySource } from "../../../lib/ipc/bot-memory-screen";
import { DetailBody, MemoryDetail } from "./MemoryDetail";
import { MEMORY, sourceWords, tierWords, usesWords } from "./memory-words";

/** Rows a page holds (the mock: "Show 20 more"). */
const MEMORY_PAGE = 20;

const BUTTON = "inline-flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60";

function iconOf(item: BotMemoryItemInfo): typeof IconBookmark {
  if (item.source === "noticed") return IconSparkle;
  if (item.source === "asked") return IconQuestion;
  if (item.source === "facts") return IconLines;
  if (item.memory?.about_kind === "pool") return IconPool;
  return item.memory?.slot === "focus" ? IconFolder : IconBookmark;
}

function Meta({ item, now }: { item: BotMemoryItemInfo; now: number }): JSX.Element {
  // What the user told Bot is permanent: its own mark, never a tier that moves.
  const tier = item.permanent ? MEMORY.permanent : item.away_ms !== null ? MEMORY.away : tierWords(item.tier);
  // Why the memory score keeps it ("important", "failed hard") comes first.
  const parts = [...item.kept, `${sourceWords(item.source)} · ${agoWords(item.at_ms, now)}`, usesWords(item.uses), item.used_ms !== null ? `last used ${agoWords(item.used_ms, now)}` : null].filter((p): p is string => p !== null);
  return (
    <div className="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-meta text-muted">
      {parts.map((m, i) => (
        <span key={m} className="flex items-center gap-2.5">
          {i > 0 && <span aria-hidden="true" className="size-[3px] rounded-full bg-faint" />}
          {m}
        </span>
      ))}
      {tier && (
        <span className="inline-flex items-center rounded-full bg-surface-2 px-2 text-label text-ink-2" title={item.permanent ? MEMORY.permanentHelp : undefined} aria-label={item.permanent ? `${MEMORY.permanent}: ${MEMORY.permanentHelp}` : undefined} data-testid="bot-memory-tier">
          {tier}
        </span>
      )}
    </div>
  );
}

/** One item: its words, where from, its tier; opens in place. */
function MemoryRow({ item, detail, now, open, current, rowKey, onToggle, onMap, onChanged }: { item: BotMemoryItemInfo; detail?: BotMemoryDetailInfo; now: number; open: boolean; current?: boolean; rowKey: string; onToggle: () => void; onMap?: (key: string) => void; onChanged: () => void }): JSX.Element {
  const words = item.memory && item.memory.slot !== "note" ? memoryWords(item.memory, true) : <>{item.text}</>;
  const forgetNoticed = () => {
    if (item.noticed_key) void learningForget(item.noticed_key).then(onChanged);
  };
  return (
    <li className={"[&+&]:border-t [&+&]:border-divider" + (open || current ? " bg-selected" : "")} data-row-key={rowKey} data-testid="bot-memory-row" aria-current={current || undefined}>
      <div className="grid grid-cols-[32px_minmax(0,1fr)_auto] items-center gap-x-3.5 px-3.5 py-3">
        <LogoTile icon={iconOf(item)} size={32} />
        <button type="button" className="min-w-0 rounded-lg text-left outline-none focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open} onClick={onToggle}>
          <div className="text-body leading-snug text-ink-2">{words}</div>
          <Meta item={item} now={now} />
          {item.why && <div className="mt-0.5 text-meta text-faint">{item.why}</div>}
        </button>
        <div className="flex gap-0.5">
          {item.memory && (
            <>
              <button type="button" className={BUTTON} onClick={() => item.memory && editMemory(item.memory)} aria-label={`${MEMORY.edit}: ${item.text}`}>
                <IconEdit width={13} height={13} aria-hidden="true" />
                {MEMORY.edit}
              </button>
              <button type="button" className={BUTTON} onClick={() => item.memory && askForget(item.memory)} aria-label={`${MEMORY.forget}: ${item.text}`} data-testid="bot-memory-forget">
                {MEMORY.forget}
              </button>
            </>
          )}
          {item.noticed_key && (
            <button type="button" className={BUTTON} onClick={forgetNoticed} aria-label={`${MEMORY.forget}: ${item.text}`}>
              {MEMORY.forget}
            </button>
          )}
        </div>
      </div>
      {open && (
        <div className="px-3.5 pt-1 pb-4 pl-[60px]">
          {detail ? <DetailBody detail={detail} now={now} onMap={onMap} /> : <MemoryDetail itemKey={item.key} now={now} onMap={onMap} />}
        </div>
      )}
    </li>
  );
}

/** The segments: All and each source, with their counts. */
function Sources({ value, summary, onChange }: { value: MemorySource | null; summary: BotMemorySummaryInfo | null; onChange: (source: MemorySource | null) => void }): JSX.Element {
  const n = (k: MemorySource) => summary?.[k];
  const all = summary ? summary.told + summary.noticed + summary.asked + summary.facts : undefined;
  return (
    <Segmented
      label={MEMORY.sources}
      value={value ?? "all"}
      onChange={(v) => onChange(v === "all" ? null : v)}
      wrap
      segments={[
        { value: "all" as const, label: MEMORY.all, count: all },
        { value: "told" as const, label: MEMORY.told, count: n("told") },
        { value: "noticed" as const, label: MEMORY.noticed, count: n("noticed") },
        { value: "asked" as const, label: MEMORY.asked, count: n("asked") },
        { value: "facts" as const, label: MEMORY.facts, count: n("facts") },
      ]}
      testId="bot-memory-sources"
    />
  );
}

export function MemoryList({ filter, setFilter, summary, now, door, onMap, onChanged }: { filter: MemoryFilter; setFilter: (next: MemoryFilter) => void; summary: BotMemorySummaryInfo | null; now: number; door: string | null; onMap: (key: string) => void; onChanged: () => void }): JSX.Element {
  const [open, setOpen] = useState<string | null>(null);
  // The words read as typing pauses, not one read per key.
  const [typed, setTyped] = useState(filter.words);
  useEffect(() => {
    const timer = window.setTimeout(() => typed !== filter.words && setFilter({ ...filter, words: typed }), 200);
    return () => window.clearTimeout(timer);
  }, [typed, filter, setFilter]);
  const key = `${MEMORY_LIST}${filter.tier ?? "-"}:${filter.source ?? "-"}:${filter.words.trim()}`;
  const fetchPage = useCallback((request: PageRequest) => memoryPage(filter, request), [filter]);
  const list = useWindowedPages<BotMemoryItemInfo>(key, fetchPage, { pageSize: MEMORY_PAGE, keyOf: (m) => m.key });
  const shown = usePagedState(list, "what Bot remembers");
  // `onChanged` says the memory changed: the counts and this list read again.
  const changed = onChanged;
  const left = list.total === null ? 0 : list.total - list.items.length - (list.skipped ?? 0);
  // Find in memory once there's more than a page to look through (the mock).
  const findable = typed !== "" || (summary !== null && summary.short + summary.mid + summary.long + summary.away > MEMORY_PAGE);
  return (
    <section className="flex flex-col gap-2.5" aria-label={MEMORY.sources}>
      <div className="flex flex-wrap items-center gap-2.5">
        <Sources value={filter.source} summary={summary} onChange={(source) => setFilter({ ...filter, source })} />
        <span className="text-meta text-muted">{MEMORY.newest}</span>
        {findable && (
          <label className="ml-auto flex h-8 w-[220px] items-center gap-2 rounded-[10px] bg-fill px-2.5 text-meta inset-ring-1 inset-ring-hairline/75 focus-within:ring-2 focus-within:ring-accent/60">
            <IconSearch width={14} height={14} aria-hidden="true" className="text-faint" />
            <input type="search" autoCorrect="off" autoCapitalize="off" spellCheck={false} className="min-w-0 grow bg-transparent text-ink outline-none placeholder:text-faint" placeholder={MEMORY.find} aria-label={MEMORY.find} value={typed} onChange={(e) => setTyped(e.target.value)} data-testid="bot-memory-find" />
          </label>
        )}
      </div>
      {door && <DoorRow door={door} now={now} onMap={onMap} onChanged={changed} />}
      <LoadingState
        state={shown.state}
        slow={shown.slow}
        what="what Bot remembers"
        skeleton={<ListSkeleton label={MEMORY.sources} rows={4} />}
        empty={
          <p className="rounded-[14px] bg-surface px-4 py-5 text-meta text-muted" data-testid="bot-memory-none">
            {filter.words.trim() ? MEMORY.noneFound(filter.words.trim()) : filter.tier || filter.source ? MEMORY.noneHere : MEMORY.empty}
          </p>
        }
        onRetry={list.refresh}
      >
          <WindowedRows
            list={list}
            keyOf={(m) => m.key}
            rowHeight={64}
            className="overflow-hidden rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75"
            label={MEMORY.sources}
            auto={false}
            render={(m, rowKey) => <MemoryRow key={rowKey} rowKey={rowKey} item={m} now={now} open={open === m.key} onToggle={() => setOpen(open === m.key ? null : m.key)} onMap={onMap} onChanged={changed} />}
          />
          {list.hasMore && left > 0 && (
            <button type="button" className="self-center rounded-lg px-3 py-1.5 text-meta font-medium text-accent-hi outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={list.loadMore} disabled={list.loadingMore} data-testid="bot-memory-more">
              {MEMORY.more(left)}
            </button>
          )}
      </LoadingState>
    </section>
  );
}

/** A door from the conversation (a memory's chip): that memory, opened,
 * on top of the list, wherever it sits in it. */
function DoorRow({ door, now, onMap, onChanged }: { door: string; now: number; onMap: (key: string) => void; onChanged: () => void }): JSX.Element | null {
  const [detail, setDetail] = useState<BotMemoryDetailInfo | null>(null);
  useEffect(() => {
    let live = true;
    void memoryDetail(door)
      .then((d) => live && setDetail(d))
      .catch(() => live && setDetail(null));
    return () => {
      live = false;
    };
  }, [door]);
  if (!detail) return null;
  return (
    <ul className="overflow-hidden rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75" aria-label={MEMORY.sources}>
      <MemoryRow item={detail.item} detail={detail} now={now} open current rowKey={`door:${detail.item.key}`} onToggle={() => undefined} onMap={onMap} onChanged={onChanged} />
    </ul>
  );
}
