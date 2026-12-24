/**
 * The session page's notes under its header: its worktree and git state,
 * whether it's parked, and — when it started any — one quiet line to who
 * works for it, which opens the Subagents tab (AJ-E1520). The line's
 * counts are the tab's own, from the page's one read
 * (`useHeardSubagentCounts`), in the tab's words (`lib/subagents`).
 */
import type { JSX } from "react";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { showTab } from "../pages/PageShell";
import { useHeardSubagentCounts, type SubagentCounts } from "../pages/session/useSubagents";
import { countWords } from "../lib/subagents";
import { ParkCard } from "./ParkCard";
import { WorktreeGit } from "./WorktreeGit";

export function SessionNotes({ session, live, now }: { session: InstanceInfo; live: boolean; now: number }): JSX.Element {
  const subagents = useHeardSubagentCounts(session.account_id, session.conversation_id);
  return (
    <div className="flex flex-col gap-1 text-label text-muted">
      <WorktreeGit sessionId={session.id} live={live} />
      <ParkCard session={session} now={now} />
      {subagents && countWords(subagents) && <SubagentsLine counts={subagents} />}
    </div>
  );
}

/** D-48 on another app's session page (0.3.4: it had none): the same
 * line, inline in the header's facts, from the page's own read. */
export function ConversationSubagents({ accountId, conversationId }: { accountId: string; conversationId: string }): JSX.Element | null {
  const counts = useHeardSubagentCounts(accountId, conversationId);
  return counts && countWords(counts) ? <SubagentsLine counts={counts} inline /> : null;
}

function SubagentsLine({ counts, inline = false }: { counts: SubagentCounts; inline?: boolean }): JSX.Element {
  const words = countWords(counts);
  const Line = inline ? "span" : "p";
  return (
    <Line className={inline ? "inline-flex items-center gap-1 text-label text-muted" : "flex flex-wrap items-baseline gap-x-1"} data-testid="session-subagents-line">
      <span className="min-w-0 text-balance">{words}</span>
      <button
        type="button"
        data-testid="session-subagents-open"
        aria-label={`Open its subagents: ${words}`}
        onClick={() => showTab("subagents")}
        className="min-h-6 shrink-0 whitespace-nowrap rounded px-0.5 text-muted outline-none hover:bg-surface-3 hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
      >
        <span aria-hidden="true">› </span>Subagents
      </button>
    </Line>
  );
}
