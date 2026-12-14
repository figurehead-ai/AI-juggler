/**
 * 0.5.6, 0.5.10 (Bot memory v2 §9) — the Bot memory screen's commands:
 * the tiles and sort filters (one grouped count), a page of what Bot keeps
 * (grouped by what it is about; by tier, sort, subject and words), a page
 * of those subjects (the side column), one memory opened or forgotten,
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
import type { BotMemoryChipInfo } from "../../types/generated/BotMemoryChipInfo";
import type { BotMemoryDetailInfo } from "../../types/generated/BotMemoryDetailInfo";
import { toldItem } from "../bot-memory-items";
import type { BotMemoryItemInfo } from "../../types/generated/BotMemoryItemInfo";
import type { BotMemoryMapInfo } from "../../types/generated/BotMemoryMapInfo";
import type { BotMemorySubjectInfo } from "../../types/generated/BotMemorySubjectInfo";
import type { BotMemorySummaryInfo } from "../../types/generated/BotMemorySummaryInfo";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";
import { MEMORY_REGISTRY } from "../../types/generated/memoryRegistry";

export type { BotDreamInfo, BotForgotAllInfo, BotMemoryChipInfo, BotMemoryDetailInfo, BotMemoryItemInfo, BotMemoryMapInfo, BotMemorySubjectInfo, BotMemorySummaryInfo };

/** A tier the list filters by (`away`: put away by the upkeep). */
export type MemoryTier = "short" | "mid" | "long" | "away";

/** The list's filter: a tier, a sort's code (the registry's, or
 * `reflection`), a subject's key, the words a memory holds. */
export interface MemoryFilter {
  tier: MemoryTier | null;
  sort: string | null;
  subject: string | null;
  words: string;
}

const EMPTY_MAP: BotMemoryMapInfo = { focus: "", nodes: [], edges: [], more: 0, ready: true };

function previewItems(): BotMemoryItemInfo[] {
  const seam = window.__AIJ_BOT__ ?? {};
  return seam.memoryItems ?? (seam.memories?.items ?? []).map(toldItem);
}

function matches(item: BotMemoryItemInfo, filter: MemoryFilter, subject = true): boolean {
  const tier = filter.tier === "away" ? item.away_ms !== null : item.away_ms === null && (filter.tier === null || item.tier === filter.tier);
  const words = filter.words.trim().toLowerCase();
  const hay = `${item.text} ${item.subject.name}`.toLowerCase();
  return tier && (filter.sort === null || item.sort === filter.sort) && (!subject || filter.subject === null || item.subject.key === filter.subject) && (words === "" || words.split(/\s+/).every((w) => hay.includes(w)));
}

/** The preview's rows in the list's order: by subject, newest use first. */
function ordered(items: BotMemoryItemInfo[]): BotMemoryItemInfo[] {
  const rank = (i: BotMemoryItemInfo) => Math.max(i.used_ms ?? i.at_ms, i.at_ms);
  return [...items].sort((a, b) => (a.subject.key === b.subject.key ? rank(b) - rank(a) : a.subject.key < b.subject.key ? -1 : 1));
}

export async function memorySummary(): Promise<BotMemorySummaryInfo> {
  if (!hasLiveBackend()) {
    const seam = window.__AIJ_BOT__ ?? {};
    const items = previewItems().filter((i) => i.away_ms === null);
    const of = (pick: (i: BotMemoryItemInfo) => boolean) => items.filter(pick).length;
    const codes = [...MEMORY_REGISTRY.sorts.map((s) => s.sort as string), "reflection"];
    return {
      short: of((i) => i.tier === "short"),
      mid: of((i) => i.tier === "mid"),
      long: of((i) => i.tier === "long"),
      away: previewItems().length - items.length,
      sorts: codes.map((sort) => ({ sort, word: items.find((i) => i.sort === sort)?.sort_word ?? "", count: of((i) => i.sort === sort) })).filter((s) => s.count > 0),
      told: of((i) => i.memory !== null),
      noticed: of((i) => i.noticed_key !== null),
      questions: seam.memories?.questions ?? (seam.turns ?? []).length,
      watches: seam.memories?.watches ?? 0,
      learning: true,
      forget_and_backups: seam.memories?.forget_and_backups ?? "",
    };
  }
  return call("bot_memory_summary");
}

const orNull = (words: string) => (words.trim() === "" ? null : words.trim());

export async function memoryPage(filter: MemoryFilter, page: PageRequest): Promise<Page<BotMemoryItemInfo>> {
  if (!hasLiveBackend()) return pageOf(ordered(previewItems().filter((i) => matches(i, filter))), page);
  return call("bot_memory_page", { tier: filter.tier, sort: filter.sort, subject: filter.subject, words: orNull(filter.words), page });
}

/** A page of what the filtered memories are about, most first (the
 * subject filter itself left out: the column picks it). */
export async function memorySubjects(filter: MemoryFilter, page: PageRequest): Promise<Page<BotMemorySubjectInfo>> {
  if (!hasLiveBackend()) {
    const by = new Map<string, BotMemorySubjectInfo>();
    for (const item of previewItems().filter((i) => matches(i, filter, false))) {
      const was = by.get(item.subject.key);
      by.set(item.subject.key, { subject: item.subject, rows: (was?.rows ?? 0) + 1 });
    }
    return pageOf([...by.values()].sort((a, b) => b.rows - a.rows || (a.subject.key < b.subject.key ? -1 : 1)), page);
  }
  return call("bot_memory_subjects", { tier: filter.tier, sort: filter.sort, words: orNull(filter.words), page });
}

/** One memory opened (`key`: its node key, or a memory's own key from a
 * door in the conversation). `null`: it is gone. */
export async function memoryDetail(key: string): Promise<BotMemoryDetailInfo | null> {
  if (!hasLiveBackend()) {
    const item = previewItems().find((i) => i.key === key || i.memory?.key === key);
    if (!item) return null;
    const seam = window.__AIJ_BOT__ ?? {};
    const known = seam.memoryDetails?.[item.key];
    if (known) return known;
    const why = item.permanent ? "You asked Bot to remember it. Kept until you forget it." : "Bot keeps it while it’s useful.";
    const moves = item.permanent ? "In long-term. Permanent: you told Bot this, so it stays as it is until you change or forget it." : "In short-term. It moves to mid-term after 3 uses (0 so far).";
    return { item, from: null, from_words: item.from_words, why_kept: why, moves, evidence: [], evidence_more: 0, uses: [], uses_more: 0, versions: [], map: seam.memoryMap ?? { ...EMPTY_MAP, focus: item.key } };
  }
  return call("bot_memory_detail", { key });
}

/** The map around `focus` ("": the first memory of the list). */
export async function worldNeighbourhood(focus: string, hops: number, perHop: number): Promise<BotMemoryMapInfo> {
  if (!hasLiveBackend()) return window.__AIJ_BOT__?.memoryMap ?? EMPTY_MAP;
  return call("bot_world_neighbourhood", { focus, hops, perHop });
}

/** A pass changed something (the preview's filter; the backend's own). */
function changed(d: BotDreamInfo): boolean {
  return d.promoted + d.decayed + d.archived + d.folded + d.merged + d.proposed + d.pruned + d.events + d.rolled_up + d.shaped + d.confirmed + d.contradicted + d.retired + d.reflected + d.moved.length > 0;
}

export async function dreamLogPage(changes: boolean, page: PageRequest): Promise<Page<BotDreamInfo>> {
  if (!hasLiveBackend()) return pageOf((window.__AIJ_BOT__?.dreams ?? []).filter((d) => !changes || changed(d)), page);
  return call("bot_dream_log_page", { changes, page });
}

/** Forgets one memory Bot keeps (not one the user told it: those go
 * through their own sheet). */
export async function memoryForgetItem(key: string): Promise<void> {
  if (!hasLiveBackend()) {
    const seam = window.__AIJ_BOT__ ?? {};
    seam.memoryItems = previewItems().filter((i) => i.key !== key);
    (seam.calls ??= []).push(["bot_memory_forget_item", { key }]);
    return;
  }
  await call("bot_memory_forget_item", { key });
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
