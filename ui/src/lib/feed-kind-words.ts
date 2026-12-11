/**
 * AJ-E3870 (0.5.8, the maintainer: "this is not a bot report") — words for
 * feed things that had none: Bot's own report, and any kind without a
 * line of its own, said by its kind and subject. No feed row ever reads
 * "Something changed.".
 */
import type { FeedItemInfo } from "./ipc/feed";

/** AJ-E3870: Bot's report in one line: its first sentence, or what it
 * holds ("Bot's report: 2 need you"), never a generic line. */
export function reportWords(item: FeedItemInfo): string {
  const report = item.report;
  const lead = report?.sentences[0]?.text.trim();
  if (lead) return `Bot's report: ${lead}`;
  const needs = report?.needs.length ?? 0;
  if (needs > 0) return `Bot's report: ${needs} ${needs === 1 ? "needs" : "need"} you`;
  return report?.state === "refused" ? "Bot's report didn't check out; the window's summary is shown" : "Bot's report on your sessions";
}

/** A change with no words of its own, said by its kind and subject
 * ("Update: AI Juggler 0.5.9"), never "Something changed.". */
export function namedChange(item: FeedItemInfo): string {
  const kind = item.kind.replaceAll("_", " ");
  const named = `${kind.charAt(0).toUpperCase()}${kind.slice(1)}`;
  return item.subject ? `${named}: ${item.subject}` : named;
}
