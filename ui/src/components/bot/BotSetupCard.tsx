/**
 * AJ-E3871 (`docs/design/bot-onboarding.md` §4) — a step of setting AI
 * Juggler up with Bot, as the card under Bot's answer, on Bot's confirm
 * card's parts (one look for every card, ui-consistency): "Setup · 3 of
 * 8", the step's title, what its button does in one sentence, the button,
 * Skip this, Skip setup, and the guide page it teaches from.
 *
 * The button opens the app's own flow, never a copy (§8): Find my apps;
 * the setup wizard at its Permissions step (each prompt's priming card,
 * the registry's words, before the system asks: PAT-OSP); the wizard's
 * Keep running step inside the card, with the Usage readings switch; the
 * tour's offer; the pool sheet; Report and Notification settings. Opening it is the step done; Bot then says what
 * happened when the user asks for the next step. A step that can't run
 * yet shows its button disabled with the reason and the fix (D-127).
 * The name, what you use and tasks have nothing to click: the box below
 * is the step, or Bot's words are.
 *
 * Usability (PAT-USE): the reasoning is in `features/bot/setup.rs`'s
 * module doc, for the card, the line under the newest answer and the
 * start screen's entry.
 */
import { useState, type JSX } from "react";
import { ConfirmShell } from "./BotConfirmParts";
import { Button } from "../primitives";
import { IconCheck } from "../icons-controls";
import { KeepRunningStep } from "../setup/KeepRunningStep";
import { TourOfferStep } from "../setup/TourOfferStep";
import { UsageReadingsSwitch } from "../../screens/settings/UsageReadingsSwitch";
import { findMyApps, openSetupPermissions } from "../../lib/found-tools";
import { openPoolSheet } from "../../lib/pools";
import { startTour, TOUR } from "../../lib/tour";
import { trustOpen } from "../../lib/ipc/trust";
import { errorText } from "../../lib/bridge";
import { nextSetupStep, setupDone, skipSetup, skipSetupStep, SETUP_TOPICS, SETUP_WORDS, useBotSetup, type SetupTopicWords } from "../../lib/bot-setup";
import type { BotCard } from "../../types/generated/BotCard";

export type SetupCard = Extract<BotCard, { card: "setup" }>;

const openSettings = (section: string) => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section } }));

/** What a topic's buttons open: the app's own flows. A step shown inside
 * the card returns true (the card opens it below its words). */
const OPENS: Record<string, { primary?: () => boolean; secondary?: () => void }> = {
  add: { primary: () => (findMyApps(), false) },
  permissions: { primary: () => (openSetupPermissions(), false) },
  keep_running: { primary: () => true },
  pools: { primary: () => (openPoolSheet({ mode: "create" }), false) },
  reports: { primary: () => (openSettings("bot-reports"), false), secondary: () => openSettings("notifications") },
  tour: { primary: () => (startTour(), false) },
};

const keepValue = () => undefined;

/** Topic 4: the wizard's Keep running step and the Usage readings switch. */
function KeepRunning(): JSX.Element {
  return (
    <div className="flex flex-col gap-3">
      <KeepRunningStep onValue={keepValue} />
      {/* Settings' row is a list item: its own list, on the same surface. */}
      <ul aria-label="Usage readings" className="flex min-w-0 flex-col rounded-card bg-surface p-1.5 inset-ring-1 inset-ring-frame">
        <UsageReadingsSwitch />
      </ul>
    </div>
  );
}

/** The step shown inside the card, when its button opens it there. */
function Inside({ topic }: { topic: string }): JSX.Element | null {
  if (topic === "keep_running") return <KeepRunning />;
  return null;
}

/** Where the step stands: why it can't run yet (D-127), or done/skipped. */
function StepState({ card, done, skipped, clicks }: { card: SetupCard; done: boolean; skipped: boolean; clicks: boolean }): JSX.Element | null {
  if (card.blocked) {
    return (
      <p className="text-meta text-muted" data-testid="bot-setup-blocked">
        {card.blocked}
      </p>
    );
  }
  if (!clicks || !(done || skipped)) return null;
  return (
    <output className="flex items-center gap-2 text-body text-ink" data-testid="bot-setup-step-done">
      {done && <IconCheck width={16} height={16} strokeWidth={2.4} aria-hidden="true" className="text-success" />}
      {done ? SETUP_WORDS.doneLine : SETUP_WORDS.skippedLine}
    </output>
  );
}

interface Moves {
  primary: () => void;
  secondary: () => void;
  skipThis: () => void;
  skipAll: () => void;
}

/** The card's buttons: the step's own (its flow), Next step once it is
 * settled (or when it has nothing to click), Skip this. */
function StepButtons({ words, blocked, settled, inside, done, moves }: { words: SetupTopicWords; blocked: boolean; settled: boolean; inside: boolean; done: boolean; moves: Moves }): JSX.Element {
  const clicks = words.primary !== undefined;
  return (
    <div className="flex flex-wrap items-center gap-2">
      {clicks && !inside && (
        <Button size="sm" variant={done ? "secondary" : "accent"} disabled={blocked} onClick={moves.primary} data-testid="bot-setup-primary">
          {words.primary}
        </Button>
      )}
      {words.secondary && (
        <Button size="sm" variant="secondary" disabled={blocked} onClick={moves.secondary} data-testid="bot-setup-secondary">
          {words.secondary}
        </Button>
      )}
      {(settled || inside || !clicks) && (
        <Button size="sm" variant="accent" onClick={() => void nextSetupStep()} data-testid="bot-setup-next">
          {SETUP_WORDS.nextStep}
        </Button>
      )}
      {(!settled || !clicks) && (
        <Button size="sm" variant="ghost" onClick={moves.skipThis} data-testid="bot-setup-skip-this">
          {SETUP_WORDS.skipThis}
        </Button>
      )}
    </div>
  );
}

/** The card's foot: the guide page it teaches from, and Skip setup. */
function StepFoot({ page, skipAll }: { page: string; skipAll: () => void }): JSX.Element {
  return (
    <div className="flex items-center justify-between gap-2">
      <button type="button" className="rounded-md text-meta text-accent-hi underline underline-offset-2 outline-none hover:no-underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => void trustOpen({ kind: "guide", id: page })} data-testid="bot-setup-guide">
        {SETUP_WORDS.guide}
      </button>
      <Button size="sm" variant="ghost" onClick={skipAll} data-testid="bot-setup-skip-all">
        {SETUP_WORDS.skipAll}
      </Button>
    </div>
  );
}

export function BotSetupCard({ card, onClose }: { card: SetupCard; onClose: () => void }): JSX.Element {
  const setup = useBotSetup();
  const [inside, setInside] = useState(false);
  const [skippedAll, setSkippedAll] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const words = SETUP_TOPICS[card.topic] ?? { does: "" };
  const opens = OPENS[card.topic];
  const done = setup?.done.includes(card.topic) ?? false;
  const skipped = setup?.skipped.includes(card.topic) ?? false;
  const fail = (cause: unknown) => setError(errorText(cause));
  const moves: Moves = {
    primary: () => {
      setError(null);
      if (opens?.primary?.()) setInside(true);
      void setupDone(card.topic).catch(fail);
    },
    secondary: () => {
      setError(null);
      opens?.secondary?.();
      void setupDone(card.topic).catch(fail);
    },
    skipThis: () => void skipSetupStep(card.topic).catch(fail),
    skipAll: () => void skipSetup().then(() => setSkippedAll(true), fail),
  };
  if (skippedAll) {
    return (
      <output className="block rounded-[14px] bg-surface px-3.5 py-3 text-body text-ink-2 inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-surface-2" data-testid="bot-setup-skipped">
        {SETUP_WORDS.allSkipped}
      </output>
    );
  }
  return (
    <ConfirmShell label={card.title} testId="bot-setup-card" eyebrow={SETUP_WORDS.eyebrow(card.number, card.of)} onClose={onClose}>
      <div className="flex flex-col gap-1" data-topic={card.topic}>
        <span className="text-section font-semibold text-ink">{card.title}</span>
        <span className="text-body text-ink-2">{words.does}</span>
      </div>
      {card.topic === "tour" && <TourOfferStep stops={TOUR.length} />}
      {inside && <Inside topic={card.topic} />}
      <StepState card={card} done={done} skipped={skipped} clicks={words.primary !== undefined} />
      <StepButtons words={words} blocked={card.blocked !== null} settled={done || skipped} inside={inside} done={done} moves={moves} />
      <StepFoot page={card.page} skipAll={moves.skipAll} />
      {error && (
        <p className="text-meta text-danger" role="alert">
          {error}
        </p>
      )}
    </ConfirmShell>
  );
}
