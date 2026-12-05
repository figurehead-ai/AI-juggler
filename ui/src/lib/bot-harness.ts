/**
 * ADR-0040 §6.5 and §10 (AJ-E3836 steps 18–19) — what Bot is doing, as
 * the window shows it:
 *
 * - **the live step list** of the question being answered: each step the
 *   run ends is told by `bot://run-changed` under the ask's own id, and
 *   row 2 lists them while Bot works ("Working · 3 done · 9 s");
 * - **the background jobs** the user started: which are live (read once
 *   Bot opens, and again when one ends or the window shows again), each
 *   one's latest step and state (running, Paused while this Mac is busy).
 *
 * Code's words only (the step keys of `bot-status-words`), never model
 * text. One subscription, held while Bot shows.
 */
import { useEffect, useSyncExternalStore } from "react";
import { listeners } from "./listeners";
import { botJobsLive, onRunChanged, type BotJobInfo, type BotRunChanged } from "./ipc/bot-jobs";
import type { BotStepLineInfo } from "../types/generated/BotStepLineInfo";

/** The most steps kept for one run's live list (the newest). */
const STEPS_KEPT = 40;

interface BotHarnessState {
  /** The live jobs, oldest first. */
  jobs: BotJobInfo[];
  /** Each run's steps told so far, by its id (the ask's or the job's). */
  steps: Record<string, BotStepLineInfo[]>;
}

let state: BotHarnessState = { jobs: [], steps: {} };
const { subscribe, notify } = listeners();

function set(next: Partial<BotHarnessState>): void {
  state = { ...state, ...next };
  notify();
}

function harnessState(): BotHarnessState {
  return state;
}

export function useHarness(): BotHarnessState {
  return useSyncExternalStore(subscribe, harnessState, harnessState);
}

/** Back to nothing heard (tests). */
export function resetHarness(): void {
  state = { jobs: [], steps: {} };
  notify();
}

/** Reads which jobs are live. */
export async function readJobs(): Promise<void> {
  try {
    set({ jobs: await botJobsLive() });
  } catch {
    // Kept as it was: the next change reads it again.
  }
}

const LIVE = new Set(["queued", "running", "paused"]);

/** One change heard. */
export function heard(changed: BotRunChanged): void {
  const job = state.jobs.find((one) => one.id === changed.run_id);
  if (changed.step) {
    const kept = [...(state.steps[changed.run_id] ?? []).filter((s) => s.seq !== changed.step!.seq), changed.step].slice(-STEPS_KEPT);
    state = { ...state, steps: { ...state.steps, [changed.run_id]: kept } };
  }
  if (job) {
    if (!LIVE.has(changed.state)) {
      // Ended: its result is a turn in its topic; the list reads again.
      const steps = { ...state.steps };
      delete steps[changed.run_id];
      set({ jobs: state.jobs.filter((one) => one.id !== changed.run_id), steps });
      window.dispatchEvent(new Event(JOB_ENDED));
      return;
    }
    const steps = changed.step && changed.step.kind === "model" ? job.steps + 1 : job.steps;
    set({ jobs: state.jobs.map((one) => (one.id === job.id ? { ...one, state: changed.state, steps } : one)) });
    return;
  }
  notify();
}

/** Said when a job ends (the conversation reads its result post). */
export const JOB_ENDED = "aij:bot-job-ended";

/** A run's steps told so far are let go (its answer landed). */
export function forgetSteps(run: string): void {
  if (!(run in state.steps)) return;
  const steps = { ...state.steps };
  delete steps[run];
  set({ steps });
}

/** A job the window just started (before its first change is heard). */
export function jobStarted(job: BotJobInfo): void {
  set({ jobs: [...state.jobs.filter((one) => one.id !== job.id), job] });
}

/** Holds the one subscription while Bot shows, and reads the live jobs
 * when it opens. */
export function useRunChanges(open: boolean): void {
  useEffect(() => {
    if (!open) return undefined;
    void readJobs();
    return onRunChanged(heard, () => void readJobs());
  }, [open]);
}
