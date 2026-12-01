/**
 * The switch's targets in the one order by room (`lib/room`), with each
 * one's room as Home's Runway reads it (`runwayOf` on its account), and
 * "Suggested" on the best: Continue on another account, the switch card,
 * the limit dialog and the switch dialog all read this, so they agree with
 * Home's "Best for new work" (the 0.2 walk, F1). The backend's ranking
 * still explains each row; it no longer decides the order or the pick.
 */
import { runwayOf } from "../components/AccountRunway";
import type { QuotaDisplayData } from "./ipc/quota";
import type { SwitchTargetData } from "./ipc/switch-targets";
import { rankByRoom, type RoomKind } from "./room";
import type { CreditsCover } from "./credits";
import { accountDisplay, accountName, accountOfApp, accountOfProfile, listsApps, shareAccount, type SubscriptionInfo } from "./subscriptions";
import { ACCOUNT_NOT_KNOWN_YET } from "./account-words";

/** A target's room, in the one runway's words. */
export interface TargetRoom {
  left: number | null;
  kind: RoomKind;
  /** "75% left this week"; "Using credits · 14,150 left". */
  words: string;
  /** "Week resets Thu 08:00", when known. */
  resets: string | null;
  resetsAtMs: number | null;
  /** A used-up window its credits carry on past (0.3.2). */
  credits: CreditsCover | null;
  /** How old its reading is, when it's old ("as of 2 days ago",
   * F-rc3c-1): in `words`; after `resets` where they stand alone. */
  age?: string | null;
  /** D-62: whose room it is, its Account's name; unset or null for a
   * folder no Account lists (or before the accounts are read), which
   * keeps its own. */
  account?: string | null;
}

export type RoomTarget = SwitchTargetData & { room: TargetRoom };

/** The room of the account a profile is on (its account's runway; the
 * profile's own before the accounts are read). */
export function roomOfProfile(profileId: string, accounts: SubscriptionInfo[] | null, displays: QuotaDisplayData[]): Omit<TargetRoom, "kind"> {
  const account = accounts ? accountOfProfile(accounts, profileId) : undefined;
  const display = account ? accountDisplay(account, displays) : displays.find((d) => d.account === profileId);
  const run = runwayOf(display);
  return { left: run.left, words: run.words, resets: run.resets, resetsAtMs: run.resetsAtMs ?? null, credits: run.credits ?? null, age: run.age ?? null, account: account?.account_id ? accountName(account) : null };
}

/** AJ-E3210 (D-135): the room of the Account desktop App `appId` is on
 * (its own sign-in's, from its records), for a session it runs; before
 * that's known, "Account not known yet", never its folder's CLI's room.
 * A CLI App, or one not named, reads its folder's (`roomOfProfile`). */
export function roomOfApp(appId: string | null | undefined, profileId: string, accounts: SubscriptionInfo[] | null, displays: QuotaDisplayData[]): Omit<TargetRoom, "kind"> {
  if (!appId?.startsWith("app:") || !accounts || !listsApps(accounts)) return roomOfProfile(profileId, accounts, displays);
  const account = accountOfApp(accounts, appId);
  if (!account) return { left: null, words: ACCOUNT_NOT_KNOWN_YET, resets: null, resetsAtMs: null, credits: null, account: null };
  const run = runwayOf(accountDisplay(account, displays));
  return { left: run.left, words: run.words, resets: run.resets, resetsAtMs: run.resetsAtMs ?? null, credits: run.credits ?? null, account: accountName(account) };
}

/** AJ-E213: the words for an App that isn't signed in (the rc5 walk: its
 * account's "76% left" beside New session's "isn't signed in"): never a
 * percentage, never suggested. Each App is its own row, named by its App
 * ("Claude Code CLI · Work"), so the words need no qualifier. */
export const NOT_SIGNED_IN = "Not signed in";

/** No room is its own to show: its own App isn't signed in. */
export function roomless(target: Pick<SwitchTargetData, "signed_out">): boolean {
  return target.signed_out === true;
}

/** Its own App's sign-in, in words, when it isn't signed in; else `null`. */
export function signInWords(target: Pick<SwitchTargetData, "signed_out">): string | null {
  return roomless(target) ? NOT_SIGNED_IN : null;
}

function signedOutRoom(profileId: string, accounts: SubscriptionInfo[] | null): Omit<TargetRoom, "kind"> {
  const account = accounts ? accountOfProfile(accounts, profileId) : undefined;
  return { left: null, words: NOT_SIGNED_IN, resets: null, resetsAtMs: null, credits: null, account: account?.account_id ? accountName(account) : null };
}

/** AJ-E213: the Account a target's App is on, as the accounts list each
 * Account's Apps (D-135: a desktop App by its own records' sign-in, a CLI
 * App by its folder's, one not signed in with its folder's group), else
 * its folder's; `undefined` before the accounts are read, or for a
 * desktop App whose Account isn't known yet. */
export function accountOfTarget(target: Pick<SwitchTargetData, "account_id" | "place_id" | "app_id">, accounts: SubscriptionInfo[] | null): SubscriptionInfo | undefined {
  if (!accounts) return undefined;
  if (target.place_id) return listsApps(accounts) ? accountOfApp(accounts, target.place_id) : accountOfProfile(accounts, target.account_id);
  return (listsApps(accounts) ? accountOfApp(accounts, target.app_id ?? `cli:${target.account_id}`) : undefined) ?? accountOfProfile(accounts, target.account_id);
}

/** AJ-E213 R2: a target's room, its own App's: a desktop App's Account's
 * (`roomOfApp`, "Account not known yet" before its records name one), a
 * CLI App's folder's, "Not signed in" for one that isn't. */
function roomOfTarget(target: SwitchTargetData, accounts: SubscriptionInfo[] | null, displays: QuotaDisplayData[]): Omit<TargetRoom, "kind"> {
  if (roomless(target)) return signedOutRoom(target.account_id, accounts);
  return target.place_id ? roomOfApp(target.place_id, target.account_id, accounts, displays) : roomOfProfile(target.account_id, accounts, displays);
}

/** AJ-E213 R4: two Apps on one Account rank together, where the better of
 * them ranks, the signed-in one first (the room order already puts it
 * first); an App on no Account keeps its own place. */
function keepAccountsTogether<T extends SwitchTargetData>(ranked: T[], accounts: SubscriptionInfo[] | null): T[] {
  const keyOf = (target: T) => accountOfTarget(target, accounts)?.key ?? `app:${target.app_id ?? target.place_id ?? target.account_id}`;
  const groups = new Map<string, T[]>();
  for (const target of ranked) groups.set(keyOf(target), [...(groups.get(keyOf(target)) ?? []), target]);
  return [...groups.values()].flat();
}

/** `targets` by room, the best "Suggested". One the ranking holds back,
 * or on the source's own account (no new room), can't be suggested. The
 * source's own tool comes first among the ones with room (0.3.4). */
export function rankTargets(
  targets: readonly SwitchTargetData[],
  accounts: SubscriptionInfo[] | null,
  displays: QuotaDisplayData[],
  sourceProfile: string | null,
): RoomTarget[] {
  const rooms = new Map(targets.map((target) => [target, roomOfTarget(target, accounts, displays)]));
  const usable = (target: SwitchTargetData) =>
    target.filtered_reason == null &&
    !roomless(target) &&
    target.account_id !== sourceProfile &&
    !(accounts && sourceProfile && shareAccount(accounts, sourceProfile, target.account_id));
  const ranked = rankByRoom(targets, (target) => rooms.get(target)!.left, usable, (target) => rooms.get(target)!.credits !== null, (target) => !target.cross_provider).map(({ item, kind, suggested }) => ({
    ...item,
    suggested,
    room: { ...rooms.get(item)!, kind },
  }));
  return keepAccountsTogether(ranked, accounts);
}

/** AJ-E3404: the CLI Apps first (no desktop App's `place_id`), each side
 * keeping its order by room: Continue here… on a session AI Juggler can't
 * send to, where a CLI App is the one the composer then answers; `on`
 * false keeps the order. */
export function cliAppsFirst<T extends { place_id?: string | null }>(targets: readonly T[], on = true): T[] {
  if (!on) return [...targets];
  return [...targets.filter((target) => !target.place_id), ...targets.filter((target) => target.place_id)];
}
