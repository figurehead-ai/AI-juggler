/**
 * 0.5.4 B9 (H22) — the announced first check of the Mac's built-in AI.
 *
 * D-157 turns the AI lines on wherever an engine runs, but on a fresh
 * install Apple's AI stays "Not checked yet": the check starts a helper
 * the system may ask about, and no system prompt comes unannounced
 * (PAT-OSP). So the check is offered once, in words, in the setup
 * wizard's Meet Bot step and as a one-time Home card: Turn on is the
 * priming (the `helper` entry, `osPromptPrime`: this card is its sheet),
 * the check runs, and with Apple's AI ready Bot is switched on too (the
 * others are on by default). Either answer is kept, and the offer never
 * comes back by itself; Settings › AI keeps its Check this Mac.
 */
import { refreshModels } from "./ai-models";
import { keep, readKept } from "./local-store";
import { aiBetaSet, type AiJobInfo } from "./ipc/ai";
import { aiEnginesCheck } from "./ipc/models";
import { BOT_HELPER, osPromptPrime } from "./ipc/os-prompts";
import { setupView, type AppleSetup } from "../components/ai/engine-setup-view";

const KEY = "aij.ai.firstCheck";

/** Turn on or Not now was pressed before (in any place it was offered). */
export function firstCheckAnswered(): boolean {
  const kept = readKept(KEY);
  return kept === "on" || kept === "not-now";
}

export function firstCheckNotNow(): void {
  keep(KEY, "not-now");
}

/** Turn on: primes the helper and checks (one call), then switches Bot on
 * where Apple's AI is ready. Returns what the check found. */
export async function firstCheckTurnOn(chat: AiJobInfo | null): Promise<AppleSetup> {
  keep(KEY, "on");
  await osPromptPrime(BOT_HELPER);
  const catalog = await aiEnginesCheck();
  refreshModels();
  const apple = setupView(catalog, null, null).apple ?? "unchecked";
  if (apple === "ready" && !chat?.beta_on) await aiBetaSet("chat", true);
  return apple;
}
