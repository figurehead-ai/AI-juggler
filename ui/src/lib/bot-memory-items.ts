/**
 * 0.5.6, 0.5.10 — what the user told Bot, as the memory screen's list
 * shows it: "You said", under You (the preview and its gallery build
 * their lists from it; no backend here, so the gallery's Node side can
 * import it).
 */
import type { BotMemoryChipInfo } from "../types/generated/BotMemoryChipInfo";
import type { BotRowInfo } from "../types/generated/BotRowInfo";
import type { BotMemoryInfo } from "../types/generated/BotMemoryInfo";
import type { BotMemoryItemInfo } from "../types/generated/BotMemoryItemInfo";
import { MEMORY_REGISTRY } from "../types/generated/memoryRegistry";

/** The user as a row's subject (the registry's self-named entity). */
export const YOU: BotMemoryChipInfo = { key: "user:me", kind: "user", word: "You", name: "You", row: null, id: "me", gone: false };

const SAID = MEMORY_REGISTRY.sorts.find((s) => s.sort === "note")?.word ?? "";

export function toldItem(memory: BotMemoryInfo): BotMemoryItemInfo {
  return { key: memory.key, sort: "note", sort_word: SAID, kind: "memory", text: memory.text, subject: YOU, chips: [], events: 0, from_words: "Your words in the conversation", tier: "long", away_ms: null, at_ms: memory.at_ms, used_ms: null, uses: memory.used, memory, noticed_key: null, why: null, permanent: true, forget_blocked: null };
}

/** The page a thing a memory names opens (its Bot row kind and id, as
 * Bot's own rows open theirs); `null`: it has none, or is gone. An
 * Account's page is keyed by its Account, the thing's id. */
export function chipRow(chip: BotMemoryChipInfo): BotRowInfo | null {
  if (chip.row === null || chip.gone) return null;
  return {
    kind: chip.row,
    id: chip.id,
    title: chip.name,
    name_hidden: false,
    state: null,
    at_ms: null,
    started_ms: null,
    provider: null,
    app_id: null,
    app_label: null,
    desktop: false,
    project: null,
    project_id: null,
    pool: null,
    pool_id: null,
    holder: null,
    files_changed: null,
    branch: null,
    used_percent: null,
    window: null,
    resets_at_ms: null,
    blocked_by: null,
    quote: null,
    then_state: null,
    gone: false,
    account_key: chip.id,
  };
}
