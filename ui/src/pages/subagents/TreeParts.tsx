/**
 * What a row of the tree shows, the same wherever it is listed (the
 * Subagents tab, a project's, the Overview's narrow list): its kind's
 * mark and tag ("Main agent", "Subagent", "Session"), its name, its state
 * and the lines that say who started whom.
 */
import type { JSX } from "react";
import { IconSessions, IconSubtasks } from "../../components/icons";
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import { sessionWorks } from "../../lib/session-standing";
import { kindWords, sessionLook, sessionName, statusOf, titleOf, type StateLook } from "./words";

export type Kind = "main" | "agent" | "session";

const KIND_WORDS: Record<Kind, string> = { main: "Main agent", agent: "Subagent", session: "Session" };
const KIND_HINTS: Record<Kind, string> = {
  main: "The session itself: it starts the subagents and sessions below",
  agent: "Works inside the session that started it",
  session: "A session of its own, with its own page",
};

/** A subagent's or a session's row, in the words every place uses. */
export type RowFacts = { kind: Kind; name: string; look: StateLook; works: boolean; type: string | null };

export function factsOf(row: SubagentRowInfo): RowFacts | null {
  if (row.agent) return { kind: "agent", name: titleOf(row.agent), look: statusOf(row.agent.status), works: row.agent.status === "running", type: kindWords(row.agent.kind) };
  if (!row.session) return null;
  return { kind: "session", name: sessionName(row.session), look: sessionLook(row.session), works: sessionWorks(row.session), type: null };
}

/** Its kind's mark, in the live colour while it works. */
export function KindMark({ kind, works, size = 14 }: { kind: Kind; works: boolean; size?: number }): JSX.Element {
  const Icon = kind === "agent" ? IconSubtasks : IconSessions;
  return <Icon aria-hidden="true" width={size} height={size} className={"shrink-0 " + (works ? "text-live" : "text-muted")} />;
}

/** Its tag: the type its tool names for a subagent ("Frontend worker"),
 * else its kind ("Subagent", "Session", "Main agent"). */
export function KindTag({ kind, type = null }: { kind: Kind; type?: string | null }): JSX.Element {
  return (
    <span className="shrink-0 rounded-md bg-surface-2 px-1.5 py-px text-label text-muted" title={type ? `A subagent of type ${type}. ${KIND_HINTS[kind]}` : KIND_HINTS[kind]} data-testid="row-kind">
      {type ?? KIND_WORDS[kind]}
    </span>
  );
}

/** Its state; `narrow`: a row with little room, whose hint then says the
 * state's word too. */
export function StateWords({ look, testId = "row-state", narrow = false }: { look: Pick<StateLook, "word" | "mark" | "text" | "icon" | "hint">; testId?: string; narrow?: boolean }): JSX.Element {
  const Icon = look.icon;
  return (
    <span className={"inline-flex min-w-0 max-w-full items-center gap-1.5 whitespace-nowrap text-label font-medium " + look.text} title={narrow && !look.hint.startsWith(look.word) ? `${look.word}. ${look.hint}` : look.hint} data-testid={testId}>
      <Icon aria-hidden="true" width={11} height={11} className={"shrink-0 " + look.mark} />
      <span className="truncate">{look.word}</span>
    </span>
  );
}

/** The lines before a row: one column a level, an elbow to the row at
 * `at` px from its top; `long` where a row has no fold arrow, so names on
 * one level start together. */
export function Elbows({ guides, last, at, long = false }: { guides: readonly boolean[]; last: boolean; at: number; long?: boolean }): JSX.Element {
  return (
    <span aria-hidden="true" className="-mb-px flex shrink-0 self-stretch" data-testid="row-elbows" data-levels={guides.length + 1}>
      {guides.map((down, level) => (
        <span key={level} className={"w-[18px] " + (down ? "ml-2 -mr-2 border-l border-faint" : "")} />
      ))}
      <span className={`relative ml-2 ${long ? "w-[34px]" : "w-[14px]"}`}>
        <span className="absolute left-0 right-1 top-0 rounded-bl-md border-b border-l border-faint" style={{ height: at }} />
        {!last && <span className="absolute bottom-0 left-0 border-l border-faint" style={{ top: Math.max(0, at - 6) }} />}
      </span>
    </span>
  );
}
