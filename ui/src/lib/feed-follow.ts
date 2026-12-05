/**
 * 0.5.5 J18 — a thread's follow-ups under a post: a run of the same words
 * in a row is told once (its newest), with how many times it came.
 */
import { followUp, storyText } from "./feed-story";
import type { FeedItemInfo } from "./ipc/feed";

/** A thread's follow-up, told once for a run of the same words. */
export interface FollowLine {
  /** The run's newest item (what its line opens). */
  item: FeedItemInfo;
  /** How many follow-ups in a row said these words. */
  times: number;
}

/** 0.5.5 J18: a thread's follow-ups, each run of the same words in a row
 * told once (its newest), with how many times it came: three turns that
 * each stopped at the same limit read as one line, never three. */
export function collapsedFollow(follow: readonly FeedItemInfo[]): FollowLine[] {
  const last = follow[follow.length - 1];
  const out: (FollowLine & { text: string })[] = [];
  for (const item of follow) {
    const text = storyText(followUp(item, item === last));
    const before = out[out.length - 1];
    if (before && before.text === text) {
      before.item = item;
      before.times += 1;
    } else {
      out.push({ item, times: 1, text });
    }
  }
  return out.map(({ item, times }) => ({ item, times }));
}
