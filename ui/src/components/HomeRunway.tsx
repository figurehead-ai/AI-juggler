/**
 * Accounts as one runway each (AJ-E2105, D-35, D-62): profiles grouped by
 * their sign-in (AJ-E2109's `subscriptions_list`), one runway for all of
 * an Account's profiles, and where to start new work by that runway
 * (`accountAdvice`: New session's and the Accounts page's advice).
 * Before the list answers, each profile stands for itself.
 *
 * Home's "Runway by account" card drew these rows until 0.5.8; since the
 * maintainer's ruling each App on Home's Your apps card carries its
 * Account's runway itself (`HomeAppRunway`), so the card is gone and this
 * module keeps only the grouping other screens read.
 */
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import { signedIn } from "../lib/bridge";
import { newWorkAdvice, runwayOf, type Runway } from "./AccountRunway";
import { accountDisplay, accountLine, accountNamesApart, type SubscriptionInfo } from "../lib/subscriptions";

export interface AccountGroup {
  key: string;
  name: string;
  /** Its plan, or its email once accounts know it. */
  detail: string | null;
  profiles: AccountInfo[];
  /** The subscription, once the list has answered. */
  subscription: SubscriptionInfo | null;
}

/** Accounts with their profiles: by subscription, any profile no account
 * lists standing for itself. AJ-E3210 (D-135): an Account only a Claude
 * app profile is on (its own sign-in, no folder's CLI on it) is a row too,
 * with that App, unless `cliOnly` (where new work starts in a terminal). */
export function accountGroups(accounts: AccountInfo[], subscriptions: SubscriptionInfo[] | null, cliOnly = false): AccountGroup[] {
  const out: AccountGroup[] = [];
  const placed = new Set<string>();
  const shown: Array<{ subscription: SubscriptionInfo; profiles: AccountInfo[] }> = [];
  for (const subscription of subscriptions ?? []) {
    const profiles = accounts.filter((account) => subscription.profiles.some((profile) => profile.id === account.id));
    const appsOnly = !cliOnly && subscription.profiles.length === 0 && (subscription.apps?.length ?? 0) > 0;
    if (profiles.length === 0 && !appsOnly) continue;
    for (const profile of profiles) placed.add(profile.id);
    shown.push({ subscription, profiles });
  }
  // SK48-8 (the 0.5.0 walk, F3): twins listed together carry their tool.
  const named = accountNamesApart(shown.map((row) => row.subscription));
  for (const { subscription, profiles } of shown) {
    out.push({ key: subscription.key, name: named(subscription), detail: accountLine(subscription), profiles, subscription });
  }
  for (const account of accounts.filter((account) => !placed.has(account.id))) {
    out.push({ key: account.id, name: account.label, detail: account.plan, profiles: [account], subscription: null });
  }
  return out;
}

/** An Account's one runway: its newest measured window over every folder
 * signed in to it, and the sessions on any of them. */
function groupRunway(group: AccountGroup, quota: QuotaDisplayData[], sessions: InstanceInfo[]): Runway {
  const ids = new Set(group.profiles.map((profile) => profile.id));
  const display = group.subscription ? accountDisplay(group.subscription, quota) : quota.find((q) => q.account === group.profiles[0]?.id);
  return runwayOf(display, sessions.filter((s) => s.account_id !== null && ids.has(s.account_id)));
}

/** Where to start new work, by Account (D-62): the Accounts as they're
 * grouped here, named as Accounts, never by a folder's App. */
export function accountAdvice(accounts: AccountInfo[], subscriptions: SubscriptionInfo[] | null, quota: QuotaDisplayData[], sessions: InstanceInfo[]) {
  const rows = accountGroups(accounts.filter((account) => signedIn(account.login_state)), subscriptions, true).map((group) => ({ name: group.name, group, run: groupRunway(group, quota, sessions) }));
  return { count: rows.length, ...newWorkAdvice(rows) };
}
