/**
 * AJ-E1520 (0.3) — the Subagents views' words: a status as an icon and a
 * word (never colour alone), a type and a model in plain words, times
 * and token counts in a few characters.
 */
import type { ComponentType, SVGProps } from "react";
import { IconStateFailed, IconStateFinished, IconStateRunning, IconStateStopped, IconStateUnknown, IconStateWaiting } from "../../components/icons";
import { formatDuration } from "../../components/indicator";
import { compactCount } from "../../lib/compact";
import type { SubagentInfo } from "../../lib/ipc/subagents";
import type { SubagentSectionInfo } from "../../types/generated/SubagentSectionInfo";
import { sessionWorks, standingWord, type Stood } from "../../lib/session-standing";

type Icon = ComponentType<SVGProps<SVGSVGElement>>;

/** How a state looks: a word and a glyph, never colour alone. The hues
 * are few (D-117): what works in the live colour, what finished in green,
 * only a failure in red, a session waiting on you in amber on its glyph. */
export type StateLook = { word: string; mark: string; text: string; icon: Icon; hint: string };

export const STATUS: Record<string, StateLook> = {
  running: { word: "Working", mark: "text-live", text: "text-live", icon: IconStateRunning, hint: "Still working: nothing in its records says it ended." },
  done: { word: "Done", mark: "text-success", text: "text-success", icon: IconStateFinished, hint: "It finished." },
  failed: { word: "Failed", mark: "text-danger", text: "text-danger", icon: IconStateFailed, hint: "It ended with an error." },
  stopped: { word: "Stopped", mark: "text-muted", text: "text-muted", icon: IconStateStopped, hint: "It was stopped before it finished." },
  unknown: { word: "Unknown", mark: "text-muted", text: "text-muted", icon: IconStateUnknown, hint: "Its records don't say how it ended (its session has ended)." },
};

/** A session's, in the rail's words (`lib/session-standing`). */
export function sessionLook(session: Stood & { account_id?: string | null }): StateLook {
  const word = standingWord(session);
  if (session.account_id === null && !session.live) return { ...STATUS.unknown!, hint: "It isn't in this computer's list of conversations yet." };
  if (sessionWorks(session)) return { ...STATUS.running!, word, hint: "It is working now." };
  if (session.live && session.state === "asks_you") return { word, mark: "text-warning", text: "text-ink-2", icon: IconStateWaiting, hint: "It waits for you: open it to answer." };
  return { word, mark: "text-muted", text: "text-muted", icon: IconStateStopped, hint: session.live ? "It is open, with no turn running now." : "It isn't running now." };
}

export function statusOf(word: string): StateLook {
  return STATUS[word] ?? STATUS.unknown!;
}

/** A type in plain words: `general-purpose` → "General purpose". */
export function kindWords(kind: string | null): string | null {
  if (!kind) return null;
  const words = kind.replace(/[-_]+/g, " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** A model in a word or two: `claude-opus-4-1-20250805` → "Opus 4.1",
 * `gpt-5-codex` → "GPT-5 Codex"; anything else as it is. */
export function modelWords(model: string | null): string | null {
  if (!model) return null;
  const claude = /^claude-(opus|sonnet|haiku)-(\d+)(?:-(\d{1,2}))?(?:-\d{8})?$/.exec(model);
  if (claude) {
    const family = claude[1]!.charAt(0).toUpperCase() + claude[1]!.slice(1);
    return claude[3] ? `${family} ${claude[2]}.${claude[3]}` : `${family} ${claude[2]}`;
  }
  const gpt = /^gpt-([\d.]+)(?:-(.+))?$/.exec(model);
  if (gpt) return gpt[2] ? `GPT-${gpt[1]} ${gpt[2].charAt(0).toUpperCase()}${gpt[2].slice(1)}` : `GPT-${gpt[1]}`;
  return model;
}

/** A count in a few characters: "412k", "1.2M", "940". */
export function tokenWords(n: number | null): string {
  if (n === null) return "—";
  return compactCount(n, (value) => (value >= 10 ? 0 : 1));
}

/** How long it ran (or has run): "4m", "32s". */
export function timeWords(agent: Pick<SubagentInfo, "duration_ms">): string {
  return agent.duration_ms === null ? "—" : formatDuration(agent.duration_ms);
}

/** What a row is called: its task, else its type. */
export function titleOf(agent: Pick<SubagentInfo, "task" | "kind">): string {
  return agent.task ?? (agent.kind ? `A ${kindWords(agent.kind)?.toLowerCase()} subagent` : "A subagent");
}

/** What a day's row says of what finished on it: "11 done", "1 failed of
 * 2" (its failures apart: they are drawn in red), its sessions named. */
export function dayCounts({ count, sessions, done, failed }: Pick<SubagentSectionInfo, "count" | "sessions" | "done" | "failed">): { failed: string | null; rest: string } {
  const agents = count - sessions;
  const also = sessions > 0 ? `${sessions} ${sessions === 1 ? "session" : "sessions"}` : null;
  const said = agents === 0 ? null : failed > 0 ? `of ${agents}` : done === agents ? `${done} done` : `${done} of ${agents} done`;
  return { failed: failed > 0 ? `${failed} failed` : null, rest: [said, also].filter(Boolean).join(" · ") };
}

/** A share, 0–100, as words: "41%", "0.6%", "<0.1%". */
export function shareWords(pct: number): string {
  if (pct > 0 && pct < 0.1) return "<0.1%";
  return pct < 10 ? `${Math.round(pct * 10) / 10}%` : `${Math.round(pct)}%`;
}
