/**
 * ADR-0042 §10.1 — a Bot report's words: its head ("Morning report"), the
 * code-written needs lines, the status line's headline, its folded parts,
 * the reactions and the gap line. D-168: nothing says how or whether
 * anything was tested; "Written by AI", "This is wrong" and "Checked
 * against N records" describe the post itself.
 */
import type { BotReportInfo } from "../types/generated/BotReportInfo";
import type { NeedLine } from "../types/generated/NeedLine";

/** "9:00 AM", in the user's clock. */
export function clockWords(ms: number): string {
  return new Date(ms).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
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

export const REPORT = {
  bot: "Bot",
  ai: "AI",
  checked: "checked",
  records: (n: number) => (n === 1 ? "1 record" : `${n} records`),
  writtenBy: (model: string | null | undefined) => (model ? `Written by AI with ${model}` : "Written by AI"),
  ownSummary: "Summed up by AI Juggler from the records",
  checkedAgainst: (n: number) => `Checked against ${n === 1 ? "1 record" : `${n} records`}`,
  wrong: "This is wrong",
  wrongSaid: "Marked wrong · Undo",
  useful: "Useful",
  notUseful: "Not useful",
  less: "Less like this",
  pin: "Pin",
  pinned: "Pinned",
  statusLabel: "How this report was made",
  cite: (n: number, name: string) => `Open ${name} (${n})`,
  gap: (at: number) => `No report for ${clockWords(at)}`,
  gapAll: "what happened is under All",
  stillWorking: (n: number) => (n === 1 ? "1 session still working" : `${n} sessions still working`),
} as const;
