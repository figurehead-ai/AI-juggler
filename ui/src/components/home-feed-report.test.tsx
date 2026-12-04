/**
 * ADR-0042 §10.1 vitest — a Bot report in Home's feed: J23's three rows
 * (the needs lines in code's words and Bot's cited sentences; one status
 * line that opens how it was made; the reactions), every cite opening its
 * record, This is wrong per sentence, and the gap line in place of a
 * report that couldn't be checked (code's words, no AI label).
 */
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeedReport } from "./HomeFeedReport";
import { feedItem } from "../preview/feed";
import { REPORT, needWords, reportTitle } from "../lib/report-words";
import type { BotReportInfo } from "../types/generated/BotReportInfo";

afterEach(cleanup);
beforeEach(() => Reflect.set(window, "__AIJ_REPORT_ACTS__", []));

const AT = new Date(2026, 11, 3, 13, 0).getTime();

const report = (over: Partial<BotReportInfo> = {}): BotReportInfo => ({
  id: "r1",
  trigger: "scheduled",
  window_start_ms: AT - 4 * 3_600_000,
  window_end_ms: AT,
  state: "posted",
  needs: [{ key: "asks", session_id: "s-web", name: "web-app", at_ms: AT - 600_000 }],
  sentences: [
    { text: "api and docs finished their test fixes.", cites: [0, 1] },
    { text: "web-app is still on the login form.", cites: [2] },
  ],
  cites: [
    { kind: "session", id: "s-api", name: "api" },
    { kind: "session", id: "s-docs", name: "docs" },
    { kind: "session", id: "s-web", name: "web-app" },
  ],
  records_checked: 3,
  model: "Apple on-device",
  pinned: false,
  reaction: null,
  ...over,
});

function draw(r: BotReportInfo, onOpen = vi.fn(), onAll = vi.fn()) {
  const item = feedItem({ id: `r:${r.id}`, at_ms: AT, kind: "bot_report", category: "reports", level: 1, report: r });
  render(<HomeFeedReport item={item} report={r} when="1:00 PM" onOpen={onOpen} onAll={onAll} />);
  return { onOpen, onAll };
}

describe("a Bot report", () => {
  it("row 1: the needs lines in code's words, then Bot's sentences with their cites", () => {
    const { onOpen } = draw(report());
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-need").textContent).toBe(`web-app ${needWords({ key: "asks" })}`);
    expect(within(words).getAllByTestId("report-sentence")).toHaveLength(2);
    fireEvent.click(within(words).getByRole("button", { name: REPORT.cite(2, "docs") }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-docs", name: "docs" });
    fireEvent.click(within(words).getByRole("button", { name: "web-app" }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-web" });
    expect(screen.getByText(/Afternoon report/)).toBeTruthy();
    expect(reportTitle({ trigger: "important", window_end_ms: AT })).toBe("Report");
  });

  it("a need says why in the agent's own words; what only went on working is one quiet line after the sentences", () => {
    draw(report({
      needs: [
        { key: "asks", session_id: "s-web", name: "web-app", at_ms: AT - 600_000, why: "Keep the old path?" },
        { key: "working", session_id: "", name: "", at_ms: AT, count: 3 },
      ],
    }));
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-need").textContent).toBe(`web-app ${needWords({ key: "asks" })}: “Keep the old path?”`);
    expect(within(words).getByTestId("report-working").textContent).toBe(REPORT.stillWorking(3));
    expect(words.lastElementChild?.getAttribute("data-testid")).toBe("report-working");
  });

  it("a post whose sentences are all code's is AI Juggler's own summary: no AI label, This is wrong kept", () => {
    draw(report({ model: null }));
    const status = screen.getByTestId("report-status");
    expect(status.textContent).not.toContain(REPORT.ai);
    fireEvent.click(status);
    const made = screen.getByTestId("report-made");
    expect(made.textContent).toContain(REPORT.ownSummary);
    expect(made.textContent).not.toContain("Written by AI");
    expect(within(made).getAllByTestId("report-wrong")).toHaveLength(2);
    expect(screen.getByTestId("report-actions")).toBeTruthy();
  });

  it("row 2: one status line; open, Written by AI, the records checked and This is wrong per sentence", () => {
    draw(report());
    const status = screen.getByTestId("report-status");
    expect(status.getAttribute("aria-expanded")).toBe("false");
    expect(status.textContent).toContain(REPORT.records(3));
    expect(screen.queryByTestId("report-made")).toBeNull();
    fireEvent.click(status);
    const made = screen.getByTestId("report-made");
    expect(made.textContent).toContain(REPORT.writtenBy("Apple on-device"));
    expect(made.textContent).toContain(REPORT.checkedAgainst(3));
    const wrong = within(made).getAllByTestId("report-wrong");
    expect(wrong).toHaveLength(2);
    fireEvent.click(wrong[1]!);
    expect(window.__AIJ_REPORT_ACTS__).toContain("wrong:r1:1:true");
    expect(wrong[1]!.getAttribute("aria-pressed")).toBe("true");
  });

  it("row 3: Useful, Not useful, Less like this and Pin", () => {
    draw(report());
    const actions = screen.getByTestId("report-actions");
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.useful }));
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.pin }));
    expect(window.__AIJ_REPORT_ACTS__).toEqual(["react:r1:useful", "pin:r1:true"]);
    expect(within(actions).getByRole("button", { name: REPORT.useful }).getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.useful }));
    expect(window.__AIJ_REPORT_ACTS__).toContain("react:r1:none");
  });

  it("a report that couldn't be checked is its gap line: code's words, no AI label, a link to All", () => {
    const { onAll } = draw(report({ state: "refused", needs: [], sentences: [], cites: [] }));
    const gap = screen.getByTestId("feed-report-gap");
    expect(gap.textContent).toBe(`${REPORT.gap(AT)} · ${REPORT.gapAll}`);
    expect(gap.textContent).not.toMatch(/\bAI\b/);
    expect(screen.queryByTestId("report-status")).toBeNull();
    fireEvent.click(within(gap).getByRole("button", { name: REPORT.gapAll }));
    expect(onAll).toHaveBeenCalledOnce();
  });
});
