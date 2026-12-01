/**
 * AJ-E3401 R1 — the typed parts of a turn the tools' apps draw beside
 * its words: a plan or task list as a checklist ("Plan · 3 of 7 done"),
 * a subagent as a small card (its kind, its task, its state, and a way
 * to the Subagents tab, which stays the full list), the thinking the
 * tool kept in words behind "Show thinking", the pictures a run's calls
 * got back, and what a turn cost in tokens. Calm (D-117): muted words,
 * no colour unless a state needs it, nothing that moves.
 */
import { useState, type JSX } from "react";
import type { PlanInfo } from "../../types/generated/PlanInfo";
import type { TurnBlockInfo, TurnCallInfo } from "../../lib/ipc/conversations";
import type { TurnUsageInfo } from "../../types/generated/TurnUsageInfo";
import { showTab } from "../PageShell";
import { ConversationImage } from "./ConversationImage";

/** A plan or task list: its items, done ticked, the current one marked. */
function PlanCard({ plan }: { plan: PlanInfo }): JSX.Element {
  const done = plan.items.filter((item) => item.done).length;
  const total = plan.items.length + plan.hidden;
  return (
    <div className="flex w-full max-w-[560px] flex-col gap-1.5 rounded-xl border border-hairline bg-surface-2/60 px-3.5 py-2.5" data-testid="plan-card">
      <p className="text-meta font-semibold text-ink">
        Plan <span className="font-normal text-muted">· {done} of {total} done</span>
      </p>
      {plan.explanation && <p className="text-meta text-ink-2">{plan.explanation}</p>}
      <ul className="flex flex-col gap-1">
        {plan.items.map((item, index) => (
          <li key={index} className="flex items-baseline gap-2 text-meta leading-[1.5]" data-state={item.done ? "done" : item.doing ? "doing" : "todo"}>
            <span aria-hidden="true" className={"w-3.5 shrink-0 text-center " + (item.done ? "text-success" : item.doing ? "text-ink" : "text-muted")}>
              {item.done ? "✓" : item.doing ? "▸" : "○"}
            </span>
            <span className={item.done ? "text-muted line-through decoration-hairline" : item.doing ? "font-medium text-ink" : "text-ink-2"}>{item.text}</span>
            <span className="sr-only">{item.done ? "(done)" : item.doing ? "(in progress)" : "(to do)"}</span>
          </li>
        ))}
        {plan.hidden > 0 && <li className="text-label text-muted">{plan.hidden} more</li>}
      </ul>
    </div>
  );
}

/** The tools whose call starts a subagent. */
const SUBAGENT_TOOLS = new Set(["Task", "Agent", "spawn_agent", "spawn_subagent", "task"]);

/** Whether a call starts a subagent. */
function isSubagentCall(call: TurnCallInfo): boolean {
  return SUBAGENT_TOOLS.has(call.tool) || (call.subagent_type !== null && call.subagent_type !== undefined);
}

/** A subagent the run started: its kind, its task, its state. */
function SubagentCard({ call }: { call: TurnCallInfo }): JSX.Element {
  const state = !call.done ? "Working" : call.failed ? "✕ Failed" : "Done";
  return (
    <div className="flex w-full max-w-[560px] flex-wrap items-baseline gap-x-3 gap-y-1 rounded-xl border border-hairline bg-surface-2/60 px-3.5 py-2" data-testid="subagent-card">
      <span className="text-meta font-semibold text-ink">{call.subagent_type ?? "Subagent"}</span>
      <span className="min-w-0 flex-1 truncate text-meta text-ink-2">{call.description ?? call.line}</span>
      <span className={"text-label " + (call.failed ? "text-ink-2" : "text-muted")}>{state}</span>
      <button type="button" onClick={() => showTab("subagents")} className="text-label font-medium text-muted underline decoration-hairline underline-offset-2 outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="subagent-card-open">
        See in Subagents
      </button>
    </div>
  );
}

/** The thinking a run kept in words, behind "Show thinking". */
export function Thinking({ thoughts }: { thoughts: string[] }): JSX.Element | null {
  const [open, setOpen] = useState(false);
  if (thoughts.length === 0) return null;
  return (
    <li className="flex flex-col gap-1" data-testid="thinking">
      <button type="button" aria-expanded={open} onClick={() => setOpen((now) => !now)} className="w-fit text-label font-medium text-muted outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="thinking-toggle" data-find-reveal>
        {open ? "Hide thinking" : "Show thinking"}
      </button>
      {open &&
        thoughts.map((thought, index) => (
          <p key={index} className="whitespace-pre-wrap break-words text-meta italic leading-[1.5] text-ink-2" data-testid="thought" data-find>
            {thought}
          </p>
        ))}
    </li>
  );
}

/** What a run's calls added beside its line: their pictures, plans and
 * subagents (the latest plan only: it is the list as it stands). */
export function RunParts({ block }: { block: TurnBlockInfo }): JSX.Element | null {
  const images = block.calls.flatMap((call) => call.images ?? []);
  const plan = [...block.calls].reverse().find((call) => call.plan)?.plan ?? null;
  const agents = block.calls.filter(isSubagentCall);
  if (images.length === 0 && !plan && agents.length === 0) return null;
  return (
    <div className="flex flex-col gap-2" data-testid="run-parts">
      {images.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {images.map((image) => (
            <ConversationImage key={`${image.line}:${image.nth}`} image={image} />
          ))}
        </div>
      )}
      {plan && <PlanCard plan={plan} />}
      {agents.map((call, index) => (
        <SubagentCard key={call.call_id ?? index} call={call} />
      ))}
    </div>
  );
}

/** "1.6k" for 1,600. */
function short(count: number): string {
  if (count < 1000) return String(count);
  if (count < 10_000) return `${(count / 1000).toFixed(1).replace(/\.0$/, "")}k`;
  if (count < 1_000_000) return `${Math.round(count / 1000)}k`;
  return `${(count / 1_000_000).toFixed(1).replace(/\.0$/, "")}M`;
}

/** A price in dollars from millionths ("$0.02", "<$0.01"). */
function dollars(micros: number): string {
  if (micros < 10_000) return "<$0.01";
  return `$${(micros / 1_000_000).toFixed(2)}`;
}

/** A turn's tokens and cost in words ("1.6k tokens · $0.02"), and the
 * breakdown for its title. */
function usageWords(usage: TurnUsageInfo): { words: string; detail: string } {
  const total = usage.input + usage.output + usage.cache_read + usage.cache_write;
  const cost = usage.cost_micros !== null ? ` · ${dollars(usage.cost_micros)}` : "";
  const detail = [
    `${usage.input.toLocaleString()} in`,
    `${usage.output.toLocaleString()} out`,
    usage.cache_read ? `${usage.cache_read.toLocaleString()} from the cache` : null,
    usage.cache_write ? `${usage.cache_write.toLocaleString()} cached` : null,
    usage.cost_micros !== null ? `${dollars(usage.cost_micros)} at list prices` : "not priced",
  ]
    .filter(Boolean)
    .join(" · ");
  return { words: `${short(total)} tokens${cost}`, detail };
}

export function TurnUsage({ usage }: { usage: TurnUsageInfo }): JSX.Element {
  const { words, detail } = usageWords(usage);
  return (
    <span className="text-label tabular-nums text-muted" title={detail} data-testid="turn-usage">
      {words}
      <span className="sr-only">: {detail}</span>
    </span>
  );
}
