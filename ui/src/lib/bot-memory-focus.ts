/**
 * AJ-E3832 G9: the memory a chip asked What Bot remembers to show. Set
 * just before the tab opens, read once when the list mounts.
 */
import { expandBot } from "./bot-store";

let pending: string | null = null;

/** Asks the memories list to show this memory (its key). */
export function focusMemory(key: string | null): void {
  pending = key;
}

/** The memory to show, once. */
export function takeMemoryFocus(): string | null {
  const key = pending;
  pending = null;
  return key;
}

/** AJ-E3819 R2: the Bot page on What Bot remembers, the one place Bot's
 * memory is seen, edited and forgotten (Settings › AI links here). */
export function openBotMemories(): void {
  expandBot();
  window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0);
}
