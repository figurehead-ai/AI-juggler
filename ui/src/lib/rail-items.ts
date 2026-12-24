/**
 * AJ-E2104, AJ-E2107 — the rail's one list. AI Juggler's own sessions and
 * the sessions other apps run, each as one item with:
 *
 * - one state in E21's words: Asks you, Working, Idle, Done (review it),
 *   Ended. Every tool's and app's status maps onto them here, and a state
 *   worked out rather than recorded says "probably" (D-37);
 * - its place: the App it runs in (D-62): a desktop app in one of its
 *   profiles ("Claude app · b-work"), or a CLI tool on its folder
 *   ("Claude Code · Work Max"), whose terminal (or AI Juggler, for its own
 *   sessions) is where its window is, never its name;
 * - why it is in Needs you, when it is.
 *
 * Pure, so the order, fold and grouping rules are unit-tested.
 */
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { ConversationInfo } from "./ipc/conversations";
import { conversationTitle } from "./conversations";
import { appOfTool } from "./app-of";
import { cliAppKey, cliAppWord, desktopAppKey, desktopAppWord, desktopProfile, hostWords, ownDesktopAppKey } from "./app-name";
import { toolSpec } from "./tools";
import { shortName, tellFactsApart } from "./session-titles";
import { waitingSince, type NeedRow } from "./waiting";
import { endedWord } from "./ended-how";
import { pausedOf, pausedWord } from "./left-behind";
import { asksWord, attentionLevel, itemLevel, levelTone, stuckWord } from "./attention";
import { isRailState, restState, stateWord } from "./rail-state-words";
import { withEveryPlace, type TwoPlaces } from "./two-places";
export { goToWhere } from "./go-to-where"; // moved out, so this list stays within its size

export type RailState = "asks_you" | "working" | "working_background" | "idle" | "done_review" | "ended";

/** Why an item is in Needs you (`resume`: its limit reset since it stopped there, AJ-E2312 1). */
export type Need = "asks" | "limit" | "resume" | "stuck" | "failed" | "review" | "cut_off";

/** AI Juggler itself: the `kind` of a place whose window is AI Juggler's
 * own terminal, and the id its icon is asked with. */
export const OWN_PLACE = "ai-juggler";
export const OWN_APP = "AI Juggler";
/** A place whose app isn't named (a session no app shows now). */
export const SOME_APP = "An app";

export interface RailPlace {
  /** The App (D-62): a CLI tool and its folder, or a desktop app and its
   * instance. */
  key: string;
  /** The App's app: "Claude Code", "Claude app", "ChatGPT". */
  app: string;
  /** D-38: the icon's id: the desktop app's, or a CLI tool's own app;
   * `null` when the registry doesn't know it. */
  appId: string | null;
  /** Where its window is: `desktop`, `terminal`, `editor`, `own` (AI
   * Juggler's terminal), or unknown. */
  kind: string | null;
  /** The App's profile, in words: its folder's label, or the app's
   * instance. */
  profile: string | null;
  /** The process the place's Open brings forward: the desktop app, or the
   * terminal or editor a CLI session is in. */
  appPid: number | null;
  /** Where a CLI App's window is ("Terminal", "AI Juggler"); `null` for a
   * desktop App. A detail of the session, never the App's name. */
  host: string | null;
}

/** A place in words: its App, then where its window is when that's a
 * terminal or editor ("Claude Code · Work Max · in Terminal"). AI
 * Juggler's own terminal isn't said: you're in it. */
export function placeWords(place: RailPlace): string[] {
  return [place.app, place.profile, place.kind === "own" ? null : hostWords(place.host)].filter((part): part is string => Boolean(part));
}

/** The CLI App tool `tool` runs on the folder `accountId` (labelled
 * `folder`), its window in `host`. */
export function cliPlace(tool: string, accountId: string | null, folder: string, host: { name: string | null; kind: string | null; pid: number | null }): RailPlace {
  return { key: cliAppKey(tool, accountId, folder), app: cliAppWord(tool), appId: appOfTool(tool).appId, kind: host.kind, profile: folder || null, appPid: host.pid, host: host.name };
}

/** A session's App, by the key its rail row and every mark of it use (a
 * desktop session with a session id: its app on its folder; else its
 * tool's CLI App on its folder). */
export function sessionAppKey(row: Pick<InstanceInfo, "kind" | "provider" | "account_id" | "account_label">): string {
  return row.kind === "desktop"
    ? ownDesktopAppKey(toolSpec(row.provider).host_app ?? null, row.provider, row.account_id, row.account_label)
    : cliAppKey(row.provider, row.account_id, row.account_label);
}

/** A conversation's App, by the same key: the desktop app it's open in
 * first, else its tool's CLI App on its folder. */
export function conversationAppKey(c: Pick<ConversationInfo, "places" | "tool" | "account_id" | "account_label">): string {
  const first = (c.places ?? [])[0];
  return first?.kind === "desktop" ? desktopAppKey(first.app_id ?? null, first.app, first.instance) : cliAppKey(c.tool, c.account_id, c.account_label);
}

export interface RailItem {
  /** `s:<session>` or `c:<account>/<conversation>`. */
  key: string;
  session: InstanceInfo | null;
  conversation: ConversationInfo | null;
  title: string;
  projectId: string | null;
  project: string | null;
  place: RailPlace;
  /** The other places it's open in (one row that says so). */
  alsoIn: string[];
  twoPlaces?: TwoPlaces | null; // AJ-E2326 R4: live in AI Juggler's session and another app (`lib/two-places`)
  accountId: string | null;
  accountLabel: string;
  tool: string;
  state: RailState;
  /** Worked out, not recorded: the word says "probably". */
  probably: boolean;
  need: Need | null;
  snoozed?: Need | null; // a need the user snoozed: the row keeps its word, and nothing counts or lights it
  lastMs: number;
  viewedMs: number | null;
  live: boolean;
  background: boolean;
  still?: ConversationInfo["still_running"] | null; // 0.5.16: what it started that still runs (`stillBeside`)
  inactive: boolean;
  archived: boolean;
  /** Sub-agents it runs now, when read (AJ-E1520: its tool's subagent
   * reader, the one its Subagents tab reads, for AI Juggler's sessions
   * and the ones other apps run alike; never its child processes). */
  subagents: number;
  /** AJ-E1502: the user pinned it (an AI Juggler session's own pin, or
   * the rail's pin of one another app runs). Pinned rows lead their group. */
  pinned: boolean;
  /** When it started: the order it was first seen in (Your order, D-47). */
  startMs: number;
  /** 0.3.9: the row it was started from, when its app records one (a
   * Claude app side session): drawn under it (`rail-tree`). */
  parentKey: string | null;
  endedHow?: string | null; // D-96 C: how it ended, when its signal said (`lib/ended-how`)
  paused?: ConversationInfo["paused"] | null; // 0.5.5 J25: stopped at a usage limit, nothing since: "Paused: out of usage", never "Ended"
}

export { stateWord }; // its words live in `rail-state-words`, so this list stays within its size

/** Why it needs you, in a few words — the reason line ("Limit reached", "Probably stuck") —
 * else its state in words. One wording for every row that shows a session's state (AJ-E2104 Req.3). */
export function needWord(item: Pick<RailItem, "need" | "state" | "probably"> & Partial<Pick<RailItem, "endedHow" | "session" | "paused" | "snoozed">>): string {
  switch (item.need ?? item.snoozed) {
    case "asks": return asksWord(item.probably);
    case "limit":
      return "Limit reached";
    case "resume": return "Room again"; // AJ-E2312 1: past its reset, nothing says it's at its limit
    case "failed":
      return "Stopped with an error";
    case "stuck":
      return stuckWord(item.probably); // H36: one set of words, the project's too
    case "cut_off":
      return "Cut off: Resume it";
    case "review":
      return stateWord("done_review");
    default:
      if (item.paused && (item.state === "ended" || item.state === "idle")) return pausedWord(item.paused); // 0.5.5 J25
      if (item.state === "ended" && item.endedHow) return endedWord(item.endedHow); // D-96 C
      if (item.session?.parked) return "Parked"; // SK-20: apart from Needs you, as the backend's leaves it
      return stateWord(item.state, item.probably);
  }
}

/** The state's colour token (text and dot); D-117: only L2 and L3 take amber and red. */
export const STATE_TONE: Record<RailState, { text: string; dot: string }> = {
  asks_you: { text: "text-warning", dot: "bg-warning" },
  working: { text: "text-muted", dot: "bg-live" },
  working_background: { text: "text-muted", dot: "bg-live" },
  idle: { text: "text-muted", dot: "bg-faint" },
  done_review: { text: "text-muted", dot: "bg-success" },
  ended: { text: "text-muted", dot: "bg-faint" },
};

const ENDED = new Set(["finished", "stopped", "failed", "handed_over"]);
/** A status that is itself a need (as Home has always read it). */
const NEED_STATUSES = new Set(["waiting_user", "stuck", "quota_blocked", "failed"]);
const ACTIVE = new Set(["running", "starting"]);

function folderOf(cwd: string | null): string {
  return (cwd ?? "").replace(/\/+$/, "").split("/").pop() ?? "";
}

/** AI Juggler's own session: Needs you from its attention (a snoozed one,
 * or one parked till its reset, waits in its place), Working, Ended. */
export function sessionItem(row: InstanceInfo, projectName: (id: string | null) => string | null, snoozed: boolean): RailItem {
  const raw = row.needs_attention ?? (NEED_STATUSES.has(row.status) ? (row.status as NonNullable<InstanceInfo["needs_attention"]>) : null);
  const parked = Boolean(row.parked); // SK-20: it read "Asks you" here (its need left out, its state kept)
  const attention = parked ? null : raw;
  // AJ-E2310: a turn AI Juggler's stop cut off waits for Resume, nothing
  // asks (the runtime lab 3: it read "Asks you").
  const cutOff = row.attention?.rule === "turn_cut_off";
  const ended = ENDED.has(row.status);
  // AJ-E2302/E2306: the tool's own word (its protocol or its hooks), never a guess; rc29: so is whether it asks.
  // rc20: only while it runs; an ended one never keeps what it said
  // before it ended ("Asks you" after Stop).
  const exact = ended ? null : (row.runtime?.state as RailState | null | undefined);
  const said: Need | null = cutOff
    ? "cut_off"
    : attention === "waiting_user" ? (exact && exact !== "asks_you" && exact !== "ended" ? null : "asks") : needOfAttention(attention);
  // D-117, the one rule (as the backend's `session_kind`): a need at level 0 is no need; a
  // parked session is calm (CI run 43777785232: its limit lit the folded rail, uncounted).
  const needs = said !== null && attentionLevel({ need: said, parked: row.parked != null }) > 0 ? said : null;
  const need = snoozed ? null : needs;
  const guessed: RailState = need === "asks" || need === "stuck" || need === "limit" || need === "resume" || need === "cut_off" ? "asks_you" : ended ? "ended" : ACTIVE.has(row.status) ? "working" : "idle";
  const state: RailState = snoozed && needs !== null ? (ended ? "ended" : "idle") : exact && isRailState(exact) ? exact : guessed;
  return {
    key: `s:${row.id}`,
    session: row,
    conversation: null,
    // The shared short name: never "main" (the rc12 walk's ended
    // sessions read "main" in Needs you).
    title: shortName(row),
    projectId: row.project_id,
    project: projectName(row.project_id),
    place:
      row.kind === "desktop"
        ? { key: sessionAppKey(row), app: desktopAppWord(toolSpec(row.provider).desktop_app ?? "", row.provider) || toolSpec(row.provider).display_name, appId: toolSpec(row.provider).host_app ?? null, kind: "own", profile: row.account_label, appPid: null, host: null }
        : cliPlace(row.provider, row.account_id, row.account_label, { name: OWN_APP, kind: "own", pid: null }),
    alsoIn: [],
    accountId: row.account_id,
    accountLabel: row.account_label,
    tool: row.provider,
    state,
    // "Looks stuck" is the supervisor's guess.
    probably: needs === "stuck",
    need,
    snoozed: snoozed ? needs : null,
    lastMs: row.last_activity_ms ?? row.started_at_ms,
    viewedMs: null,
    live: ACTIVE.has(row.status) || attention !== null || (parked && row.attention?.rule === "limit_hit" /* its tool still open */),
    background: false, still: ended ? null : row.still_running,
    inactive: false,
    archived: row.lifecycle === "archived",
    subagents: row.subtask_count ?? 0,
    pinned: row.pinned === true,
    startMs: row.started_at_ms,
    parentKey: null, endedHow: ended ? (row.ending?.how ?? null) : null,
  };
}

/** An AI Juggler session's state for a row outside the rail by place (the
 * Project lens, a page's list): the state, its word or the reason it
 * needs you, and the word's colour — the place rows' wording. */
export function sessionState(row: InstanceInfo): { state: RailState; word: string; tone: string; dot: string; needs: boolean } {
  const item = sessionItem(row, () => null, false);
  const level = itemLevel(item); // D-117: amber L2, red L3; else calm
  return { state: item.state, word: needWord(item), tone: level >= 2 ? levelTone(level).text : STATE_TONE[item.state].text, dot: level >= 2 ? levelTone(level).dot : STATE_TONE[item.state].dot, needs: item.need !== null };
}

/** A status alone (a paired Mac's row: no attention record) as the
 * rail's state and words. */
export function statusState(status: string): { state: RailState; word: string } {
  const need: Need | null = status === "waiting_user" ? "asks" : status === "quota_blocked" ? "limit" : status === "stuck" ? "stuck" : status === "failed" ? "failed" : null;
  const state: RailState = need === "asks" || need === "stuck" || need === "limit" ? "asks_you" : ENDED.has(status) ? "ended" : ACTIVE.has(status) ? "working" : "idle";
  return { state, word: needWord({ need, state, probably: need === "stuck" }) };
}

/** A session another app runs. "Done, review it" clears once the user has
 * looked: AI Juggler's seen mark, or the app's own last view, after its
 * last activity (AJ-E2107). `pinned`: the rail's pin (AI Juggler's own
 * record; the app's files are never written). */
export function conversationItem(c: ConversationInfo, projectName: (id: string | null) => string | null, seenMs: number | null, pinned = false): RailItem {
  const places = c.places ?? [];
  const first = places[0];
  const last = c.last_activity_ms ?? 0;
  const looked = Math.max(seenMs ?? 0, c.viewed_ms ?? 0);
  const raw = c.live ? c.state : null;
  const paused = pausedOf(c); // 0.5.5 J25: stopped at a usage limit, nothing since: paused, not done
  const state: RailState = !c.live
    ? "ended"
    : raw === "asks_you"
      ? "asks_you"
      : raw === "working"
        ? "working"
        : raw === "done_review" && looked < last && !paused
          ? "done_review"
          : restState(c.still_running);
  return {
    key: `c:${c.account_id}/${c.id}`,
    session: null,
    conversation: c,
    title: conversationTitle(c),
    projectId: c.project_id,
    project: projectName(c.project_id) ?? (folderOf(c.cwd) || null),
    place:
      first?.kind === "desktop"
        ? { key: conversationAppKey(c), app: desktopAppWord(first.app, c.tool, first.shown), appId: first.app_id ?? null, kind: "desktop", profile: desktopProfile(first.instance, first.profile), appPid: first.app_pid ?? null, host: null }
        : cliPlace(c.tool, c.account_id, c.account_label, { name: first?.app || null, kind: first?.kind ?? null, pid: first?.app_pid ?? null }),
    alsoIn: places.slice(1).map((place) => place.label || place.app),
    accountId: c.account_id,
    accountLabel: c.account_label,
    tool: c.tool,
    state,
    probably: state === "asks_you" && c.probably === true,
    need: state === "asks_you" ? "asks" : state === "done_review" ? "review" : null,
    lastMs: last,
    // A payload without the field (an older reader's) reads as never
    // viewed: "viewed NaN d ago" in the 0.2.0 re-render's replica rows.
    viewedMs: c.viewed_ms ?? null,
    live: c.live,
    background: c.live && c.background, still: c.live ? c.still_running : null,
    inactive: !c.live && c.inactive,
    // rc7 walk: archived in its app, or here (0.4.1), or (0.4.3) its App's
    // records no longer list it: left out as AI Juggler's archived ones are.
    archived: c.app_archived === true || c.archived_here === true || c.app_unlisted === true,
    subagents: c.subtask_count ?? 0,
    pinned,
    startMs: c.started_ms ?? last,
    parentKey: c.started_from ? `c:${c.account_id}/${c.started_from}` : null,
    paused,
  };
}

export interface ItemInputs {
  sessions: InstanceInfo[];
  conversations: ConversationInfo[];
  projects: ProjectInfo[];
  seen: Record<string, number>;
  snoozed?: (row: InstanceInfo) => boolean;
  /** The rail's pins of sessions other apps run, by key (`lib/rail-order`). */
  pins?: ReadonlySet<string>;
  /** D-49: the backend's Needs you, by item key (its word decides); H36, H37: `probably`, the keys whose state it worked out (else a stuck one is the supervisor's guess, an ask its row's). */
  needOf?: ReadonlyMap<string, Need> & { readonly probably?: ReadonlySet<string>; readonly snoozed?: ReadonlyMap<string, Need> };
}

/** Every item: the session-table sessions, then the conversation-index ones. */
export function itemsOf({ sessions, conversations, projects, seen, snoozed = () => false, pins, needOf }: ItemInputs): RailItem[] {
  const names = new Map(projects.map((p) => [p.id, p.name]));
  const projectName = (id: string | null) => (id === null ? null : (names.get(id) ?? null));
  const rowOf = (c: ConversationInfo) => conversationItem(c, projectName, seen[`c:${c.account_id}/${c.id}`] ?? null, pins?.has(`c:${c.account_id}/${c.id}`) === true);
  const items = tellFactsApart(withEveryPlace([ // AJ-E2326 R5: and under the desktop App whose Code child holds one of ours
    ...sessions.filter((row) => !row.went_on_in /* AJ-E2311 item 1: a hand-over is one row, its successor's */).map((row) => sessionItem(row, projectName, snoozed(row))),
    ...conversations.filter((c) => c.session_id === null).map(rowOf),
  ], sessions, conversations, rowOf, OWN_APP));
  // D-49: what is in Needs you is the backend's (one list, one count).
  if (!needOf) return items;
  return items.map((item) => {
    const need = needOf.get(item.key) ?? null, hushed = need === null ? (needOf.snoozed?.get(item.key) ?? null) : null, says = need ?? hushed;
    const fact = needOf.probably?.has(item.key), guessed = says === "stuck" ? (fact ?? true) : says === "asks" && (fact ?? (item.session === null && item.probably)); // H36, H37: worked out, or reported
    if (need === item.need && hushed === (item.snoozed ?? null) && guessed === item.probably) return item;
    // The row's word follows the need (the 0.2 walk, F4: "Done, review it" on Home and in
    // the centre, "Working" on its rail row); D-117: with none, calm (unlit, as uncounted).
    // Snoozed, it keeps its word (its page's header says it too) and is calm: not at work, not asking.
    const state: RailState = hushed ? (item.live && item.state !== "ended" ? "idle" : "ended") : need === null ? calmState(item) : (NEED_STATE[need] ?? item.state);
    return { ...item, need, snoozed: hushed, state, probably: guessed, live: item.live || (item.session !== null && need !== null) };
  });
}

const NEED_ORDER: Need[] = ["failed", "asks", "limit", "resume", "stuck", "review"];

/** With no need, a need's state (Asks you, Done) gives way to what it is doing. */
function calmState(item: RailItem): RailState {
  if (item.state !== "asks_you" && item.state !== "done_review") return item.state;
  return item.session ? (ENDED.has(item.session.status) ? "ended" : ACTIVE.has(item.session.status) ? "working" : "idle") : item.live ? restState(item.still) : "ended";
}

/** The state a need says, as `sessionItem` reads a session's (a failure keeps its own). */
const NEED_STATE: Partial<Record<Need, RailState>> = { asks: "asks_you", stuck: "asks_you", limit: "asks_you", resume: "asks_you", review: "done_review" };

/** Needs you, in `byNeed`'s order (what broke, then what asks, …). */
export function needsYou(items: RailItem[]): RailItem[] {
  return items.filter((item) => item.need !== null).sort(byNeed);
}

/** Needs you's one order, in every grouping (AJ-E2802 R7): the kind of need (failed, L3 on top
 * (D-117), then asks, out of room, stuck, to review), then the one waiting longest (since it
 * began to wait, `lib/waiting`), then a steady tie-break. */
function byNeed(a: Pick<RailItem, "need" | "lastMs" | "key"> & NeedRow, b: Pick<RailItem, "need" | "lastMs" | "key"> & NeedRow): number {
  return NEED_ORDER.indexOf(a.need!) - NEED_ORDER.indexOf(b.need!) || waitingSince(a) - waitingSince(b) || a.key.localeCompare(b.key);
}

/** The need an AI Juggler session's attention record says. */
export function needOfAttention(attention: string | null | undefined): Need | null {
  return attention === "waiting_user" ? "asks" : attention === "quota_blocked" ? "limit" : attention === "limit_reset" ? "resume" : attention === "stuck" ? "stuck" : attention === "failed" ? "failed" : null;
}

/** Open now: open and interactive. A session that needs you stays in its
 * place here too, its state in amber; Needs you lists it as well, as a
 * shortcut (D-47, which replaced "not in Needs you"). ADR-0032 (D-100):
 * pins never mean open. An ended pinned session stays pinned under its App
 * (shown there without unfolding, wherever the App is: Open now or
 * Inactive apps), but it never puts its App in Open now. */
export function openNow(item: RailItem): boolean {
  // 0.5.11: the backend's one rule (`sessions::shown`, the one Home and Bot read; a parked session isn't open).
  return item.session?.open ?? item.conversation?.open ?? false;
}

/** The start of `now`'s day, local time. */
export function startOfDay(now: number): number {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/** Ended today (archived ones only when asked for). */
export function endedToday(item: RailItem, now: number, archived = false): boolean {
  if (item.need !== null || item.inactive) return false;
  if (item.archived && !archived) return false;
  if (item.pinned) return false;
  return item.state === "ended" && item.lastMs >= startOfDay(now);
}
