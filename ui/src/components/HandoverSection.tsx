/**
 * Continue in another app, for a session AI Juggler runs in its
 * terminal: a card in its page's side column. D-25: the ranked switch list
 * is one step away: folded, with one line of what it holds, opened by
 * "Switch account…" (the header) or ⌘⇧H, and open by itself when the
 * session hit its limit or a way back is on offer. AJ-E209: the ranked,
 * badged destinations; AJ-E706: paired Macs as destinations and, for a
 * session that came from another Mac, the way back (AJ-E708: with any
 * divergence that waits for you). Suggest-only: every move is a click.
 * 0.3: Save handover… under them, ending with Reveal in Finder.
 * D-103.3: an ended session's card stays quiet: no search for room (and
 * no teaser from one) until it's opened or the dialog is; its account's
 * notice is one quiet line under the title instead.
 */
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { createPortal } from "react-dom";
import { Card } from "./primitives";
import { SwitchTargetRows } from "./SwitchTargetRows";
import { RemoteSwitchTargets } from "./RemoteSwitchTargets";
import { CrossMachineSwitchFlow } from "./CrossMachineSwitchFlow";
import { CrossMachineSwitchBack } from "./CrossMachineSwitchBack";
import { SaveHandover } from "./HandoverView";
import { AccountRoomLine, ContinueFold } from "./ContinueSummary";
import { statusLive } from "../lib/session-process";
import { ContinueDialog } from "./ContinueDialog";
import { cliAppName } from "../lib/app-name";
import { fleetDivergences, fleetSwitchBackPlan, fleetSwitchTargets } from "../lib/ipc/fleet-switch";
import { switchTargets, type SwitchTargetData } from "../lib/ipc/switch-targets";
import type { DivergenceRecordInfo } from "../types/generated/DivergenceRecordInfo";
import type { FleetSwitchBackPlanInfo } from "../types/generated/FleetSwitchBackPlanInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { RemoteSwitchTargetInfo } from "../types/generated/RemoteSwitchTargetInfo";
import type { SwitchBackSuggestionData } from "../lib/ipc/switchBack";
import { cliAppsFirst, rankTargets, type TargetRoom } from "../lib/room-targets";
import { useHandoverFocus } from "../lib/handover-focus";
import { useOwnRoom } from "../lib/own-room-notices";
import { sessionState } from "../lib/rail-items";
import { useSubscriptions } from "../lib/subscriptions";
import { useRunways } from "../pages/session/data";

/** What the folded list holds, in one line: the Suggested one (most
 * room, `lib/room`) with its room, or that none has much room. */
export function handoverTeaser(targets: Array<SwitchTargetData & { room?: TargetRoom }> | null): string {
  if (targets === null) return "Ranking the other apps…";
  const open = targets.filter((target) => target.filtered_reason == null);
  // rc33 M4: when the session itself can't switch yet, its reason, as the
  // list and the dialog say it (not "No other app can take it now").
  const notYet = targets.find((target) => target.not_yet)?.not_yet;
  if (open.length === 0 && notYet) return notYet;
  if (open.length === 0) return targets.length === 0 ? "Add another app to juggle between them." : "No other app can take it now.";
  const count = open.length === 1 ? "1 app can take it over" : `${open.length} apps can take it over`;
  const best = open.find((target) => target.suggested);
  // Walk A7: room AI Juggler hasn't measured isn't "not much room".
  // One that can't start now (not signed in) has no room to measure.
  const startable = open.filter((target) => target.room?.kind !== "blocked");
  if (!best && startable.length > 0 && startable.every((target) => !target.room || target.room.kind === "unknown")) return `${count}; their room isn't measured yet.`;
  if (!best) return `${count}, but none of their accounts has much room left now.`;
  // D-62: the room is the App's Account's, named with it.
  const why = best.room?.left != null ? `${best.room.account ? `${best.room.account}, ` : ""}${best.room.left}% left` : best.top_factors[0];
  return `${count}. Suggested: ${best.account_label}${why ? `, ${why}` : ""}.`;
}

/** The switch list shows open when asked for (or out of room), or with a
 * switch-back plan or a suggestion to see, unless its user folded it. */
const listOpen = (folded: boolean, asked: boolean, offered: boolean): boolean => !folded && (asked || offered);

/** D-143 (amends D-103.3): its account out of room opens the list by
 * itself (ended or inactive too, not only at its limit); out or low, it
 * looks for room at once; an ended one with room only once it's opened. A
 * press still folds it away. */
function useHandoverFold(session: InstanceInfo, folded: boolean, asked: boolean, offered: boolean, dialog: boolean): { open: boolean; quiet: boolean } {
  const room = useOwnRoom(session.account_id);
  const open = listOpen(folded, asked || room === "out", offered);
  return { open, quiet: !statusLive(session.status) && !open && !dialog && room === null };
}

/** Folded: what's possible first, then an ended one's account fact (never
 * the fact alone once it has looked). */
function HandoverFolded({ teaser, ended, accountId }: { teaser: string | null; ended: boolean; accountId: string | null }): JSX.Element {
  return (
    <>
      {teaser !== null && (
        <p className="text-meta leading-[1.5] text-ink-2" data-testid="handover-teaser">
          {teaser}
        </p>
      )}
      {ended && <AccountRoomLine accountId={accountId} />}
    </>
  );
}

export function HandoverSection({
  session,
  switchBackSuggestions = [],
  onSwitchBack,
  onHandover,
}: {
  session: InstanceInfo;
  switchBackSuggestions?: SwitchBackSuggestionData[];
  onSwitchBack?: (sessionId: string) => void;
  onHandover: (sessionId: string, targetProfileId: string, targetLabel: string, targetPlaceId?: string | null) => void;
}): JSX.Element {
  // At its limit only: past its reset it resumes where it is (AJ-E2312 1).
  const [switchOpen, setSwitchOpen] = useState(() => session.status === "quota_blocked" && session.needs_attention !== "limit_reset");
  // Folded by its user: a switch-back plan or a suggestion opens the list,
  // and a press still folds it away.
  const [folded, setFolded] = useState(false);
  // 0.3: a session open on its page that hits its limit now (it stays
  // open, its status changes under the page) opens its switch list too.
  const statusBefore = useRef(session.status);
  useEffect(() => {
    if (session.status === "quota_blocked" && statusBefore.current !== "quota_blocked") {
      setSwitchOpen(true);
      setFolded(false);
    }
    statusBefore.current = session.status;
  }, [session.status]);
  // ⌘⇧H, the row menu, Switch account…, a banner's or Home's "Continue
  // in another app…" (0.3.2): the list opens in a dialog over the
  // page, its Suggested account holding the keyboard.
  const [dialog, setDialog] = useState(false);
  // AJ-E3404: the reply area's Continue here… lists the CLI Apps first.
  const [cliFirst, setCliFirst] = useState(false);
  useHandoverFocus((ask) => (setCliFirst(ask.cliFirst === true), setDialog(true)), session.id);
  // Refetched when the session or its live state changes: the ranker's
  // inputs (quota, sessions) move with them.
  const [rows, setRows] = useState<SwitchTargetData[] | null>(null);
  const instanceId = session.id;
  // The one order by room, as Home's Runway reads it (the 0.2 walk, F1).
  const accounts = useSubscriptions();
  const displays = useRunways();
  const targets = useMemo(
    () => (rows === null ? null : cliAppsFirst(rankTargets(rows, accounts, displays, session.account_id), dialog && cliFirst)),
    [rows, accounts, displays, session.account_id, dialog, cliFirst],
  );
  // rc30: also when it learns its conversation, a turn starts or ends, or
  // the list opens: a live session's first turn left every target greyed
  // "hasn't started a conversation yet" until a relaunch.
  const turn = `${session.conversation_id ?? ""}|${sessionState(session).state}`;
  const [remoteTargets, setRemoteTargets] = useState<RemoteSwitchTargetInfo[]>([]);
  const [backPlan, setBackPlan] = useState<FleetSwitchBackPlanInfo | null>(null);
  const [divergence, setDivergence] = useState<DivergenceRecordInfo | null>(null);
  const [crossTarget, setCrossTarget] = useState<RemoteSwitchTargetInfo | null>(null);
  const [backOpen, setBackOpen] = useState(false);
  const [crossTick, setCrossTick] = useState(0);
  useEffect(() => {
    let alive = true;
    fleetSwitchTargets(instanceId)
      .then((rows) => alive && setRemoteTargets(rows))
      .catch(() => alive && setRemoteTargets([]));
    fleetSwitchBackPlan(instanceId)
      .then((plan) => alive && setBackPlan(plan))
      .catch(() => alive && setBackPlan(null));
    fleetDivergences()
      .then((rows) => alive && setDivergence(rows.find((row) => row.session_id === instanceId) ?? null))
      .catch(() => alive && setDivergence(null));
    return () => {
      alive = false;
    };
  }, [instanceId, session.status, crossTick]);
  const suggestions = switchBackSuggestions.filter((suggestion) => suggestion.session_id === session.id);
  const { open, quiet } = useHandoverFold(session, folded, switchOpen, Boolean(backPlan) || suggestions.length > 0, dialog);
  useEffect(() => {
    let alive = true;
    if (!quiet)
      switchTargets(instanceId)
        .then((next) => alive && setRows(next))
        .catch(() => alive && setRows((now) => now ?? []));
    return () => {
      alive = false;
    };
  }, [instanceId, session.status, turn, dialog, switchOpen, quiet]);
  const list = (
    // In the dialog, under its header; in the card, under the fold.
    <div className={(dialog ? "" : "mt-3 ") + "flex flex-col gap-2"}>
      {/* AJ-E207 Req.3: the reset-trigger suggestion — suggested,
          never executed; the user clicks. */}
      {suggestions.map((suggestion) => (
        <button
          key={suggestion.session_id}
          type="button"
          onClick={() => onSwitchBack?.(suggestion.session_id)}
          data-testid="switch-back-card"
          className="rounded-lg border border-transparent bg-accent-soft px-3 py-2 text-left text-meta text-accent-hi transition-colors hover:bg-accent/15"
        >
          <span className="block" data-testid="switch-back-card-copy">
            {suggestion.copy}
          </span>
          <span className="text-muted">Resume the original conversation ▸</span>
        </button>
      ))}
      {backPlan && (
        <button
          type="button"
          onClick={() => setBackOpen(true)}
          data-testid={divergence ? "cross-back-diverged-card" : "cross-back-card"}
          className={
            "rounded-lg border px-3 py-2 text-left text-meta transition-colors " +
            (divergence ? "border-warning/50 text-ink hover:border-warning" : "border-transparent bg-accent-soft text-accent-hi hover:bg-accent/15")
          }
        >
          <span className="block">
            {divergence ? (
              <>
                <span aria-hidden="true">⚠ </span>Diverged — {divergence.turns_since} new {divergence.turns_since === 1 ? "turn" : "turns"} on{" "}
                {divergence.machine_label} since the work left. Choose what to keep.
              </>
            ) : (
              <>
                Came from {backPlan.original_machine_label} ({backPlan.original_account_label}) — {backPlan.new_turns} new{" "}
                {backPlan.new_turns === 1 ? "turn" : "turns"} here.
              </>
            )}
          </span>
          <span className="text-muted">{divergence ? "Review the conflict ▸" : `Switch back to ${backPlan.original_machine_label} ▸`}</span>
        </button>
      )}
      {targets === null ? (
        <p className="text-meta text-ink-2" data-testid="handover-targets-loading">
          Ranking destinations…
        </p>
      ) : targets.length === 0 ? (
        <p className="text-meta text-ink-2" data-testid="handover-targets-empty">
          Add another app to juggle between them.
        </p>
      ) : (
        <SwitchTargetRows targets={targets} onPick={(target) => (setDialog(false), onHandover(session.id, target.recipe_id, target.account_label, target.place_id ?? null))} />
      )}
      {remoteTargets.length > 0 && (
        <>
          <p className="mt-1 text-section font-semibold text-ink">Continue on another machine</p>
          <RemoteSwitchTargets targets={remoteTargets} onPick={(target) => (setDialog(false), setCrossTarget(target))} />
        </>
      )}
    </div>
  );
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="handover-card">
      <ContinueFold
        open={open}
        onToggle={(next) => {
          setSwitchOpen(next);
          setFolded(!next);
        }}
        testId="handover-section"
      >
        {dialog ? (
          <p className="mt-3 text-meta text-ink-2" data-testid="handover-in-dialog">
            Choosing in the dialog…
          </p>
        ) : (
          list
        )}
      </ContinueFold>
      {!open && <HandoverFolded teaser={quiet ? null : handoverTeaser(targets)} ended={!statusLive(session.status)} accountId={session.account_id} />}
      {/* 0.3: save its handover, beside the switch actions. */}
      <SaveHandover sessionId={session.id} />
      {dialog && (
        <ContinueDialog title="Switch account" detail={`Now in ${cliAppName(session.provider, session.account_label)}`} onClose={() => setDialog(false)}>
          {list}
        </ContinueDialog>
      )}
      {/* Out to the body: the page's column is a size container, which
          would hold a fixed sheet inside it. */}
      {crossTarget &&
        createPortal(
          <CrossMachineSwitchFlow
            sessionId={session.id}
            target={crossTarget}
            onClose={() => {
              setCrossTarget(null);
              setCrossTick((tick) => tick + 1);
            }}
          />,
          document.body,
        )}
      {backOpen &&
        backPlan &&
        createPortal(
          <CrossMachineSwitchBack
            sessionId={session.id}
            plan={backPlan}
            divergence={divergence ? { turns_since: divergence.turns_since, last_activity_ms: divergence.last_activity_ms, summary: divergence.summary } : null}
            onClose={() => {
              setBackOpen(false);
              setCrossTick((tick) => tick + 1);
            }}
            onResolved={() => setCrossTick((tick) => tick + 1)}
          />,
          document.body,
        )}
    </Card>
  );
}
