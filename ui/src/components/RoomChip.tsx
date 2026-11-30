/**
 * 0.4.1: the one "Out" mark (`lib/room-mark`), drawn as the session
 * header's state chip is: a rounded chip, its tone's border and wash, an
 * icon and the words. Out is the danger tone with an empty gauge; low the
 * calmer amber with a low one. `size="sm"` for rows and cards, `md` for a
 * page's header; `compact` where a line is tight (the rail's App header):
 * "Out", the reset in its title. Its title says the whole of it.
 */
import { useMemo, type JSX } from "react";
import { attentionLevel, type AttentionLevel } from "../lib/attention";
import { IconGaugeEmpty, IconGaugeLow } from "./icons";
import { WARNING_CHIP } from "./primitives";
import type { RoomMark } from "../lib/room-mark";
import { READINGS_EVERY_MS, useQuotaDisplays } from "../lib/kept-reads";
import { useSubscriptions } from "../lib/subscriptions";
import { accountMark, liveOnAccount, liveOnRoom, roomCountWords, roomCounts, roomMarkOfApp, workingRows, type WorkingRow } from "../lib/room-mark";
import { useConversations } from "../lib/conversations";
import type { SubscriptionInfo } from "../lib/subscriptions";
import { clocksWhole } from "../lib/time-words";
import { openAccounts } from "../lib/accounts-filter";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

// AJ-E1550 (PAT-SURF, PAT-COLOR): the level's tint and its words in the
// level's colour (AA), with its icon; no edge (Increase Contrast's frame).
const TONE: Record<RoomMark["kind"], string> = {
  out: "border-frame bg-danger-soft text-danger",
  // 0.5.1 F76: the kit's one warning chip (no amber behind words).
  low: `border-frame ${WARNING_CHIP}`,
};

/** D-117 (AJ-E3607): where the caller knows the level of the room it
 * marks (the live work on it), room nothing live depends on is a note
 * (L1): the neutral chip with ink-2 words and a quiet (muted) glyph, Out
 * and low alike, never a loud word or a loud glyph (COL-4; H35, 0.5.4:
 * an L1 note's icon is quiet everywhere, as AJ-E3609/E3610's are; its
 * red glyph read as L3). Its tone is loud at its level: Out red while
 * work runs on it (L3), low amber when a session works at 10 % or less
 * (L2). */
const NOTE = "border-frame bg-surface-2 text-ink-2";

/** The mark's level with `live` sessions working on the room it marks
 * (the one quota rule, `attentionLevel`); unset `live`: unknown. */
export function roomLevel(mark: RoomMark, live: number | undefined): AttentionLevel | undefined {
  if (live === undefined) return undefined;
  return attentionLevel({ need: "quota", left: mark.left ?? (mark.kind === "out" ? 0 : 25), liveSessions: live });
}

/** Whether the mark is loud at `level` (unknown: always, as before D-117's
 * level reached the caller). */
function loudAt(kind: RoomMark["kind"], level: AttentionLevel | undefined): boolean {
  return level === undefined || level >= (kind === "out" ? 3 : 2);
}

export function RoomChip({ mark, size = "sm", compact = false, iconOnly = false, brief = false, live, testId = "room-chip" }: { mark: RoomMark | null; size?: "sm" | "md"; compact?: boolean; iconOnly?: boolean; /** Its icon and short word ("Out"): when it resets is said beside it (Home's runway line, F43). */ brief?: boolean; /** D-117: the sessions working on the room it marks; with none, Out and low are notes. Unset: loud, as before. */ live?: number; testId?: string }): JSX.Element | null {
  if (!mark) return null;
  const level = roomLevel(mark, live);
  const Icon = mark.kind === "out" ? IconGaugeEmpty : IconGaugeLow;
  // D-100 (the 0.4.2 review): in the rail's App header the mark is its
  // icon alone (its words on hover), so the App's name keeps the room.
  // D-118 (one quiet mark per need, the rail calm): a glyph, no amber or
  // red disc: low room is a note (muted), Out its danger glyph; the loud
  // copy of a need is its Needs you row. H35 (0.5.4): Out is red only at
  // its level (L3, work runs on the Account); with nothing running it is
  // a note, its glyph muted as low's.
  if (iconOnly) {
    return (
      <span title={mark.title} data-testid={testId} data-kind={mark.kind} data-level={level} className={`inline-flex size-[18px] shrink-0 items-center justify-center ${mark.kind === "out" && loudAt(mark.kind, level) ? "text-danger" : "text-muted"}`}>
        <Icon aria-hidden="true" width={11} height={11} />
        <span className="sr-only">{mark.title}</span>
      </span>
    );
  }
  // 0.4.5 (the maintainer's 0.4.4 finding: "Out · resets 6:00 AM
  // tomorrow" ran past Home's narrowest app card): never wider than its
  // container; words that don't fit go on to a second line inside it,
  // the icon beside the first, a clock never parted from its AM. One
  // line is drawn exactly as before: the icon sits in a line-tall box,
  // centred as it was, and each size's corner is half its one-line
  // height (line, padding and border: md 26, sm 20, compact 18 px), what
  // `rounded-full` came to; two lines are a rounded box, not a capsule
  // whose ends crowd the icon.
  const box =
    size === "md"
      ? "gap-1.5 px-2.5 py-0.5 text-meta leading-5 rounded-[13px]"
      : compact
        ? "gap-0.5 px-1 text-label leading-4 rounded-[9px]"
        : "gap-1 px-1.5 py-px text-label leading-4 rounded-[10px]";
  return (
    // Screen readers hear its title as text (an aria-label on a plain
    // span is prohibited: axe's aria-prohibited-attr); sighted users see
    // the short word and get the title on hover.
    <span
      title={mark.title}
      data-testid={testId}
      data-kind={mark.kind}
      data-level={level}
      className={`inline-flex max-w-full shrink-0 items-start border font-semibold ${box} ${loudAt(mark.kind, level) ? TONE[mark.kind] : NOTE}`}
    >
      {/* Compact (the rail's App header) is the red word alone: its icon
          took the room the App's name needs ("Work M…", the 0.4.1 gate). */}
      {!compact && (
        <span className={`flex shrink-0 items-center ${size === "md" ? "h-5" : "h-4"} ${loudAt(mark.kind, level) ? "" : "text-muted"}`} data-testid={`${testId}-glyph`}>
          <Icon aria-hidden="true" width={size === "md" ? 14 : 12} height={size === "md" ? 14 : 12} />
        </span>
      )}
      <span aria-hidden="true" className="min-w-0 break-words">
        {compact || brief ? mark.short : clocksWhole(mark.label)}
      </span>
      <span className="sr-only">{mark.title}</span>
    </span>
  );
}

/** The mark for folder `profileId`, from the shared reads every screen
 * uses (the readings kept for half a minute, the Accounts). F-rc3c-3:
 * the Accounts are read as often as the readings (a mark stays drawn in
 * the rail; read once, a folder that moved Accounts was still counted in
 * the one it left, its new reading marking that one Out). */
export function useRoomMark(profileId: string | null | undefined, sessions: readonly InstanceInfo[] = [], appId: string | null = null): RoomMark | null {
  const { displays } = useQuotaDisplays();
  const accounts = useSubscriptions(0, !!profileId || !!appId, READINGS_EVERY_MS);
  // AJ-E3210: an App's mark is its own Account's (a Claude app profile
  // and its CLI on one folder can be on two).
  return roomMarkOfApp(appId, profileId, accounts, displays, sessions);
}

/** H35: what a rail mark is given to know its level: AI Juggler's
 * sessions (the live ones other apps run are read here), and the keys of
 * its App's own rows. */
export interface RoomWork {
  sessions: readonly InstanceInfo[];
  own?: readonly string[];
}

/** H35: the work running now (`workingRows`), from `sessions` and the
 * conversations every screen shares; `null` while not `wanted`. */
function useWorking(sessions: readonly InstanceInfo[] | undefined, wanted = true): WorkingRow[] | null {
  const { all } = useConversations();
  return useMemo(() => (wanted && sessions !== undefined ? workingRows(sessions, all) : null), [wanted, sessions, all]);
}

/** H35 (D-117): the live work on the room the mark of folder `profileId`
 * (App `appId`) reads (`liveOnRoom`), for `RoomChip`'s `live`; read only
 * while there is a mark (`wanted`). Without `work`: unknown (loud, as
 * before D-117's level reached the caller). */
export function useRoomLive(profileId: string | null | undefined, appId: string | null, work: RoomWork | undefined, wanted: boolean): number | undefined {
  const reads = wanted && work !== undefined;
  const accounts = useSubscriptions(0, reads && (!!profileId || !!appId), READINGS_EVERY_MS);
  const working = useWorking(work?.sessions, reads);
  return work === undefined ? undefined : liveOnRoom(appId, profileId, accounts, working ?? [], work.own);
}

/** H35: whether an Account out of room has work running on it (Out's
 * L3, by the one level rule, `roomLevel`): the top bar's count is loud
 * only then. */
function outWithWork(accounts: readonly SubscriptionInfo[] | null, displays: Parameters<typeof accountMark>[1], working: readonly WorkingRow[], now: number = Date.now()): boolean {
  return (accounts ?? []).some((account) => {
    const mark = accountMark(account, displays, now);
    return mark?.kind === "out" && loudAt("out", roomLevel(mark, liveOnAccount(account, working)));
  });
}

/** The chip for folder `profileId`, read where it's drawn; `appId`: the
 * App it marks (AJ-E3210: by that App's own Account). */
export function ProfileRoomChip({ profileId, appId = null, size, compact, live, testId }: { profileId: string | null | undefined; appId?: string | null; size?: "sm" | "md"; compact?: boolean; live?: number; testId?: string }): JSX.Element | null {
  return <RoomChip mark={useRoomMark(profileId, [], appId)} size={size} compact={compact} live={live} testId={testId} />;
}

/** An Account's own mark (its page's header): by its readings, wherever
 * they were read (AJ-E3210: an Account only a Claude app profile is on
 * has no folder of its own). */
export function useAccountRoomMark(account: SubscriptionInfo): RoomMark | null {
  const { displays } = useQuotaDisplays();
  return accountMark(account, displays);
}

/** D-87, 0.4.1: the top bar's calm count of Accounts out of room or low
 * ("1 account out"), with the gauge, beside This Mac's line; a click
 * opens Accounts on the out ones (0.4.2), or the low ones when none is
 * out. Nothing when every account has room. D-117 (c2) and D-118's mock:
 * chrome spends no colour on a note: a ghost button, no fill or border
 * (no amber fill anywhere, budget rule 2); low room is a note (L1) in
 * muted words. Runway by account and Needs you carry the loud copy when
 * live work is on it. H35 (0.5.4): Out is the danger word only while
 * work runs on an out Account (L3, `outWithWork`); out with nothing
 * running is a note (L1): muted, still saying how many are out.
 * Without `sessions`: unknown, the danger word as before. */
export function RoomCount({ sessions }: { sessions?: readonly InstanceInfo[] } = {}): JSX.Element | null {
  const { displays } = useQuotaDisplays();
  const accounts = useSubscriptions(0, true, READINGS_EVERY_MS);
  const working = useWorking(sessions);
  const counts = roomCounts(accounts, displays);
  const words = roomCountWords(counts);
  if (!words) return null;
  const out = counts.out > 0;
  const loud = out && (working === null || outWithWork(accounts, displays, working));
  const Icon = out ? IconGaugeEmpty : IconGaugeLow;
  return (
    <button
      type="button"
      // 0.4.2: it lands on what it says: the out Accounts (by the filter's
      // id, lib/accounts-filter); only low ones: Accounts, low ones marked.
      onClick={() => openAccounts(out ? "out" : "low")}
      title={`${words}: show ${counts[out ? "out" : "low"] === 1 ? "it" : "them"} in Accounts`}
      data-testid="header-room-count"
      data-kind={out ? "out" : "low"}
      data-level={out && working !== null ? (loud ? 3 : 1) : undefined}
      className={`btn-ghost inline-flex h-7 shrink-0 items-center gap-1 whitespace-nowrap rounded-full px-1.5 text-meta font-medium outline-none focus-visible:ring-2 focus-visible:ring-accent/60 ${loud ? "text-danger" : "text-muted"}`}
    >
      <Icon aria-hidden="true" width={13} height={13} />
      {/* Its number alone until the bar has room for its words (the
          header fits one row at 1024 and 1280 with the list open). */}
      <span aria-hidden="true" className="tabular-nums @min-[1180px]/header:hidden">{counts.out > 0 ? counts.out : counts.low}</span>
      <span className="sr-only @min-[1180px]/header:not-sr-only">{words}</span>
    </button>
  );
}
