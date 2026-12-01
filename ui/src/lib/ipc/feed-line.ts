/**
 * AJ-E3831 (D-154) — a finished turn's AI summary for its feed post over
 * IPC (`feed_line`, on by default where an engine runs, D-157: never
 * blocking the post), and "This
 * is wrong" about it (`feed_line_wrong`, kept on this Mac).
 *
 * The preview and tests set `window.__AIJ_FEED_LINES__` by the turn's
 * session or conversation id; with none, a turn has no summary ("none").
 *
 * A line not written within the post's wait answers `waiting` (the
 * agent's words meanwhile) and lands later as `feed://line`
 * (`onFeedLine`, ADR-0041 §6 amended).
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import { lateAnswers, namesTurn } from "../late-answers";
import type { FeedLineInfo } from "../../types/generated/FeedLineInfo";
import type { ReviewAsk } from "../../types/generated/ReviewAsk";

export type { FeedLineInfo };

declare global {
  interface Window {
    __AIJ_FEED_LINES__?: Record<string, FeedLineInfo>;
    __AIJ_FEED_LINE_WRONG__?: string[];
  }
}

const NONE: FeedLineInfo = { state: "none", turn: "", line: null, excerpt: null, model: null };

/** The summary of the turn `ask` names (the agent's own words always; the
 * model's line when the job runs and a draft passed). */
export async function feedLine(ask: ReviewAsk): Promise<FeedLineInfo> {
  if (!hasLiveBackend()) return window.__AIJ_FEED_LINES__?.[ask.conversation_id ?? ask.session_id ?? ""] ?? NONE;
  return call("feed_line", { ask });
}

/** The event a line written after its post's wait arrives by. */
export const FEED_LINE = "feed://line";

/** Hears each line that lands after its post stopped waiting (`null`:
 * the window was hidden meanwhile, ask again). Returns the stop. */
export const onFeedLine = lateAnswers(FEED_LINE, (detail): FeedLineInfo | null => (isFeedLineInfo(detail) ? detail : null));

function isFeedLineInfo(detail: unknown): detail is FeedLineInfo {
  return namesTurn(detail);
}

/** "This is wrong" about a summary (`wrong` false: its Undo). */
export async function feedLineWrong(turn: string, line: string, wrong = true): Promise<void> {
  if (!hasLiveBackend()) {
    window.__AIJ_FEED_LINE_WRONG__ = [...(window.__AIJ_FEED_LINE_WRONG__ ?? []).filter((one) => one !== turn), ...(wrong ? [turn] : [])];
    return;
  }
  return call("feed_line_wrong", { turn, line, wrong });
}
