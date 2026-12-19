/**
 * 0.5.10 (Bot memory v2 §9) — the memory list's side column: what the
 * memories are about (an Account, a project, a session, You), most
 * memories first, each with how many it has under the list's other
 * filters; a page at a time ("Show more"). Picking one filters the list
 * to it; Everything clears it. Collapsible as every side column (its own
 * toggle, at its heading's left, ⌥⌘B, the slim edge; floated over a
 * narrow page).
 */
import { useCallback, type JSX } from "react";
import { useWindowedPages, type PageRequest } from "../../../lib/paged";
import { usePagedState } from "../../../lib/paged-state";
import { MEMORY_LIST } from "../../../lib/bot-memory";
import { memorySubjects, type BotMemorySubjectInfo, type MemoryFilter } from "../../../lib/ipc/bot-memory-screen";
import { LoadingState } from "../../LoadingState";
import { ListSkeleton } from "../../ListSkeleton";
import { MEMORY } from "./memory-words";
import { SidePanelToggle } from "../../SidePanelToggle";

const SUBJECTS_PAGE = 12;

const ROW = "flex h-8 w-full items-center gap-2 rounded-lg px-2 text-left text-meta outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60";

export function MemorySubjects({ filter, onPick }: { filter: MemoryFilter; onPick: (subject: string | null) => void }): JSX.Element {
  const key = `${MEMORY_LIST}subjects:${filter.tier ?? "-"}:${filter.sort ?? "-"}:${filter.words.trim()}`;
  const fetchPage = useCallback((request: PageRequest) => memorySubjects(filter, request), [filter]);
  const list = useWindowedPages<BotMemorySubjectInfo>(key, fetchPage, { pageSize: SUBJECTS_PAGE, keyOf: (s) => s.subject.key });
  const shown = usePagedState(list, "what Bot's memories are about");
  return (
    <nav className="flex flex-col gap-1" aria-label={MEMORY.subjects} data-testid="bot-memory-subjects">
      {/* In the side column, its toggle starts the heading's row. */}
      <span className="flex min-w-0 items-center gap-2 px-2">
        <SidePanelToggle />
        <span className="section-label">{MEMORY.subjects}</span>
      </span>
      <span className="px-2 pb-1 text-label text-muted">{MEMORY.subjectsHelp}</span>
      <button type="button" className={ROW + (filter.subject === null ? " bg-selected font-medium text-ink" : " text-ink-2")} aria-pressed={filter.subject === null} onClick={() => onPick(null)}>
        {MEMORY.allSubjects}
      </button>
      <LoadingState state={shown.state} slow={shown.slow} what="what Bot's memories are about" skeleton={<ListSkeleton label={MEMORY.subjects} rows={4} />} empty={<p className="px-2 text-meta text-muted">{MEMORY.subjectsNone}</p>} onRetry={list.refresh}>
        <ul className="flex flex-col gap-0.5">
          {list.items.map((s) => {
            const on = filter.subject === s.subject.key;
            return (
              <li key={s.subject.key}>
                <button type="button" className={ROW + (on ? " bg-selected" : "")} aria-pressed={on} onClick={() => onPick(on ? null : s.subject.key)} data-testid="bot-memory-subject">
                  {s.subject.word !== s.subject.name && <span className="shrink-0 text-muted">{s.subject.word}</span>}
                  <span className={"min-w-0 grow truncate " + (on ? "font-medium text-ink" : "text-ink-2")}>{s.subject.name}</span>
                  <span className="shrink-0 tabular-nums text-muted">{s.rows}</span>
                </button>
              </li>
            );
          })}
        </ul>
        {list.hasMore && (
          <button type="button" className="self-start rounded-lg px-2 py-1 text-meta font-medium text-accent-hi outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={list.loadMore} disabled={list.loadingMore} data-testid="bot-memory-subjects-more">
            {MEMORY.subjectsMore}
          </button>
        )}
      </LoadingState>
    </nav>
  );
}
