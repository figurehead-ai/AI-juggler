/**
 * 0.5.4 B9 (H22) — the announced first check of the Mac's built-in AI:
 * Home's one-time card (the right column, with the other setup) and the
 * head of the wizard's Meet Bot step. Turn on primes the `helper` entry
 * (this card is its announcement, PAT-OSP) and checks; the card then says
 * what came of it, in place. Qwen is offered, with its size, only where
 * Apple's AI can't run.
 */
import { useState, type JSX } from "react";
import { Button } from "../primitives";
import { useAiJob } from "../../lib/ai-availability";
import { firstCheckAnswered, firstCheckNotNow, firstCheckTurnOn } from "../../lib/ai-first-check";
import { useHelperSetUp } from "../../lib/helper-setup";
import { useModelsCatalog } from "../../lib/ai-models";
import { aiOpenSystemPage } from "../../lib/ipc/models";
import { useBotNav } from "../bot/bot-nav";
import { gb } from "../../screens/settings/ai/models-words";
import { APPLE, FIRST_CHECK } from "./engine-setup-words";
import { setupView, type AppleSetup } from "./engine-setup-view";

/** Whether to offer the first check: never answered, the helper not set up
 * and Apple's AI not checked yet. Held once true, so the card stays to say
 * what came of the check (which makes the offer's own conditions false). */
export function useFirstCheckOffer(): boolean {
  const helperSetUp = useHelperSetUp();
  const catalog = useModelsCatalog();
  const eligible = helperSetUp === false && catalog !== null && setupView(catalog, null, null).apple === "unchecked" && !firstCheckAnswered();
  const [held, setHeld] = useState(false);
  // Held from the first render it holds (React's state-from-props pattern).
  if (eligible && !held) setHeld(true);
  return held || eligible;
}

/** Home's one-time card (the right column, with the other setup). */
export function BuiltInAiHome(): JSX.Element | null {
  return useFirstCheckOffer() ? <BuiltInAiCard place="home" /> : null;
}

type Phase = { at: "offer" } | { at: "checking" } | { at: "done"; apple: AppleSetup } | { at: "failed"; why: string };

export function BuiltInAiCard({ place, onAnswered }: { place: "home" | "wizard"; onAnswered?: (on: boolean) => void }): JSX.Element | null {
  const chat = useAiJob("chat");
  const catalog = useModelsCatalog();
  const nav = useBotNav();
  const [phase, setPhase] = useState<Phase>({ at: "offer" });
  const [gone, setGone] = useState(false);
  if (gone) return null;
  const turnOn = () => {
    setPhase({ at: "checking" });
    void firstCheckTurnOn(chat).then(
      (apple) => {
        setPhase({ at: "done", apple });
        onAnswered?.(true);
      },
      (cause: unknown) => setPhase({ at: "failed", why: cause instanceof Error ? cause.message : String(cause) }),
    );
  };
  const notNow = () => {
    firstCheckNotNow();
    setGone(true);
    onAnswered?.(false);
  };
  // The downloadable AI the setup guide names (only offered where Apple's can't run).
  const download = setupView(catalog, null, null).download;
  const titleId = `built-in-ai-${place}`;
  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-3 rounded-[14px] bg-surface p-4 shadow-card" data-testid="built-in-ai-card" data-phase={phase.at}>
      <h3 id={titleId} className="text-body font-semibold text-ink">
        {FIRST_CHECK.title}
      </h3>
      {phase.at === "offer" && (
        <>
          <p className="text-body text-ink-2">{FIRST_CHECK.line}</p>
          <p className="text-meta text-muted">{FIRST_CHECK.how}</p>
          <div className="flex flex-wrap items-center gap-2">
            <Button variant="primary" onClick={turnOn} data-testid="built-in-ai-turn-on">
              {FIRST_CHECK.turnOn}
            </Button>
            <Button variant="ghost" onClick={notNow} data-testid="built-in-ai-not-now">
              {FIRST_CHECK.notNow}
            </Button>
            <span className="text-meta text-muted">{FIRST_CHECK.notNowLine}</span>
          </div>
        </>
      )}
      {phase.at === "checking" && (
        // The check the user just started (Turn on): an action's own progress.
        <output className="flex items-center gap-2.5 text-body text-ink-2" data-testid="built-in-ai-checking" data-progress="">
          <span aria-hidden="true" className="dot-live size-2.5 shrink-0 rounded-full bg-accent" data-testid="checking-mark" />
          {FIRST_CHECK.checking}
        </output>
      )}
      {phase.at === "done" && (
        <>
          <output className={"text-body " + (phase.apple === "ready" ? "text-ink" : "text-ink-2")} data-testid="built-in-ai-result" data-apple={phase.apple}>
            {FIRST_CHECK.result[phase.apple]}
          </output>
          <div className="flex flex-wrap items-center gap-2">
            {phase.apple === "off" && <Button onClick={() => void aiOpenSystemPage("apple_intelligence")}>{APPLE.open}</Button>}
            {phase.apple === "cant_run" && download && (
              <Button onClick={() => nav.openSettings("ai-models")}>{FIRST_CHECK.download(download.name, gb(download.size_bytes ?? 0))}</Button>
            )}
            {(phase.apple === "unchecked" || phase.apple === "no_answer" || phase.apple === "blocked") && <Button onClick={() => nav.openSettings("ai")}>{FIRST_CHECK.settings}</Button>}
            {place === "home" && (
              <Button variant="ghost" onClick={() => setGone(true)} data-testid="built-in-ai-done">
                {FIRST_CHECK.done}
              </Button>
            )}
          </div>
        </>
      )}
      {phase.at === "failed" && (
        <>
          <output className="text-body text-ink-2" data-testid="built-in-ai-result">
            {phase.why}
          </output>
          <div>
            <Button onClick={() => nav.openSettings("ai")}>{FIRST_CHECK.settings}</Button>
          </div>
        </>
      )}
    </section>
  );
}
