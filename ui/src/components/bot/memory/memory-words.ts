/**
 * 0.5.6, 0.5.10 — the Bot memory screen's words, in one place (the
 * screen, its tests and the gallery read them). A kind's and a sort's
 * words are the registry's (`MEMORY_REGISTRY`): kinds are data.
 */
import type { MemoryTier } from "../../../lib/ipc/bot-memory-screen";
import { THIS_MACHINE_IN_TEXT } from "../../../lib/machine-words";
import { MEMORY_REGISTRY } from "../../../types/generated/memoryRegistry";

export const MEMORY = {
  lede: "What Bot keeps about your work, as it says it: what keeps happening, what holds, what you told it. Each shows how many times it happened and when, where it came from, and when Bot last used it. Your sessions’ and usage’s live state is read fresh for each question, never stored.",
  views: "Show memory as",
  viewList: "List",
  viewMap: "Map",
  viewDreams: "Upkeep",
  tiers: "Tiers",
  now: "Now",
  nowTitle: "This question",
  nowHelp: "The screen you’re on and what matches your words, read fresh each time. Never stored.",
  short: "Short-term",
  shortHelp: "New, not reused yet",
  mid: "Mid-term",
  midHelp: "Reused, so kept longer",
  long: "Long-term",
  longHelp: "Kept until you forget it",
  away: "Put away",
  permanent: "Permanent",
  permanentHelp: "You told Bot this. It stays until you change or forget it.",
  awayHelp: "Unused for a while: kept, left out of answers",
  allTiers: "Show every tier",
  sorts: "What kind of memory",
  all: "All",
  list: "What Bot keeps",
  find: "Find in memory",
  newest: "By what it’s about, newest use first",
  subjects: "What it’s about",
  subjectsHelp: "Pick one to see only its memories.",
  allSubjects: "Everything",
  subjectsNone: "Nothing yet.",
  subjectsMore: "Show more",
  subjectGone: "no longer in AI Juggler",
  events: (n: number) => (n === 1 ? "from 1 event" : `from ${n} events`),
  correct: "Correct",
  correctAs: (text: string) => `Remember: ${text}`,
  openThing: "Open",
  openAs: (word: string, name: string) => `Open ${word} ${name}`,
  forgetItemAsk: "Forget this memory?",
  forgetAsk: (text: string) => `Forget “${text}”? Bot learns it again only if it keeps happening.`,
  more: (left: number) => `Show ${Math.min(20, left)} more · ${left} left`,
  empty: "Nothing yet. Say “Remember: shop matters most” in the conversation; what Bot notices and learns shows here too.",
  noneHere: "Nothing here. Try another kind of memory or every tier.",
  noneFound: (words: string) => `Nothing in memory holds “${words}”.`,
  close: "Close",
  cameFrom: "Where it came from",
  evidence: "What it rests on",
  evidenceNone: "Nothing dated: it holds as a fact.",
  evidenceGone: "its record is no longer kept",
  evidenceMore: (n: number) => `and ${n} earlier`,
  whyKept: "Why it’s kept",
  howItMoves: "Its tier",
  usedIn: "When Bot used it",
  notUsed: "Not used in an answer yet.",
  earlier: (n: number) => `and ${n} earlier`,
  versions: "Older versions",
  connected: "Connected to",
  connectedNone: "Not linked to anything yet.",
  connectedMore: (n: number) => `${n} more links. Open it on the map to see them.`,
  onMap: "Open on the map",
  cleared: "a question you cleared",
  edit: "Edit",
  forget: "Forget",
  watches: (n: number) => `All your watches · ${n}`,
  watchesHelp: "Set here or on the Watches page. They aren’t part of Bot’s memory, and stay when you clear the conversation.",
  forgetAll: "Forget everything",
  forgetAllHelp: "Clears what you told Bot and what it noticed. Your conversation, sessions, tasks and watches stay, and so does what you set for reports and the feed.",
  forgetAllAsk: "Forget everything Bot keeps?",
  forgetAllFacts: (told: number, noticed: number) => `${told} things you told Bot and ${noticed} it noticed go, with their links in its map. This can’t be undone.`,
  forgetAllDone: (n: number) => (n === 1 ? "Forgot 1 memory." : `Forgot ${n} memories.`),
  learning: (on: boolean) => `Learning from what you do: ${on ? "on" : "off"}`,
  learningWhere: "(switch below, in What Bot noticed)",
  privacy: `On ${THIS_MACHINE_IN_TEXT} only · never synced, never sent`,
} as const;

const TIER_WORDS: Record<Exclude<MemoryTier, "away">, string> = { short: MEMORY.short, mid: MEMORY.mid, long: MEMORY.long };

/** A tier's name ("Short-term"); "" for one this screen doesn't know. */
export function tierWords(tier: string): string {
  return tier === "short" || tier === "mid" || tier === "long" ? TIER_WORDS[tier] : "";
}

/** "used 5 times", "used once", "not used yet". */
export function usesWords(uses: number): string {
  return uses === 0 ? "not used yet" : uses === 1 ? "used once" : `used ${uses} times`;
}

/** A node kind's word, as the registry says it ("Session", "Habit");
 * a kind it doesn't know: none. */
export function kindWord(kind: string): string {
  return MEMORY_REGISTRY.kinds.find((k) => k.name === kind)?.word ?? "";
}

/** The upkeep log's words. */
export const DREAMS = {
  title: "Upkeep",
  lede: "About once an hour Bot tidies its memory: what happened is counted into its patterns, old events are rolled up into them, Bot’s own ideas are checked against what keeps happening, what you keep using moves up a tier and what you don’t steps down or is put away. What you told Bot is never changed, merged or put away.",
  changesOnly: "Only passes that changed something",
  allPasses: "Every pass",
  filter: "Which passes",
  none: "No upkeep has changed anything yet.",
  noneAtAll: "Upkeep hasn’t run yet. It runs two minutes after AI Juggler starts, then hourly.",
  quiet: "Nothing changed.",
  stopped: "Stopped early for a question; the next pass carries on.",
  promoted: (n: number) => `${n} moved up a tier`,
  decayed: (n: number) => `${n} stepped down`,
  archived: (n: number) => `${n} put away`,
  folded: (n: number) => (n === 1 ? "1 question folded into its topic" : `${n} questions folded into their topic`),
  merged: (n: number) => (n === 1 ? "1 duplicate merged" : `${n} duplicates merged`),
  proposed: (n: number) => `${n} marked as probably the same`,
  pruned: (n: number) => (n === 1 ? "1 weak link dropped" : `${n} weak links dropped`),
  events: (n: number) => (n === 1 ? "1 thing that happened counted" : `${n} things that happened counted`),
  rolledUp: (n: number) => (n === 1 ? "1 old event rolled up into its pattern" : `${n} old events rolled up into their patterns`),
  shaped: (n: number) => (n === 1 ? "1 pattern’s usual day and time worked out" : `${n} patterns’ usual day and time worked out`),
  confirmed: (n: number) => `${n} of Bot’s ideas confirmed by what kept happening`,
  contradicted: (n: number) => `${n} of Bot’s ideas put away: what happened since disagrees`,
  retired: (n: number) => `${n} of Bot’s ideas retired: what they rested on is gone`,
  reflected: (n: number) => (n === 1 ? "Bot noticed 1 new thing" : `Bot noticed ${n} new things`),
  reflectedDropped: (n: number) => `${n} left out: a name or number didn’t match what it cites`,
  moved: "What moved",
  movedVerb: { rolled_up: "Rolled up", promoted: "Confirmed", contradicted: "Put away", retired: "Retired" } as Record<string, string>,
  movedGone: "forgotten since",
  movedMore: (n: number) => `and ${n} more`,
  putAway: "Put away in this pass",
  putAwayMore: (n: number) => `and ${n} more`,
  notRecorded: "Each pass names up to 5 patterns and ideas it moved. Tier steps and merges are counted only.",
} as const;
