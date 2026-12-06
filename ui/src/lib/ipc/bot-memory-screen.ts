/**
 * 0.5.6 — the Bot memory screen's commands: the tiles (one count read),
 * a page of what Bot keeps (by tier, source and words), one item opened,
 * the map around a node (a few steps, never the whole graph), the upkeep
 * log a page at a time, and Forget everything.
 *
 * The preview and tests read the Bot seam (`window.__AIJ_BOT__`): its
 * `memories` (what the user told Bot) make the list, and `memoryItems`,
 * `memoryMap` and `dreams`, when set, the rest.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import { pageOf } from "../paged";
import type { BotDreamInfo } from "../../types/generated/BotDreamInfo";
import type { BotForgotAllInfo } from "../../types/generated/BotForgotAllInfo";
import type { BotMemoryDetailInfo } from "../../types/generated/BotMemoryDetailInfo";
import { toldItem } from "../bot-memory-items";
import type { BotMemoryItemInfo } from "../../types/generated/BotMemoryItemInfo";
import type { BotMemoryMapInfo } from "../../types/generated/BotMemoryMapInfo";
import type { BotMemorySummaryInfo } from "../../types/generated/BotMemorySummaryInfo";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";

export type { BotDreamInfo, BotForgotAllInfo, BotMemoryDetailInfo, BotMemoryItemInfo, BotMemoryMapInfo, BotMemorySummaryInfo };

/** A tier the list filters by (`away`: put away by the upkeep). */
export type MemoryTier = "short" | "mid" | "long" | "away";
/** Where an item came from. */
export type MemorySource = "told" | "noticed" | "asked" | "facts";

/** The list's filter. */
export interface MemoryFilter {
  tier: MemoryTier | null;
  source: MemorySource | null;
  words: string;
}

const EMPTY_MAP: BotMemoryMapInfo = { focus: "", nodes: [], edges: [], more: 0, ready: true };


function previewItems(): BotMemoryItemInfo[] {
  const seam = window.__AIJ_BOT__ ?? {};
  return seam.memoryItems ?? (seam.memories?.items ?? []).map(toldItem);
}

function matches(item: BotMemoryItemInfo, filter: MemoryFilter): boolean {
  const tier = filter.tier === "away" ? item.away_ms !== null : item.away_ms === null && (filter.tier === null || item.tier === filter.tier);
  const words = filter.words.trim().toLowerCase();
  return tier && (filter.source === null || item.source === filter.source) && (words === "" || item.text.toLowerCase().includes(words));
}

export async function memorySummary(): Promise<BotMemorySummaryInfo> {
  if (!hasLiveBackend()) {
    const seam = window.__AIJ_BOT__ ?? {};
    const items = previewItems().filter((i) => i.away_ms === null);
    const of = (pick: (i: BotMemoryItemInfo) => boolean) => items.filter(pick).length;
    return {
      short: of((i) => i.tier === "short"),
      mid: of((i) => i.tier === "mid"),
      long: of((i) => i.tier === "long"),
      away: previewItems().length - items.length,
      told: of((i) => i.source === "told"),
      noticed: of((i) => i.source === "noticed"),
      asked: of((i) => i.source === "asked"),
      facts: of((i) => i.source === "facts"),
      questions: seam.memories?.questions ?? (seam.turns ?? []).length,
      watches: seam.memories?.watches ?? 0,
      learning: true,
      forget_and_backups: seam.memories?.forget_and_backups ?? "",
    };
  }
  return call("bot_memory_summary");
}

export async function memoryPage(filter: MemoryFilter, page: PageRequest): Promise<Page<BotMemoryItemInfo>> {
  if (!hasLiveBackend()) return pageOf(previewItems().filter((i) => matches(i, filter)), page);
  const words = filter.words.trim();
  return call("bot_memory_page", { tier: filter.tier, origin: filter.source, words: words === "" ? null : words, page });
}

/** One item opened (`key`: its node key, or a memory's own key from a
 * door in the conversation). `null`: it is gone. */
export async function memoryDetail(key: string): Promise<BotMemoryDetailInfo | null> {
  if (!hasLiveBackend()) {
    const item = previewItems().find((i) => i.key === key || i.memory?.key === key);
    if (!item) return null;
    const why = item.source === "told" ? "You asked Bot to remember it. Kept until you forget it." : "Bot keeps it while it's useful.";
    return { item, from: null, from_words: "Your words in the conversation", why_kept: why, moves: "In long-term. Permanent: you told Bot this, so it stays as it is until you change or forget it.", uses: [], uses_more: 0, versions: [], map: window.__AIJ_BOT__?.memoryMap ?? { ...EMPTY_MAP, focus: item.key } };
  }
  return call("bot_memory_detail", { key });
}

/** The map around `focus` ("": the item Bot used last). */
export async function worldNeighbourhood(focus: string, hops: number, perHop: number): Promise<BotMemoryMapInfo> {
  if (!hasLiveBackend()) return window.__AIJ_BOT__?.memoryMap ?? EMPTY_MAP;
  return call("bot_world_neighbourhood", { focus, hops, perHop });
}

export async function dreamLogPage(changes: boolean, page: PageRequest): Promise<Page<BotDreamInfo>> {
  if (!hasLiveBackend()) {
    const dreams = (window.__AIJ_BOT__?.dreams ?? []).filter((d) => !changes || d.promoted + d.decayed + d.archived + d.folded + d.merged + d.proposed + d.pruned > 0);
    return pageOf(dreams, page);
  }
  return call("bot_dream_log_page", { changes, page });
}

/** Forget everything (the sheet asked first). */
export async function memoryForgetAll(): Promise<BotForgotAllInfo> {
  if (!hasLiveBackend()) {
    const seam = window.__AIJ_BOT__ ?? {};
    const told = seam.memories?.items.length ?? 0;
    if (seam.memories) seam.memories = { ...seam.memories, items: [] };
    seam.memoryItems = [];
    (seam.calls ??= []).push(["bot_memory_forget_all", null]);
    return { told, noticed: 0 };
  }
  return call("bot_memory_forget_all");
}
