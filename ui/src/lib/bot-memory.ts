/**
 * AJ-E3819's UI part — memory from the conversation: Forget asks first
 * (the forget sheet, with FORGET_AND_BACKUPS word for word), Edit puts the
 * words back in the box, Undo forgets what was just kept. The Bot page's
 * "What Bot remembers" tab reads the list (lazily, when it opens).
 */
import { sharedRead, useSharedReadState } from "./shared-read";
import { botForget, botMemories, type BotMemoriesInfo } from "./ipc/bot";
import { memorySummary, type BotMemorySummaryInfo } from "./ipc/bot-memory-screen";
import { refreshPaged } from "./paged";
import { MEMORY_CHANGED, botState, openBot, setDraft } from "./bot-store";
import { errorText } from "./bridge";
import type { BotMemoryInfo } from "../types/generated/BotMemoryInfo";
import type { BotTurnInfo } from "../types/generated/BotTurnInfo";

/** The event the forget sheet listens for. */
export const FORGET_EVENT = "aij:bot-forget";
/** The event that says the memory list changed (defined in bot-store). */
export { MEMORY_CHANGED };

/** Asks to forget `memory` (the sheet confirms). */
export function askForget(memory: BotMemoryInfo): void {
  window.dispatchEvent(new CustomEvent<BotMemoryInfo>(FORGET_EVENT, { detail: memory }));
}

/** The words that said it, back in the box to change. */
export function editMemory(memory: BotMemoryInfo): void {
  const words = memory.slot === "alias" && memory.about ? `Remember: call ${memory.about} ${memory.text}` : memory.slot === "focus" && memory.about ? `Remember: ${memory.about} matters most` : `Remember: ${memory.text}`;
  if (botState().mode === "closed") openBot();
  setDraft(words);
}

/** 0.5.10, Correct (§9): a memory Bot keeps is set right in the user's
 * own words, a new note that wins over what Bot learned (Bot's evidence
 * is never edited); the box starts from Bot's sentence. */
export function correctMemory(text: string): void {
  if (botState().mode === "closed") openBot();
  setDraft(`Remember: ${text}`);
}

const undone = new Set<string>();

/** Whether the memory a turn kept was undone. */
export function wasUndone(key: string): boolean {
  return undone.has(key);
}

/** Undo: forgets what was just kept. */
export async function undoMemory(turn: BotTurnInfo): Promise<void> {
  if (!turn.memory) return;
  await botForget(turn.memory.key);
  undone.add(turn.memory.key);
  window.dispatchEvent(new Event(MEMORY_CHANGED));
}

/** Forgets a memory (the sheet's button). */
export async function forgetMemory(key: string): Promise<void> {
  await botForget(key);
  undone.add(key);
  window.dispatchEvent(new Event(MEMORY_CHANGED));
}

/** AJ-E1548 #1: one read of the list for every view of it (the tab's
 * count, the side card, the list), read again once when it changes
 * (Remember, Forget, Undo), so a count never disagrees with its list. */
const MEMORIES = sharedRead(botMemories, "Bot's memory");
/** 0.5.6: the memory screen's counts (its tiers, sources and the tab's
 * count), one read for all, read again with the list when it changes. */
const SUMMARY = sharedRead(memorySummary, "Bot's memory");
/** The memory screen's list keys start with this (read again on a change). */
export const MEMORY_LIST = "bot-memory:";
if (typeof window !== "undefined")
  window.addEventListener(MEMORY_CHANGED, () => {
    void MEMORIES.refresh();
    void SUMMARY.refresh();
    refreshPaged(MEMORY_LIST);
  });

/** The memory screen's counts. */
export function useMemorySummary(): BotMemorySummaryInfo | null {
  return useSharedReadState(SUMMARY).data ?? null;
}

/** The counts with their read's state and Retry (the tier tiles). */
export function useMemorySummaryRead(): ReturnType<typeof useSharedReadState<BotMemorySummaryInfo>> {
  return useSharedReadState(SUMMARY);
}

/** What the memory screen's list shows with no filter: every tier, not
 * what was put away (the tab's count, so it never disagrees with it). */
export function keptCount(summary: BotMemorySummaryInfo | null): number | null {
  return summary === null ? null : summary.short + summary.mid + summary.long;
}

/** The list, read when a view wants it, again when it changes. */
export function useMemories(): { info: BotMemoriesInfo | null; error: string | null } {
  const { data, state } = useSharedReadState(MEMORIES);
  const failure = state === "error" ? MEMORIES.failure() : undefined;
  return { info: data ?? null, error: failure === undefined ? null : errorText(failure) };
}
