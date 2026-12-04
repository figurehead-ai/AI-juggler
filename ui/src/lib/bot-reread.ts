/**
 * 0.5.5 J20 — Bot's turns let go below the kept ones, read again: the
 * page just below (as the reader scrolls down to it), or the newest page
 * at once (an ask, Back to the newest). Split from bot-store.ts (its size).
 */
import { botPage } from "./ipc/bot";
import { errorText } from "./bridge";
import { belowBot, laterBefore, moreAbove, trimmedBot, withLater } from "./bot-kept";
import { botState, mergeTopics, patchBot } from "./bot-store";

/** The page above the oldest turn shown. */
export async function loadEarlier(): Promise<void> {
  const state = botState();
  const oldest = state.turns[0];
  if (!state.more || state.loading) return;
  patchBot({ loading: true });
  try {
    // A New topic shows none at first: Earlier reads the newest kept.
    const page = await botPage(oldest ? oldest.cursor : null);
    const older = [...page.turns.items].reverse();
    const now = botState();
    // J20: the reader is at the page just read (Earlier was asked for), so
    // the newest kept go if there are too many, never that page: kept
    // around a reader further down, it was let go as it came, the next
    // Earlier read it again, and so on (J20 stress past 200 turns).
    const kept = trimmedBot({ turns: [...older, ...now.turns], above: Math.max(0, now.above - older.length), gap: now.gap }, older[0]?.id ?? now.anchor);
    patchBot({ ...kept, topics: mergeTopics(now.topics, page.topics), more: moreAbove(page.turns.next_cursor !== null, kept), loading: false });
  } catch (cause) {
    patchBot({ loading: false, error: errorText(cause) });
  }
}

/** J20: the page let go just below the kept turns, read again. */
export async function loadLater(): Promise<void> {
  const wanted = botState().gap[0];
  if (!wanted || botState().loadingLater) return;
  patchBot({ loadingLater: true });
  try {
    const page = await botPage(laterBefore(botState().gap)?.cursor ?? null, wanted.count);
    // The reader is at the page just read: the oldest kept go if there are
    // too many, never that page (it would be let go as it came).
    const kept = withLater(botState(), page.turns.items, null);
    patchBot({ ...kept, more: moreAbove(botState().more, kept), topics: mergeTopics(botState().topics, page.topics), loadingLater: false });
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
  const kept = trimmedBot({ turns: [...at.turns, ...fresh], above: at.above, gap: at.gap }, at.anchor);
  patchBot({ ...kept, more: moreAbove(at.more, kept), topics: mergeTopics(at.topics, page.topics) });
}
