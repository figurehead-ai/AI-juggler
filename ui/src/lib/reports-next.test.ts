/**
 * D-175 — Home's Bot reports with none yet says when the next report
 * comes and what it waits for, or why none comes and where that is
 * changed; never a bare "No report yet" (the maintainer's day of it).
 */
import { describe, expect, it } from "vitest";
import { checkedWords, nextReportWords, reportsStatusWords } from "./reports-next";
import { REPORT_JOB, type JobAnswer } from "./bot-reports";
import { clock } from "./time-words";
import type { ReportsNextInfo } from "./ipc/reports-next";

const NOW = new Date(2026, 11, 6, 12, 0, 0, 0).getTime();
const SIX_PM = new Date(2026, 11, 6, 18, 0, 0, 0).getTime();
const NINE_AM = new Date(2026, 11, 7, 9, 0, 0, 0).getTime();
const ready: JobAnswer = { job: REPORT_JOB, state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: null, pick: null, covers: [] };
const at = (over: Partial<ReportsNextInfo>): ReportsNextInfo => ({ state: "on", next_ms: SIX_PM, waits: "change", changed: 0, checked: null, ...over });
const words = (info: ReportsNextInfo | null, job: JobAnswer | null = ready) => nextReportWords(info, job, NOW);

describe("D-175: the next report, said", () => {
  it("names the next time and what it waits for", () => {
    expect(words(at({})).line).toBe(`The next one comes at ${clock(SIX_PM)}, once something changes.`);
    expect(words(at({ waits: "slot", changed: 3 })).line).toBe(`The next one comes at ${clock(SIX_PM)}, covering 3 sessions that changed.`);
    expect(words(at({ waits: "slot", changed: 1 })).line).toBe(`The next one comes at ${clock(SIX_PM)}, covering 1 session that changed.`);
    expect(words(at({ waits: "due", next_ms: NOW + 60_000 })).line).toBe(`The next one comes at ${clock(NOW + 60_000)}.`);
    expect(words(at({ next_ms: NINE_AM })).line).toBe(`The next one comes at ${clock(NINE_AM)} tomorrow, once something changes.`);
    expect(words(at({ next_ms: null, waits: "event" })).line).toBe("The next one comes when something breaks or a lot gets done.");
    expect(words(at({})).fix).toBeNull();
  });

  it("says why none comes, and offers the fix where the user can make one", () => {
    expect(words(at({ state: "off", next_ms: null }))).toEqual({ line: "Reports are turned off.", fix: { label: "Turn on", section: "notifications" } });
    expect(words(at({ state: "away", next_ms: null })).line).toBe("The next one comes when you're back at your computer, covering the time away.");
    expect(words(at({ state: "battery", next_ms: null })).line).toBe("Reports wait while the battery is low.");
    expect(words(at({ state: "quiet", next_ms: NINE_AM })).line).toBe(`Reports wait for quiet hours to end at ${clock(NINE_AM)} tomorrow.`);
    expect(words(at({}), { ...ready, state: "waiting" })).toEqual({ line: "Reports start once Apple's on-device model is ready.", fix: { label: "AI settings", section: "ai-models" } });
    expect(words(at({}), { ...ready, state: "beta_off" }).fix).toEqual({ label: "AI settings", section: "ai-models" });
    // Not read yet: nothing guessed.
    expect(words(null)).toEqual({ line: "", fix: null });
  });
});

describe("0.5.7: the last check, said beside the next report", () => {
  const ONE_PM = new Date(2026, 11, 6, 13, 0, 0, 0).getTime();
  const HALF_ELEVEN = new Date(2026, 11, 6, 11, 30, 0, 0).getTime();
  const LATE = new Date(2026, 11, 6, 13, 5, 0, 0).getTime();
  const check = (found: string, why: string | null = null, since: number | null = HALF_ELEVEN) => at({ checked: { at_ms: ONE_PM, found, why, since_ms: since } });

  it("says when it ran and that nothing was new since the last report", () => {
    expect(checkedWords(check("nothing_new"), LATE)).toBe(`Checked at ${clock(ONE_PM)}: nothing new since the ${clock(HALF_ELEVEN)} report.`);
    expect(checkedWords(check("nothing_new", null, null), LATE)).toBe(`Checked at ${clock(ONE_PM)}: nothing new.`);
    expect(reportsStatusWords(check("nothing_new"), ready, LATE)).toBe(`Checked at ${clock(ONE_PM)}: nothing new since the ${clock(HALF_ELEVEN)} report. The next one comes at ${clock(SIX_PM)}, once something changes.`);
  });

  it("a check that didn't finish, or a report held back, says why: never \"nothing new\"", () => {
    expect(checkedWords(check("failed", "it took too long and was stopped"), LATE)).toBe(`Checked at ${clock(ONE_PM)}: the check didn't finish because it took too long and was stopped.`);
    expect(checkedWords(check("not_posted", "one of its facts didn't match what AI Juggler knows"), LATE)).toBe(
      `Checked at ${clock(ONE_PM)}: no report went out because one of its facts didn't match what AI Juggler knows.`,
    );
  });

  it("names a check and a report of another day as a sentence does (0.5.10)", () => {
    const yesterday = (h: number, m: number) => new Date(2026, 11, 5, h, m, 0, 0).getTime();
    const sixYesterday = at({ checked: { at_ms: yesterday(18, 0), found: "nothing_new", why: null, since_ms: yesterday(17, 4) } });
    const said = checkedWords(sixYesterday, LATE);
    expect(said).toBe(`Checked yesterday at ${clock(yesterday(18, 0))}: nothing new since yesterday's ${clock(yesterday(17, 4))} report.`);
    expect(said).not.toContain("the yesterday");
    expect(said).not.toContain("at yesterday");
    const lastWeek = new Date(2026, 10, 20, 17, 4, 0, 0).getTime();
    const old = checkedWords(at({ checked: { at_ms: lastWeek, found: "nothing_new", why: null, since_ms: lastWeek } }), LATE);
    expect(old).toMatch(/^Checked on .+ at .+: nothing new since the .+ report on .+\.$/);
  });

  it("says nothing of a check whose report is there to read, or before the first", () => {
    expect(checkedWords(check("posted"), LATE)).toBe("");
    expect(checkedWords(check("writing"), LATE)).toBe("");
    expect(checkedWords(at({}), LATE)).toBe("");
    expect(checkedWords(null, LATE)).toBe("");
    expect(reportsStatusWords(at({}), ready, LATE)).toBe(`The next one comes at ${clock(SIX_PM)}, once something changes.`);
  });
});
