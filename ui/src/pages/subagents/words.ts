/**
 * AJ-E1520 (0.3) — the Subagents views' words: a status as an icon and a
 * word (never colour alone), a type and a model in plain words, times
 * and token counts in a few characters.
 */
import type { ComponentType, SVGProps } from "react";
import { IconStateFailed, IconStateFinished, IconStateQuota, IconStateRunning, IconStateStopped, IconStateStuck, IconStateUnknown, IconStateWaiting } from "../../components/icons";
import { IconPause } from "../../components/icons-controls";
import { formatDuration } from "../../components/indicator";
import { compactCount } from "../../lib/compact";
import type { SubagentInfo } from "../../lib/ipc/subagents";
import type { RailItem } from "../../lib/rail-items";
import type { SubagentSectionInfo } from "../../types/generated/SubagentSectionInfo";
import { rowState } from "../../components/row/SessionRow";
import { railItemOf, sessionWorks, standingWord } from "../../lib/session-standing";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";

type Icon = ComponentType<SVGProps<SVGSVGElement>>;

/** How a state looks: a word and a glyph, never colour alone. The hues
 * are few (D-117): what works in the live colour, what finished in green,
 * only a failure in red, a session waiting on you in amber on its glyph. */
export type StateLook = { word: string; mark: string; text: string; icon: Icon; hint: string };

export const STATUS: Record<string, StateLook> = {
  running: { word: "Working", mark: "text-live", text: "text-live", icon: IconStateRunning, hint: "Still working: nothing in its records says it ended." },
  left: { word: "Left running", mark: "text-muted", text: "text-muted", icon: IconStateStuck, hint: "Nothing from it for more than 12 hours, and its records don't say it ended." },
  done: { word: "Done", mark: "text-success", text: "text-success", icon: IconStateFinished, hint: "It finished." },
  failed: { word: "Failed", mark: "text-danger", text: "text-danger", icon: IconStateFailed, hint: "It ended with an error." },
  stopped: { word: "Stopped", mark: "text-muted", text: "text-muted", icon: IconStateStopped, hint: "It was stopped before it finished." },
  unknown: { word: "Unknown", mark: "text-muted", text: "text-muted", icon: IconStateUnknown, hint: "Its records don't say how it ended (its session has ended)." },
};

/** The tree's headings, in the tab, the Overview and a project's page. */
export const HEADINGS: Record<string, string> = { working: "Working now", left: "Left running", waiting: "Waiting for you", paused: "Paused", finished: "Finished" };

/** What needs you, by the rail's need: its glyph and what to do. */
const NEEDS: Record<string, { icon: Icon; hint: string }> = {
  asks: { icon: IconStateWaiting, hint: "It waits for you: open it to answer." },
  limit: { icon: IconStateQuota, hint: "Its account is out of usage: open it to carry on elsewhere or wait." },
  resume: { icon: IconStateQuota, hint: "Its limit has reset: open it to carry on." },
  stuck: { icon: IconStateStuck, hint: "Nothing has come from it for a while: open it to look." },
};

/** One nothing waits on now: paused, done, or open and quiet. */
function calmLook(session: StartedSessionInfo, item: RailItem | null, word: string): StateLook {
  if (session.standing === "paused") return { word, mark: "text-muted", text: "text-muted", icon: IconPause, hint: `${word}. It stopped partway and can carry on after the reset.` };
  if (item?.need === "review") return { word, mark: "text-success", text: "text-muted", icon: IconStateFinished, hint: item.still?.hint ?? "It finished something you haven't looked at yet." };
  return { word, mark: "text-muted", text: "text-muted", icon: IconStateStopped, hint: item?.still?.hint ?? (session.live ? "It is open, with no turn running now." : "It isn't running now.") };
}

/** A session's, in its rail row's words and level (`lib/session-standing`). */
export function sessionLook(session: StartedSessionInfo, now: number = Date.now()): StateLook {
  if (session.account_id === null && !session.live) return { ...STATUS.unknown!, hint: "It isn't in this computer's list of conversations yet." };
  const item = railItemOf(session);
  const { word, level } = item ? rowState(item, now) : { word: standingWord(session), level: session.standing === "waiting" ? 2 : 0 };
  if (sessionWorks(session)) return { ...STATUS.running!, word, hint: item?.state === "working_background" && item.still ? item.still.hint : "It is working now." };
  if (level === 3) return { ...STATUS.failed!, word, hint: "It stopped with an error: open it to see why." };
  if (level === 2) return { word, mark: "text-warning", text: "text-ink-2", ...(NEEDS[item?.need ?? "asks"] ?? NEEDS.asks!) };
  if (item?.snoozed) return { word, mark: "text-muted", text: "text-muted", icon: (NEEDS[item.snoozed] ?? NEEDS.asks!).icon, hint: "You snoozed it: it still waits, and no count has it until the snooze ends." };
  return calmLook(session, item, word);
}

/** What a session is called: its rail row's name. */
export function sessionName(session: StartedSessionInfo): string {
  return railItemOf(session)?.title || session.title || "A session";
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

/** A model in a word or two: `claude-opus-4-1-20250805` → "Opus 4.1" (any
 * family, by its name in the id), `gpt-5-codex` → "GPT-5 Codex"; anything else as it is. */
export function modelWords(model: string | null): string | null {
  if (!model) return null;
  const claude = /^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{8})?$/.exec(model);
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
