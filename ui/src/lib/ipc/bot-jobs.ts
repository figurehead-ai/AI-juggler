/**
 * ADR-0040 §6, §7 and §10 (AJ-E3836 steps 17–19) — the harness's window
 * calls: the `＠` picker's lines, the background jobs the user started
 * (live ones, Start on the "keep working in the background?" card, Stop
 * by id), and a run's progress as it happens (`bot://run-changed`).
 *
 * The preview and tests set `window.__AIJ_BOT_HARNESS__`: the picker's
 * lines and the live jobs; calls made are noted there.
 */
import { call } from "./transport";
import { listenWhileShown } from "../shown-window";
import { hasLiveBackend } from "../bridge";
import type { BotJobInfo } from "../../types/generated/BotJobInfo";
import type { BotMentionInfo } from "../../types/generated/BotMentionInfo";
import type { BotRunChanged } from "../../types/generated/BotRunChanged";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";

export type { BotJobInfo, BotMentionInfo, BotRunChanged };

/** The preview's seam. */
export interface BotHarnessSeam {
  /** Everything `＠` can attach, in the backend's order (suggested first). */
  mentions?: BotMentionInfo[];
  /** The live background jobs. */
  jobs?: BotJobInfo[];
  /** Run changes to replay to a listener (tests). */
  changed?: ((changed: BotRunChanged) => void)[];
  /** Calls made, for tests: `[command, args]`. */
  calls?: [string, unknown][];
}

declare global {
  interface Window {
    __AIJ_BOT_HARNESS__?: BotHarnessSeam;
  }
}

function seam(): BotHarnessSeam {
  window.__AIJ_BOT_HARNESS__ ??= {};
  return window.__AIJ_BOT_HARNESS__;
}

function note(command: string, args: unknown): void {
  (seam().calls ??= []).push([command, args]);
}

/** The picker's page size (the backend's `MENTION_PAGE`). */
export const MENTION_PAGE = 8;

/** A page of the `＠` picker's lines for `query` (nothing typed:
 * suggested first, then all). */
export async function botMention(query: string, page: PageRequest = { cursor: null, limit: MENTION_PAGE }): Promise<Page<BotMentionInfo>> {
  if (!hasLiveBackend()) {
    const words = query.trim().toLowerCase();
    const all = (seam().mentions ?? []).filter((m) => !words || m.name.toLowerCase().includes(words) || (m.place ?? "").toLowerCase().includes(words)).map((m) => (words ? { ...m, suggested: false } : m));
    const start = page.cursor ? Number(page.cursor) : 0;
    const limit = page.limit ?? MENTION_PAGE;
    const items = all.slice(start, start + limit);
    return { items, next_cursor: start + limit < all.length ? String(start + limit) : null, total: all.length };
  }
  return call("bot_mention", { query, page });
}

/** The live background jobs the user started. */
export async function botJobsLive(): Promise<BotJobInfo[]> {
  if (!hasLiveBackend()) return seam().jobs ?? [];
  return call("bot_jobs_live");
}

/** ADR-0040 §6.3: starts a background job for the turn `turn` (the
 * user's Start on its card); the job's id. */
export async function botJobStart(turn: string): Promise<string> {
  if (!hasLiveBackend()) {
    note("bot_job_start", turn);
    const id = `job-${turn}`;
    seam().jobs = [...(seam().jobs ?? []), { id, turn, conversation_id: "", goal: "", state: "queued", started_ms: Date.now(), steps: 0, steps_max: 200, records: 0 }];
    return id;
  }
  return call("bot_job_start", { turn });
}

/** ADR-0040 §6.4: stops the background job `job` by id; whether it was
 * live. */
export async function botJobStop(job: string): Promise<boolean> {
  if (!hasLiveBackend()) {
    note("bot_job_stop", job);
    const was = (seam().jobs ?? []).some((j) => j.id === job);
    seam().jobs = (seam().jobs ?? []).filter((j) => j.id !== job);
    return was;
  }
  return call("bot_job_stop", { job });
}

/** Hears every run's progress (a question's steps by its ask's id, a
 * job's by its id) while subscribed; the stop. */
export function onRunChanged(heard: (changed: BotRunChanged) => void, caughtUp?: () => void): () => void {
  if (!hasLiveBackend()) {
    const list = (seam().changed ??= []);
    list.push(heard);
    return () => {
      const at = list.indexOf(heard);
      if (at >= 0) list.splice(at, 1);
    };
  }
  // Nothing is pushed while the window is hidden; when it shows again,
  // `caughtUp` says so (the job list reads itself again).
  return listenWhileShown<BotRunChanged>("bot://run-changed", heard, () => caughtUp?.());
}
