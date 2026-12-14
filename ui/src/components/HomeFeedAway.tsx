/**
 * D-118 (AJ-E3702 R5, R9) — "While you were away": when the last look
 * (`summary_seen_at_ms`, the key the morning summary kept, read through
 * its own command) is 2 h or more ago, the feed's only rule line marks
 * the boundary, and a digest card under it says what happened since:
 * counts by kind and the three most important things, "Show all" in
 * place and "Mark all seen". 0.5.10 (AJ-E3870): its rows are grouped by
 * how much they matter, "Needs you" over "Also while you were away"
 * (`awayGroups`, no heading for one group), oldest first in each, so the
 * order is seen and every run of times reads in order. It replaces the morning summary card.
 *
 * Seen (not read): the boundary moves on "Mark all seen", once Home
 * has been in front 10 s with the digest on screen, or (no digest) once
 * Home has been in front 10 s at all ([`useLookedAt`]). The card stays for
 * this visit; the next one starts from the new boundary.
 */
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { overnightSummary, overnightSummarySeen } from "../lib/ipc/park";
import { sharedRead, useSharedRead } from "../lib/shared-read";
import { clock } from "../lib/time-words";
import { MARK_HINTS, digestWords, exactWhen, feedWhen, said } from "../lib/feed-words";
import { awayGroups, foldedSentence, stateOf, type Away, type LastLook } from "../lib/feed-rollup";
import type { FeedItemInfo } from "../lib/ipc/feed";

/** The last look, kept between Home's openings. */
const summary = sharedRead(() => overnightSummary());

/** In front this long with the digest on screen, the boundary moves. */
const SEEN_AFTER_MS = 10_000;

/** When the user last looked: `null` when none was ever kept (the
 * summary's default window is not a look). Marking it seen doesn't read
 * it again: the card stays for this visit, and the next one reads the new
 * boundary as Home opens. */
export function useLastLook(): LastLook | null {
  const read = useSharedRead(summary);
  // Its read as Home opened is the return: what came after it is "since
  // you came back", above the divider.
  return useMemo(() => (read && !read.default_window ? { sinceMs: read.since_ms, backMs: read.generated_ms } : null), [read]);
}

function markSeen(): void {
  void overnightSummarySeen().catch(() => undefined);
}

/** 0.5.7 (D-176): Home looked at with no away card keeps the look too:
 * in front (focused, not just open behind the user's apps) this long.
 * Only the card kept it before, and the card needs a kept look to show,
 * so none ever showed (the maintainer's Nightly had never kept one). */
export function useLookedAt(active: boolean): void {
  useEffect(() => {
    if (!active) return undefined;
    let timer = 0;
    const arm = (): void => {
      window.clearTimeout(timer);
      if (document.visibilityState === "visible" && document.hasFocus()) timer = window.setTimeout(markSeen, SEEN_AFTER_MS);
    };
    arm();
    window.addEventListener("focus", arm);
    window.addEventListener("blur", arm);
    document.addEventListener("visibilitychange", arm);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("focus", arm);
      window.removeEventListener("blur", arm);
      document.removeEventListener("visibilitychange", arm);
    };
  }, [active]);
}

/** The divider's words: "While you were away · since 9:12 PM". */
export function awayWords(sinceMs: number, now: number): string {
  const sameDay = new Date(sinceMs).toDateString() === new Date(now).toDateString();
  return `While you were away · since ${sameDay ? clock(sinceMs) : feedWhen(sinceMs, now)}`;
}

export function HomeFeedAway({ away, now, onOpen, pos, rowKey }: { away: Away; now: number; onOpen: (item: FeedItemInfo) => boolean; /** AJ-E3707: its place in the feed. */ pos?: number; /** J20: its row's key in the feed's window. */ rowKey?: string }): JSX.Element {
  const [all, setAll] = useState(false);
  const [seen, setSeen] = useState(false);
  const box = useRef<HTMLDivElement | null>(null);
  useEffect(() => {
    const node = box.current;
    if (seen || !node || typeof IntersectionObserver === "undefined") return undefined;
    let timer = 0;
    const observer = new IntersectionObserver(([entry]) => {
      window.clearTimeout(timer);
      if (entry?.isIntersecting && document.visibilityState === "visible") {
        timer = window.setTimeout(() => {
          setSeen(true);
          markSeen();
        }, SEEN_AFTER_MS);
      }
    });
    observer.observe(node);
    return () => {
      observer.disconnect();
      window.clearTimeout(timer);
    };
  }, [seen]);
  const things = all ? away.all : away.top;
  return (
    <article data-row-key={rowKey} aria-label={`${awayWords(away.sinceMs, now)}: ${digestWords(away.kinds)}`} aria-posinset={pos} aria-setsize={pos === undefined ? undefined : -1} className="flex flex-col gap-2 py-1" data-testid="feed-away">
      <p aria-hidden="true" className="section-label flex items-center gap-2.5" data-testid="feed-away-divider">
        <span aria-hidden="true" className="h-px w-3.5 shrink-0 bg-hairline" />
        <span aria-hidden="true" className="shrink-0">{awayWords(away.sinceMs, now)}</span>
        <span aria-hidden="true" className="h-px flex-1 bg-hairline" />
      </p>
      <div ref={box} className="flex flex-col gap-2 rounded-xl bg-surface px-4 py-3" data-testid="feed-digest">
        <p className="text-[0.84375rem] text-ink" data-testid="feed-digest-words">{digestWords(away.kinds)}.</p>
        {awayGroups(things).map((group) => (
          <div key={group.label ?? "all"} className="flex flex-col gap-1" data-testid="feed-digest-group">
            {group.label && (
              <p aria-hidden="true" className="section-label pt-0.5" data-testid="feed-digest-group-label">
                {group.label}
              </p>
            )}
            <ul aria-label={group.label ?? undefined} className="flex flex-col gap-1">
              {group.things.map((thing) => {
                const item = stateOf(thing);
                return (
                  <li key={thing.key} className="flex items-baseline gap-3 text-meta text-ink-2">
                    <button type="button" onClick={() => void onOpen(item)} className="min-w-0 rounded text-left outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-digest-item" data-feed-ids={thing.items.map((one) => one.id).join(" ")}>
                      {said(foldedSentence(item))}
                    </button>
                    <time className="ml-auto shrink-0 text-label text-muted" title={exactWhen(item.at_ms)}>{feedWhen(item.at_ms, now)}</time>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
        <div className="flex items-center gap-1">
          {away.all.length > away.top.length && (
            <button type="button" aria-expanded={all} onClick={() => setAll((was) => !was)} className="btn-ghost rounded-md px-2 py-0.5 text-meta font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-digest-all">
              {all ? "Show fewer" : `Show all ${away.all.length}`}
            </button>
          )}
          <button type="button" disabled={seen} onClick={() => { setSeen(true); markSeen(); }} className="btn-ghost rounded-md px-2 py-0.5 text-meta font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60 disabled:opacity-60" title={seen ? undefined : MARK_HINTS.seen} data-testid="feed-digest-seen">
            {seen ? "Seen" : "Mark all seen"}
          </button>
        </div>
      </div>
    </article>
  );
}
