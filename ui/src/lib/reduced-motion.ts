/**
 * Whether the person would rather have less motion (the system's Reduce
 * motion), kept current as they change it: the pool canvas's edge
 * pulses (a brief glow instead of a moving dot), and the setup clips'
 * stills.
 *
 * 0.5.8: read through `useSyncExternalStore`, which reads the value again
 * once subscribed. The hook it replaces subscribed anew on every render
 * (a new query each time) and never read the value again, so a change
 * that came while a clip re-rendered was missed and the clip played on
 * (the visual gate saw 2 of 16 clips still playing under Reduce Motion).
 */
import { useSyncExternalStore } from "react";

const QUERY = "(prefers-reduced-motion: reduce)";

function query(): MediaQueryList | null {
  return typeof window !== "undefined" && window.matchMedia ? window.matchMedia(QUERY) : null;
}

function subscribe(changed: () => void): () => void {
  const list = query();
  list?.addEventListener?.("change", changed);
  return () => list?.removeEventListener?.("change", changed);
}

function reducedNow(): boolean {
  return query()?.matches ?? false;
}

export function useReducedMotion(): boolean {
  return useSyncExternalStore(subscribe, reducedNow, () => false);
}
