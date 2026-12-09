/**
 * 0.5.6 — what the user told Bot, as the memory screen's list shows it
 * (the preview and its gallery build their lists from it; no backend
 * here, so the gallery's Node side can import it).
 */
import type { BotMemoryInfo } from "../types/generated/BotMemoryInfo";
import type { BotMemoryItemInfo } from "../types/generated/BotMemoryItemInfo";

export function toldItem(memory: BotMemoryInfo): BotMemoryItemInfo {
  return { key: memory.key, source: "told", kind: "memory", text: memory.text, tier: "long", away_ms: null, at_ms: memory.at_ms, used_ms: null, uses: memory.used, memory, noticed_key: null, why: null, permanent: true, kept: [] };
}
