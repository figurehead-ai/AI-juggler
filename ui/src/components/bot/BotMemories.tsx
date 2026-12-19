/**
 * 0.5.6 — What Bot remembers, a tab of the Bot page (ADR-0037 §9 as
 * amended by D-136; the approved 0.5.6 memory-screen mock): what Bot
 * keeps, by its world model's tiers (Now, short, mid, long, put away),
 * what kind of memory each is, and three ways to see it: the List (0.5.10:
 * memories, never things, grouped by what they are about, with that
 * column beside it, collapsible; 20 a page; a row opens with where it
 * came from, why it's kept, the dated events it rests on, its tier, its
 * uses, older versions and what it's connected to), the Map (the world model
 * around one node, a few steps at a time) and Upkeep (each tidying pass
 * and what it changed). The list is the map's text alternative. The Map
 * and Upkeep load only when chosen; this screen loads when the tab opens.
 * Facts about sessions and usage are never kept: Bot reads them fresh.
 */
import { takeMemoryFocus } from "../../lib/bot-memory-focus";
import { useState, type JSX, type ReactNode } from "react";
import { Segmented } from "../controls";
import { ListSkeleton } from "../ListSkeleton";
import { IconLock } from "./bot-icons";
import { BotNoticed } from "./BotNoticed";
import { MEMORY_CHANGED, useMemorySummaryRead } from "../../lib/bot-memory";
import { lazyNamed } from "../../lib/lazy";
import type { MemoryFilter } from "../../lib/ipc/bot-memory-screen";
import { MemoryTiles } from "./memory/MemoryTiles";
import { MemoryList } from "./memory/MemoryList";
import { MemoryFoot } from "./memory/MemoryFoot";
import { MemorySubjects } from "./memory/MemorySubjects";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelScope, useSideColumn } from "../SidePanelToggle";
import { DREAMS, MEMORY } from "./memory/memory-words";

const MemoryMap = lazyNamed(() => import("./memory/MemoryMap"), "default", false, () => <ListSkeleton label={MEMORY.viewMap} rows={6} />);
const DreamLog = lazyNamed(() => import("./memory/DreamLog"), "default", false, () => <ListSkeleton label={DREAMS.title} rows={3} />);

type View = "list" | "map" | "dreams";

const changed = () => window.dispatchEvent(new Event(MEMORY_CHANGED));

/** The list's room before its subjects' column folds to the slim edge. */
const SUBJECTS_FROM = 900;

/** The list with what its memories are about beside it (the side column:
 * hidden or shown by its own toggle, at its heading's left, ⌥⌘B or the
 * edge; a narrow page floats it over the list). */
function ListWithSubjects({ filter, setFilter, children }: { filter: MemoryFilter; setFilter: (next: MemoryFilter) => void; children: ReactNode }): JSX.Element {
  const [own, side] = useSideColumn("bot-memory", SUBJECTS_FROM);
  const subjects = <MemorySubjects filter={filter} onPick={(subject) => setFilter({ ...filter, subject })} />;
  return (
    <div ref={own} className={"relative grid items-start " + (side.collapsed ? "grid-cols-[minmax(0,1fr)_auto] gap-x-3" : "grid-cols-[minmax(0,1fr)_240px] gap-4")} data-testid="bot-memory-columns" data-side={side.collapsed ? "collapsed" : "shown"}>
      {children}
      {side.collapsed ? (
        <div className="sticky top-0 flex self-stretch">
          <SideEdge page="bot-memory" label={MEMORY.subjects} />
        </div>
      ) : (
        <aside id={SIDE_PANEL_ID("bot-memory")} className="sticky top-0 rounded-[14px] bg-surface p-2 inset-ring-1 inset-ring-hairline/75" aria-label={MEMORY.subjects} data-side-panel="bot-memory" data-testid="bot-memory-side">
          <SidePanelScope page="bot-memory">{subjects}</SidePanelScope>
        </aside>
      )}
      {side.collapsed && side.narrow && side.open && (
        <SideFloat page="bot-memory" label={MEMORY.subjects} className="right-[52px]">
          <div className="px-2">{subjects}</div>
        </SideFloat>
      )}
    </div>
  );
}

export function BotMemories(): JSX.Element {
  const counts = useMemorySummaryRead();
  const summary = counts.data ?? null;
  const [now] = useState(() => Date.now());
  const [door] = useState(takeMemoryFocus);
  const [view, setView] = useState<View>("list");
  const [filter, setFilter] = useState<MemoryFilter>({ tier: null, sort: null, subject: null, words: "" });
  const [mapFocus, setMapFocus] = useState("");
  const [forgot, setForgot] = useState<number | null>(null);
  const onMap = (key: string) => {
    setMapFocus(key);
    setView("map");
  };
  return (
    <div className="min-h-0 flex-1 overflow-y-auto pb-6" data-testid="bot-memories">
      <p className="mb-3 max-w-[90ch] text-meta text-muted">{MEMORY.lede}</p>
      <div className="mb-[18px] flex flex-wrap items-center gap-x-3 gap-y-1 rounded-xl bg-surface-2 px-3.5 py-2.5 text-meta text-ink-2">
        <IconLock width={15} height={15} aria-hidden="true" className="text-faint" />
        <span>{MEMORY.privacy}</span>
        {summary && (
          <span className="text-muted" data-testid="bot-memory-learning">
            {MEMORY.learning(summary.learning)} {MEMORY.learningWhere}
          </span>
        )}
      </div>
      <MemoryTiles summary={summary} state={counts.state} onRetry={counts.retry} tier={filter.tier} onTier={(tier) => setFilter({ ...filter, tier })} />
      <div className="mb-3 flex items-center">
        <Segmented
          label={MEMORY.views}
          value={view}
          onChange={setView}
          segments={[
            { value: "list", label: MEMORY.viewList },
            { value: "map", label: MEMORY.viewMap },
            { value: "dreams", label: MEMORY.viewDreams },
          ]}
          testId="bot-memory-view"
        />
      </div>
      {view === "list" ? (
        <div className="flex flex-col gap-5">
          <ListWithSubjects filter={filter} setFilter={setFilter}>
            <MemoryList filter={filter} setFilter={setFilter} summary={summary} now={now} door={door} onMap={onMap} onChanged={changed} />
          </ListWithSubjects>
          {/* ADR-0042: the learning switch, What Bot noticed, How Bot reports. */}
          <BotNoticed />
        </div>
      ) : view === "map" ? (
        <MemoryMap start={mapFocus} now={now} />
      ) : (
        <DreamLog now={now} onMap={onMap} />
      )}
      {summary && <MemoryFoot summary={summary} onForgot={setForgot} />}
      <p className="mt-3 text-meta text-muted empty:hidden" aria-live="polite" data-testid="bot-memory-forgot">
        {forgot === null ? "" : MEMORY.forgetAllDone(forgot)}
      </p>
    </div>
  );
}
