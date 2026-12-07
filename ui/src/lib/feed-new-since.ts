/**
 * 0.5.7 (D-177) — what's new in Home's feed, marked once: one quiet line,
 * "New since 2:41 PM", under the posts that came after the newest one
 * the reader had seen (the feed's horizon, `feed-state`). It replaces the
 * unread dot on every post (the maintainer: ugly, and nothing said what
 * it meant). Screen readers still hear ", unread" on each post above it.
 *
 * The line stays where it is for the visit (no surprise moves): Home
 * opening, or the window coming back to the front, starts one. The
 * horizon itself moves to the newest post shown once the feed has been
 * in front 10 s (the away digest's rule), so the next visit draws the line
 * at the new place; "Mark all read" moves it to now at once. No line when
 * nothing is new, and none beside the away digest (its line is the
 * boundary then: one line, never two).
 */
import { useEffect, useMemo, useState } from "react";
import { keepSeen, readHorizon } from "./feed-state";
import { clock } from "./time-words";
import type { FeedItemInfo } from "./ipc/feed";

/** In front this long with the feed shown, its posts are seen. */
export const SEEN_AFTER_MS = 10_000;

const DAY_MS = 86_400_000;

/** The line's words: "New since 2:41 PM" (the user's clock), "New since
 * yesterday 9:12 PM", or the date further back. */
export function newSinceWords(since: number, now: number): string {
  const today = new Date(new Date(now).toDateString()).getTime();
  const when = since >= today ? clock(since) : since >= today - DAY_MS ? `yesterday ${clock(since)}` : new Date(since).toLocaleDateString([], { month: "short", day: "numeric" });
  return `New since ${when}`;
}

/** The keys of the cards above the line: the run of cards newer than
 * `since` the feed starts with (a run, so the line is one place). */
export function newRun(cards: readonly { key: string; head: Pick<FeedItemInfo, "at_ms"> }[], since: number): ReadonlySet<string> {
  const run = new Set<string>();
  for (const card of cards) {
    if (card.head.at_ms <= since) break;
    run.add(card.key);
  }
  return run;
}

const visible = () => typeof document === "undefined" || document.visibilityState !== "hidden";

/** The line's place for this visit, and its setter ("Mark all read").
 * `shown`: the posts on screen (the ones held behind the new-updates pill
 * aren't seen yet). */
export function useNewSince(now: number, shown: readonly FeedItemInfo[]): [number, (at: number) => void] {
  const [since, setSince] = useState(() => readHorizon(now));
  const newest = useMemo(() => shown.reduce((max, item) => Math.max(max, item.at_ms), 0), [shown]);
  // Seen: the feed in front 10 s; the line moves on the next visit.
  useEffect(() => {
    if (newest === 0) return undefined;
    let timer = 0;
    const arm = () => {
      window.clearTimeout(timer);
      if (visible()) timer = window.setTimeout(() => keepSeen(newest), SEEN_AFTER_MS);
    };
    arm();
    document.addEventListener("visibilitychange", arm);
    return () => {
      document.removeEventListener("visibilitychange", arm);
      window.clearTimeout(timer);
    };
  }, [newest]);
  // The window back in front is a new visit: the line takes its new place.
  useEffect(() => {
    const back = () => {
      if (visible()) setSince(readHorizon(Date.now()));
    };
    document.addEventListener("visibilitychange", back);
    return () => document.removeEventListener("visibilitychange", back);
  }, []);
  return [since, setSince];
}
