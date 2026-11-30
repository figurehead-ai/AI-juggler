/**
 * AJ-E3835 (ADR-0041 §7) — the AI broker in the window: one small store
 * the Models card and Bot's header read, so the two agree. Read when a
 * reader shows, again on each `ai://broker-changed` (the backend folds a
 * burst, at most four a second), and nothing while no one reads it.
 */
import { useEffect, useState, useSyncExternalStore } from "react";
import { aiBrokerStatus, BROKER_QUIET, onAiBrokerChanged, type AiBrokerInfo } from "./ipc/ai-broker";

let view: AiBrokerInfo = BROKER_QUIET;
const listeners = new Set<() => void>();
let readers = 0;
let stopListening: (() => void) | null = null;

function subscribe(listen: () => void): () => void {
  listeners.add(listen);
  return () => listeners.delete(listen);
}

/** Reads the broker again (starts nothing). */
async function refreshBroker(): Promise<void> {
  try {
    view = await aiBrokerStatus();
    for (const listen of listeners) listen();
  } catch {
    // Keeps what it had; the next change reads again.
  }
}

/** Tests: back to quiet. */
export function resetBrokerView(): void {
  view = BROKER_QUIET;
}

/** The broker now, while the caller is shown. */
export function useBroker(): AiBrokerInfo {
  useEffect(() => {
    readers += 1;
    if (readers === 1) stopListening = onAiBrokerChanged(() => void refreshBroker());
    void refreshBroker();
    return () => {
      readers -= 1;
      if (readers === 0) {
        stopListening?.();
        stopListening = null;
      }
    };
  }, []);
  return useSyncExternalStore(subscribe, () => view, () => view);
}

/** The time now, looked at every `every` ms while `on` (Bot's waiting
 * line crosses its one second between broker changes); still otherwise. */
export function useNowWhile(on: boolean, every = 250): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!on) return undefined;
    // poll: only while Bot's own question waits, a quarter second apart,
    // until the answer comes or the panel closes.
    const timer = window.setInterval(() => setNow(Date.now()), every);
    return () => window.clearInterval(timer);
  }, [on, every]);
  return now;
}
