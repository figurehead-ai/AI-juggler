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
import { FoldChevron } from "./controls/FoldChevron";
import { runwayLines } from "./AccountRunway";
import { errorText } from "../lib/bridge";
import { instancePark } from "../lib/ipc/park";
import { quotaDisplayAll, type QuotaDisplayData } from "../lib/ipc/quota";
import { switchTargets, type SwitchTargetData } from "../lib/ipc/switch-targets";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { stagingReady, type StagedSwitchInfo } from "../lib/ipc/staging";
import { rankTargets, roomOfProfile, type RoomTarget } from "../lib/room-targets";
import { accountNameOf, useSubscriptions, type SubscriptionInfo } from "../lib/subscriptions";
import { SuggestedMark } from "./SwitchTargetRows";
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
  const [carry, setCarry] = useState(false);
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

  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation();
            close();
          }
          if (event.key === "Tab" && dialogRef.current) {
            const items = [...dialogRef.current.querySelectorAll<HTMLElement>("button:not([disabled])")];
            const first = items[0];
            const last = items[items.length - 1];
            if (event.shiftKey && document.activeElement === first) {
              event.preventDefault();
              last?.focus();
            } else if (!event.shiftKey && document.activeElement === last) {
              event.preventDefault();
              first?.focus();
            }
          }
        }}
        // AJ-E2311 item 4 (the 0.4.6 walk at 1280×800: "see what carries
        // over" and Not now were cut off, with no scroll): never taller
        // than the window (DialogFrame); the title and the way out stay,
        // the choices between them scroll.
        role="dialog"
        aria-modal="true"
        tabIndex={-1}
        aria-labelledby="limit-title"
        aria-describedby="limit-what"
        className="w-full max-w-lg rounded-card border border-hairline bg-surface outline-none shadow-dialog"
        data-testid="limit-dialog"
        headerClassName="flex flex-col gap-1 px-6 pt-6 pb-3"
        headerTestId="limit-header"
        header={
          <>
          <div className="flex items-start gap-3">
            <h2 id="limit-title" className="min-w-0 flex-1 text-base font-semibold">
              {who} hit its limit
            </h2>
            {/* 0.3: a close like every other dialog's (Not now does the same). */}
            <button
              type="button"
              onClick={close}
              aria-label="Close"
              title="Close"
              data-testid="limit-close"
              className="-mr-3 -mt-2 flex size-8 shrink-0 items-center justify-center rounded-lg text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60"
            >
              <IconClose width={16} height={16} aria-hidden="true" />
            </button>
          </div>
          <p id="limit-what" className="text-sm leading-relaxed text-ink-2">
            {resetAt
              ? resetAt > now
                ? `It ${resetsWords(resetAt, now)}, in ${inWords(resetAt - now)}. `
                : "Its window has reset. "
              : "Its reset time isn't known yet. "}
            {stillOpen ? "The session is still open where it stopped; nothing is lost." : "The session is paused where it stopped; nothing is lost."}
          </p>
          </>
        }
        bodyClassName="flex flex-col gap-4 px-6 pb-4"
        bodyTestId="limit-body"
        footerClassName="flex flex-wrap items-center justify-between gap-2 px-6 py-3"
        footerTestId="limit-footer"
        footer={
          parking !== "done" && (
          <>
          <button
            type="button"
            onClick={onChooseAnother}
            className="text-xs text-muted underline decoration-hairline underline-offset-2 outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
          >
            Choose another app or tool…
          </button>
          <Button size="sm" variant="ghost" onClick={close} data-testid="limit-not-now">
            Not now
          </Button>
          </>
          )
        }
      >
        {parking === "done" ? (
          <section className="flex flex-col gap-3 rounded-xl bg-surface-2 p-4" data-testid="limit-parked">
            <p className="text-sm">
              Parked.{" "}
              {resetAt ? `At ${whenWords(resetAt, now)} it's offered back to you` : "When the reset is known, it's offered back to you"}; nothing restarts on
              its own.
            </p>
            <Button size="sm" variant="primary" data-autofocus onClick={close}>
              Done
            </Button>
          </section>
        ) : (
          <>
            {/* AJ-E3614 (D-117): the two ways on are the inset tone, no
                accent card and no outline; the suggestion's tag and its one
                filled button lead. */}
            <section className="flex flex-col gap-3 rounded-xl bg-surface-2 p-4" data-testid="limit-continue">
              {targets === null ? (
                <p className="text-xs text-ink-2">Finding the best app for this…</p>
              ) : target ? (
                <>
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-medium">Continue now in {targetName}</span>
                    {target.suggested && <SuggestedMark />}
                  </div>
                  {ready && (
                    <p className="text-xs text-ink-2" data-testid="limit-ready">
                      <IconCheck aria-hidden="true" width={12} height={12} strokeWidth={2.5} className="mr-1.5 inline align-[-1px] text-success" />
                      Ready to continue in {targetName} · prepared {ago(now - ready.prepared_at_ms)}
                    </p>
                  )}
                  {target.room.kind === "credits" && target.room.credits && (
                    <p className="text-xs text-ink" data-testid="limit-target-credits">
                      {usingCreditsWords(target.room.credits)}. {creditsConsequence(target.room.resetsAtMs, now, "It goes on")}
                    </p>
                  )}
                  {targetLines.length > 0 && (
                    <p className="text-xs text-ink-2" data-testid="limit-target-runway">
                      {targetLines.map((line) => `${line.label}: ${line.words}`).join(" · ")}
                    </p>
                  )}
                  <p className="text-xs leading-relaxed text-ink-2">
                    Takes the conversation, the branch and the project's context with it ({target.badge}):{" "}
                    <button
                      type="button"
                      aria-expanded={carry}
                      onClick={() => setCarry((open) => !open)}
                      className="inline-flex items-center gap-0.5 text-ink underline decoration-hairline underline-offset-2 outline-none focus-visible:ring-1 focus-visible:ring-accent/60"
                    >
                      see what carries over
                      {/* AJ-E3614 (D-117 point 3): a fold keeps its chevron. */}
                      <FoldChevron open={carry} />
                    </button>
                    .
                  </p>
                  {carry && (
                    <p className="text-xs text-ink-2" data-testid="limit-drops">
                      {target.drops.length > 0 ? `Doesn't carry: ${target.drops.join(", ")}.` : "Everything this pair supports carries over."}
                    </p>
                  )}
                  <Button size="sm" variant="primary" data-autofocus onClick={() => onContinue(target)}>
                    Continue in {targetName}
                  </Button>
                </>
              ) : (
                <p className="text-xs text-ink-2" data-testid="limit-no-target">
                  No other app can take this session right now. Wait for the reset, or add an account.
                </p>
              )}
            </section>

            <section className="flex flex-col gap-2 rounded-xl bg-surface-2 p-4" data-testid="limit-wait">
              <span className="text-sm font-medium">Wait for the reset</span>
              <p className="text-xs leading-relaxed text-ink-2">
                {stillOpen ? "Keeps it open where it stopped. " : "Parks the session. "}
                {resetAt ? `At ${whenWords(resetAt, now)} it's offered back to you` : "Once the reset is known it's offered back to you"};
                nothing {stillOpen ? "runs" : "restarts"} on its own.
              </p>
              {/* 0.3: said with the wait it belongs to, not under the footer. */}
              <p className="text-xs leading-relaxed text-ink-2" data-testid="limit-switch-back">
                You can switch back to {who} after the reset.
              </p>
              <Button
                size="sm"
                variant="secondary"
                disabled={parking === "busy" || session.status !== "quota_blocked"}
                title={session.status !== "quota_blocked" ? "Only a session stopped by its limit can be parked" : undefined}
                data-autofocus={target ? undefined : true}
                onClick={() => void park()}
              >
                {parking === "busy" ? "Parking…" : resetAt ? `Park until ${whenWords(resetAt, now)}` : "Park until the reset"}
              </Button>
              {error && <p className="text-xs text-danger">{error}</p>}
            </section>

          </>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
