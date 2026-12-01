/**
 * AJ-E3835 (ADR-0041 §7) — the AI broker, as the window reads it: what
 * the model is doing now and what waits, by job (`ai_broker_status`, a
 * snapshot that starts nothing), and why background work waits. The
 * backend says when it changed (`ai://broker-changed`, at most four a
 * second).
 *
 * The preview and tests set `window.__AIJ_AI_BROKER__`; with none,
 * nothing runs and nothing waits.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import { listenWhileShown } from "../shown-window";
import type { AiBrokerInfo } from "../../types/generated/AiBrokerInfo";

export type { AiBrokerInfo };

/** The event the backend sends when the broker's status changed. */
const AI_BROKER_CHANGED = "ai://broker-changed";

/** Nothing runs, nothing waits. */
export const BROKER_QUIET: AiBrokerInfo = { running: null, waiting: [], waiting_total: 0, paused: [] };

declare global {
  interface Window {
    __AIJ_AI_BROKER__?: AiBrokerInfo;
  }
}

/** What runs and what waits now. */
export async function aiBrokerStatus(): Promise<AiBrokerInfo> {
  if (!hasLiveBackend()) return window.__AIJ_AI_BROKER__ ?? BROKER_QUIET;
  return call("ai_broker_status");
}

/** Calls `on` when the broker's status changed, and once when the window
 * is shown again. Returns the stop. */
export function onAiBrokerChanged(on: () => void): () => void {
  const heard = () => on();
  window.addEventListener(AI_BROKER_CHANGED, heard);
  const stop = hasLiveBackend() ? listenWhileShown<null>(AI_BROKER_CHANGED, heard, heard) : null;
  return () => {
    window.removeEventListener(AI_BROKER_CHANGED, heard);
    stop?.();
  };
}
