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
import { SESSION_PREFS_DEFAULT } from "../lib/ipc/session-prefs";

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

/** Settings › Sessions › Stuck after, until it's read (settings_policy.rs). */
const STUCK_AFTER_DEFAULT = SESSION_PREFS_DEFAULT.stuck_after_minutes;

/** The stuck hint: mid-task, no output and little processor use, for the
 * Stuck after minutes (juggler-supervisor heuristics.rs). */
function stuckHint(minutes: number): string {
  const time = minutes === 1 ? "1 minute" : `${minutes} minutes`;
  return `It's in the middle of a task but has shown no output, with little processor use, for ${time} (Stuck after, in Settings › Sessions).`;
}

/** A session's example: its name over what happened, where and on which App. */
const session = (what: string) => ({ title: "Fix the login redirect", line: `${what} · in web · Work` });

export const KINDS: Record<NotifyKind, KindWords> = {
  // 0.5.8: every hint says what you're told about, with the real trigger
  // (notifications/engine.rs, mod.rs, sources.rs; juggler-supervisor
  // heuristics.rs and machine.rs). The examples stay the backend's words.
  waiting: { id: "waiting", label: "A session waits for you", hint: "It asked you a question or wants your approval, and has waited as long as you set under When to tell me.", when: "a session waits for you", icon: IconAsk, example: session("Waiting for your reply") },
  // The hint's minutes are Settings › Sessions › Stuck after: see `kindHint`.
  stuck: { id: "stuck", label: "A session looks stuck", hint: stuckHint(STUCK_AFTER_DEFAULT), when: "a session looks stuck", icon: IconStateStuck, example: session("No output for a while") },
  limit: { id: "limit", label: "A session hits its usage limit", hint: "Its account ran out until the limit resets.", when: "a session hits its usage limit", icon: IconStateQuota, example: session("Hit its usage limit") },
  // A session in a Desktop or CLI app tells a finish at each turn's end;
  // with the Bot report notification on, finishes go in the report
  // (notifications/mod.rs, digest::carries_finishes).
  finished: { id: "finished", label: "A session finishes its work", hint: "It finished replying and went idle, or ended on its own (not when you stop it). If “A Bot report is ready” is on too, they arrive in the report instead, unless you're away.", when: "a session finishes its work", icon: IconDone, example: session("Finished") },
  left_behind: { id: "left_behind", label: "A session leaves something running", hint: "Such as a dev server. Once per session.", when: "a session leaves something running", icon: IconBroom, example: session("Left 1 process running") },
  // AJ-E3615 (D-117): a session that broke (L3) reaches you under this switch too.
  crash: { id: "crash", label: "A session crashes or stops with an error", hint: "It stopped with an error, or crashed and was restarted (restarted only while “Restart sessions that crash” is on, in Settings › Sessions).", when: "a session crashes or stops with an error", icon: IconRestart, example: session("Stopped with an error") },
  // AJ-E2501: what AI Juggler notices itself. The need opens at the first
  // level on a measured reading or a forecast under 45 minutes, and is
  // told once while it stays open (core alerts.rs, centre.rs).
  quota: { id: "quota", label: "An account is running low", hint: "It reached your first warning level under When to tell me, or will run out within about 45 minutes. One notification until it's under half used again.", when: "an account is running low", icon: IconGaugeLow, example: { title: "Work is almost out of room", line: "7% of its 5-hour window left" } },
  reset: { id: "reset", label: "An account has room again", hint: "An account that was running low is under half used again, usually because its 5-hour or weekly limit reset.", when: "an account has room again", icon: IconUsage, example: { title: "Work has room again — its 5-hour window reset", line: "Sessions on it can carry on" } },
  // Memory under 10 %, disk under 20 GB, the processor over 90 % for 60 s,
  // swap pressure or thermal throttling; at most every 30 minutes.
  this_mac: { id: "this_mac", label: `${THIS_MACHINE} is running short`, hint: "Low on memory or disk space (under 20 GB free), the processor busy for a minute, heavy swapping, or slowing down to cool off. At most every 30 minutes.", when: `${THIS_MACHINE} runs short`, icon: IconComputer, example: { title: `${THIS_MACHINE} is getting tight` } },
  // AJ-E3817: on by default; the user asked for each watch when they set it.
  watch: { id: "watch", label: "Watches and reminders", hint: "Something you asked to be told about happened, or a reminder came due. On unless you turn it off.", when: "something you asked to be told about happens or a reminder comes due", icon: IconEye, example: { title: "Fix the login redirect", line: "Finished · your watch" } },
  // AJ-E3712: off by default, like every other kind.
  digest: { id: "digest", label: "A Bot report is ready", hint: "Works only while “Write Bot reports” (below) is on. If “A session finishes its work” is on too, finished sessions arrive in the report, not one notification each.", when: "a Bot report is ready", icon: IconSparkle, example: { title: "Bot report" } },
};

/** A kind's hint, with what only Settings knows: the stuck one names the
 * real Stuck after minutes from Settings › Sessions (KINDS holds the
 * default's words). */
export function kindHint(id: NotifyKind, stuckAfterMinutes: number = STUCK_AFTER_DEFAULT): string {
  return id === "stuck" ? stuckHint(stuckAfterMinutes) : KINDS[id].hint;
}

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
