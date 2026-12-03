/**
 * 0.5.5 J20 — Bot's turns let go below the kept ones, read again: the
 * page just below (as the reader scrolls down to it), or the newest page
 * at once (an ask, Back to the newest). Split from bot-store.ts (its size).
 */
import { botPage } from "./ipc/bot";
import { errorText } from "./bridge";
import { belowBot, laterBefore, trimmedBot, withLater } from "./bot-kept";
import { botState, mergeTopics, patchBot } from "./bot-store";

/** J20: the page let go just below the kept turns, read again. */
export async function loadLater(): Promise<void> {
  const wanted = botState().gap[0];
  if (!wanted || botState().loadingLater) return;
  patchBot({ loadingLater: true });
  try {
    const page = await botPage(laterBefore(botState().gap)?.cursor ?? null, wanted.count);
    patchBot({ ...withLater(botState(), page.turns.items, botState().anchor), topics: mergeTopics(botState().topics, page.topics), loadingLater: false });
  } catch (cause) {
    patchBot({ loadingLater: false, error: errorText(cause) });
  }
}

/** J20: back to the newest turns (the ones read far back let go). */
export async function showNewestBot(): Promise<void> {
  if (botState().gap.length === 0) return;
  const page = await botPage(null);
  patchBot({ turns: [...page.turns.items].reverse(), topics: mergeTopics(botState().topics, page.topics), above: botState().above + botState().turns.length + belowBot(botState().gap) - page.turns.items.length, gap: [], more: true, anchor: null });
}


/** ADR-0040 §6.6: a background job ended and posted its result as a turn
 * of its own: the newest turns are read and the new ones added at the
 * end (unless the reader is far back: Back to the newest reads them). */
export async function readPosted(): Promise<void> {
  const now = botState();
  if (!now.loaded || now.gap.length > 0) return;
  const page = await botPage(null, 5);
  const have = new Set(botState().turns.map((turn) => turn.id));
  const fresh = [...page.turns.items].reverse().filter((turn) => !have.has(turn.id));
  if (fresh.length === 0) return;
  const at = botState();
  patchBot({ ...trimmedBot({ turns: [...at.turns, ...fresh], above: at.above, gap: at.gap }, at.anchor), topics: mergeTopics(at.topics, page.topics) });
}
