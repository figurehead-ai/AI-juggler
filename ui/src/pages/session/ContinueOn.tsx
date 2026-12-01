/**
 * AJ-E2108 — Continue in another app (D-62), on a session's page: the
 * accounts with their profiles beneath, of every tool, how much each has
 * left, the move's badge and a one-line check of what the profile lacks.
 * A profile on the session's own account gives no new room (one runway);
 * only another App on its own folder is offered (F94, by its App id). The click opens the switch screen (AJ-E1542/1543).
 * Another app's session is read, never touched, and continues on the
 * other account while it stays open in its app. 0.3: Save handover… at
 * its foot. F40: the dialog's "Now in" is its App by id (ADR-0032).
 * D-103.3: reading an ended session stays quiet. The card is folded, as
 * a terminal session's is: its account's notice one quiet line under its
 * title, and the search for room starts only when the user opens it (or
 * ⌘⇧H, the header's or the bell's Continue), never on opening the page. A
 * live one lists its apps at once, as before.
 */
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { useHandoverFocus } from "../../lib/handover-focus";
import { Card } from "../../components/primitives";
import { RoomChip } from "../../components/RoomChip";
import { roomMarkFrom } from "../../lib/room-mark";
import { Pill } from "../../components/Pill";
import { WhyButton } from "../../components/WhyTip";
import { RoomLine, StartThereLink } from "../../components/SwitchTargetRows";
import { BadgeLine, RoomTag, SuggestedTag, TargetButton, TargetLogo } from "../../components/switch/TargetCard";
import { switchTargets, type PickTarget, type SwitchTargetData } from "../../lib/ipc/switch-targets";
import type { QuotaDisplayData } from "../../lib/ipc/quota";
import type { SwitchBackSuggestionData } from "../../lib/ipc/switchBack";
import { switchSetupCheck, type SetupCheckInfo } from "../../lib/ipc/switchSetup";
import { accountOfTarget, cliAppsFirst, NOT_SIGNED_IN, rankTargets, roomless, signInWords, type RoomTarget, type TargetRoom } from "../../lib/room-targets";
import { accountNamesApart, accountOfProfile, type SubscriptionInfo } from "../../lib/subscriptions";
import { appWords, sessionAppName, type SessionModel } from "./model";
import { useSessionApp } from "./AccountMenu";
import { targetApp, useTargetApp, type FolderTarget, type TargetApp } from "../../lib/apps";
import type { RailPlace } from "../../lib/rail-items";
import { CardTitle } from "./CardTitle";
import { toolSpec } from "../../lib/tools";
import { SaveHandover } from "../../components/HandoverView";
import { ContinueDialog } from "../../components/ContinueDialog";
import { ContinueFold } from "../../components/ContinueSummary";
import { FoldedLines, useFold } from "./ContinueFold";

/** A target App (D-62: a tool on one of its folders), as the page shows it; AJ-E2317: `placeId`, the desktop App it is. */
export type Target = {
  profileId: string;
  label: string;
  /** The App's name ("Codex · Personal"), as the rail says it; its
   * label when its tool isn't known. */
  name?: string;
  recipeId: string;
  placeId?: string | null;
  blocked: string | null;
  /** 0.3.4: held back because its tool's first-run setup isn't done there
   * ("Start a session on it" does it). */
  setupNeeded: boolean;
  /** 0.3.5: its tool's own first run isn't done there; the switch does it. */
  firstRun?: boolean;
  /** AJ-E213: its own App isn't signed in: no room is shown for it. */
  signedOut?: boolean;
  /** AJ-E213: the App it is, by its App id (`cli:<folder>` for a CLI App). */
  appId?: string | null;
  /** What the move carries ("Full story, fresh start · Beta"), when known. */
  badge: { words: string; validated: boolean } | null;
  /** Another tool than the session's. */
  crossTool: boolean;
  /** Its tool (its App's icon), when known. */
  tool?: string | null;
  /** A desktop App's mark, when it's one (`lib/apps`' `targetApp`). */
  mark?: RailPlace | null;
  /** Its account's room, as Home's Runway reads it (`lib/room-targets`). */
  room: TargetRoom | null;
  /** The one with the most room (the one order by room, `lib/room`). */
  suggested: boolean;
};

/** 0.3.5: a target whose tool hasn't done its own first run (a Claude app
 * profile's folder) says the switch does it, after what else it needs. */
export function withFirstRun(words: string | null, firstRun: boolean): string | null {
  if (!firstRun) return words;
  return words ? `${words} · its first-run setup too` : "Its first-run setup is done as it switches";
}

/** The one-line check, in words. */
export function setupWords(check: SetupCheckInfo | null | undefined): string | null {
  if (check === undefined) return null;
  if (check === null) return "Couldn't check its setup";
  if (check.offers.length === 0) return "Ready: same tools set up";
  // What this conversation didn't use doesn't count against the target
  // (`null`: the tool doesn't say, so it counts).
  const offers = check.offers.filter((offer) => offer.used !== false);
  if (offers.length === 0) return "Ready: has what this conversation used";
  const kinds = new Set(offers.map((offer) => offer.kind));
  const what =
    kinds.size === 1 && kinds.has("mcp-server")
      ? `${offers.length} MCP ${offers.length === 1 ? "server" : "servers"}`
      : `${offers.length} ${offers.length === 1 ? "thing" : "things"}`;
  const yours = offers.some((offer) => offer.verdict !== "copy");
  return `Needs ${what}, ${yours ? "some set up by you" : "set up as it switches"}`;
}

/** Targets grouped by account (AJ-E213: each App's own), the session's own account apart. */
export function byAccount(targets: Target[], accounts: SubscriptionInfo[], sourceProfile: string) {
  const source = accountOfProfile(accounts, sourceProfile);
  const groups = new Map<string, { account: SubscriptionInfo | undefined; targets: Target[] }>();
  for (const target of targets) {
    const account = accountOfTarget({ account_id: target.profileId, place_id: target.placeId ?? null, app_id: target.appId ?? undefined }, accounts);
    const key = target.profileId === sourceProfile ? `own:${sourceProfile}` : (account?.key ?? (target.placeId ? `app:${target.placeId}` : `profile:${target.profileId}`));
    const group = groups.get(key) ?? { account, targets: [] };
    group.targets.push(target);
    groups.set(key, group);
  }
  const same = source?.state === "signed_in" ? (groups.get(source.key)?.targets ?? []) : [];
  if (source) groups.delete(source.key);
  // SK48-8 (the 0.5.0 walk, F3): twins listed together carry their tool.
  const named = accountNamesApart([...groups.values()].flatMap((group) => (group.account ? [group.account] : [])));
  const others = [...groups.values()].map((group) => ({ ...group, name: group.account ? named(group.account) : group.targets[0]!.label }));
  return { others, sameAccount: same };
}

/** The backend's rows as the page's targets: never the App it is in (F94: `sourceApp`, by its id; its own folder in a terminal is
 * Continue in AI Juggler), but its own folder's other desktop App is one. Ranked rows (`rankTargets`) keep their order,
 * room and suggestion. */
export function targetsOf(rows: Array<SwitchTargetData | RoomTarget>, ownProfile: string, appOf: (target: FolderTarget) => TargetApp = (target) => targetApp(target, { stored: [], places: [], listed: false }), sourceApp: string | null = null): Target[] {
  return rows
    .filter((row) => (row.place_id ? row.place_id !== sourceApp : row.account_id !== ownProfile))
    .map((row) => {
      // The App it's reached through (K3: a profile's folder is that profile's; AJ-E2317: by its place id).
      const app = appOf({ folder: row.account_id, tool: row.provider, label: row.account_label, placeId: row.place_id ?? null, appId: row.app_id ?? null });
      return {
        room: "room" in row ? row.room : null,
        suggested: "room" in row ? row.suggested : false,
        profileId: row.account_id,
        label: row.account_label,
        name: app.name,
        mark: app.mark,
        recipeId: row.recipe_id,
        placeId: row.place_id ?? null,
        blocked: row.filtered_reason,
        setupNeeded: row.held_back === "set_up",
        firstRun: row.first_run === true,
        signedOut: row.signed_out === true,
        appId: row.app_id ?? null,
        badge: row.badge ? { words: row.badge, validated: row.validated } : null,
        crossTool: row.cross_provider,
        tool: row.provider ?? null,
      };
    });
}

export function ContinueOn({
  model,
  accounts,
  displays,
  onPick,
  onCarryIn,
  carryInWhy = null,
  switchBack,
  onSwitchBack,
}: {
  model: SessionModel;
  accounts: SubscriptionInfo[];
  displays: QuotaDisplayData[];
  /** Opens the switch screen from `model.switchSource`: AI Juggler's
   * session, or the session another app runs, alike. */
  onPick?: PickTarget;
  /** Continues a session another app runs here, on its own profile. */
  onCarryIn?: () => void;
  /** rc21: why it can't continue here (its tool won't open it by its id). */
  carryInWhy?: string | null;
  switchBack?: SwitchBackSuggestionData | null;
  onSwitchBack?: () => void;
}): JSX.Element {
  const source = model.switchSource;
  const outside = model.sessionId === null;
  const [rows, setRows] = useState<SwitchTargetData[] | null>(null);
  const [checks, setChecks] = useState<Record<string, SetupCheckInfo | null>>({});
  // ⌘⇧H, the row menu, Switch account…, a banner's or Home's "Continue
  // on another account…" (F8, 0.3.2): the list opens in a dialog over the
  // page, its Suggested account holding the keyboard; AJ-E3404's Continue here… lists CLI Apps first.
  const [dialog, setDialog] = useState(false), [cliFirst, setCliFirst] = useState(false);
  // rc30: the targets are asked again whenever what they depend on can
  // have changed: the session learned its conversation, a turn started or
  // ended, or the dialog opened (a live session's first turn once left
  // every target greyed "hasn't started a conversation yet" until a
  // relaunch). The rows on screen stay while asking again; only another
  // session starts from "Looking for room…".
  const turn = `${model.conversationId ?? ""}|${model.state.working ? "working" : "still"}`;
  const asked = useRef<string | null>(null);
  // D-103.3: an ended one searches only once the user opens it. D-143
  // amends it: its account out of room or low, it searches at once, and
  // out of room its list opens by itself (its user can still fold it).
  const quiet = !model.live;
  const { open, setChosen, searching } = useFold(model, dialog);
  useEffect(() => {
    let alive = true;
    if (searching) {
      if (asked.current !== source) setRows(null);
      asked.current = source;
      switchTargets(source).then(
        (next) => alive && setRows(next),
        () => alive && setRows((now) => now ?? []),
      );
    }
    return () => {
      alive = false;
    };
  }, [source, turn, dialog, searching]);
  // The one order by room, with Home's "Best for new work" as Suggested
  // (the 0.2 walk, F1).
  // Each named by the App it's reached through (the 0.4.6 RC walk K3).
  const appOf = useTargetApp();
  const targets = useMemo(
    () => targetsOf(cliAppsFirst(rankTargets(rows ?? [], accounts, displays, model.profileId), dialog && cliFirst), model.profileId, appOf, model.owner ?? null),
    [rows, accounts, displays, model.profileId, appOf, model.owner, dialog, cliFirst],
  );
  const { others, sameAccount } = byAccount(targets, accounts, model.profileId);
  const notYet = rows?.find((row) => row.not_yet)?.not_yet ?? null;
  // The one-line checks, for the first few profiles offered.
  useEffect(() => {
    let alive = true;
    for (const target of others.flatMap((group) => group.targets).slice(0, 4)) {
      if (target.recipeId in checks) continue;
      const id = target.recipeId;
      switchSetupCheck(source, id).then(
        (check) => alive && setChecks((now) => ({ ...now, [id]: check })),
        () => alive && setChecks((now) => ({ ...now, [id]: null })),
      );
    }
    return () => {
      alive = false;
    };
    // `checks` is read to skip what's done; asking again on its change would loop.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [source, others.length]);

  useHandoverFocus((ask) => (setCliFirst(ask.cliFirst === true), setDialog(true)), source);
  const pick = onPick && ((recipeId: string, label: string, placeId: string | null) => (setDialog(false), onPick(recipeId, label, placeId)));
  // Where the original stays, for a session another app runs.
  const app = appWords(model.places[0], model.tool);
  const nowIn = useSessionApp(model).name;
  const list = (
    <>
    {switchBack && onSwitchBack && (
      <button type="button" onClick={onSwitchBack} data-testid="continue-switch-back" className="rounded-lg border border-transparent bg-accent-soft px-3 py-2 text-left text-meta text-accent-hi outline-none hover:bg-accent/15 focus-visible:ring-1 focus-visible:ring-accent/60">
        <span className="block">{switchBack.copy}</span>
        <span className="text-muted">Go back to where it came from ▸</span>
      </button>
    )}
    {/* Why the session itself can't switch yet, said once, not on every
        card (BTN-5, LST-3; the 0.5.0 walk, F2). */}
    {notYet && others.length > 0 && (
      <p className="text-meta leading-snug text-ink-2" data-testid="continue-not-yet">
        {notYet}
      </p>
    )}
    {rows === null ? (
      <p className="text-meta text-ink-2" role="status">Looking for room…</p>
    ) : others.length === 0 ? (
      <p className="text-meta text-ink-2" data-testid="continue-none">No other app to continue in.</p>
    ) : (
      <ul className="flex flex-col gap-4" aria-label="Apps to continue in">
        {others.map((group) => {
          const name = group.name;
          // The account's room, from a target signed in there; "Not
          // signed in" only when none is.
          const room = (group.targets.find((target) => !roomless({ signed_out: target.signedOut })) ?? group.targets[0]!).room;
          return (
            <li key={group.account?.key ?? group.targets[0]!.profileId} className="flex flex-col gap-2" data-testid="continue-account" data-room={room?.kind}>
              <span className="flex min-w-0 items-center justify-between gap-2">
                <span className="min-w-0 text-label font-semibold uppercase tracking-[0.07em] text-section-label [overflow-wrap:anywhere]">{name}</span>
                <RoomFigure room={room} />
              </span>
              {room && room.kind !== "blocked" && <RoomLine name={name} room={room} testId="continue-room" chip={false} />}
              {group.targets.map((target) => (
                <ContinueTarget key={`${target.profileId}${target.recipeId}${target.placeId ?? ""}`} target={target} saidOnce={notYet} accountRoom={room} check={target.recipeId in checks ? checks[target.recipeId] : undefined} pick={pick} onStart={() => setDialog(false)} />
              ))}
            </li>
          );
        })}
      </ul>
    )}
    {sameAccount.map((target) => (
      <p key={target.profileId} className="text-label text-muted" data-testid="continue-no-room">
        {target.name ?? target.label} shares this account, so it gives no new room.
      </p>
    ))}
    {outside && <OutsideNote model={model} app={app} onCarryIn={onCarryIn} carryInWhy={carryInWhy} />}
    </>
  );
  const shown = dialog ? (
    <p className="text-meta text-ink-2" data-testid="continue-in-dialog">
      Choosing in the dialog…
    </p>
  ) : (
    list
  );
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="continue-on">
      {quiet ? (
        <ContinueFold open={open} onToggle={setChosen} testId="continue-fold">
          {open && <div className="mt-3 flex flex-col gap-3">{shown}</div>}
        </ContinueFold>
      ) : (
        <>
          <CardTitle>Apps that can take it over</CardTitle>
          {shown}
        </>
      )}
      {quiet && !open && <FoldedLines rows={searching ? rows : undefined} targets={others.flatMap((group) => group.targets)} accountId={model.profileId} />}
      {/* 0.3: save its handover, beside the switch actions (a session
          another app runs is only read for it). */}
      <SaveHandover sessionId={source} />
      {dialog && (
        <ContinueDialog title="Switch account" detail={`Now in ${nowIn}`} onClose={() => setDialog(false)}>
          {list}
        </ContinueDialog>
      )}
    </Card>
  );
}

/** A target card's one line: its own reason (unless the list says it once
 * above), else its own sign-in (when the account's line doesn't say it),
 * else what its set-up check found. */
function targetWords(target: Target, saidOnce: string | null, accountRoom: TargetRoom | null, check: SetupCheckInfo | null | undefined): string | null {
  const sign = signInWords({ signed_out: target.signedOut });
  const own = sign && !(sign === NOT_SIGNED_IN && accountRoom?.kind === "blocked") ? sign : null;
  const reason = target.blocked !== null && target.blocked !== saidOnce ? target.blocked : null;
  return reason ?? own ?? withFirstRun(check === undefined ? null : setupWords(check), target.firstRun === true);
}

/** A session another app runs: where a pick goes on (the App picked, AJ-E213), and the original. */
function OutsideNote({ model, app, onCarryIn, carryInWhy }: { model: SessionModel; app: string | null; onCarryIn?: () => void; carryInWhy: string | null }): JSX.Element {
  return (
    <div className="flex flex-col gap-2 border-t border-hairline pt-3" data-testid="continue-outside">
      <p className="text-meta leading-[1.5] text-ink-2">
        {`Picking one continues it there: in that ${toolSpec(model.tool).desktop_app ?? "desktop"} app profile, or in a terminal for a CLI. ${model.live ? `The original stays open in ${app ?? "its app"}, untouched.` : "The original stays as it is."}`}
      </p>
      {model.live ? (
        <p className="text-label text-muted" data-testid="continue-same-profile">
          To carry on with it in {sessionAppName(model)} itself, close it in {app ?? "its app"} first: one conversation can't have two writers.
        </p>
      ) : (
        onCarryIn && (
          <WhyButton size="md" variant="secondary" why={carryInWhy} onClick={onCarryIn} data-testid="continue-carry-in" className="w-fit">
            Continue in AI Juggler
          </WhyButton>
        )
      )}
    </div>
  );
}

/** One App to continue in, as a target card (D-142): its logo and badge,
 * its name, Suggested and how much carries as tags, and its one-line
 * check (its own sign-in, or what it lacks) under them. */
function ContinueTarget({ target, saidOnce = null, accountRoom, check, pick, onStart }: { target: Target; saidOnce?: string | null; accountRoom: TargetRoom | null; check: SetupCheckInfo | null | undefined; pick: ((recipeId: string, label: string, placeId: string | null) => void) | undefined; onStart: () => void }): JSX.Element {
  const words = targetWords(target, saidOnce, accountRoom, check);
  const badge = target.crossTool ? target.badge : null;
  return (
    <div className="flex flex-col gap-1">
      <TargetButton
        disabled={!pick || target.blocked !== null}
        title={target.blocked ?? `Continue in ${target.name ?? target.label}`}
        onClick={() => pick?.(target.recipeId, target.label, target.placeId ?? null)}
        data-testid="continue-target"
        data-cross-tool={target.crossTool ? "true" : undefined}
        data-suggested={target.suggested ? "true" : undefined}
        suggested={target.suggested && target.blocked === null}
        logo={<TargetLogo tool={target.tool ?? null} kind={target.mark?.kind === "desktop" ? "desktop" : "cli"} place={target.mark} folderId={target.profileId} label={target.label} />}
        name={target.name ?? target.label}
        tags={target.suggested && <SuggestedTag />}
        detail={
          (badge || words) && (
            <>
              {badge && <BadgeLine badge={badge.words} validated={badge.validated} />}
              {words && <span data-testid="continue-check">{words}</span>}
            </>
          )
        }
      />
      {target.setupNeeded && <StartThereLink accountId={target.profileId} label={target.label} onStart={onStart} />}
    </div>
  );
}

/** An account's room, short, beside its name ("75% left", "Out of room",
 * "Using credits"). */
function RoomFigure({ room }: { room: TargetRoom | null }): JSX.Element {
  // 0.5.0: a tag in its status colour (TAG-5, the same as the switch's).
  if (room?.kind === "blocked")
    return (
      <span className="inline-flex shrink-0" data-testid="continue-signed-out">
        <Pill tone="neutral">{NOT_SIGNED_IN}</Pill>
      </span>
    );
  // 0.4.1: out or low, the one mark every screen shows (never suggested),
  // its title and screen-reader words saying an old reading's age.
  if (room && room.left !== null && (room.kind === "out" || room.kind === "low")) return <RoomChip mark={roomMarkFrom(room.left, room.resetsAtMs, false, undefined, room.age ?? null)} compact testId="switch-target-room" />;
  return <RoomTag room={room} />;
}
