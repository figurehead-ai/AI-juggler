/**
 * 0.5.6, 0.5.10 — the Bot memory screen's preview world (generic
 * fixtures, shaped as a few weeks of a multi-account user's work, as Bot
 * memory v2 keeps it): what happened, counted into named patterns with
 * their days and dates (an Account's limits, a session's errors, a
 * project's merged pull requests); a fact it holds; one idea Bot noticed
 * while idle; a watch; what the user told Bot; one pattern put away. The
 * map around the busiest pattern, the dated events it rests on, and three
 * upkeep passes, the latest saying what it moved.
 */
import { YOU, toldItem } from "../lib/bot-memory-items";
import type { BotSeam } from "../lib/ipc/bot";
import type { BotMemoryChipInfo } from "../types/generated/BotMemoryChipInfo";
import type { BotMemoryDetailInfo } from "../types/generated/BotMemoryDetailInfo";
import type { BotMemoryInfo } from "../types/generated/BotMemoryInfo";
import type { BotMemoryItemInfo } from "../types/generated/BotMemoryItemInfo";
import type { BotDreamInfo } from "../types/generated/BotDreamInfo";
import type { BotRowKind } from "../types/generated/BotRowKind";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

const chip = (row: BotRowKind, word: string, id: string, name: string): BotMemoryChipInfo => ({ key: `${row}:${id}`, kind: row, word, name, row, id, gone: false });

const WORK = chip("account", "Account", "sub-work-max", "Work Max");
const PERSONAL = chip("account", "Account", "sub-personal", "Personal");
const API = chip("session", "Session", "s-api", "api");
const WEB = chip("project", "Project", "p-web-app", "web-app");
const SHOP = chip("project", "Project", "p-acme-shop", "acme-shop");
const WEB_S = chip("session", "Session", "s-web", "web");

const FROM_RECORDS = "AI Juggler’s notices and records";

/** A memory Bot keeps, with the defaults a pattern has. */
function kept(now: number, item: Partial<BotMemoryItemInfo> & Pick<BotMemoryItemInfo, "key" | "sort" | "sort_word" | "kind" | "text" | "subject">): BotMemoryItemInfo {
  return { chips: [], events: 0, from_words: FROM_RECORDS, tier: "short", away_ms: null, at_ms: now - DAY, used_ms: null, uses: 0, memory: null, noticed_key: null, why: null, permanent: false, forget_blocked: null, ...item };
}

/** The seam's memory screen parts, around `memories`. */
export function memoryWorld(memories: BotMemoryInfo[], now: number): Pick<BotSeam, "memoryItems" | "memoryMap" | "memoryDetails" | "dreams"> {
  const told = memories.map(toldItem);
  const limits = kept(now, { key: "pattern:limit_hit:account:sub-work-max", sort: "pattern", sort_word: "Pattern", kind: "pattern", text: "Account “Work Max” hit its usage limit 7 times on 5 days since 3 Nov, mostly Thursday afternoon", subject: WORK, chips: [SHOP], events: 7, tier: "mid", at_ms: now - 2 * DAY, uses: 4, used_ms: now - 3 * HOUR });
  const errors = kept(now, { key: "pattern:session_failed:session:s-api", sort: "pattern", sort_word: "Pattern", kind: "pattern", text: "Session “api” stopped with an error 3 times on 2 days since 16 Nov", subject: API, chips: [WEB], events: 3, at_ms: now - 5 * HOUR, uses: 1, used_ms: now - 2 * HOUR });
  const merged = kept(now, { key: "pattern:pr_merged:project:p-web-app", sort: "pattern", sort_word: "Pattern", kind: "pattern", text: "Project “web-app” had a pull request merged 5 times on 4 days since 4 Nov, mostly Tuesday morning", subject: WEB, events: 5, tier: "mid", at_ms: now - DAY, uses: 2, used_ms: now - DAY });
  const runsOn = kept(now, { key: "state:usual_account:project:p-acme-shop", sort: "state", sort_word: "Fact", kind: "state", text: "Project “acme-shop” usually runs on Account “Work Max”", subject: SHOP, chips: [WORK], tier: "long", at_ms: now - 9 * DAY, uses: 6, used_ms: now - 3 * HOUR });
  const idea = kept(now, { key: "state:insight:account:sub-work-max", sort: "reflection", sort_word: "Bot noticed", kind: "state", text: "About Account “Work Max”, Bot sees: it runs out on the days acme-shop’s agents run overnight", subject: WORK, chips: [SHOP], from_words: "Bot, while idle, from the memories it cites", at_ms: now - DAY });
  const watch = kept(now, { key: "commitment:api-errors", sort: "commitment", sort_word: "Watch", kind: "commitment", text: "You asked to be told: when api stops with an error", subject: YOU, chips: [API], from_words: "The Watches page", tier: "long", at_ms: now - 10 * DAY, permanent: true, forget_blocked: "It’s kept with its watch. Remove the watch on the Watches page." });
  const habit = kept(now, { key: "memory:observed-switch", sort: "pattern", sort_word: "Pattern", kind: "memory", text: "When Work Max runs low, you switch to Personal", subject: YOU, chips: [WORK, PERSONAL], from_words: "What you pin, open, skip and ask", at_ms: now - 2 * DAY, noticed_key: "observed:switch", why: "Seen 4 times this week, each under 15% left" });
  const away = kept(now, { key: "pattern:sign_in_ended:account:sub-personal", sort: "pattern", sort_word: "Pattern", kind: "pattern", text: "Account “Personal” was signed out twice on 2 days since 12 Oct", subject: PERSONAL, events: 2, away_ms: now - 5 * HOUR, at_ms: now - 30 * DAY });
  const memoryItems = [limits, idea, errors, merged, runsOn, ...told, watch, habit, away];
  const evidence = [2, 2.3, 7, 9, 9.2, 14, 16].map((d, n) => ({ at_ms: now - d * DAY - n * HOUR, words: n === 6 ? "" : "Work Max hit its weekly limit", kept: n !== 6, source: n === 6 ? null : n % 3 === 0 ? WEB_S : API }));
  const memoryDetails: Record<string, BotMemoryDetailInfo> = {
    [limits.key]: {
      item: limits,
      from: null,
      from_words: FROM_RECORDS,
      why_kept: "Bot keeps how often this happens and when, so it can tell a one-off from a habit. The count and the dates never fade; the pattern steps down a tier when nothing new happens.",
      moves: "In mid-term. It moves to long-term after 6 uses (4 so far). Unused for 30 days, it steps down.",
      evidence,
      evidence_more: 0,
      uses: [{ turn: "t8", at_ms: now - 3 * HOUR, question: "Is Work Max going to last the week?" }],
      uses_more: 3,
      versions: [],
      map: {
        focus: limits.key,
        ready: true,
        more: 2,
        nodes: [
          { key: limits.key, kind: "pattern", name: "Work Max hit its usage limit 7 times", hop: 0, tier: "mid", item: true, away: false, more: 0 },
          { key: WORK.key, kind: "account", name: "Work Max", hop: 1, tier: "long", item: false, away: false, more: 3 },
          { key: SHOP.key, kind: "project", name: "acme-shop", hop: 1, tier: "long", item: false, away: false, more: 2 },
        ],
        edges: [
          { from: limits.key, to: WORK.key, kind: "involves", words: "about" },
          { from: limits.key, to: SHOP.key, kind: "involves", words: "about" },
        ],
      },
    },
  };
  const focus = limits.key;
  const memoryMap: BotSeam["memoryMap"] = {
    focus,
    ready: true,
    more: 4,
    nodes: [
      { key: focus, kind: "pattern", name: "Work Max hit its usage limit 7 times", hop: 0, tier: "mid", item: true, away: false, more: 0 },
      { key: WORK.key, kind: "account", name: "Work Max", hop: 1, tier: "long", item: false, away: false, more: 3 },
      { key: idea.key, kind: "state", name: "it runs out on the days acme-shop’s agents run overnight", hop: 2, tier: "short", item: true, away: false, more: 0 },
      { key: runsOn.key, kind: "state", name: "acme-shop usually runs on Work Max", hop: 2, tier: "long", item: true, away: false, more: 0 },
      { key: SHOP.key, kind: "project", name: "acme-shop", hop: 1, tier: "long", item: false, away: false, more: 2 },
    ],
    edges: [
      { from: focus, to: WORK.key, kind: "involves", words: "about" },
      { from: focus, to: SHOP.key, kind: "involves", words: "about" },
      { from: idea.key, to: WORK.key, kind: "about", words: "about" },
      { from: runsOn.key, to: WORK.key, kind: "about", words: "about" },
    ],
  };
  const pass: Omit<BotDreamInfo, "id" | "at_ms"> = { events: 0, waiting: 0, rolled_up: 0, shaped: 0, confirmed: 0, contradicted: 0, retired: 0, reflected: 0, reflected_dropped: 0, promoted: 0, decayed: 0, archived: 0, folded: 0, merged: 0, proposed: 0, pruned: 0, stopped: false, moved: [], moved_more: 0, put_away: [], put_away_more: 0 };
  const dreams: BotSeam["dreams"] = [
    { ...pass, id: 12, at_ms: now - 5 * HOUR, events: 9, rolled_up: 4, shaped: 2, reflected: 1, reflected_dropped: 1, promoted: 2, archived: 1, moved: [{ verb: "rolled_up", item: limits }, { verb: "rolled_up", item: errors }, { verb: "promoted", item: idea }], put_away: [away] },
    { ...pass, id: 11, at_ms: now - 6 * HOUR, events: 3, merged: 1, pruned: 3 },
    { ...pass, id: 10, at_ms: now - 7 * HOUR },
  ];
  return { memoryItems, memoryMap, memoryDetails, dreams };
}
