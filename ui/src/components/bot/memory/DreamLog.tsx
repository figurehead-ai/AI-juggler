/**
 * 0.5.6, 0.5.10 — the upkeep log ("dreaming"): each pass with when it ran
 * and what it did (what happened counted, old events rolled up into their
 * patterns, Bot's own ideas confirmed, put away or retired, new ones it
 * noticed and the ones its check left out; moved up, stepped down, put
 * away, folded, merged), newest first, 20 a page in the shared window.
 * The memories a pass moved and what it put away are listed as they are
 * now (each opens as a list row does); which items moved up a tier,
 * stepped down or were merged isn't recorded, only how many, and the log
 * says so. Loaded only when Upkeep is chosen.
 */
import { useCallback, useState, type JSX } from "react";
import { WindowedRows } from "../../WindowedRows";
import { ListSkeleton } from "../../ListSkeleton";
import { LoadingState } from "../../LoadingState";
import { Segmented } from "../../controls";
import { useWindowedPages, type PageRequest } from "../../../lib/paged";
import { usePagedState } from "../../../lib/paged-state";
import { dreamLogPage, type BotDreamInfo } from "../../../lib/ipc/bot-memory-screen";
import { MemoryDetail, whenAt } from "./MemoryDetail";
import { DREAMS, MEMORY } from "./memory-words";

function changes(d: BotDreamInfo): string[] {
  const all: [number, (n: number) => string][] = [
    [d.events, DREAMS.events],
    [d.rolled_up, DREAMS.rolledUp],
    [d.shaped, DREAMS.shaped],
    [d.reflected, DREAMS.reflected],
    [d.reflected_dropped, DREAMS.reflectedDropped],
    [d.confirmed, DREAMS.confirmed],
    [d.contradicted, DREAMS.contradicted],
    [d.retired, DREAMS.retired],
    [d.promoted, DREAMS.promoted],
    [d.decayed, DREAMS.decayed],
    [d.archived, DREAMS.archived],
    [d.folded, DREAMS.folded],
    [d.merged, DREAMS.merged],
    [d.proposed, DREAMS.proposed],
    [d.pruned, DREAMS.pruned],
  ];
  return all.filter(([n]) => n > 0).map(([n, words]) => words(n));
}

function Pass({ dream, now, rowKey, onMap }: { dream: BotDreamInfo; now: number; rowKey: string; onMap: (key: string) => void }): JSX.Element {
  const [open, setOpen] = useState<string | null>(null);
  const done = changes(dream);
  return (
    <li className="flex flex-col gap-1.5 px-3.5 py-3 [&+&]:border-t [&+&]:border-divider" data-row-key={rowKey} data-testid="bot-dream">
      <div className="flex flex-wrap items-baseline gap-x-2.5">
        <span className="text-body font-medium text-ink tabular-nums">{whenAt(dream.at_ms, now)}</span>
        <span className="text-meta text-ink-2">{done.length === 0 ? DREAMS.quiet : done.join(" · ")}</span>
      </div>
      {dream.stopped && <span className="text-meta text-muted">{DREAMS.stopped}</span>}
      {dream.moved.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="section-label">{DREAMS.moved}</span>
          <ul className="flex flex-col gap-1" aria-label={DREAMS.moved} data-testid="bot-dream-moved">
            {dream.moved.map((m, i) => (
              <li key={`${m.verb}-${m.item?.key ?? i}`} className="flex items-baseline gap-2 text-meta">
                <span className="shrink-0 rounded-full bg-surface-2 px-2 text-label text-ink-2">{DREAMS.movedVerb[m.verb] ?? m.verb}</span>
                {m.item ? (
                  <button type="button" className="min-w-0 truncate rounded text-left text-ink-2 outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open === m.item.key} onClick={() => m.item && setOpen(open === m.item.key ? null : m.item.key)}>
                    {m.item.text}
                  </button>
                ) : (
                  <span className="text-muted">{DREAMS.movedGone}</span>
                )}
              </li>
            ))}
            {dream.moved_more > 0 && <li className="text-label text-muted">{DREAMS.movedMore(dream.moved_more)}</li>}
          </ul>
        </div>
      )}
      {dream.put_away.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="section-label">{DREAMS.putAway}</span>
          <ul className="flex flex-wrap gap-1.5" aria-label={DREAMS.putAway}>
            {dream.put_away.map((item) => (
              <li key={item.key}>
                <button type="button" className={"inline-flex h-7 max-w-[320px] items-center rounded-lg px-2.5 text-label text-ink-2 outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60 " + (open === item.key ? "bg-selected" : "bg-surface-2")} aria-expanded={open === item.key} onClick={() => setOpen(open === item.key ? null : item.key)}>
                  <span className="truncate">{item.text}</span>
                </button>
              </li>
            ))}
            {dream.put_away_more > 0 && <li className="self-center text-label text-muted">{DREAMS.putAwayMore(dream.put_away_more)}</li>}
          </ul>
        </div>
      )}
      {open && (
        <div className="rounded-xl bg-selected p-3">
          <MemoryDetail itemKey={open} now={now} onMap={onMap} />
        </div>
      )}
    </li>
  );
}

export default function DreamLog({ now, onMap }: { now: number; onMap: (key: string) => void }): JSX.Element {
  const [only, setOnly] = useState<"changes" | "all">("changes");
  const fetchPage = useCallback((request: PageRequest) => dreamLogPage(only === "changes", request), [only]);
  const list = useWindowedPages<BotDreamInfo>(`bot-dreams:${only}`, fetchPage, { pageSize: 20, keyOf: (d) => String(d.id) });
  const shown = usePagedState(list, "the upkeep log");
  return (
    <section className="flex flex-col gap-3" aria-label={DREAMS.title} data-testid="bot-dream-log">
      <p className="max-w-[90ch] text-meta text-muted">{DREAMS.lede}</p>
      <div className="flex flex-wrap items-center gap-2.5">
        <Segmented label={DREAMS.filter} value={only} onChange={setOnly} segments={[{ value: "changes", label: DREAMS.changesOnly }, { value: "all", label: DREAMS.allPasses }]} />
        <span className="text-meta text-muted">{DREAMS.notRecorded}</span>
      </div>
      <LoadingState
        state={shown.state}
        slow={shown.slow}
        what="the upkeep log"
        skeleton={<ListSkeleton label={DREAMS.title} rows={3} />}
        empty={
          <p className="rounded-[14px] bg-surface px-4 py-5 text-meta text-muted">{only === "changes" ? DREAMS.none : DREAMS.noneAtAll}</p>
        }
        onRetry={list.refresh}
      >
          <WindowedRows list={list} keyOf={(d) => String(d.id)} rowHeight={56} className="overflow-hidden rounded-[14px] bg-surface inset-ring-1 inset-ring-hairline/75" label={DREAMS.title} auto={false} render={(d, rowKey) => <Pass key={rowKey} rowKey={rowKey} dream={d} now={now} onMap={onMap} />} />
          {list.hasMore && (
            <button type="button" className="self-center rounded-lg px-3 py-1.5 text-meta font-medium text-accent-hi outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={list.loadMore} disabled={list.loadingMore}>
              {MEMORY.more(Math.max(0, (list.total ?? 0) - list.items.length - (list.skipped ?? 0)))}
            </button>
          )}
      </LoadingState>
    </section>
  );
}
