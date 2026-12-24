/**
 * AJ-E1520 — what works for a session, counted in one set of words
 * wherever it is said: its Subagents tab, its Overview, its page's header
 * and the rail.
 */
import type { SubagentsSummaryInfo } from "../types/generated/SubagentsSummaryInfo";

const plural = (n: number, one: string, many: string) => `${n.toLocaleString()} ${n === 1 ? one : many}`;

/** `1 subagent working`, `3 subagents working` (I-08). */
function subagentsRunning(count: number): string {
  return `${plural(count, "subagent", "subagents")} working`;
}

/** "3 working now · 374 subagents · 1 session it started": what each
 * number counts, zeros left out. `works`: the first part says what works
 * now (the tab draws it strong). `they`: several sessions started them (a
 * project). */
export function countParts(summary: Pick<SubagentsSummaryInfo, "working" | "total" | "sessions" | "sessions_further">, they = false): { words: string; works: boolean }[] {
  const { working, total, sessions, sessions_further: further } = summary;
  const started = they ? "they started" : "it started";
  return [
    working > 0 ? { words: `${working.toLocaleString()} working now`, works: true } : null,
    total > 0 ? { words: plural(total, "subagent", "subagents"), works: false } : null,
    sessions > 0 ? { words: `${plural(sessions, "session", "sessions")} ${started}`, works: false } : null,
    further > 0 ? { words: `${further.toLocaleString()} more those started`, works: false } : null,
  ].filter((part): part is { words: string; works: boolean } => part !== null);
}

/** The same, on one line. */
export function countWords(summary: Parameters<typeof countParts>[0], they = false): string {
  return countParts(summary, they)
    .map((part) => part.words)
    .join(" · ");
}

/** A rail row's number in words: what works for the session now (nothing
 * said when nothing does). `rows`: a group's, over so many of its rows. */
export function workingWords({ subagents, sessions }: { subagents: number; sessions: number }, rows = 1): string {
  if (subagents + sessions === 0) return "";
  const where = rows > 1 ? ` in ${rows.toLocaleString()} sessions` : "";
  if (sessions === 0) return subagentsRunning(subagents) + where;
  const by = rows > 1 ? "they started" : "it started";
  const parts = [plural(sessions, `session ${by}`, `sessions ${by}`), subagents > 0 ? plural(subagents, "subagent", "subagents") : null].filter(Boolean);
  return `${(subagents + sessions).toLocaleString()} working now${where}: ${parts.join(", ")}`;
}
