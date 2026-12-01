/**
 * AJ-E3704 — the words of the journal gaps' items (`feed-words` and
 * `feed-story` read them): a runway crossing (W4, W5), a day's usage
 * (W10) and what a session left when it ended (S12). Only what was
 * measured is said: an estimate says "about", an unknown count says
 * nothing (never "0 files").
 */
import { tokenWords } from "./quotaWindow";
import type { FeedItemInfo } from "./ipc/feed";
import type { Part } from "./feed-words";
import type { FeedFactsInfo } from "../types/generated/FeedFactsInfo";
import type { FeedUsageDayInfo } from "../types/generated/FeedUsageDayInfo";

const DAY_MS = 86_400_000;
const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

/** A day as a usage line names it: "Yesterday", else its weekday and
 * date ("Mon, Nov 24"). */
export function dayWords(dayMs: number, now: number): string {
  const today = new Date(now);
  today.setHours(0, 0, 0, 0);
  if (dayMs >= today.getTime()) return "Today";
  if (dayMs >= today.getTime() - DAY_MS) return "Yesterday";
  return new Date(dayMs).toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" });
}

/** W10: a day's usage after its day: the new tokens (the value), then
 * where they went, the busiest project and the fullest window an
 * Account reached ("1.4M new tokens" · " across 3 accounts and 18
 * sessions. web-app was the busiest."). */
export function usageDayWords(day: FeedUsageDayInfo): { tokens: string; rest: string } {
  const where = ` across ${count(day.accounts, "account", "accounts")} and ${count(day.sessions, "session", "sessions")}.`;
  const busiest = day.busiest ? ` ${day.busiest} was the busiest.` : "";
  const top = day.top ? ` ${day.top.account} reached ${day.top.used}% of its ${day.top.window} window.` : "";
  return { tokens: `${tokenWords(day.tokens)} new tokens`, rest: `${where}${busiest}${top}` };
}

/** S12: what a session left when it ended, from its ending's facts:
 * "It changed 5 files; 3 are not committed." */
export function endFactsWords(facts: Pick<FeedFactsInfo, "dirty_files" | "edited_files">): string | null {
  const edited = facts.edited_files ?? 0;
  const dirty = facts.dirty_files ?? 0;
  const left = `${dirty === 1 ? "is" : "are"} not committed`;
  if (edited > 0 && dirty > 0) return `It changed ${count(edited, "file", "files")}; ${dirty} ${left}.`;
  if (edited > 0) return `It changed ${count(edited, "file", "files")}.`;
  if (dirty > 0) return `${count(dirty, "file", "files")} ${left}.`;
  return null;
}

/** [`endFactsWords`] as a sentence that follows another ("." first). */
export function endAfter(facts: Pick<FeedFactsInfo, "dirty_files" | "edited_files">): string {
  const end = endFactsWords(facts);
  return end ? `. ${end}` : "";
}

/** A runway crossing or a day's usage as the feed's sentence (after its
 * author); `null` for any other kind. */
export function gapSentence(item: FeedItemInfo): Part[] | null {
  const { facts } = item;
  const window = facts.window ? `its ${facts.window} window` : "its usage window";
  if (item.kind === "runway") {
    if (facts.phase === "out" || facts.meter === 0) return [{ text: `ran out of ${window}.` }];
    if (facts.meter === null) return [{ text: `ran low on ${window}.` }];
    return [{ text: `dropped to ${facts.estimate ? "about " : ""}` }, { text: `${facts.meter}%`, strong: true }, { text: ` of ${window}.` }];
  }
  if (item.kind !== "usage_day") return null;
  const day = facts.usage_day;
  if (!day) return [{ text: "Usage was recorded that day." }];
  const told = usageDayWords(day);
  return [{ text: `${dayWords(day.day_ms, Date.now())}: ` }, { text: told.tokens, strong: true }, { text: told.rest }];
}
