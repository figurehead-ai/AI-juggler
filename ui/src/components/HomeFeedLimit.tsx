/**
 * 0.5.5 J18 — a post's choices when its conversation's newest turn was
 * stopped by its tool at a limit (L2): its state, Limit reached, then
 * Switch account… (its page's switch list, where a switch is made) or
 * Wait (for the reset: the post is read). The rail's and Needs you's
 * words for the same state.
 */
import type { JSX } from "react";
import { levelTone } from "../lib/attention";
import { focusHandoverSoon } from "../lib/handover-focus";
import { limitStopWords } from "../lib/limit-stop-words";
import type { FeedItemInfo } from "../lib/ipc/feed";
import type { CardActions } from "./HomeFeedCard";
import { showToast } from "./Toast";

/** 0.5.5 J18: a turn its tool stopped at a limit, still the newest (L2):
 * its state, Limit reached, and its two choices: Switch account… (its
 * page's switch list, where a switch is made) or Wait (for the reset:
 * the post is read). */
export function LimitChoices({ item, actions }: { item: FeedItemInfo; actions: Pick<CardActions, "open" | "waited"> }): JSX.Element {
  const limit = item.facts.turn?.limit;
  const { session_id, account_id, conversation_id } = item.target;
  const source = session_id ?? (account_id && conversation_id ? `conversation:${account_id}:${conversation_id}` : null);
  const button = "inline-flex h-7 items-center rounded-[7px] px-2 text-label outline-none hover:bg-surface-3 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60";
  return (
    <>
      <span className={"px-1 text-label font-semibold " + levelTone(2).text} data-testid="feed-limit-state">Limit reached</span>
      {source && (
        <button
          type="button"
          data-home-action
          className={button}
          data-testid="feed-limit-switch"
          onClick={() => {
            if (actions.open(item)) focusHandoverSoon(source);
          }}
        >
          Switch account…<span className="sr-only"> {item.subject}</span>
        </button>
      )}
      <button
        type="button"
        data-home-action
        className={button}
        data-testid="feed-limit-wait"
        onClick={() => {
          actions.waited?.(item);
          showToast({ message: limit ? `It waits: it ${limitStopWords(limit)}.` : "It waits for its limit to reset." });
        }}
      >
        Wait<span className="sr-only"> for {item.subject}'s limit to reset</span>
      </button>
    </>
  );
}
