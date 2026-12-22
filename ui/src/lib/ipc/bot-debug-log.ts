/**
 * 0.5.11: Bot debug log. Off by default; on, each Bot turn's full
 * request and steps go to a file on this Mac only (never in a bug report
 * or diagnostics). In the preview the seam `__AIJ_BOT_DEBUG__` answers.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { BotDebugLogInfo } from "../../types/generated/BotDebugLogInfo";

export type { BotDebugLogInfo };

declare global {
  interface Window {
    __AIJ_BOT_DEBUG__?: BotDebugLogInfo;
  }
}

const seams = (): Window => window;

const OFF: BotDebugLogInfo = { on: false, bytes: 0, turns: 0 };

/** Bot debug log now. */
export async function botDebugLogGet(): Promise<BotDebugLogInfo> {
  if (!hasLiveBackend()) return seams().__AIJ_BOT_DEBUG__ ?? OFF;
  return call("bot_debug_log_get");
}

/** Turns Bot debug log on or off. */
export async function botDebugLogSet(on: boolean): Promise<BotDebugLogInfo> {
  if (!hasLiveBackend()) {
    const next = { ...(seams().__AIJ_BOT_DEBUG__ ?? OFF), on };
    seams().__AIJ_BOT_DEBUG__ = next;
    return next;
  }
  return call("bot_debug_log_set", { on });
}

/** Clears Bot debug log. */
export async function botDebugLogClear(): Promise<BotDebugLogInfo> {
  if (!hasLiveBackend()) {
    const next = { ...(seams().__AIJ_BOT_DEBUG__ ?? OFF), bytes: 0, turns: 0 };
    seams().__AIJ_BOT_DEBUG__ = next;
    return next;
  }
  return call("bot_debug_log_clear");
}

/** Shows Bot debug log's file in Finder. */
export async function botDebugLogReveal(): Promise<void> {
  if (!hasLiveBackend()) return;
  return call("bot_debug_log_reveal");
}
