/**
 * 0.5.5 (D-169, ADR-0042 §3.1 and §10.2) — the feed's Bot reports filter,
 * as the approved mock (`feed-x-reports-055/3-filter-bar`): first, beside
 * every other filter, All included; offered only with an engine; Home's
 * default only once reports are written; while it's chosen the state chips
 * and the Showing picker hide and one help line says when reports come.
 */
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedState, keptFilters, showInFeed } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import { onReports, REPORT_JOB, reportsFilters, reportsState, type JobAnswer } from "../lib/bot-reports";
import type { FeedItemInfo } from "../lib/ipc/feed";
import { clock } from "../lib/time-words";

const NOW = (() => {
  const noon = new Date();
  noon.setHours(12, 0, 0, 0);
  return noon.getTime();
})();
const MIN = 60_000;

function job(over: Partial<JobAnswer> & { job: string }): JobAnswer {
  return { state: "ready", beta: true, beta_on: true, model_id: "built-in", model_name: "Built-in model", why: null, pick: null, covers: [], ...over };
}
const CHAT = job({ job: "chat" });
const REPORT = job({ job: REPORT_JOB });

const seedJobs = (jobs: JobAnswer[]) => Reflect.set(window, "__AIJ_AI_JOBS__", jobs);
const seed = (items: FeedItemInfo[]) => Reflect.set(window, "__AIJ_FEED__", items);
const done = (id: string, at: number) =>
  feedItem({ id, at_ms: at, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, subject: `Session ${id}`, facts: { project: "web-app", project_id: "p-web" }, target: { session_id: id, project_id: "p-web" } });

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={vi.fn()} onOpenApp={vi.fn()} toReview={0} onReviewAll={vi.fn()} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: vi.fn(() => true), review: vi.fn(), railOf: () => null }} running={1} />,
  );
}

const tabs = () => [...within(screen.getByTestId("feed-chip")).getAllByRole("button")].map((one) => one.dataset["tab"]);
const pressed = () => within(screen.getByTestId("feed-chip")).getAllByRole("button").find((one) => one.getAttribute("aria-pressed") === "true")?.dataset["tab"];

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"], now: NOW + MIN });
  forgetFeedState();
  forgetSharedReads();
  seed([done("a", NOW - 9 * MIN), done("b", NOW - 30 * MIN)]);
});
afterEach(() => {
  vi.useRealTimers();
  cleanup();
  for (const key of ["__AIJ_FEED__", "__AIJ_AI_JOBS__"]) Reflect.deleteProperty(window, key);
});

describe("the rules (lib/bot-reports)", () => {
  it("not read yet, or no engine: not offered", () => {
    expect(reportsState(null)).toEqual({ shown: false, on: false });
    expect(reportsState([])).toEqual({ shown: false, on: false });
    expect(reportsState([job({ job: "chat", state: "no_engine" })])).toEqual({ shown: false, on: false });
    expect(reportsState([job({ job: "chat", state: "off" })])).toEqual({ shown: false, on: false });
  });

  it("no report job yet (only Bot's chat engine): not offered (D-127); a report job not running: offered, never the default", () => {
    expect(reportsState([CHAT])).toEqual({ shown: false, on: false });
    expect(reportsState([CHAT, job({ job: REPORT_JOB, state: "beta_off" })])).toEqual({ shown: true, on: false });
  });

  it("the report job routed and running (or a moment from it): the default", () => {
    expect(reportsState([CHAT, REPORT])).toEqual({ shown: true, on: true });
    expect(reportsState([job({ job: REPORT_JOB, state: "waiting" })])).toEqual({ shown: true, on: true });
    expect(reportsState([CHAT, job({ job: REPORT_JOB, state: "no_engine" })])).toEqual({ shown: false, on: false });
  });

  it("a choice holds over the filters it was made on; any change to them leaves reports", () => {
    const at = { include_mine: false };
    expect(onReports({ shown: true, on: true }, { at, reports: true }, at)).toBe(true);
    expect(onReports({ shown: true, on: true }, { at, reports: true }, { ...at })).toBe(false);
    expect(onReports({ shown: false, on: false }, { at, reports: true }, at)).toBe(false);
  });

  it("reports span every App and project; the reader's own acts stay as set", () => {
    expect(reportsFilters({ include_mine: true, project: "p-web", folders: ["acc"], state: "failed", category: "sessions" })).toEqual({ category: "reports", include_mine: true });
  });
});

describe("the filter bar", () => {
  it("without an engine there is no Bot reports filter, and the feed opens on All", async () => {
    feed();
    await screen.findAllByTestId("feed-card");
    expect(tabs()).toEqual(["all", "needs", "sessions", "tasks", "pools", "switches", "mac"]);
    expect(pressed()).toBe("all");
    expect(screen.getByTestId("feed-states")).toBeTruthy();
  });

  it("before the report job exists: no Bot reports filter at all (D-127)", async () => {
    seedJobs([CHAT]);
    feed();
    await waitFor(() => expect(tabs()[0]).toBe("all"));
    expect(screen.queryByTestId("feed-chip-reports")).toBeNull();
  });

  it("with a report job but no reports yet: first, not the default; All stays chosen with its posts", async () => {
    seedJobs([CHAT, job({ job: REPORT_JOB, state: "beta_off" })]);
    feed();
    await waitFor(() => expect(tabs()[0]).toBe("reports"));
    expect(tabs()).toEqual(["reports", "all", "needs", "sessions", "tasks", "pools", "switches", "mac"]);
    expect(screen.getByTestId("feed-chip-reports").textContent).toBe("Bot reports");
    expect(pressed()).toBe("all");
    expect(await screen.findAllByTestId("feed-card")).toHaveLength(2);
  });

  it("chosen with none written: the help line and the empty line, no state chips or picker, Show All goes back", async () => {
    seedJobs([CHAT, job({ job: REPORT_JOB, state: "beta_off" })]);
    feed();
    fireEvent.click(await screen.findByTestId("feed-chip-reports"));
    expect(pressed()).toBe("reports");
    expect(screen.getByTestId("feed-reports-help").textContent).toContain("Bot writes one report across your accounts");
    // Reports aren't written yet: no way to change them shown (D-127).
    expect(screen.queryByTestId("feed-reports-change")).toBeNull();
    expect(screen.queryByTestId("feed-states")).toBeNull();
    expect(screen.queryByTestId("feed-facet")).toBeNull();
    const empty = await screen.findByTestId("feed-empty");
    expect(empty.dataset["reports"]).toBe("yes");
    // D-175: why none comes, and where that's changed (Bot's switch for
    // reports is off in AI settings).
    expect(screen.getByTestId("feed-reports-next").textContent).toBe("No report yet. Bot's reports are turned off in AI settings; AI Juggler's summary shows under All.");
    expect(screen.getByTestId("feed-reports-fix").textContent).toBe("AI settings");
    expect(screen.queryAllByTestId("feed-card")).toHaveLength(0);
    // Never remembered: the reader's filters are as they were.
    expect(keptFilters().category ?? null).toBeNull();
    fireEvent.click(screen.getByTestId("feed-show-all"));
    await waitFor(() => expect(pressed()).toBe("all"));
    expect(screen.getByTestId("feed-states")).toBeTruthy();
    expect(await screen.findAllByTestId("feed-card")).toHaveLength(2);
  });

  it("with reports written it is Home's default; Report settings is there; All and every other filter stay", async () => {
    seedJobs([CHAT, REPORT]);
    feed();
    await waitFor(() => expect(pressed()).toBe("reports"));
    expect(screen.getByTestId("feed-reports-change").textContent).toBe("Report settings");
    // It opens the reports' own switch (Bot has no report setting).
    const opened: unknown[] = [];
    const onOpen = (event: Event) => opened.push(event instanceof CustomEvent ? event.detail : null);
    window.addEventListener("aij:open-settings", onOpen);
    fireEvent.click(screen.getByTestId("feed-reports-change"));
    window.removeEventListener("aij:open-settings", onOpen);
    expect(opened).toEqual([{ section: "notifications" }]);
    expect(screen.queryByTestId("feed-states")).toBeNull();
    fireEvent.click(screen.getByTestId("feed-chip-all"));
    await waitFor(() => expect(pressed()).toBe("all"));
    expect(screen.getByTestId("feed-states")).toBeTruthy();
    expect(screen.getByTestId("feed-facet")).toBeTruthy();
    fireEvent.click(screen.getByTestId("feed-chip-sessions"));
    await waitFor(() => expect(pressed()).toBe("sessions"));
    fireEvent.click(screen.getByTestId("feed-chip-reports"));
    await waitFor(() => expect(pressed()).toBe("reports"));
    // The remembered filter is the reader's last own one.
    expect(keptFilters().category).toBe("sessions");
  });

  it("0.5.7: the last check beside the next report: above reports listed, in the empty line with none", async () => {
    const checked = { at_ms: NOW - 5 * MIN, found: "nothing_new", why: null, since_ms: NOW - 95 * MIN };
    Reflect.set(window, "__AIJ_REPORTS_NEXT__", { state: "on", next_ms: NOW + 6 * 60 * MIN, waits: "change", changed: 0, checked });
    const posted = feedItem({ id: "r:r1", at_ms: NOW - 95 * MIN, kind: "bot_report", category: "reports", level: 1 });
    seed([posted, done("a", NOW - 9 * MIN)]);
    seedJobs([CHAT, REPORT]);
    feed();
    await waitFor(() => expect(pressed()).toBe("reports"));
    const status = await screen.findByTestId("feed-reports-status");
    expect(status.textContent).toBe(`Checked at ${clock(NOW - 5 * MIN)}: nothing new since the ${clock(NOW - 95 * MIN)} report. The next one comes at ${clock(NOW + 6 * 60 * MIN)}, once something changes.`);
    cleanup();
    forgetSharedReads();
    // None listed: the empty line says it once; no status line above it.
    seed([done("a", NOW - 9 * MIN)]);
    feed();
    await waitFor(() => expect(pressed()).toBe("reports"));
    await screen.findByTestId("feed-reports-next");
    await waitFor(() => expect(screen.getByTestId("feed-reports-next").textContent).toBe(`No report yet. Checked at ${clock(NOW - 5 * MIN)}: nothing new since the ${clock(NOW - 95 * MIN)} report. The next one comes at ${clock(NOW + 6 * 60 * MIN)}, once something changes.`));
    expect(screen.queryByTestId("feed-reports-status")).toBeNull();
    Reflect.deleteProperty(window, "__AIJ_REPORTS_NEXT__");
  });

  it("a filter set from elsewhere on Home (its counts line) leaves the default", async () => {
    seedJobs([CHAT, REPORT]);
    feed();
    await waitFor(() => expect(pressed()).toBe("reports"));
    showInFeed("needs");
    await waitFor(() => expect(pressed()).toBe("needs"));
  });

  it("More is in words, and keeps its options", async () => {
    seedJobs([CHAT]);
    feed();
    const more = await screen.findByTestId("feed-more");
    expect(more.textContent).toBe("More");
    expect(more.getAttribute("aria-label")).toBe("More feed options");
  });
});
