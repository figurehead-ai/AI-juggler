/**
 * D-25 — an account hit its limit: one decision, three ways on.
 *
 * 1. **Continue now** on the best other account (the ranker's pick),
 *    with its runway in words and what a switch carries over — and, when
 *    the switch was prepared before the limit (AJ-E1513), "Ready".
 * 2. **Wait for the reset**: park the session; at the reset it is offered
 *    back — nothing restarts on its own (AJ-E1003).
 * 3. **Choose another…**: the session view, with every target ranked.
 *
 * Nothing happens until the user picks; Escape or Close leaves it as it is.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { Button } from "./primitives";
import { keepTabInside } from "./form";
import { Disclosure, RadioCard, RadioCards } from "./controls";
import { Alert } from "./Alert";
import { CarryList } from "./FactPanel";
import { RecommendedTag } from "./Pill";
import { LogoTile, ToolLogo } from "./ToolLogo";
import { IconClock } from "./icons-menu";
import { IconSnooze } from "./icons-actions";
import { runwayLines, SESSION_READING } from "./AccountRunway";
import { errorText } from "../lib/bridge";
import { instancePark } from "../lib/ipc/park";
import { quotaDisplayAll, type QuotaDisplayData } from "../lib/ipc/quota";
import { switchTargets, type SwitchTargetData } from "../lib/ipc/switch-targets";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { stagingReady, type StagedSwitchInfo } from "../lib/ipc/staging";
import { rankTargets, roomOfProfile, type RoomTarget } from "../lib/room-targets";
import { accountNameOf, useSubscriptions, type SubscriptionInfo } from "../lib/subscriptions";
import { IconCheck, IconClose } from "./icons-controls";
import { resetsWords, whenWords } from "../lib/time-words";
import { creditsConsequence, usingCreditsWords } from "../lib/credits";
import { useTargetApp } from "../lib/apps";
import { knownFolderTool } from "../lib/palette";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

function inWords(ms: number): string {
  const minutes = Math.max(0, Math.round(ms / 60_000));
  const hours = Math.floor(minutes / 60);
  if (hours === 0) return `${minutes} min`;
  return minutes % 60 === 0 ? `${hours} h` : `${hours} h ${minutes % 60} min`;
}

function ago(ms: number): string {
  return ms < 60_000 ? "just now" : `${inWords(ms)} ago`;
}

/** The pick: the one order by room's suggestion (`lib/room`, as Home's
 * "Best for new work"), else the first other account that isn't out of
 * room (one carrying on with its credits can be: a session there goes on,
 * 0.3.2). Never the same account, a held-back one, or one out of room:
 * that would walk into another limit (the 0.2 walk, F1). */
export function pickTarget(
  targets: SwitchTargetData[],
  fromAccount: string | null,
  accounts: SubscriptionInfo[] | null = null,
  displays: QuotaDisplayData[] = [],
): RoomTarget | null {
  const ranked = rankTargets(targets, accounts, displays, fromAccount);
  return ranked.find((t) => t.suggested) ?? ranked.find((t) => t.room.kind !== "blocked" && t.room.kind !== "out") ?? null;
}

export function LimitDialog({
  session,
  sessions,
  now = Date.now(),
  onContinue,
  onChooseAnother,
  onParked,
  onClose,
}: {
  session: InstanceInfo;
  sessions: InstanceInfo[];
  now?: number;
  onContinue: (target: SwitchTargetData) => void;
  onChooseAnother: () => void;
  onParked: () => void;
  onClose: () => void;
}): JSX.Element {
  const [targets, setTargets] = useState<SwitchTargetData[] | null>(null);
  const [displays, setDisplays] = useState<QuotaDisplayData[]>([]);
  const [staged, setStaged] = useState<StagedSwitchInfo | null>(null);
  const [choice, setChoice] = useState<string | null>(null);
  const [parking, setParking] = useState<"idle" | "busy" | "done">("idle");
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const invoker = useRef<Element | null>(typeof document === "undefined" ? null : document.activeElement);

  useEffect(() => {
    let alive = true;
    switchTargets(session.id).then((rows) => alive && setTargets(rows), () => alive && setTargets([]));
    quotaDisplayAll().then((rows) => alive && setDisplays(rows), () => null);
    stagingReady(session.id).then((ready) => alive && setStaged(ready), () => null);
    return () => {
      alive = false;
    };
  }, [session.id]);

  const close = () => {
    onClose();
    const back = invoker.current as HTMLElement | null;
    requestAnimationFrame(() => back?.focus?.());
  };

  useEffect(() => {
    dialogRef.current?.querySelector<HTMLElement>("[data-autofocus]")?.focus();
  }, [targets]);

  const accounts = useSubscriptions();
  // The reset the session recorded, else its Account's window's, as
  // Home's runway and the room notice read it (walk K3: the notice said
  // "resets at 9:06 PM", this dialog "isn't known yet"). 0.4.4: its
  // Account out on another window too has room again only when the later
  // resets, so the later of the two.
  const room = session.account_id ? roomOfProfile(session.account_id, accounts, displays) : null;
  const own = session.quota?.resets_at_ms ?? null;
  const back = room && room.left === 0 && !room.credits ? room.resetsAtMs : null;
  const resetAt = own !== null && back !== null ? Math.max(own, back) : (own ?? room?.resetsAtMs ?? null);
  // 0.3: an interactive tool stays open at its limit (rule `limit_hit`).
  const stillOpen = session.attention?.rule === "limit_hit";
  // D-62: the limit is the Account's (its folders share it), so it's named
  // by the Account; until the accounts are read, or for a folder in none,
  // the folder's own name stands in.
  const who = accountNameOf(accounts, session.account_id, session.account_label);
  const target = targets ? pickTarget(targets, session.account_id, accounts, displays) : null;
  // The App it's reached through (the 0.4.6 RC walk K3: a Claude app
  // profile's folder is that profile's, never "Claude Code CLI · Work Max").
  const appOf = useTargetApp();
  const targetName = target ? appOf({ folder: target.account_id, tool: target.provider ?? knownFolderTool(target.account_id), label: target.account_label }).name : "";
  const ready = target && staged?.target_account_id === target.account_id ? staged : null;
  const targetLines = target
    ? runwayLines(
        displays.find((d) => d.account === target.account_id),
        sessions.filter((s) => s.account_id === target.account_id),
      ).filter((line) => line.left !== null)
    : [];

  const park = async () => {
    setParking("busy");
    setError(null);
    try {
      await instancePark(session.id);
      setParking("done");
      onParked();
    } catch (cause) {
      setParking("idle");
      setError(errorText(cause));
    }
  };

  // AJ-E3619 rank 12 (D-126 batch 2): one decision, two cards (RC-1):
  // continue on the suggested App (its logo, Ready, its room) or wait for
  // the reset; what carries over is a CarryList behind one fold under the
  // cards; one primary in the foot that names the chosen outcome (BTN-1,
  // BTN-2), Choose another as a text action on the left (BTN-3).
  const way = choice ?? (target ? "continue" : "wait");
  const canPark = session.status === "quota_blocked";
  const parkWords = resetAt ? `Park until ${whenWords(resetAt, now)}` : "Park until the reset";
  // The ruling on R12: the runway's words, the source last and quieter
  // ("58% left · resets at 7:13 AM · as of its last session").
  const fromSession = targetLines.length === 1 && targetLines[0]!.label === SESSION_READING;
  const roomWords = fromSession ? targetLines[0]!.words : targetLines.map((line) => `${line.label}: ${line.words}`).join(" · ");
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation();
            close();
          }
          // Tab stays inside, the cards' radios among the stops.
          keepTabInside(dialogRef.current, event);
        }}
        role="dialog"
        aria-modal="true"
        tabIndex={-1}
        aria-labelledby="limit-title"
        aria-describedby="limit-what"
        size="M-cards"
        className="w-full rounded-card border border-hairline bg-surface outline-none shadow-dialog"
        data-testid="limit-dialog"
        headerClassName="flex items-start gap-3 px-6 pt-6 pb-2"
        headerTestId="limit-header"
        header={
          <>
            <LogoTile icon={IconClock} size={40} on />
            <div className="flex min-w-0 flex-1 flex-col">
              <h2 id="limit-title" className="type-section">
                {who} hit its limit
              </h2>
              <p id="limit-what" className="type-help mt-0.5">
                {resetAt
                  ? resetAt > now
                    ? `It ${resetsWords(resetAt, now)}, in ${inWords(resetAt - now)}. `
                    : "Its window has reset. "
                  : "Its reset time isn't known yet. "}
                {stillOpen ? "The session is still open where it stopped; nothing is lost." : "The session is paused where it stopped; nothing is lost."}
              </p>
            </div>
            <button
              type="button"
              onClick={close}
              aria-label="Close"
              title="Close"
              data-testid="limit-close"
              className="-mr-2 -mt-1 flex size-8 shrink-0 items-center justify-center rounded-lg text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60"
            >
              <IconClose width={16} height={16} aria-hidden="true" />
            </button>
          </>
        }
        bodyClassName="flex flex-col gap-4 px-6 pt-3 pb-4"
        bodyTestId="limit-body"
        footerClassName="flex flex-wrap items-center gap-2 px-6 py-3"
        footerTestId="limit-footer"
        footer={
          parking === "done" ? (
            <Button variant="primary" className="ml-auto" data-autofocus onClick={close}>
              Done
            </Button>
          ) : (
            <>
              <Button variant="ghost" className="mr-auto" onClick={onChooseAnother}>
                Choose another app or tool…
              </Button>
              <Button variant="ghost" onClick={close} data-testid="limit-not-now">
                Not now
              </Button>
              {way === "continue" && target ? (
                <Button variant="primary" data-autofocus onClick={() => onContinue(target)}>
                  Continue in {targetName}
                </Button>
              ) : (
                <Button variant="primary" data-autofocus disabled={parking === "busy" || !canPark} onClick={() => void park()}>
                  {parking === "busy" ? "Parking…" : parkWords}
                </Button>
              )}
            </>
          )
        }
      >
        {parking === "done" ? (
          <Alert level="info" title="Parked." testId="limit-parked">
            {resetAt ? `At ${whenWords(resetAt, now)} it's offered back to you` : "When the reset is known, it's offered back to you"}; nothing restarts on its own.
          </Alert>
        ) : (
          <>
            {targets === null ? (
              <p className="text-meta text-ink-2">Finding the best app for this…</p>
            ) : (
              <RadioCards label="How to go on" value={way} onChange={setChoice}>
                {target ? (
                  <RadioCard
                    value="continue"
                    align="start"
                    logo={<ToolLogo tool={target.provider ?? knownFolderTool(target.account_id) ?? ""} kind="cli" size={40} />}
                    title={`Continue now in ${targetName}`}
                    sub={
                      ready ? (
                        <span data-testid="limit-ready">
                          <IconCheck aria-hidden="true" width={12} height={12} strokeWidth={2.5} className="mr-1 inline align-[-1px] text-success" />
                          Ready to continue in {targetName} · prepared {ago(now - ready.prepared_at_ms)}
                        </span>
                      ) : (
                        "The conversation goes on there, where it stopped."
                      )
                    }
                    testId="limit-continue"
                  >
                    {target.room.kind === "credits" && target.room.credits ? (
                      <span className="text-meta text-ink-2" data-testid="limit-target-credits">
                        {usingCreditsWords(target.room.credits)}. {creditsConsequence(target.room.resetsAtMs, now, "It goes on")}
                      </span>
                    ) : roomWords ? (
                      <span className="text-meta text-ink-2" data-testid="limit-target-runway">
                        {roomWords}
                        {fromSession && <span className="text-muted"> · as of its last session</span>}
                      </span>
                    ) : null}
                    {target.suggested && (
                      <span className="mt-1.5 flex">
                        <RecommendedTag />
                      </span>
                    )}
                  </RadioCard>
                ) : null}
                <RadioCard
                  value="wait"
                  align="start"
                  logo={<LogoTile icon={IconSnooze} size={40} on={way === "wait"} />}
                  title="Wait for the reset"
                  sub={`${stillOpen ? "Keeps it open where it stopped" : "Parks the session"}. ${resetAt ? `At ${whenWords(resetAt, now)} it's offered back to you` : "Once the reset is known it's offered back to you"}; nothing ${stillOpen ? "runs" : "restarts"} on its own.`}
                  disabled={!canPark}
                  reason={canPark ? undefined : "Only a session stopped by its limit can be parked"}
                  testId="limit-wait"
                />
              </RadioCards>
            )}
            {targets !== null && !target && (
              <p className="text-meta text-ink-2" data-testid="limit-no-target">
                No other app can take this session right now. Wait for the reset, or add an account.
              </p>
            )}
            {way === "continue" && target && (
              <Disclosure testId="limit-carry" summary={`What carries over to ${targetName}`}>
                <div className="mt-2.5 pl-5" data-testid="limit-drops">
                  <CarryList
                    label="What carries over"
                    yes={{ label: "Goes along", items: ["The conversation", "The branch", "The project's context"] }}
                    no={{ label: "Stays behind", items: target.drops }}
                  />
                  <p className="mt-2 text-meta text-muted">{target.badge}</p>
                </div>
              </Disclosure>
            )}
            {way === "wait" && <p className="text-meta text-muted" data-testid="limit-switch-back">You can switch back to {who} after the reset.</p>}
            {error && <Alert level="broken">{error}</Alert>}
          </>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
