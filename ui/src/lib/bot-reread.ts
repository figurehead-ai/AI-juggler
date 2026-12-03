/**
 * 0.5.5 J20 — Bot's turns let go below the kept ones, read again: the
 * page just below (as the reader scrolls down to it), or the newest page
 * at once (an ask, Back to the newest). Split from bot-store.ts (its size).
 */
import { botPage } from "./ipc/bot";
import { errorText } from "./bridge";
import { belowBot, laterBefore, withLater } from "./bot-kept";
import { botState, mergeTopics, patchBot } from "./bot-store";

/** J20: the page let go just below the kept turns, read again. */
export async function loadLater(): Promise<void> {
  const wanted = botState().gap[0];
  if (!wanted || botState().loadingLater) return;
  patchBot({ loadingLater: true });
  try {
    const page = await botPage(laterBefore(botState().gap), wanted.count);
    patchBot({ ...withLater(botState(), page.turns, botState().anchor), topics: mergeTopics(botState().topics, page.topics), loadingLater: false });
  } catch (cause) {
    patchBot({ loadingLater: false, error: errorText(cause) });
  }
}

/** J20: back to the newest turns (the ones read far back let go). */
export async function showNewestBot(): Promise<void> {
  if (botState().gap.length === 0) return;
  const page = await botPage(null);
  patchBot({ turns: [...page.turns].reverse(), topics: mergeTopics(botState().topics, page.topics), above: botState().above + botState().turns.length + belowBot(botState().gap) - page.turns.length, gap: [], more: true, anchor: null });
}

