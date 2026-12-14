/**
 * ADR-0042 §10.1 — a Bot report's words: its head ("Morning report"), the
 * code-written needs lines, the status line's headline, its folded parts,
 * the reactions and the gap line. D-168: nothing says how or whether
 * anything was tested; "This is wrong" and "Checked against N records"
 * describe the post itself. D-172: no "Written by AI" or "AI" label.
 */
import type { BotReportInfo } from "../types/generated/BotReportInfo";
import type { NeedLine } from "../types/generated/NeedLine";
import type { ReportNote } from "../types/generated/ReportNote";
import type { ReportProgress } from "../types/generated/ReportProgress";
import type { ReportVerdict } from "../types/generated/ReportVerdict";

/** "9:00 AM", in the user's clock. */
export function clockWords(ms: number): string {
  return new Date(ms).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
}

/** "3 PM", or "3:30 PM" off the hour, in the user's clock. */
function hourWords(ms: number): string {
  const at = new Date(ms);
  return at.toLocaleTimeString([], at.getMinutes() === 0 ? { hour: "numeric" } : { hour: "numeric", minute: "2-digit" });
}

/** "today", "yesterday", or "on Dec 3". */
function dayWords(ms: number, now: number): string {
  const midnight = (t: number) => {
    const d = new Date(t);
    return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  };
  const days = Math.round((midnight(now) - midnight(ms)) / 86_400_000);
  if (days === 0) return "today";
  if (days === 1) return "yesterday";
  return `on ${new Date(ms).toLocaleDateString([], { month: "short", day: "numeric" })}`;
}

/** Briefings §2: a briefing's window in the user's time with its day,
 * "From 3 PM to 8 PM today", "From 9 PM yesterday to 7 AM today". */
export function windowWords(report: Pick<BotReportInfo, "window_start_ms" | "window_end_ms">, now: number): string {
  const [from, to] = [dayWords(report.window_start_ms, now), dayWords(report.window_end_ms, now)];
  const start = hourWords(report.window_start_ms);
  const end = hourWords(report.window_end_ms);
  return from === to ? `From ${start} to ${end} ${to}` : `From ${start} ${from} to ${end} ${to}`;
}

/** Code's verdict on a group, as a briefing says it (`groups.rs`
 * `Verdict::words`). */
const VERDICT_WORDS: Record<ReportVerdict, string> = {
  waiting_on_you: "waiting on you",
  stuck: "stuck",
  moving: "moving",
  done: "done",
  quiet: "quiet",
};

export function verdictWords(verdict: ReportVerdict): string {
  return VERDICT_WORDS[verdict];
}

/** A measured figure (§5), "12 of 14 tasks" or "3 of 5 plan steps":
 * shown only when one was measured. */
export function progressWords(progress: Pick<ReportProgress, "done" | "total" | "source">): string {
  const of = progress.source.startsWith("plan:") ? "plan steps" : "tasks";
  return `${progress.done} of ${progress.total} ${progress.total === 1 ? of.replace(/s$/u, "") : of}`;
}

/** The post's title: a time of day's report by its part of the day. */
export function reportTitle(report: Pick<BotReportInfo, "trigger" | "window_end_ms">): string {
  if (report.trigger !== "scheduled") return report.trigger === "returned" ? "While you were away" : "Report";
  const hour = new Date(report.window_end_ms).getHours();
  if (hour < 12) return "Morning report";
  if (hour < 17) return "Afternoon report";
  return "Evening report";
}

/** A needs line's words after its name (code's, never Bot's). */
export function needWords(line: Pick<NeedLine, "key">): string {
  switch (line.key) {
    case "asks":
      return "asks you";
    case "failed":
      return "stopped with an error";
    case "limit":
      return "hit its limit";
    case "stuck":
      return "looks stuck";
    default:
      return "needs you";
  }
}

/** Why the report came now. */
export function whyNow(report: Pick<BotReportInfo, "trigger">): string {
  switch (report.trigger) {
    case "important":
      return "something needs you";
    case "progress":
      return "a lot got done";
    case "returned":
      return "you came back";
    default:
      return "your report time";
  }
}

/** D-196 (briefings §6, §12): a progress note under its report, said
 * of `name` (its project, or its session where a project has several):
 * "Asked shop-api's agent at 7:58 PM". A skip says why in code's plain
 * words ("its account is near its limit"); none says who started what. */
export function noteWords(note: Pick<ReportNote, "outcome" | "at_ms" | "why">, name: string): string {
  const asked = `Asked ${name}'s agent${note.at_ms == null ? "" : ` at ${clockWords(note.at_ms)}`}`;
  switch (note.outcome) {
    case "answered":
      return asked;
    case "worked":
      return `${asked}; it started working instead of answering`;
    case "late":
      return `${asked}; its answer comes in the next report`;
    default:
      return note.why ? `Didn't ask ${name}'s agent: ${note.why}` : `Didn't ask ${name}'s agent`;
  }
}

export const REPORT = {
  bot: "Bot",
  checked: "checked",
  records: (n: number) => (n === 1 ? "1 record" : `${n} records`),
  checkedAgainst: (n: number) => `Checked against ${n === 1 ? "1 record" : `${n} records`}`,
  wrong: "This is wrong",
  wrongSaid: "Marked wrong · Undo",
  useful: "Useful",
  notUseful: "Not useful",
  less: "Less like this",
  pin: "Pin",
  pinned: "Pinned",
  statusLabel: "How this report was made",
  /** The chip shows the number, so its name starts with it (WCAG 2.5.3, label in name). */
  cite: (n: number, name: string) => `${n}: open ${name}`,
  gap: (at: number) => `No report for ${clockWords(at)}`,
  gapAll: "what happened is under All",
  notesLabel: "Progress notes",
  /** 0.5.10: with the progress-note setting on, a working session isn't
   * interrupted: its note is asked once it's idle, in the next report. */
  stillWorking: (n: number, notesNext?: number | null) => {
    const base = n === 1 ? "1 session still working" : `${n} sessions still working`;
    const next = Math.min(notesNext ?? 0, n);
    if (next <= 0) return base;
    if (next === n) return `${base}; ${n === 1 ? "its note comes" : "their notes come"} in the next report`;
    return `${base}; ${next === 1 ? "1 note comes" : `${next} notes come`} in the next report`;
  },
} as const;
