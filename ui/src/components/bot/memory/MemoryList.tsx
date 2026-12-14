/**
 * 0.5.6, 0.5.10 (Bot memory v2 §9) — the memory screen's list: its sort
 * filters (each with its count), Find in memory, then what Bot keeps,
 * grouped by what it is about (a header per thing, the user's own "You"
 * among them), newest use first, 20 a page in the shared window
 * (`useWindowedPages` + `WindowedRows`). Beside it, the subjects' side
 * column ([`MemorySubjects`]): pick a thing to see only its memories.
 *
 * Each row is a memory, never a thing: its first line is the sentence Bot
 * itself uses ("Account “Work” hit its usage limit 7 times on 5 days
 * since 1 Dec, mostly Thursday afternoon"); its second, the sort, the
 * things it names (chips), how many events it rests on, where it came
 * from, its tier and when Bot last used it. Actions: Correct (a new note
 * in the user's words), Forget (each kind its own way; disabled with its
 * reason when it can't), Open (the thing's own page). A row opens in
 * place (its detail read only then); a door from the conversation opens
 * its memory on top. The list is the map's text alternative.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { ConfirmSheet } from "../../ConfirmSheet";
import { WindowedRows } from "../../WindowedRows";
import { ListSkeleton } from "../../ListSkeleton";
import { LoadingState } from "../../LoadingState";
import { Segmented } from "../../controls";
import { LogoTile } from "../../ToolLogo";
import { IconBookmark, IconEdit, IconLines, IconSearch, IconSparkle } from "../bot-icons";
import { memoryWords } from "../BotMemoryParts";
import { opens, useBotNav } from "../bot-nav";
import { useWindowedPages, type PageRequest } from "../../../lib/paged";
import { usePagedState } from "../../../lib/paged-state";
import { askForget, correctMemory, editMemory, MEMORY_CHANGED, MEMORY_LIST } from "../../../lib/bot-memory";
import { chipRow } from "../../../lib/bot-memory-items";
import { learningForget } from "../../../lib/ipc/learning";
import { agoWords } from "../../../lib/time-words";
import { memoryDetail, memoryForgetItem, memoryPage, type BotMemoryChipInfo, type BotMemoryDetailInfo, type BotMemoryItemInfo, type BotMemorySummaryInfo, type MemoryFilter } from "../../../lib/ipc/bot-memory-screen";
import { MEMORY_REGISTRY } from "../../../types/generated/memoryRegistry";
import { DetailBody, MemoryDetail } from "./MemoryDetail";
import { MEMORY, tierWords, usesWords } from "./memory-words";

/** Rows a page holds (the mock: "Show 20 more"). */
const MEMORY_PAGE = 20;

const BUTTON = "inline-flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60 disabled:cursor-not-allowed disabled:text-faint disabled:hover:bg-transparent";

/** A row's mark: the user's own words, what Bot noticed on its own, or a
 * memory Bot keeps from the records. */
function iconOf(item: BotMemoryItemInfo): typeof IconBookmark {
  if (item.permanent) return IconBookmark;
  if (item.sort_word === MEMORY_REGISTRY.reflection_word || item.noticed_key !== null) return IconSparkle;
  return IconLines;
}

/** A thing a memory names: its word and its name, a button that filters
 * the list to it. */
function Chip({ chip, onPick }: { chip: BotMemoryChipInfo; onPick: (key: string) => void }): JSX.Element {
  return (
    <button type="button" className="inline-flex h-5 max-w-[220px] items-center gap-1 rounded-md bg-surface-2 px-1.5 text-label text-ink-2 outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => onPick(chip.key)} aria-label={`${chip.word} ${chip.name}: ${MEMORY.subjectsHelp}`} data-testid="bot-memory-chip">
      <span className="text-muted">{chip.word}</span>{" "}
      <span className="truncate">{chip.name}</span>
    </button>
  );
}

function Meta({ item, now, onPick }: { item: BotMemoryItemInfo; now: number; onPick: (key: string) => void }): JSX.Element {
  // What the user told Bot is permanent: its own mark, never a tier that moves.
  const tier = item.permanent ? MEMORY.permanent : item.away_ms !== null ? MEMORY.away : tierWords(item.tier);
  const parts = [item.events > 0 ? MEMORY.events(item.events) : null, `${item.from_words} · ${agoWords(item.at_ms, now)}`, usesWords(item.uses), item.used_ms !== null ? `last used ${agoWords(item.used_ms, now)}` : null].filter((p): p is string => p !== null);
  return (
    <div className="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-meta text-muted">
      <span className="font-medium text-ink-2" data-testid="bot-memory-sort">
        {item.sort_word}
      </span>
      {item.chips.map((chip) => (
        <Chip key={chip.key} chip={chip} onPick={onPick} />
      ))}
      {parts.map((m) => (
        <span key={m} className="flex items-center gap-2.5">
          <span aria-hidden="true" className="size-[3px] rounded-full bg-faint" />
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

/** One memory: its group's header when it starts one, its sentence, its
 * second line, its actions; opens in place. Forget goes as this memory is
 * forgotten: what the user told Bot through its sheet, what Bot noticed
 * from what they do through learning's own forget, anything else Bot
 * keeps after its own sheet. */
function MemoryRow({ item, head = false, detail, now, open, current, rowKey, onToggle, onMap, onPick, onChanged }: { item: BotMemoryItemInfo; head?: boolean; detail?: BotMemoryDetailInfo; now: number; open: boolean; current?: boolean; rowKey: string; onToggle: () => void; onMap?: (key: string) => void; onPick: (key: string) => void; onChanged: () => void }): JSX.Element {
  const nav = useBotNav();
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  const forget = () => {
    if (item.memory) return askForget(item.memory);
    if (item.noticed_key) return void learningForget(item.noticed_key).then(onChanged);
    setAsking(true);
  };
  const forgetIt = () => {
    setBusy(true);
    void memoryForgetItem(item.key)
      .then(onChanged)
      .finally(() => {
        setBusy(false);
        setAsking(false);
      });
  };
  // A name or what matters is said with what it is about; a note as said.
  const words = item.memory?.about ? memoryWords(item.memory, true) : <>{item.text}</>;
  const row = chipRow(item.subject);
  const openable = row !== null && opens(row);
  return (
    <li className={"[&+&]:border-t [&+&]:border-divider" + (open || current ? " bg-selected" : "")} data-row-key={rowKey} data-testid="bot-memory-row" aria-current={current || undefined}>
      {head && <SubjectHead subject={item.subject} onPick={onPick} />}
      <div className="grid grid-cols-[32px_minmax(0,1fr)_auto] items-center gap-x-3.5 px-3.5 py-3">
        <LogoTile icon={iconOf(item)} size={32} />
        <div className="min-w-0">
          <button type="button" className="block min-w-0 rounded-lg text-left text-body leading-snug text-ink-2 outline-none focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open} onClick={onToggle} data-testid="bot-memory-text">
            {words}
          </button>
          <Meta item={item} now={now} onPick={onPick} />
          {item.why && <div className="mt-0.5 text-meta text-faint">{item.why}</div>}
        </div>
        <div className="flex gap-0.5">
          <button type="button" className={BUTTON} onClick={() => (item.memory ? editMemory(item.memory) : correctMemory(item.text))} aria-label={`${MEMORY.correct}: ${item.text}`} data-testid="bot-memory-correct">
            <IconEdit width={13} height={13} aria-hidden="true" />
            {MEMORY.correct}
          </button>
          <button type="button" className={BUTTON} onClick={forget} disabled={item.forget_blocked !== null} title={item.forget_blocked ?? undefined} aria-label={`${MEMORY.forget}: ${item.text}${item.forget_blocked ? `. ${item.forget_blocked}` : ""}`} data-testid="bot-memory-forget">
            {MEMORY.forget}
          </button>
          {openable && (
            <button type="button" className={BUTTON} onClick={() => row && nav.openRow(row)} aria-label={MEMORY.openAs(item.subject.word, item.subject.name)} data-testid="bot-memory-open">
              {MEMORY.openThing}
            </button>
          )}
        </div>
      </div>
      {open && (
        <div className="px-3.5 pt-1 pb-4 pl-[60px]">
          {detail ? <DetailBody detail={detail} now={now} onMap={onMap} /> : <MemoryDetail itemKey={item.key} now={now} onMap={onMap} />}
        </div>
      )}
      {asking && (
        <ConfirmSheet idPrefix="bot-forget-item" testId="bot-forget-item-sheet" title={MEMORY.forgetItemAsk} action={MEMORY.forget} actionTestId="bot-forget-item-confirm" busy={busy} onCancel={() => setAsking(false)} onConfirm={forgetIt}>
          {MEMORY.forgetAsk(item.text)}
        </ConfirmSheet>
      )}
    </li>
  );
}

/** A group's header: the thing its memories are about. */
function SubjectHead({ subject, onPick }: { subject: BotMemoryChipInfo; onPick: (key: string) => void }): JSX.Element {
  return (
    <div className="flex items-baseline gap-2 bg-surface-2 px-3.5 py-1.5" data-testid="bot-memory-group">
      <button type="button" className="rounded text-meta font-semibold text-ink outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => onPick(subject.key)} aria-label={`${subject.word} ${subject.name}: ${MEMORY.subjectsHelp}`}>
        {subject.word === subject.name ? subject.name : `${subject.word} ${subject.name}`}
      </button>
      {subject.gone && <span className="text-label text-muted">{MEMORY.subjectGone}</span>}
    </div>
  );
}

/** The segments: All and each sort with memories, with their counts. */
function Sorts({ value, summary, onChange }: { value: string | null; summary: BotMemorySummaryInfo | null; onChange: (sort: string | null) => void }): JSX.Element {
  const sorts = summary?.sorts ?? [];
  const all = summary ? sorts.reduce((n, s) => n + s.count, 0) : undefined;
  return (
    <Segmented
      label={MEMORY.sorts}
      value={value ?? "all"}
      onChange={(v) => onChange(v === "all" ? null : v)}
      wrap
      segments={[{ value: "all", label: MEMORY.all, count: all }, ...sorts.map((s) => ({ value: s.sort, label: s.word, count: s.count }))]}
      testId="bot-memory-sorts"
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
  const key = `${MEMORY_LIST}${filter.tier ?? "-"}:${filter.sort ?? "-"}:${filter.subject ?? "-"}:${filter.words.trim()}`;
  const fetchPage = useCallback((request: PageRequest) => memoryPage(filter, request), [filter]);
  const list = useWindowedPages<BotMemoryItemInfo>(key, fetchPage, { pageSize: MEMORY_PAGE, keyOf: (m) => m.key });
  const shown = usePagedState(list, "what Bot remembers");
  const changed = () => {
    window.dispatchEvent(new Event(MEMORY_CHANGED));
    onChanged();
  };
  const pick = (subject: string) => setFilter({ ...filter, subject: filter.subject === subject ? null : subject });
  const left = list.total === null ? 0 : list.total - list.items.length - (list.skipped ?? 0);
  // Find in memory once there's more than a page to look through (the mock).
  const findable = typed !== "" || (summary !== null && summary.short + summary.mid + summary.long + summary.away > MEMORY_PAGE);
  // A group header on the first row of each subject.
  const firstOf = new Set<string>();
  list.items.forEach((m, i) => {
    if (i === 0 || list.items[i - 1]?.subject.key !== m.subject.key) firstOf.add(m.key);
  });
  return (
    <section className="flex flex-col gap-2.5" aria-label={MEMORY.list}>
      <div className="flex flex-wrap items-center gap-2.5">
        <Sorts value={filter.sort} summary={summary} onChange={(sort) => setFilter({ ...filter, sort })} />
        <span className="text-meta text-muted">{MEMORY.newest}</span>
        {findable && (
          <label className="ml-auto flex h-8 w-[220px] items-center gap-2 rounded-[10px] bg-fill px-2.5 text-meta inset-ring-1 inset-ring-hairline/75 focus-within:ring-2 focus-within:ring-accent/60">
            <IconSearch width={14} height={14} aria-hidden="true" className="text-faint" />
            <input type="search" autoCorrect="off" autoCapitalize="off" spellCheck={false} className="min-w-0 grow bg-transparent text-ink outline-none placeholder:text-faint" placeholder={MEMORY.find} aria-label={MEMORY.find} value={typed} onChange={(e) => setTyped(e.target.value)} data-testid="bot-memory-find" />
          </label>
        )}
      </div>
      {door && <DoorRow door={door} now={now} onMap={onMap} onPick={pick} onChanged={changed} />}
      <LoadingState
        state={shown.state}
        slow={shown.slow}
        what="what Bot remembers"
        skeleton={<ListSkeleton label={MEMORY.list} rows={4} />}
        empty={
          <p className="rounded-[14px] bg-surface px-4 py-5 text-meta text-muted" data-testid="bot-memory-none">
            {filter.words.trim() ? MEMORY.noneFound(filter.words.trim()) : filter.tier || filter.sort || filter.subject ? MEMORY.noneHere : MEMORY.empty}
          </p>
        }
        onRetry={list.refresh}
      >
        <WindowedRows
          list={list}
          keyOf={(m) => m.key}
          rowHeight={72}
          className="overflow-hidden rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75"
          label={MEMORY.list}
          auto={false}
          render={(m, rowKey) => (
            <MemoryRow key={rowKey} head={firstOf.has(m.key)} rowKey={rowKey} item={m} now={now} open={open === m.key} onToggle={() => setOpen(open === m.key ? null : m.key)} onMap={onMap} onPick={pick} onChanged={changed} />
          )}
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
function DoorRow({ door, now, onMap, onPick, onChanged }: { door: string; now: number; onMap: (key: string) => void; onPick: (key: string) => void; onChanged: () => void }): JSX.Element | null {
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
    <ul className="overflow-hidden rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75" aria-label={MEMORY.list}>
      <MemoryRow item={detail.item} detail={detail} now={now} open current rowKey={`door:${detail.item.key}`} onToggle={() => undefined} onMap={onMap} onPick={onPick} onChanged={onChanged} />
    </ul>
  );
}
