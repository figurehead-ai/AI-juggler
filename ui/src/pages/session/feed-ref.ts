/**
 * AJ-E3401 — which followed read a conversation's turns came from (its
 * follow and generation), so a picture or a call's detail inside a turn
 * is asked for by its offset into that read. Given by the list that draws
 * the turns (the session page's conversation, a driven session's panel);
 * none outside a followed conversation (then nothing is asked for).
 */
import { createContext, useContext } from "react";
import type { FeedRef } from "../../lib/ipc/conversations";

export const FeedRefContext = createContext<FeedRef | null>(null);

/** The read the turns came from, when they came from one. */
export function useFeedRef(): FeedRef | null {
  return useContext(FeedRefContext);
}
