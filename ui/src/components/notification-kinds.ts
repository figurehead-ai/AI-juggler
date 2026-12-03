/**
 * Settings › Notifications' kinds (AJ-E1510, AJ-E2501, AJ-E3615,
 * AJ-E3712, AJ-E3817): what each switch says, what it means, the end of
 * "You'll get a notification when …", its icon, the group it sits in, and
 * (AJ-E3619, D-126) what such a notification looks like, for the pane's
 * "Looks like this" preview.
 *
 * The examples are the backend's own shapes (`notifications::said`,
 * `sources::quota_notice` and `reset_notice`): a session's name over
 * "<what happened> · in <folder> · <app>"; an account's over how much is
 * left. Fixture names only.
 */
import type { ControlIcon } from "./controls";
import type { SystemNotificationsInfo } from "../lib/ipc/notifications";
import { IconGaugeLow, IconStateQuota, IconStateStuck, IconUsage } from "./icons";
import { IconBroom, IconComputer } from "./icons-actions";
import { IconAsk, IconDone } from "./icons-menu";
import { IconRestart } from "./icons-settings";
import { IconEye } from "./watches/watch-icons";
import { IconSparkle } from "./bot/bot-icons";
import { THIS_MACHINE } from "../lib/machine-words";

export type NotifyKind = keyof SystemNotificationsInfo;

export interface KindWords {
  id: NotifyKind;
  label: string;
  hint: string;
  /** The end of "You'll get a notification when …". */
  when: string;
  icon: ControlIcon;
  /** What one looks like: its title and its line. */
  example: { title: string; line?: string };
}

/** A session's example: its name over what happened, where and on which App. */
const session = (what: string) => ({ title: "Fix the login redirect", line: `${what} · in web · Work` });

export const KINDS: Record<NotifyKind, KindWords> = {
  waiting: { id: "waiting", label: "A session waits for you", hint: "It asked a question or wants your approval.", when: "a session waits for you", icon: IconAsk, example: session("Waiting for your reply") },
  stuck: { id: "stuck", label: "A session looks stuck", hint: "No output for a while, with its work unfinished.", when: "a session looks stuck", icon: IconStateStuck, example: session("No output for a while") },
  limit: { id: "limit", label: "A session hits its usage limit", hint: "Its account ran out until the limit resets.", when: "a session hits its usage limit", icon: IconStateQuota, example: session("Hit its usage limit") },
  finished: { id: "finished", label: "A session finishes", hint: "It ended on its own, not stopped by you.", when: "a session finishes", icon: IconDone, example: session("Finished") },
  left_behind: { id: "left_behind", label: "A session leaves something running", hint: "Such as a dev server. Once per session.", when: "a session leaves something running", icon: IconBroom, example: session("Left 1 process running") },
  // AJ-E3615 (D-117): a session that broke (L3) reaches you under this switch too.
  crash: { id: "crash", label: "A session crashes or stops with an error", hint: "It stopped with an error, or crashed and was started again.", when: "a session crashes or stops with an error", icon: IconRestart, example: session("Stopped with an error") },
  // AJ-E2501: what AI Juggler notices itself.
  quota: { id: "quota", label: "An account is almost out of room", hint: "Its 5-hour or weekly window is nearly used up.", when: "an account is almost out of room", icon: IconGaugeLow, example: { title: "Work is almost out of room", line: "7% of its 5-hour window left" } },
  reset: { id: "reset", label: "An account has room again", hint: "Its window reset after it was almost out.", when: "an account has room again", icon: IconUsage, example: { title: "Work has room again — its 5-hour window reset", line: "Sessions on it can carry on" } },
  this_mac: { id: "this_mac", label: `${THIS_MACHINE} is getting tight`, hint: `Memory, disk or heat near its limit, as ${THIS_MACHINE} shows it.`, when: `${THIS_MACHINE} gets tight`, icon: IconComputer, example: { title: `${THIS_MACHINE} is getting tight` } },
  // AJ-E3817: on by default; the user asked for each watch when they set it.
  watch: { id: "watch", label: "Watches and reminders", hint: "A watch you set was met, or a reminder came due.", when: "a watch you set is met or a reminder comes due", icon: IconEye, example: { title: "Fix the login redirect", line: "Finished · your watch" } },
  // AJ-E3712: off by default, like every other kind.
  digest: { id: "digest", label: "Bot reports", hint: "When Bot writes a report. Finished sessions are told in it, not one each.", when: "a report is ready", icon: IconSparkle, example: { title: "Bot report" } },
};

/** The kinds in groups, as the pane lists them (TGL-3). */
export const KIND_GROUPS: readonly { label: string; kinds: readonly NotifyKind[] }[] = [
  { label: "Sessions", kinds: ["waiting", "stuck", "limit", "finished", "left_behind", "crash"] },
  { label: "Accounts", kinds: ["quota", "reset"] },
  { label: THIS_MACHINE, kinds: ["this_mac"] },
  { label: "Watches and Bot reports", kinds: ["watch", "digest"] },
];

/** Every kind, in the order the pane lists them. */
export const KIND_IDS: readonly NotifyKind[] = KIND_GROUPS.flatMap((group) => group.kinds);

/** "3 of 11 on". */
export function onCount(kinds: SystemNotificationsInfo): string {
  return `${KIND_IDS.filter((id) => kinds[id]).length} of ${KIND_IDS.length} on`;
}
