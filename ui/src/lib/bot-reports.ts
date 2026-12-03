/**
 * 0.5.5 (D-169, ADR-0042 §3.1 and §10.2) — whether Home's feed offers the
 * Bot reports filter, and whether it opens on it.
 *
 * - **Shown** only with an engine (D-144, D-127): no AI set up on this Mac,
 *   no filter, and the feed opens on All.
 * - **The default** only when reports are written: an engine routes the
 *   report job and it runs (ready, or waiting a moment for its model).
 *   Until the report job exists the filter is hidden (D-127: nothing is
 *   offered that the setup can't use yet).
 *
 * The hook the backend satisfies: the AI router's job `report` (ADR-0042
 * §3, the digest's job renamed) in `ai_jobs`' answer; until that job is
 * routed the filter isn't offered. Its posts come from the feed's
 * `reports` category (`feed_page` with `category: "reports"`), which the
 * `bot_report` kind answers once it exists; nothing else is under it.
 *
 * Every visit to Home starts on Bot reports when it is the default (the
 * mock's "first open"); a choice of another filter holds while Home is
 * open, and the remembered filters are never overwritten by it.
 */
import { useState } from "react";
import { isShown, useAiJobs, type AiJobInfo } from "./ai-availability";
import type { FeedFiltersInfo } from "./ipc/feed";

/** The AI router's job that writes reports: `off` while Bot's agent loop
 * is off (ADR-0042 §3.1), the digest's route while it is on. */
export const REPORT_JOB = "report";

/** The feed category Bot's reports are under (the backend's `in_chip`). */
const REPORTS_CATEGORY = "reports";

/** Where the feed stands on Bot's reports. */
export interface ReportsState {
  /** The filter is offered (an engine is there). */
  shown: boolean;
  /** Reports are written: the filter is Home's default. */
  on: boolean;
}

/** One job's answer, by any job's name (the report job isn't one of the
 * router's typed jobs yet). */
export type JobAnswer = Omit<AiJobInfo, "job"> & { job: string };

/** The filter's state from the AI jobs' answer (`null` until read: not
 * shown, so nothing comes and goes while it's read). */
export function reportsState(jobs: readonly JobAnswer[] | null): ReportsState {
  if (!jobs) return { shown: false, on: false };
  const report = jobs.find((info) => info.job === REPORT_JOB);
  const engine = report ? report.state !== "no_engine" && report.state !== "off" : false;
  return { shown: engine, on: engine && isShown(report) };
}

/** The feed's filters while Bot reports is chosen: its category, the
 * reader's "Include my actions" kept, nothing else (a report is across
 * every App and Account). */
export function reportsFilters(filters: FeedFiltersInfo): FeedFiltersInfo {
  return { category: REPORTS_CATEGORY, include_mine: filters.include_mine };
}

/** Whether the feed shows Bot reports now, given what the reader chose
 * (`choice`: the filters it was made over and whether it was reports;
 * `null`: no choice yet) and the remembered filters as they are. A change
 * to the filters made anywhere (another tab, Home's "6 finished today")
 * leaves reports. */
export function onReports(state: ReportsState, choice: { at: FeedFiltersInfo; reports: boolean }, filters: FeedFiltersInfo): boolean {
  return state.shown && choice.at === filters && choice.reports;
}

/** The feed's view of Bot reports for Home: its state, whether it is
 * chosen now, and choosing it. */
export function useReportsView(filters: FeedFiltersInfo): { state: ReportsState; chosen: boolean; choose: () => void } {
  const state = reportsState(useAiJobs());
  // The filters Home opened with: the default applies over them until
  // the reader or Home changes them.
  const [opened] = useState(filters);
  const [choice, setChoice] = useState<{ at: FeedFiltersInfo; reports: boolean } | null>(null);
  const chosen = onReports(state, choice ?? { at: opened, reports: state.on }, filters);
  return { state, chosen, choose: () => setChoice({ at: filters, reports: true }) };
}
