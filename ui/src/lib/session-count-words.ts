/**
 * 0.5.3 H12 (the maintainer: "1 open, 2 open???? What is open: sessions,
 * apps??"): a count of sessions says what it counts, in the rail's state
 * words (Working, Needs you, Idle), never "open". "Open now" stays a
 * section's name (it means running, open-now-means-running); the counts
 * inside it say "sessions". One wording for Your apps, the rail, Accounts
 * and the App pages.
 */
import type { RailState } from "./rail-items";
import { atWork } from "./rail-state-words";

/** "1 session", "3 sessions". */
export function sessionsCount(count: number): string {
  return `${count} ${count === 1 ? "session" : "sessions"}`;
}

/** An App's sessions in a few words: "No sessions", "1 session working",
 * "3 sessions · 2 working", "2 sessions · idle", "2 sessions · 1 needs you".
 * `needs`: how many need you (the caller's D-117 count, L2 and L3); leave
 * it 0 where the row already shows its needs as a mark (Your apps). */
export function sessionsWords(items: readonly { state: RailState }[], needs = 0): string {
  const count = items.length;
  if (count === 0) return "No sessions";
  if (needs > 0) return `${sessionsCount(count)} · ${needs} ${needs === 1 ? "needs" : "need"} you`;
  const working = items.filter((item) => atWork(item.state)).length;
  if (working === count) return `${sessionsCount(count)} working`;
  if (working > 0) return `${sessionsCount(count)} · ${working} working`;
  // A session that asks you isn't idle: its row's mark says it.
  return items.every((item) => item.state === "idle") ? `${sessionsCount(count)} · idle` : sessionsCount(count);
}
