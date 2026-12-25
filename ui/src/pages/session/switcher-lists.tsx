/**
 * AJ-E1551 — the Overview's list of who works for the session: the rows
 * of the page's one shared read (`useSubagentRows`), the same the
 * Subagents tab draws, and the column's loading state (AJ-E1552's
 * LoadingState) while they're read: a skeleton at the list's final width.
 */
import { useMemo, type JSX, type ReactNode } from "react";
import { LoadingState } from "../../components/LoadingState";
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import { useLoadDeadline } from "../../lib/loading";
import { BASE, useSubagentRows, type SubagentsMeta } from "../subagents/useSubagentRows";
import type { SessionModel } from "./model";
import { useSessionSource } from "./useSubagents";
import { Bone } from "../../components/skeleton";

/** How many finished ones the folded list shows. */
const DONE_SHOWN = 8;
/** AJ-E3106 R5: the rows of what works listed here; more open the tab. */
const WORKING_SHOWN = 30;

export type SwitcherLists = {
  /** What works now, as the tab's tree has it, and how many in all. */
  working: SubagentRowInfo[];
  workingTotal: number;
  /** The subagents left running: no work, and no end on record. */
  left: SubagentRowInfo[];
  /** The started sessions waiting for the user. */
  waiting: SubagentRowInfo[];
  /** The ones that stopped partway, out of usage. */
  paused: SubagentRowInfo[];
  /** How many each of those three has in all, as the tab's headings say. */
  leftTotal: number;
  waitingTotal: number;
  pausedTotal: number;
  /** The latest that finished, and how many in all. */
  finished: SubagentRowInfo[];
  finishedTotal: number;
  summary: SubagentsMeta["summary"] | null;
  known: boolean;
  refresh: () => void;
};

/** The base read's rows by heading. */
function byHeading(rows: readonly SubagentRowInfo[]): Pick<SwitcherLists, "working" | "left" | "waiting" | "paused" | "finished"> {
  const out: Record<string, SubagentRowInfo[]> = { working: [], left: [], waiting: [], paused: [], finished: [] };
  let what = "finished";
  for (const row of rows) {
    if (row.section) what = row.section.what === "day" ? "finished" : row.section.what;
    // What finished is a plain list here: its latest, not the tree.
    else if (what !== "finished" || !row.context) out[what]?.push(row);
  }
  return { working: out.working!, left: out.left!, waiting: out.waiting!, paused: out.paused!, finished: out.finished! };
}

export function useSwitcherLists(model: SessionModel, visible: boolean): SwitcherLists {
  const source = useSessionSource(model.profileId, model.conversationId);
  const { list, rows, meta, known } = useSubagentRows(source, BASE, visible, model.live);
  const lists = useMemo(() => byHeading(rows), [rows]);
  const counts = meta?.summary ?? null;
  const all = counts ? counts.total + counts.sessions + counts.sessions_further : 0;
  const section = (what: string) => rows.find((row) => row.section?.what === what)?.section?.count ?? 0;
  return {
    working: lists.working.slice(0, WORKING_SHOWN),
    workingTotal: counts?.working ?? 0,
    left: lists.left.slice(0, WORKING_SHOWN),
    waiting: lists.waiting.slice(0, WORKING_SHOWN),
    paused: lists.paused.slice(0, WORKING_SHOWN),
    leftTotal: section("left"),
    waitingTotal: section("waiting"),
    pausedTotal: section("paused"),
    finished: lists.finished.slice(0, DONE_SHOWN),
    finishedTotal: section("finished"),
    summary: all > 0 ? counts : null,
    known: rows.length > 0 || (known && list.error === null),
    refresh: list.refresh,
  };
}

/** AJ-E1551: the tree's column while its list is read (AJ-E1552's one
 * loading state): the root and a few branch lines at the list's own width
 * and place, "Still loading…" when slow, Retry past its deadline. */
export function SwitcherLoading({ listed, round, onRetry, children }: { listed: boolean; round: number; onRetry: () => void; children: ReactNode }): JSX.Element {
  const what = "this session's subagents";
  const { slow, timedOut } = useLoadDeadline(!listed, what, { round });
  const skeleton = (
    <output aria-label={`Reading ${what}`} className="flex max-h-40 min-h-0 flex-col gap-2 p-1.5 @xl:max-h-none @xl:p-0 @xl:pr-1" data-testid="switcher-skeleton">
      <Bone className="h-9 rounded-lg" />
      {[0, 1, 2].map((n) => (
        <Bone key={n} className="ml-[25px] h-7 rounded-md" />
      ))}
    </output>
  );
  return (
    <LoadingState state={listed ? "ready" : timedOut ? "error" : "loading"} slow={slow} what={what} skeleton={skeleton} empty={null} onRetry={onRetry}>
      {children}
    </LoadingState>
  );
}
