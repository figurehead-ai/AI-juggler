/**
 * AJ-E3871 (`docs/design/bot-onboarding.md` §5) — the ways into setting
 * AI Juggler up with Bot, and the line that keeps it in reach:
 *
 * - **The offer**, once, on Bot's start screen while nothing was offered
 *   (kept when shown, so it never comes back by itself): Set up with Bot,
 *   or Not now (the walk skipped).
 * - **The quiet entry** on Bot's start screen afterwards: Set up with Bot,
 *   or Continue setup with how far it got, while it isn't finished. No
 *   notification, badge or feed item ever points at it.
 * - **The line under Bot's newest answer** while the walk is under way
 *   and the answer has no step card: where it is, Next step, Skip setup.
 *
 * With no AI model these never show: Bot's start screen is its setup
 * guide then, and the setup wizard runs as before (Bot is AI only).
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "../primitives";
import { IconArrowRight, IconSparkle } from "./bot-icons";
import { nextSetupStep, readSetup, resumeSetup, setupOffered, skipSetup, startSetup, SETUP_WORDS, useBotSetup } from "../../lib/bot-setup";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

/** The steps done, as "3 of 8" counts them (the name isn't one). */
function stepsDone(done: readonly string[]): number {
  return done.filter((id) => id !== "name").length;
}

/** The offer (once) or the quiet entry, on Bot's start screen. */
export function BotSetupEntry(): JSX.Element | null {
  const setup = useBotSetup();
  // The offer stays for the screen that showed it, though it is kept as
  // made at once.
  const [offering, setOffering] = useState(false);
  useEffect(() => {
    void readSetup().then((read) => {
      if (read?.state !== "none") return;
      setOffering(true);
      void setupOffered();
    });
  }, []);
  if (!setup) return null;
  if (offering && (setup.state === "none" || setup.state === "offered")) {
    return (
      <section aria-label={SETUP_WORDS.offerTitle} className="flex flex-col gap-3 rounded-[14px] bg-[color-mix(in_srgb,var(--color-accent)_6%,var(--color-surface))] p-3.5 inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-[color-mix(in_srgb,var(--color-accent)_9%,var(--color-surface))]" data-testid="bot-setup-offer">
        <span className="text-label font-semibold tracking-[.07em] text-accent-hi uppercase">{SETUP_WORDS.offerEyebrow}</span>
        <div className="flex flex-col gap-1">
          <span className="text-section font-semibold text-ink">{SETUP_WORDS.offerTitle}</span>
          <span className="text-body text-ink-2">{SETUP_WORDS.offerLead}</span>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button size="sm" variant="accent" onClick={() => void startSetup()} data-testid="bot-setup-offer-start">
            {SETUP_WORDS.offerStart}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => {
              setOffering(false);
              void skipSetup();
            }}
            data-testid="bot-setup-offer-later"
          >
            {SETUP_WORDS.offerLater}
          </Button>
        </div>
      </section>
    );
  }
  if (setup.state === "done" || setup.state === "none") return null;
  const done = stepsDone(setup.done);
  const resume = done > 0 || setup.state === "walking" || setup.state === "paused";
  return (
    <button type="button" className="flex items-center gap-2.5 rounded-xl bg-surface-2 px-3 py-2.5 text-left text-body text-ink outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => void (resume ? resumeSetup() : startSetup())} data-testid="bot-setup-entry" data-state={setup.state}>
      <IconSparkle width={16} height={16} aria-hidden="true" className="shrink-0 text-accent-hi" />
      <span className="flex grow flex-col">
        <span>{resume ? SETUP_WORDS.entryResume : SETUP_WORDS.entryStart}</span>
        {resume && <span className="text-meta text-muted">{SETUP_WORDS.entryLine(done, setup.of)}</span>}
      </span>
      <IconArrowRight width={14} height={14} aria-hidden="true" className="text-faint" />
    </button>
  );
}

/** Under Bot's newest answer while the walk is under way (an answer with a
 * step's card carries its own Skip setup). */
export function BotSetupFoot({ turn }: { turn: BotTurnInfo }): JSX.Element | null {
  const setup = useBotSetup();
  // Each new answer may have moved the walk: read it again.
  const answer = turn.id;
  useEffect(() => {
    if (answer) void readSetup();
  }, [answer]);
  if (setup?.state !== "walking" || turn.card?.card === "setup") return null;
  return (
    <div className="flex flex-wrap items-center gap-2" data-testid="bot-setup-foot">
      <span className="text-meta text-muted">{SETUP_WORDS.footLabel(setup.number, setup.of)}</span>
      <Button size="sm" variant="accent" onClick={() => void nextSetupStep()} data-testid="bot-setup-foot-next">
        {SETUP_WORDS.nextStep}
      </Button>
      <Button size="sm" variant="ghost" onClick={() => void skipSetup()} data-testid="bot-setup-foot-skip">
        {SETUP_WORDS.skipAll}
      </Button>
    </div>
  );
}
