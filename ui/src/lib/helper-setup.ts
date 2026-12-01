/**
 * AJ-E1547 — whether Bot's AI helper has been set up (its `helper`
 * system-prompt entry primed). Until then no helper starts, so the system
 * asks nothing; Bot's setup guide offers "Check this Mac", which shows
 * the gate's sheet first and then checks (`models-actions` checkAgain).
 * `null` while unknown; `true` where no helper can run (nothing to set up).
 */
import { useEffect, useState } from "react";
import { BOT_HELPER, PROMPT_CHANGED, osPromptStatus } from "./ipc/os-prompts";

export function useHelperSetUp(): boolean | null {
  const [setUp, setSetUp] = useState<boolean | null>(null);
  useEffect(() => {
    let live = true;
    const read = () =>
      void osPromptStatus(BOT_HELPER).then(
        (helper) => live && setSetUp(!helper || !helper.needed || helper.primed),
        () => live && setSetUp(true),
      );
    read();
    // 0.5.4 H42: read again once the helper's entry is primed or asked
    // (Check this Mac, Turn on), not only when the view opens.
    const changed = (event: Event) => {
      const detail: unknown = event instanceof CustomEvent ? event.detail : null;
      if (typeof detail === "object" && detail !== null && "id" in detail && detail.id === BOT_HELPER) read();
    };
    window.addEventListener(PROMPT_CHANGED, changed);
    return () => {
      live = false;
      window.removeEventListener(PROMPT_CHANGED, changed);
    };
  }, []);
  return setUp;
}
