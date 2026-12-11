/**
 * D-181 (item 1g, the maintainer's report on 0.5.6): the personal Max
 * account's Runway said "29% left" while its week was nearly used up. The
 * Claude app had stopped writing its meter (it pauses its usage check
 * unless its menu-bar icon was opened in the last day), so the newest
 * reading was a day old; "estimated 0% left now" only trailed it, and the
 * tone and bar followed the old figure. The rule: an old reading never
 * reads as current. With an estimate since that's worse, the estimate
 * leads (figure, tone, bar) and the reading follows as history; without
 * one, the figure says its age. On every surface that shows the figure.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runwayDetail, runwayLines, runwayOf } from "../components/AccountRunway";
import { AppRunway, appRunway } from "../components/HomeAppRunway";
import { RunwayPanel } from "../components/usage/Runway";
import { roomMarkOf } from "./room-mark";
import { headline, windowView } from "./quotaWindow";
import { resetsWords } from "./time-words";
import { quotaDisplay, windowDisplay } from "./wire";
import type { QuotaDisplayData, WindowDisplay } from "./ipc/quota";
import type { AccountInfo } from "../types/generated/AccountInfo";

const NOW = new Date(2026, 11, 6, 19, 0).getTime();
const MIN = 60_000;
const DAY = 86_400_000;
const RESET = NOW + 4 * DAY;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

/** A week read from the Claude app `ago` ms before NOW, `used`% used,
 * with `projected`% estimated used now (the calls since), if any. */
const week = (used: number, ago: number, projected: number | null = null): WindowDisplay =>
  windowDisplay("stale", {
    percentage: used,
    projected_pct: projected,
    badge: "measured",
    measured_at_ms: NOW - ago,
    resets_at_ms: RESET,
    reset_basis: "measured",
    source: "desktop_app",
    source_words: "the Claude app",
  });
/** The window as `headline` takes it (a measured one has its percentage). */
const measured = (window: WindowDisplay): WindowDisplay & { percentage: number } => ({ ...window, percentage: window.percentage ?? 0 });
const max = (weekly: WindowDisplay, over: Partial<QuotaDisplayData> = {}): QuotaDisplayData => quotaDisplay("max", { weekly, ...over });
const folder = { id: "max", provider: "claude-code", label: "Max", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false } as AccountInfo;

describe("an old reading with a worse estimate since: the estimate leads", () => {
  const stale = week(71, DAY, 100);

  it("headline: the estimate's figure, the reading as history", () => {
    const head = headline(measured(stale), NOW);
    expect(head).toEqual({
      left: 0,
      figure: "About 0% left now (estimated)",
      last: "last reading 29% left, from the Claude app, 1 day ago",
      estimated: true,
      old: true,
    });
  });

  it("the window line (Accounts and Usage cards, the limit dialog, a session's page): words, tone and bar", () => {
    const view = windowView(stale, null, NOW);
    expect(view.words).toBe(`About 0% left now (estimated) · last reading 29% left, from the Claude app, 1 day ago · ${resetsWords(RESET, NOW)}`);
    expect(view.left).toBe(0);
    expect(view.tone).toBe("out");
    // A partial estimate: low, not the reading's ok.
    const partial = windowView(week(71, DAY, 85), null, NOW);
    expect(partial.left).toBe(15);
    expect(partial.tone).toBe("low");
    expect(partial.words.startsWith("About 15% left now (estimated) · last reading 29% left")).toBe(true);
    expect(runwayLines(max(stale), [], NOW).find((line) => line.label === "This week")!.words).toBe(view.words);
  });

  it("Home's runway: the estimate's figure, never the old reading's, and never Out from an estimate", () => {
    const run = runwayOf(max(stale), [], NOW);
    expect(run.left).toBe(0);
    expect(run.estimated).toBe(true);
    expect(run.words).toBe("About 0% left this week now (estimated) · last reading 29% left, from the Claude app, 1 day ago");
    expect(runwayDetail(run)).toBe(`Week ${resetsWords(RESET, NOW)} · last reading 29% left, from the Claude app, 1 day ago`);
    // The rail's and the pickers' mark: Low with "about", not the vendor's Out.
    const mark = roomMarkOf(max(stale), [], NOW)!;
    expect(mark.kind).toBe("low");
    expect(mark.label).toBe("Low · about 0% left · last reading 29% left, from the Claude app, 1 day ago");
  });

  it("on Home's Your apps rows (0.5.8): About … (estimated), when it resets, the reading in its tooltip, no Out chip", () => {
    render(<AppRunway view={appRunway("cli:max", "max", { accounts: [folder], subscriptions: null, quota: [max(stale)], quotaKnown: true, sessions: [] }, NOW)} id="r" />);
    const row = screen.getByTestId("home-app-runway");
    expect(within(row).getByTestId("home-app-figure").textContent).toBe("About 0% left (estimated)");
    expect(within(row).getAllByTestId("home-app-fact").map((fact) => fact.textContent)).toEqual([resetsWords(RESET, NOW)]);
    expect(within(row).getByTitle(/last reading 29% left, from the Claude app, 1 day ago/)).toBeTruthy();
    expect(within(row).queryByTestId("home-app-out")).toBeNull();
  });

  it("on the Usage Runway's gauge: the estimate's figure, the reading as its note", () => {
    render(<RunwayPanel display={max(stale)} limitsProfile={null} usage={null} usageTotal={null} color="#888" name="Max" now={NOW} />);
    const gauge = screen.getAllByTestId("window-gauge").find((one) => one.getAttribute("aria-label")?.startsWith("This week"))!;
    expect(within(gauge).getByTestId("gauge-left").textContent).toContain("About 0% left now (estimated)");
    expect(gauge.textContent).toContain("last reading 29% left, from the Claude app, 1 day ago");
    expect(gauge.textContent).not.toContain("29% left ·");
  });

  it("an estimate no worse than the reading, or a fresh reading, reads as before", () => {
    // Fresh with an estimate: the reading leads, the estimate trails.
    const fresh = windowView(week(71, 10 * MIN, 80), null, NOW);
    expect(fresh.left).toBe(29);
    expect(fresh.words).toBe(`29% left · ${resetsWords(RESET, NOW)} · from the Claude app, 10 min ago · estimated 20% left now`);
    expect(runwayOf(max(week(71, 10 * MIN, 80)), [], NOW).words).toBe("29% left this week");
  });
});

describe("an old reading with no estimate: the figure says its age", () => {
  const stale = week(71, DAY);

  it("headline and the window line", () => {
    const head = headline(measured(stale), NOW);
    expect(head).toEqual({ left: 29, figure: "29% left 1 day ago", last: "from the Claude app", estimated: false, old: true });
    const view = windowView(stale, null, NOW);
    expect(view.words).toBe(`29% left 1 day ago, from the Claude app · ${resetsWords(RESET, NOW)}`);
    expect(view.left).toBe(29);
    expect(view.tone).toBe("ok");
  });

  it("Home's runway and its figure", () => {
    const run = runwayOf(max(stale), [], NOW);
    expect(run.left).toBe(29);
    expect(run.estimated).toBeUndefined();
    expect(run.ago).toBe("1 day ago");
    // Home's Your apps rows (0.5.8): the figure, when it resets, and its age.
    render(<AppRunway view={appRunway("cli:max", "max", { accounts: [folder], subscriptions: null, quota: [max(stale)], quotaKnown: true, sessions: [] }, NOW)} id="r" />);
    const row = screen.getByTestId("home-app-runway");
    expect(within(row).getByTestId("home-app-figure").textContent).toBe("29% left");
    expect(within(row).getAllByTestId("home-app-fact").map((fact) => fact.textContent)).toEqual([resetsWords(RESET, NOW), "as of 1 day ago"]);
  });

  it("the Usage Runway's gauge", () => {
    render(<RunwayPanel display={max(stale)} limitsProfile={null} usage={null} usageTotal={null} color="#888" name="Max" now={NOW} />);
    const gauge = screen.getAllByTestId("window-gauge").find((one) => one.getAttribute("aria-label")?.startsWith("This week"))!;
    expect(within(gauge).getByTestId("gauge-left").textContent).toContain("29% left 1 day ago");
    expect(gauge.getAttribute("aria-label")).toContain("29% left 1 day ago");
  });
});
