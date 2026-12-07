/**
 * 0.5.6 — the Bot memory screen's preview world (generic fixtures): what
 * the user told Bot, one thing Bot noticed, a question kept, one item put
 * away; the map around the first memory; three upkeep passes.
 */
import { toldItem } from "../lib/bot-memory-items";
import type { BotSeam } from "../lib/ipc/bot";
import type { BotMemoryInfo } from "../types/generated/BotMemoryInfo";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

/** The seam's memory screen parts, around `memories`. */
export function memoryWorld(memories: BotMemoryInfo[], now: number): Pick<BotSeam, "memoryItems" | "memoryMap" | "dreams"> {
  const told = memories.map(toldItem);
  const base = told[0]!;
  const away = { ...base, key: "memory:away-1", source: "noticed", text: "You check the docs session after lunch", tier: "short", away_ms: now - 5 * HOUR, at_ms: now - 40 * DAY, uses: 0, memory: null, noticed_key: "observed:away-1", why: "Seen 3 times in October", permanent: false };
  const memoryItems = [
    ...told,
    { ...base, key: "memory:noticed-1", source: "noticed", text: "You open the shop project first on Mondays", tier: "short", at_ms: now - 2 * DAY, uses: 2, used_ms: now - DAY, memory: null, noticed_key: "observed:noticed-1", why: "Seen 4 times this month", permanent: false },
    // 0.5.7: an item the memory score keeps for the outcome it records.
    { ...base, key: "account:acct-work", source: "facts", kind: "account", text: "Account “Work”", tier: "long", at_ms: now - 2 * DAY, uses: 4, used_ms: now - 2 * DAY, memory: null, permanent: false, kept: ["important", "failed hard"] },
    { ...base, key: "turn:t-limit", source: "asked", kind: "turn_summary", text: "Which session is over its limit?", tier: "mid", at_ms: now - 6 * DAY, uses: 3, used_ms: now - 2 * HOUR, memory: null, permanent: false },
    away,
  ];
  const focus = base.key;
  const memoryMap: BotSeam["memoryMap"] = {
    focus,
    ready: true,
    more: 4,
    nodes: [
      { key: focus, kind: "memory", name: base.text, hop: 0, tier: "long", item: true, away: false, more: 0 },
      { key: "session:s-web", kind: "session", name: "web", hop: 1, tier: "short", item: false, away: false, more: 2 },
      { key: "turn:t-limit", kind: "turn_summary", name: "Which session is over its limit?", hop: 1, tier: "mid", item: true, away: false, more: 0 },
      { key: "project:shop", kind: "project", name: "shop", hop: 2, tier: "short", item: false, away: false, more: 2 },
      { key: "app:work", kind: "app", name: "Work", hop: 2, tier: "short", item: false, away: false, more: 0 },
    ],
    edges: [
      { from: focus, to: "session:s-web", kind: "about", words: "about" },
      { from: "turn:t-limit", to: focus, kind: "used", words: "used" },
      { from: "session:s-web", to: "project:shop", kind: "in_project", words: "in project" },
      { from: "session:s-web", to: "app:work", kind: "runs_in", words: "runs in" },
    ],
  };
  const pass = { promoted: 0, decayed: 0, archived: 0, folded: 0, merged: 0, proposed: 0, pruned: 0, stopped: false, put_away: [], put_away_more: 0 };
  const dreams: BotSeam["dreams"] = [
    { ...pass, id: 12, at_ms: now - 5 * HOUR, promoted: 2, decayed: 1, archived: 1, put_away: [away] },
    { ...pass, id: 11, at_ms: now - 6 * HOUR, merged: 1, pruned: 3 },
    { ...pass, id: 10, at_ms: now - 7 * HOUR },
  ];
  return { memoryItems, memoryMap, dreams };
}
