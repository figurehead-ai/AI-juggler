/**
 * Home's Your apps card, the runway under each App (the maintainer's
 * ruling, 0.5.8: "Every App is going to be connected to an account, so we
 * can just show apps and include the accounts in the app"). Home had a
 * second card, "Runway by account", that said much of what Your apps
 * said; now each App's row carries its Account's room, compact:
 *
 * - measured (0.5.8 order): the Account (its dot and name, its page),
 *   the thin bar (its colour by the room, PAT-COLOR, `lib/runway-look`),
 *   then one fact line: "31% left · resets Fri 7:00 AM", with "as of 4 h
 *   ago" when the reading is old; an estimate says "About 42% left
 *   (estimated)"; used up, a red bar and the fact line in red ("Out ·
 *   resets 7:00 AM tomorrow"), no pill;
 * - not measured: the Account, then one plain line, no bar ("Limits not measured yet ·
 *   How it's measured ›", the one `MeasureLimits` control), or the tool's
 *   own reason ("Grok Build doesn't report its limits to AI Juggler yet");
 * - no Account known: "Sign-in not known yet" (a CLI App's Sign in
 *   again ›), "Not signed in · Sign in ›"; never "Account unknown".
 *
 * Apps on one Account each show the same room (one runway per Account,
 * D-62): each row stands alone. The room comes from the one runway
 * (`runwayOf`, `accountDisplay`), as every screen reads it.
 */
import { memo, type JSX } from "react";
import { AccountAvatar } from "./Avatar";
import { MeasureLimits } from "./MeasureLimits";
import { runwayOf, type Runway } from "./AccountRunway";
import { attentionLevel, type AttentionLevel } from "../lib/attention";
import { signedIn } from "../lib/bridge";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import { LOW_LEFT } from "../lib/room";
import { roomMarkFrom, type RoomMark } from "../lib/room-mark";
import { RUNWAY_FILL, runwayState, runwayWidth } from "../lib/runway-look";
import { same } from "../lib/same";
import { signInFolder } from "../lib/sign-in-folder";
import { accountDisplay, accountName, accountOfApp, accountOfProfile, listsApps, type SubscriptionInfo } from "../lib/subscriptions";
import { openAccount } from "../lib/accounts-page";
import { resetsWords } from "../lib/time-words";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

/** What Home has read that the rows' runway needs. */
export interface AppRunwayReads {
  /** The CLI folders (their names, sign-ins and tools). */
  accounts: readonly AccountInfo[];
  /** The Accounts, `null` until read. */
  subscriptions: readonly SubscriptionInfo[] | null;
  quota: QuotaDisplayData[];
  /** The readings have answered once. */
  quotaKnown: boolean;
  sessions: readonly InstanceInfo[];
}

/** The Account a row names: its key, name, page and mark. */
interface RunwayAccount {
  name: string;
  /** Its page (`openAccount`), when it's a stored Account. */
  id: string | null;
  /** Its mark: the Account, or the folder that stands for it. */
  mark: SubscriptionInfo | { folder: string };
  /** Its own colour once signed in; else the neutral ring. */
  colour: boolean;
}

/** One App's runway, as its row draws it (plain data: the row draws again
 * only when it changes). */
export type AppRunwayView =
  | { kind: "pending" }
  | {
      kind: "room";
      account: RunwayAccount;
      left: number;
      credits: boolean;
      /** D-181: the figure is the estimate since an old reading. */
      estimated: boolean;
      out: boolean;
      /** The figure: "31% left", "Low · 12% left", "About 42% left (estimated)". */
      figure: string;
      /** After the figure: when it resets, how old the reading is. */
      facts: string[];
      level: AttentionLevel;
      /** Out: the one Out mark. */
      mark: RoomMark | null;
      /** The sessions working on the Account now (the Out chip's level). */
      live: number;
      /** The runway's whole words (the line's tooltip). */
      full: string;
    }
  | {
      kind: "unmeasured";
      account: RunwayAccount;
      words: string;
      /** Where "Measure its limits ›" or "How it's measured ›" asks. */
      measure: { folders: string[]; tool: string } | null;
    }
  | {
      kind: "no-account";
      words: string;
      /** Why, for its tooltip. */
      why: string | null;
      /** The fix: the CLI folder to sign in, and its button's words. */
      signIn: { folder: string; label: string; words: string } | null;
    };

/** D-117's live statuses: a session in one works on its Account now. */
const LIVE = new Set(["starting", "running", "waiting_user", "stuck", "quota_blocked"]);

/** A runway figure's colour by level: neutral, amber, red (D-117). */
const LEVEL_TEXT: Record<AttentionLevel, string> = { 0: "text-ink-2", 1: "text-ink-2", 2: "text-warning", 3: "text-danger" };

/** What a row says while an App's Account isn't known (D-63 as amended:
 * never a guess, never "Account unknown"). */
export const SIGN_IN_NOT_KNOWN = "Sign-in not known yet";

/** The Account App `appId` (on folder `folderId`) is on, the rule
 * `roomMarkOfApp` reads by (AJ-E3210, D-135): a desktop App by its own
 * sign-in's Account, as the list names each Account's Apps (none while
 * that isn't known yet: never its folder's guess); a CLI App, or one the
 * list can't place, by its folder's. `undefined`: none known. */
function accountOfHomeApp(appId: string | null, folderId: string | null, rows: readonly SubscriptionInfo[]): SubscriptionInfo | undefined {
  const listed = listsApps(rows);
  const desktop = appId?.startsWith("app:") === true;
  const own = appId && listed ? accountOfApp(rows, appId) : undefined;
  if (own || (desktop && listed)) return own;
  return folderId ? accountOfProfile(rows, folderId) : undefined;
}

/** "Sign in" for a CLI App's folder; a desktop App signs itself in. */
function signInOf(appId: string | null, folder: AccountInfo | undefined, words: string): { folder: string; label: string; words: string } | null {
  if (!folder || appId?.startsWith("app:")) return null;
  return { folder: folder.id, label: folder.label, words };
}

/** Why an App has no runway to show, when it has none (`null`: it has
 * one, its Account's or its folder's own). */
function noRoom(appId: string | null, folder: AccountInfo | undefined, account: SubscriptionInfo | undefined, rows: readonly SubscriptionInfo[] | null): AppRunwayView | null {
  if (rows && !account && appId?.startsWith("app:") === true && listsApps(rows)) {
    return { kind: "no-account", words: SIGN_IN_NOT_KNOWN, why: "It shows once this app has run a session that names its sign-in.", signIn: null };
  }
  if (account?.state === "signed_out" || (!account && folder && !signedIn(folder.login_state))) {
    return { kind: "no-account", words: "Not signed in", why: null, signIn: signInOf(appId, folder, "Sign in") };
  }
  if (account?.state === "unverified" && !account.service) {
    return { kind: "no-account", words: SIGN_IN_NOT_KNOWN, why: account.reason, signIn: signInOf(appId, folder, "Sign in again") };
  }
  // Nothing to read a runway by yet (a desktop App before its folder is known).
  if (!account && !folder) return rows ? { kind: "no-account", words: SIGN_IN_NOT_KNOWN, why: null, signIn: null } : { kind: "pending" };
  return null;
}

/** An unmeasured runway's line: "Limits not measured yet" ("· used 1.2M"
 * is the Usage page's), or the runway's own words (the tool's reason, a
 * last reading), and where to measure it when it can be. */
function unmeasured(run: Runway, display: QuotaDisplayData | undefined, named: RunwayAccount, folders: string[], tool: string | null): AppRunwayView {
  const notMeasured = run.words.startsWith("Not measured");
  const measurable = !display?.unavailable_reason && (notMeasured || run.words.startsWith("Last reading"));
  return { kind: "unmeasured", account: named, words: notMeasured ? "Limits not measured yet" : run.words, measure: measurable && tool ? { folders, tool } : null };
}

/** The figure: "31% left", "Low · 12% left", "About 42% left (estimated)",
 * or its credits' words. */
function figureOf(run: Runway & { left: number }, credits: boolean): string {
  if (credits) return run.words.replace(/ \(as of [^)]*\)$/, "");
  const low = run.left > 0 && run.left <= LOW_LEFT;
  if (run.estimated) return `${low ? "Low · about" : "About"} ${run.left}% left (estimated)`;
  return `${low ? "Low · " : ""}${run.left}% left`;
}

/** What follows the figure: when it resets; an old reading's age ("as of
 * 4 h ago", F-rc3c-1; an estimate's old reading is in its tooltip); a
 * session's own reading says so. */
function factsOf(run: Runway, credits: boolean, now: number): string[] {
  const resets = run.resetsAtMs != null && run.resetsAtMs > now ? resetsWords(run.resetsAtMs, now) : null;
  const age = !credits && !run.estimated ? (run.age ?? null) : null;
  // 0.5.8: no "from its latest session" (jargon); an old reading says its age.
  return [resets, age].filter((part): part is string => part !== null);
}

/** A measured runway, as the row draws it. */
function measuredView(run: Runway & { left: number }, named: RunwayAccount, live: number, now: number): AppRunwayView {
  const credits = run.credits != null;
  // D-181: an estimate at 0 is "About 0% left", never the vendor's Out.
  const out = !credits && run.left <= 0 && run.estimated !== true;
  // An estimated reset says "about" (`roomMarkOf`'s rule).
  const mark = out ? roomMarkFrom(0, run.resetsAtMs ?? null, run.window?.badge === "estimated", now, run.age ?? null) : null;
  return {
    kind: "room",
    account: named,
    left: run.left,
    credits,
    estimated: run.estimated === true,
    out,
    figure: figureOf(run, credits),
    facts: factsOf(run, credits, now),
    level: attentionLevel({ need: "quota", left: run.left, liveSessions: live }),
    mark,
    live,
    full: [run.words, run.resets].filter(Boolean).join(" · "),
  };
}

/** One App's runway: its Account's (or, before the Accounts answer, or
 * for a folder no Account lists, its folder's own, as it stands for
 * itself), or why there's none. */
export function appRunway(appId: string | null, folderId: string | null, reads: AppRunwayReads, now: number = Date.now()): AppRunwayView {
  const folder = folderId ? reads.accounts.find((one) => one.id === folderId) : undefined;
  const account = reads.subscriptions ? accountOfHomeApp(appId, folderId, reads.subscriptions) : undefined;
  const none = noRoom(appId, folder, account, reads.subscriptions);
  if (none || (!account && !folder)) return none ?? { kind: "pending" };
  const folders = account ? account.profiles.map((profile) => profile.id) : [folder!.id];
  const ids = new Set(folders);
  const display = account ? accountDisplay(account, reads.quota) : reads.quota.find((q) => q.account === folder!.id);
  const theirs = reads.sessions.filter((s) => s.account_id !== null && ids.has(s.account_id));
  const run = runwayOf(display, [...theirs], now);
  const named: RunwayAccount = account
    ? { name: accountName(account), id: account.account_id ?? null, mark: account, colour: account.state === "signed_in" }
    : { name: folder!.label, id: null, mark: { folder: folder!.id }, colour: false };
  if (run.left !== null) return measuredView({ ...run, left: run.left }, named, theirs.filter((s) => LIVE.has(s.status)).length, now);
  // Before the first reading: the bar's track holds the row's height.
  if (!reads.quotaKnown && !display) return { kind: "pending" };
  return unmeasured(run, display, named, folders, account?.tool ?? folder?.provider ?? null);
}

/** The runway in words, for the row's description (what a screen reader
 * says on its name and its Go to) and the tests. */
export function appRunwayWords(view: AppRunwayView): string | null {
  if (view.kind === "pending") return null;
  if (view.kind === "no-account") return view.words;
  if (view.kind === "unmeasured") return `On ${view.account.name}: ${view.words}`;
  return `On ${view.account.name}: ${view.out && view.mark ? view.mark.label : [view.figure, ...view.facts].join(" · ")}`;
}

/** The thin bar (D-118's runway meter, now under each App), its colour by
 * the room's state (PAT-COLOR, `lib/runway-look`): green, teal, amber, a
 * full red bar when out. */
function RunwayMeter({ left, soft }: { left: number; soft: boolean }): JSX.Element {
  // `soft`: credits carry the work on, or the figure is an estimate (D-181:
  // never Out from an estimate): low at 0, not the red Out bar.
  const state = runwayState(left, soft);
  // Decoration: the line under it says the room in words (and the row's
  // name and action are described by that line), as the Accounts cards' bars.
  return (
    <div aria-hidden="true" className="h-1 overflow-hidden rounded-full bg-surface-3" data-testid="home-app-runway-meter">
      <div className={"h-full rounded-full " + RUNWAY_FILL[state]} style={{ width: `${runwayWidth(left, state)}%` }} data-state={state} />
    </div>
  );
}

/** The Account's dot and name; its name opens its page (D-62). */
function AccountName({ account }: { account: RunwayAccount }): JSX.Element {
  return (
    <span className="inline-flex min-w-0 items-center gap-1.5 whitespace-nowrap">
      <AccountAvatar tone={account.colour ? "colour" : "neutral"} account={account.mark} label={account.name} size={8} />
      {account.id ? (
        <button type="button" onClick={() => openAccount(account.id!)} title={`Open ${account.name}'s page`} className="min-w-0 truncate rounded text-left font-medium text-ink-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="home-app-account">
          {account.name}
        </button>
      ) : (
        <span className="min-w-0 truncate font-medium text-ink-2" data-testid="home-app-account">
          {account.name}
        </span>
      )}
    </span>
  );
}

/** D-103.4's link look (an ink-2 link, underlined on hover), as `MeasureLimits`. */
const LINK = "rounded font-medium text-ink-2 underline-offset-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** AJ-E805 R3 (idle CPU): one App's runway, drawn again only when what it
 * shows changed (its props compared as data). `id` names its line, which
 * the row's name and Go to are described by. */
export const AppRunway = memo(function AppRunway({ view, id }: { view: AppRunwayView; id: string }): JSX.Element {
  if (view.kind === "pending") {
    return <div className="mt-1 h-1 rounded-full bg-surface-3" aria-hidden="true" data-testid="home-app-runway-pending" />;
  }
  if (view.kind === "no-account") {
    const { signIn } = view;
    return (
      <span className="flex flex-wrap items-baseline gap-x-2 text-label text-muted" data-testid="home-app-runway" data-kind="no-account">
        <span id={id} title={view.why ?? undefined}>{view.words}</span>
        {signIn && (
          <button type="button" onClick={() => signInFolder(signIn.folder, signIn.label)} className={LINK} data-testid="home-app-sign-in">
            {signIn.words} ›<span className="sr-only"> — {signIn.label}</span>
          </button>
        )}
      </span>
    );
  }
  // 0.5.8 (the coordinator's eye check): one record per row, in reading
  // order: the Account (its one dot and its name, as the Accounts page
  // names it), its bar, then one fact line. Out is that fact line in red
  // with the red bar, no pill.
  if (view.kind === "unmeasured") {
    return (
      <span id={id} className="flex min-w-0 flex-col gap-0.5 pt-1 text-label text-muted" data-testid="home-app-runway" data-kind="unmeasured">
        <span className="block min-w-0">
          <AccountName account={view.account} />
        </span>
        <span className="flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
          <span>{view.words}</span>
          {view.measure && <MeasureLimits folders={view.measure.folders} tool={view.measure.tool} name={view.account.name} />}
        </span>
      </span>
    );
  }
  return (
    <span id={id} className="flex min-w-0 flex-col gap-1 pt-1" data-testid="home-app-runway" data-kind="room" data-level={view.level}>
      <span className="block min-w-0 text-label">
        <AccountName account={view.account} />
      </span>
      <RunwayMeter left={view.left} soft={view.credits || view.estimated} />
      <span className="block min-w-0 overflow-hidden text-label text-muted" title={view.full}>
        {view.out && view.mark ? (
          // H35 (calm attention): the word is red under live work (L3); with
          // nothing running it is a quiet note, the red bar says Out.
          <span className={"font-medium " + (view.level === 3 ? "text-danger" : "text-ink-2")} data-testid="home-app-out" data-kind={view.mark.kind} data-level={view.level} title={view.mark.title}>
            {view.mark.label}
          </span>
        ) : (
          <span className="meta-line">
            <span className={"whitespace-nowrap font-medium tabular-nums " + LEVEL_TEXT[view.level]} data-testid="home-app-figure">
              {view.figure}
            </span>
            {view.facts.map((fact) => (
              // A long fact ("resets at 10:00 AM tomorrow") wraps in a
              // narrow column instead of being cut off.
              <span key={fact} className="min-w-0" data-testid="home-app-fact">
                {fact}
              </span>
            ))}
          </span>
        )}
      </span>
    </span>
  );
}, same);
