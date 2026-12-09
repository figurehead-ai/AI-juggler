/**
 * 0.4.1 (the maintainer's finding): one unmistakable mark on every
 * Account and App that's out of room, the same wherever it appears (the
 * rail, Home's apps, the Account's and App's headers, the pickers, the
 * top bar's count): an empty gauge, the word and when it resets, "Out ·
 * resets Sun 6:00 AM"; colour, icon and word together, never colour
 * alone. Low (at or under 25% left, the one rule that keeps an account
 * from being suggested, `lib/room`) gets the calmer amber "Low · 12%
 * left". Read from the one runway every screen reads (`runwayOf`; out on
 * both windows, the later reset, 0.4.4):
 * measured or computed windows only, an estimate says "about"; an
 * account whose credits carry its work on past a used-up window is not
 * out (`lib/credits`). F-rc3c-1: a mark from an old reading says how old
 * ("Out · resets Fri 12:00 PM · as of 2 days ago"), and one whose
 * window has reset since isn't a mark at all (`windowNow`).
 */
import { runwayOf } from "../components/AccountRunway";
import { accountDisplay, accountOfApp, accountOfProfile, listsApps, type SubscriptionInfo } from "./subscriptions";
import { LOW_LEFT } from "./room";
import { whenWords } from "./time-words";
import type { QuotaDisplayData, WindowDisplay } from "./ipc/quota";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ConversationInfo } from "../types/generated/ConversationInfo";

export interface RoomMark {
  kind: "out" | "low";
  /** "Out · resets Sun 6:00 AM", "Low · 12% left". */
  label: string;
  /** Where a line is tight (the rail's App header): "Out", "Low"; how
   * much and when it resets are in its title. */
  short: string;
  /** The whole of it, for its tooltip and screen readers. */
  title: string;
  /** Worked out from an estimate: its words say "about". */
  about: boolean;
  resetsAtMs: number | null;
  /** How old its reading is, when it's old ("as of 2 days ago"): in its
   * label and title. */
  age?: string | null;
  /** D-117: its % left (0 when out), for its level with the live work on
   * it (`RoomChip`'s `live`). */
  left?: number;
}

/** Whether the reading the runway uses is an estimate: the badge of the
 * window it reads (the one that keeps it out longest, when out), else the
 * session reading's confidence. */
function estimated(window: WindowDisplay | undefined, sessions: readonly InstanceInfo[]): boolean {
  if (window) return window.badge === "estimated";
  const newest = [...sessions].filter((s) => s.quota != null).sort((a, b) => (b.last_activity_ms ?? b.started_at_ms) - (a.last_activity_ms ?? a.started_at_ms))[0];
  return newest?.quota?.confidence === "estimated";
}

/** The mark for one reading of an account's room; `null` when it has
 * room, isn't measured, or its credits carry it on. */
export function roomMarkOf(display: QuotaDisplayData | undefined, sessions: readonly InstanceInfo[] = [], now: number = Date.now()): RoomMark | null {
  const run = runwayOf(display, [...sessions], now);
  if (run.left === null || run.credits) return null;
  const sinceOld = run.estimated === true;
  return roomMarkFrom(run.left, run.resetsAtMs ?? null, estimated(run.window, sessions) || sinceOld, now, run.age ?? null, sinceOld);
}

/** The mark for `left` % left (resetting at `resetsAtMs`), `about` when
 * that's an estimate, `age` how old its reading is when it's old
 * (`runwayOf`'s); `null` with room. D-181: `sinceOld`, the figure is the
 * estimate since an old reading: at 0 it's Low ("about 0% left"), never
 * the vendor's Out. */
export function roomMarkFrom(left: number, resetsAtMs: number | null, about = false, now: number = Date.now(), age: string | null = null, sinceOld = false): RoomMark | null {
  const kind = left <= 0 && !sinceOld ? "out" : left <= LOW_LEFT ? "low" : null;
  if (kind === null) return null;
  const when = resetsAtMs !== null && resetsAtMs > now ? `${about ? "about " : ""}${whenWords(resetsAtMs, now)}` : null;
  const aged = (words: string) => (age ? `${words} · ${age}` : words);
  if (kind === "out") {
    return {
      kind,
      label: aged(when ? `Out · resets ${when}` : "Out"),
      short: "Out",
      title: aged(when ? `Out of room until ${when}` : "Out of room; when it resets isn't known yet"),
      about,
      resetsAtMs,
      age,
      left: 0,
    };
  }
  const words = `${about ? "about " : ""}${left}% left`;
  return { kind, label: aged(`Low · ${words}`), short: "Low", title: aged(when ? `Low on room: ${words}, resets ${when}` : `Low on room: ${words}`), about, resetsAtMs, age, left };
}

/** The mark for folder `profileId`: its Account's room (two folders of
 * one Account share it, D-62), else its own. */
export function roomMarkOfProfile(
  profileId: string | null | undefined,
  accounts: readonly SubscriptionInfo[] | null,
  displays: readonly QuotaDisplayData[],
  sessions: readonly InstanceInfo[] = [],
  now: number = Date.now(),
): RoomMark | null {
  if (!profileId) return null;
  const account = accounts ? accountOfProfile([...accounts], profileId) : undefined;
  const display = account ? accountDisplay(account, [...displays]) : displays.find((d) => d.account === profileId);
  const theirs = account ? sessions.filter((s) => account.profiles.some((p) => p.id === s.account_id)) : sessions.filter((s) => s.account_id === profileId);
  return roomMarkOf(display, theirs, now);
}

/** AJ-E3210 (D-135): the mark for an App, by the Account it's on: a
 * desktop App (`app:…`) by its own sign-in's Account (none while that
 * isn't known yet, never its folder's guess); a CLI App, or an App not
 * named, by its folder (`roomMarkOfProfile`), whose Account is its CLI's. */
export function roomMarkOfApp(appId: string | null | undefined, ...folder: Parameters<typeof roomMarkOfProfile>): RoomMark | null {
  const [, accounts, displays, , now = Date.now()] = folder;
  if (!appId?.startsWith("app:") || (accounts !== null && !listsApps(accounts))) return roomMarkOfProfile(...folder);
  const account = accounts ? accountOfApp(accounts, appId) : undefined;
  return account ? roomMarkOf(accountDisplay(account, [...displays]), [], now) : null;
}

/** D-117's live statuses (as the Accounts card and Home's runway count
 * them): a session in one works on its Account now. */
const WORKING = new Set(["starting", "running", "waiting_user", "stuck", "quota_blocked"]);

/** H35: a session working now, by its rail key (`s:<id>`,
 * `c:<folder>/<id>`) and the folder it runs on. */
export interface WorkingRow {
  key: string;
  folder: string | null;
}

/** H35: the work running now: AI Juggler's live sessions, and the live
 * ones other apps run (as the Accounts card counts them, `openOn`). */
export function workingRows(sessions: readonly InstanceInfo[], conversations: readonly ConversationInfo[]): WorkingRow[] {
  return [
    ...sessions.filter((s) => WORKING.has(s.status)).map((s) => ({ key: `s:${s.id}`, folder: s.account_id })),
    ...conversations.filter((c) => c.live && c.session_id === null).map((c) => ({ key: `c:${c.account_id}/${c.id}`, folder: c.account_id })),
  ];
}

/** How many of `working` run on `folders`, and of `own` (row keys), each
 * once. */
function liveOnFolders(folders: ReadonlySet<string>, working: readonly WorkingRow[], own: readonly string[] = []): number {
  const keys = new Set<string>();
  const live = new Set(working.map((row) => row.key));
  for (const key of own) if (live.has(key)) keys.add(key);
  for (const row of working) if (row.folder !== null && folders.has(row.folder)) keys.add(row.key);
  return keys.size;
}

/** H35 (D-117): how many sessions work on the room the mark of App
 * `appId` (or folder `profileId`) reads, the Account `roomMarkOfApp` picks:
 * those on any folder signed in to it (the folder alone when no Account
 * lists it), and `own` (the App's own rows: a desktop App's sessions,
 * whose folder needn't be its Account's), each once. `RoomChip`'s `live`. */
export function liveOnRoom(appId: string | null | undefined, profileId: string | null | undefined, accounts: readonly SubscriptionInfo[] | null, working: readonly WorkingRow[], own: readonly string[] = []): number {
  const desktop = !!appId?.startsWith("app:") && (accounts === null || listsApps(accounts));
  const account = !accounts ? undefined : desktop ? accountOfApp(accounts, appId!) : profileId ? accountOfProfile([...accounts], profileId) : undefined;
  const folders = new Set(account ? account.profiles.map((profile) => profile.id) : !desktop && profileId ? [profileId] : []);
  return liveOnFolders(folders, working, own);
}

/** H35: the sessions working on `account` now (the top bar's count). */
export function liveOnAccount(account: SubscriptionInfo, working: readonly WorkingRow[]): number {
  return liveOnFolders(new Set(account.profiles.map((profile) => profile.id)), working);
}

/** An Account's mark as the top bar counts it, and Accounts' "Out"
 * filter shows it: signed in, by its own reading; `null` otherwise. */
export function accountMark(account: SubscriptionInfo, displays: readonly QuotaDisplayData[], now: number = Date.now()): RoomMark | null {
  return account.state === "signed_in" ? roomMarkOf(accountDisplay(account, [...displays]), [], now) : null;
}

/** How many Accounts are out, and how many low (the top bar's count):
 * each Account once, whichever of its folders the readings came from. */
export function roomCounts(accounts: readonly SubscriptionInfo[] | null, displays: readonly QuotaDisplayData[], now: number = Date.now()): { out: number; low: number } {
  let out = 0;
  let low = 0;
  for (const account of accounts ?? []) {
    const mark = accountMark(account, displays, now);
    if (mark?.kind === "out") out += 1;
    else if (mark?.kind === "low") low += 1;
  }
  return { out, low };
}

/** The top bar's words: "1 account out", "2 accounts out · 1 low",
 * "1 account low"; `null` when every account has room. */
export function roomCountWords({ out, low }: { out: number; low: number }): string | null {
  const plural = (n: number) => (n === 1 ? "account" : "accounts");
  if (out > 0) return low > 0 ? `${out} ${plural(out)} out · ${low} low` : `${out} ${plural(out)} out`;
  if (low > 0) return `${low} ${plural(low)} low`;
  return null;
}
