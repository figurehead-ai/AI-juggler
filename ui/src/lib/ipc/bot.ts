/**
 * D-136 — Bot's commands, as the window calls them: ask (writes only the
 * turn, on this Mac), a page of the one conversation, find in it, New
 * topic, clear, the clear sheet's counts, and "This is wrong".
 *
 * The preview and tests set `window.__AIJ_BOT__`: a page of turns, the
 * answers to give, the counts. With none, the conversation is empty and
 * an answer is "I don't know" (nothing is looked up in the preview).
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { BotAskInput } from "../../types/generated/BotAskInput";
import type { BotCountInfo } from "../../types/generated/BotCountInfo";
import type { BotFoundInfo } from "../../types/generated/BotFoundInfo";
import type { BotMemoriesInfo } from "../../types/generated/BotMemoriesInfo";
import type { BotDreamInfo } from "../../types/generated/BotDreamInfo";
import type { BotMemoryItemInfo } from "../../types/generated/BotMemoryItemInfo";
import type { BotMemoryMapInfo } from "../../types/generated/BotMemoryMapInfo";
import type { BotMemoryDetailInfo } from "../../types/generated/BotMemoryDetailInfo";
import { FORGET_AND_BACKUPS as FORGET_AND_BACKUPS_PREVIEW } from "../bot-words";
import type { BotPageInfo } from "../../types/generated/BotPageInfo";
import type { BotScope } from "../../types/generated/BotScope";
import type { BotTopicInfo } from "../../types/generated/BotTopicInfo";
import type { BotTopicUsageInfo } from "../../types/generated/BotTopicUsageInfo";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import type { BotStepLineInfo } from "../../types/generated/BotStepLineInfo";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";

export type { BotAskInput, BotCountInfo, BotFoundInfo, BotMemoriesInfo, BotPageInfo, BotTopicInfo, BotTopicUsageInfo, BotTurnInfo };

/** The preview's seam. */
export interface BotSeam {
  /** The conversation, newest first. */
  turns?: BotTurnInfo[];
  topics?: BotTopicInfo[];
  /** Answers by question (the preview's look-ups). */
  answers?: Record<string, Omit<BotTurnInfo, "id" | "cursor" | "at_ms" | "question">>;
  count?: BotCountInfo;
  /** The topic's totals (AJ-E3825). */
  usage?: BotTopicUsageInfo;
  memories?: BotMemoriesInfo;
  /** 0.5.6, the memory screen: every item (else `memories` as told
   * items), the map, the upkeep log. */
  memoryItems?: BotMemoryItemInfo[];
  memoryMap?: BotMemoryMapInfo;
  /** 0.5.10: memories opened, by key (else a plain detail of the row). */
  memoryDetails?: Record<string, BotMemoryDetailInfo>;
  dreams?: BotDreamInfo[];
  /** The chip the panel opens with (the preview's door). */
  scope?: BotScope;
  /** Calls made, for tests: `[command, args]`. */
  calls?: [string, unknown][];
  /** AJ-E3804 R3: hold each answer until `finish()` or Stop (the
   * thinking state, for the preview and tests). */
  hold?: boolean;
  /** Ends the held answer as answered. */
  finish?: () => void;
}

declare global {
  interface Window {
    __AIJ_BOT__?: BotSeam;
  }
}

function seam(): BotSeam {
  window.__AIJ_BOT__ ??= {};
  return window.__AIJ_BOT__;
}

function note(command: string, args: unknown): void {
  (seam().calls ??= []).push([command, args]);
}

const PREVIEW_PAGE = 20;

/** A preview turn as kept (newest first in the seam): `over` its answer. */
function keptTurn(input: BotAskInput, over: Partial<BotTurnInfo>): BotTurnInfo {
  const id = `t-${Date.now()}-${(seam().turns ?? []).length}`;
  const turn: BotTurnInfo = {
    lang: "en",
    outcome: "dont_know",
    scope: input.scope,
    rows: [],
    total: 0,
    tallies: [],
    unknown: null,
    shortcut: null,
    looked: { reach: "searched", scope: input.scope, memories: 0 },
    written: null,
    memory: null,
    used: [],
    live: true,
    redacted: false,
    flagged: false,
    ...over,
    id,
    cursor: id,
    at_ms: Date.now(),
    question: input.question,
  };
  seam().turns = [turn, ...(seam().turns ?? [])];
  return turn;
}

/** The held preview answer's Stop, by its ask's id. */
const held = new Map<string, () => void>();

/** Asks Bot; the turn as kept. `ask` is this ask's own id, for Stop
 * (AJ-E3804 R3). */
export async function botAsk(input: BotAskInput, ask?: string): Promise<BotTurnInfo> {
  if (!hasLiveBackend()) {
    note("bot_ask", input);
    if (seam().hold && ask) {
      const stopped = await new Promise<boolean>((resolve) => {
        held.set(ask, () => resolve(true));
        seam().finish = () => resolve(false);
      });
      held.delete(ask);
      seam().finish = undefined;
      if (stopped) return keptTurn(input, { outcome: "stopped", unknown: null, shortcut: null });
    }
    const preset = seam().answers?.[input.question];
    return keptTurn(input, preset ?? { outcome: "dont_know", unknown: "nothing_found", shortcut: "finished_today" });
  }
  return call("bot_ask", { input, ask: ask ?? null });
}

/** AJ-E3804 R3: stops the running ask `ask` (its engine's generation
 * ends); whether it was running. */
export async function botStop(ask: string): Promise<boolean> {
  if (!hasLiveBackend()) {
    note("bot_stop", ask);
    const stop = held.get(ask);
    stop?.();
    return stop !== undefined;
  }
  return call("bot_stop", { ask });
}

/** ADR-0040 §6.5: a run's steps, a page at a time (code-written lines,
 * never model text). The preview has none. */
export async function botRunSteps(run: string, page: PageRequest = { cursor: null, limit: null }): Promise<Page<BotStepLineInfo>> {
  if (!hasLiveBackend()) {
    note("bot_run_steps", run);
    return { items: [], next_cursor: null, total: 0 };
  }
  return call("bot_run_steps", { run, page });
}

/** A page of the conversation, newest first: before the turn whose
 * `cursor` is `before` (the oldest shown), or the newest. */
export async function botPage(before: string | null, limit = PREVIEW_PAGE): Promise<BotPageInfo> {
  if (!hasLiveBackend()) {
    const all = seam().turns ?? [];
    const at = before ? all.findIndex((t) => t.cursor === before) : -1;
    const start = at + 1;
    const turns = all.slice(start, start + limit);
    const more = start + limit < all.length;
    const low = more ? (turns.at(-1)?.at_ms ?? 0) : Number.NEGATIVE_INFINITY;
    const high = at >= 0 ? all[at]!.at_ms : Number.POSITIVE_INFINITY;
    const topics = (seam().topics ?? []).filter((t) => t.started_ms >= low && t.started_ms <= high);
    return { turns: { items: turns, next_cursor: more ? (turns.at(-1)?.cursor ?? null) : null, total: null }, topics };
  }
  return call("bot_page", { page: { cursor: before, limit } });
}

/** The turns holding `words`, oldest first. */
export async function botFind(words: string): Promise<BotFoundInfo[]> {
  if (!hasLiveBackend()) {
    const w = words.trim().toLowerCase();
    if (!w) return [];
    return (seam().turns ?? [])
      .filter((t) => t.question.toLowerCase().includes(w) || t.rows.some((r) => r.title.toLowerCase().includes(w)))
      .map((t) => ({ id: t.id, at_ms: t.at_ms }))
      .reverse();
  }
  return call("bot_find", { words });
}

/** Starts a New topic. */
export async function botNewTopic(): Promise<BotTopicInfo> {
  if (!hasLiveBackend()) {
    note("bot_new_topic", null);
    const topic = { id: `topic-${Date.now()}`, started_ms: Date.now(), first: false };
    seam().topics = [topic, ...(seam().topics ?? [])];
    return topic;
  }
  return call("bot_new_topic");
}

/** What the clear sheet says goes and stays. */
/** AJ-E3825: the topic's running totals and the latest answer's context
 * and memory. */
export async function botTopicUsage(): Promise<BotTopicUsageInfo> {
  if (!hasLiveBackend()) {
    const none = { n: 0, estimated: false };
    return seam().usage ?? { answers: 0, tokens_in: none, tokens_out: none, latest: null };
  }
  return call("bot_topic_usage");
}

export async function botCount(): Promise<BotCountInfo> {
  if (!hasLiveBackend()) {
    const turns = seam().turns ?? [];
    return seam().count ?? { questions: turns.length, since_ms: turns.at(-1)?.at_ms ?? null, memories: 0, watches: 0 };
  }
  return call("bot_count");
}

/** Clears the whole conversation from this Mac. */
export async function botClear(): Promise<number> {
  if (!hasLiveBackend()) {
    note("bot_clear", null);
    const n = (seam().turns ?? []).length;
    seam().turns = [];
    seam().topics = [];
    return n;
  }
  return call("bot_clear");
}

/** "This is wrong" about a turn's written answer, or its Undo with
 * `wrong` false (kept on this Mac; an answer marked wrong is never sent
 * back to the AI). */
export async function botWrong(turn: string, wrong = true): Promise<void> {
  if (!hasLiveBackend()) {
    note("bot_wrong", { turn, wrong });
    const kept = seam().turns?.find((t) => t.id === turn);
    if (kept) kept.flagged = wrong;
    return;
  }
  return call("bot_wrong", { turn, wrong });
}

/** The user closed a turn's card (Keep it, or its close button): the turn
 * keeps no card, so nothing on it is open any more, after a restart too. */
export async function botCardClosed(turn: string): Promise<void> {
  if (!hasLiveBackend()) {
    note("bot_card_closed", { turn });
    const kept = seam().turns?.find((t) => t.id === turn);
    if (kept) kept.card = null;
    return;
  }
  return call("bot_card_closed", { turn });
}

/** What Bot remembers: the user's names, focus and notes. */
export async function botMemories(): Promise<BotMemoriesInfo> {
  if (!hasLiveBackend()) {
    return seam().memories ?? { items: [], forget_and_backups: FORGET_AND_BACKUPS_PREVIEW, watches: 0, questions: (seam().turns ?? []).length };
  }
  return call("bot_memories");
}

/** Forgets one memory, every version (the sheet asked first). */
export async function botForget(key: string): Promise<void> {
  if (!hasLiveBackend()) {
    note("bot_forget", key);
    const memories = seam().memories;
    if (memories) seam().memories = { ...memories, items: memories.items.filter((m) => m.key !== key) };
    return;
  }
  return call("bot_forget", { key });
}

/** The preview's chip (none with the real backend: only a door sets it). */
export function previewScope(): BotScope | null {
  return hasLiveBackend() ? null : (seam().scope ?? null);
}
