/**
 * 0.5.6 — the Bot memory screen's words, in one place (the screen, its
 * tests and the gallery read them).
 */
import type { MemorySource, MemoryTier } from "../../../lib/ipc/bot-memory-screen";
import { THIS_MACHINE_IN_TEXT } from "../../../lib/machine-words";

export const MEMORY = {
  lede: "What Bot keeps, where each item came from, why it’s kept and when it was last used. Facts about your sessions and usage are read fresh for each question, never stored.",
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
  sources: "Where it came from",
  all: "All",
  told: "Told",
  noticed: "Noticed",
  asked: "Asked",
  facts: "Facts and rules",
  find: "Find in memory",
  newest: "Newest use first",
  more: (left: number) => `Show ${Math.min(20, left)} more · ${left} left`,
  empty: "Nothing yet. Say “Remember: shop matters most” in the conversation; what Bot notices and learns shows here too.",
  noneHere: "Nothing here.",
  noneFound: (words: string) => `Nothing in memory holds “${words}”.`,
  close: "Close",
  cameFrom: "Where it came from",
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
  forgetAllHelp: "Clears what you told Bot and what it noticed. Your conversation, sessions, tasks and watches stay.",
  forgetAllAsk: "Forget everything Bot keeps?",
  forgetAllFacts: (told: number, noticed: number) => `${told} things you told Bot and ${noticed} it noticed go, with their links in its map. This can’t be undone.`,
  forgetAllDone: (n: number) => (n === 1 ? "Forgot 1 memory." : `Forgot ${n} memories.`),
  learning: (on: boolean) => `Learning from what you do: ${on ? "on" : "off"}`,
  learningWhere: "(switch below, in What Bot noticed)",
  privacy: `On ${THIS_MACHINE_IN_TEXT} only · never synced, never sent`,
} as const;

const TIER_WORDS: Record<Exclude<MemoryTier, "away">, string> = { short: MEMORY.short, mid: MEMORY.mid, long: MEMORY.long };

const SOURCE_WORDS: Record<MemorySource, string> = { told: "You said", noticed: "Bot noticed", asked: "You asked", facts: "Fact" };

/** A tier's name ("Short-term"); "" for one this screen doesn't know. */
export function tierWords(tier: string): string {
  return tier === "short" || tier === "mid" || tier === "long" ? TIER_WORDS[tier] : "";
}

/** Where an item came from, in words ("You said"). */
export function sourceWords(source: string): string {
  return source === "told" || source === "noticed" || source === "asked" || source === "facts" ? SOURCE_WORDS[source] : "";
}

/** "used 5 times", "used once", "not used yet". */
export function usesWords(uses: number): string {
  return uses === 0 ? "not used yet" : uses === 1 ? "used once" : `used ${uses} times`;
}

/** A map link's kind, as a node's kind reads ("Session", "Project"). */
export const KIND_WORDS: Record<string, string> = {
  session: "Session",
  project: "Project",
  app: "App",
  profile: "Profile",
  account: "Account",
  pool: "Pool",
  task: "Task",
  memory: "Memory",
  turn_summary: "Question",
  topic: "Topic",
  conversation: "Conversation",
  user: "You",
  fact: "Fact",
  rule: "Rule",
  question: "Question",
  preference: "Preference",
  behaviour: "Habit",
};

/** The upkeep log's words. */
export const DREAMS = {
  title: "Upkeep",
  lede: "About once an hour Bot tidies its memory: what you keep using moves up a tier, what you don’t steps down or is put away, and duplicates are merged. What you told Bot is never changed, merged or put away.",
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
  folded: (n: number) => `${n} questions folded into their topic`,
  merged: (n: number) => `${n} duplicates merged`,
  proposed: (n: number) => `${n} marked as probably the same`,
  pruned: (n: number) => `${n} weak links dropped`,
  putAway: "Put away in this pass",
  putAwayMore: (n: number) => `and ${n} more`,
  notRecorded: "Which items moved up, stepped down or were merged isn’t recorded, only how many.",
} as const;
