/**
 * AJ-E1554 R2 and R6: what an App's header counts, from the rows the rail
 * already holds (the cached sessions and their relation counts: instant,
 * no new scan). Each count keeps the items it counts, so a click on it
 * opens exactly those, by id, and the number can't disagree with them.
 */
import type { RailItem } from "./rail-items";
import { atWork } from "./rail-state-words";
import { nestRows } from "./rail-tree";
import { workingWords } from "./subagents";
import { workingFor, type WorkingFor } from "./working-for";

type CountKind = "working" | "needs" | "review" | "subagents";

export interface HeadCount {
  kind: CountKind;
  /** The items it counts (for subagents, the rows something works for). */
  items: RailItem[];
  /** The number shown (for subagents, those rows' numbers together). */
  n: number;
  /** For subagents: what works for those rows. */
  works?: WorkingFor;
}

/** An App's counts, non-zero only, in the header's order: working, needs
 * you (what Needs you counts here), done to review, what works for its
 * rows: the sum of its top-level rows' numbers (`worksOf`, as the rows ask
 * it). A session under the one that started it is in that row's number
 * already. */
export function headCounts(items: readonly RailItem[], needItems: readonly RailItem[] = [], worksOf: (item: RailItem) => WorkingFor = workingFor): HeadCount[] {
  const needs = new Set(needItems.map((item) => item.key));
  const working = items.filter((item) => atWork(item.state) && !needs.has(item.key));
  const review = items.filter((item) => item.state === "done_review" && !needs.has(item.key));
  const works: WorkingFor = { subagents: 0, sessions: 0 };
  const helped = nestRows(items).flatMap(({ item, parent }) => {
    const { subagents, sessions } = parent ? { subagents: 0, sessions: 0 } : worksOf(item);
    works.subagents += subagents;
    works.sessions += sessions;
    return subagents + sessions > 0 ? [item] : [];
  });
  const all: HeadCount[] = [
    { kind: "working", items: working, n: working.length },
    { kind: "needs", items: [...needItems], n: needItems.length },
    { kind: "review", items: review, n: review.length },
    { kind: "subagents", items: helped, n: works.subagents + works.sessions, works },
  ];
  return all.filter((count) => count.n > 0);
}

/** A rail item's id, as the rail selects it. */
export function idOf(item: RailItem): string | null {
  return item.session?.id ?? item.conversation?.id ?? null;
}

/** The one a count's click opens: the next of its items after the one open
 * now, the first when none of them is (each click, the next). */
export function nextOf(items: readonly RailItem[], selectedId: string | null): RailItem | null {
  if (items.length === 0) return null;
  const at = items.findIndex((item) => idOf(item) === selectedId);
  return items[(at + 1) % items.length] ?? null;
}

/** What a count says, for its tooltip and its name. */
export function countWords(count: HeadCount): string {
  const { n, kind, items, works = { subagents: n, sessions: 0 } } = count;
  const each = items.length === 1 ? "opens it" : "each click opens the next";
  const words: Record<CountKind, string> = {
    working: `${n} working here: ${each}`,
    needs: `${n} here ${n === 1 ? "needs" : "need"} you: ${each}`,
    review: `${n} done, to review: ${each}`,
    subagents: `${workingWords(works, items.length)}. ${items.length === 1 ? "Opens its Subagents tab" : "Each click opens the next one's Subagents tab"}`,
  };
  return words[kind];
}
