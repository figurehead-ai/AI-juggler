/**
 * ADR-0042 §10.4 — the Reports topic in Bot: the reports as Bot's own
 * posts, newest first; Reply attaches the report's chip (by id, never
 * its words) and goes to the conversation, where it is asked. A
 * briefing (0.5.9) shows its groups here as on Home, each heading
 * opening its project's or App's page, each need its session; a report
 * kept before groups as it always did.
 */
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BotReports, REPORTS } from "./BotReports";
import { BotNavContext, type BotNav } from "./bot-nav";
import { botState, resetBot } from "../../lib/bot-store";
import { feedItem } from "../../preview/feed";
import type { BotReportInfo } from "../../types/generated/BotReportInfo";

const AT = new Date(2026, 11, 3, 13, 0).getTime();
const report: BotReportInfo = {
  id: "r1",
  trigger: "scheduled",
  window_start_ms: AT - 4 * 3_600_000,
  window_end_ms: AT,
  state: "posted",
  needs: [],
  sentences: [{ text: "api finished its test fixes.", cites: [0] }],
  cites: [{ kind: "session", id: "s-api", name: "api" }],
  records_checked: 1,
  model: "Apple on-device",
  pinned: false,
  reaction: null,
};

beforeEach(() => {
  resetBot();
  Reflect.set(window, "__AIJ_FEED__", [feedItem({ id: "r:r1", at_ms: AT, kind: "bot_report", category: "reports", level: 1, subject: "Report for 1:00 PM", report })]);
  Reflect.set(window, "__AIJ_REPORT_ACTS__", []);
});
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
});

describe("the Reports topic", () => {
  it("shows the reports as Bot's posts; Reply attaches the report's chip and goes to the conversation", async () => {
    let replied = false;
    render(<BotReports now={AT + 60_000} onReply={() => (replied = true)} />);
    const post = await screen.findByTestId("bot-report");
    expect(post.textContent).toContain("api finished its test fixes.");
    act(() => {
      fireEvent.click(screen.getByRole("button", { name: REPORTS.replyTo("Report for 1:00 PM") }));
    });
    expect(botState().refs).toEqual([{ kind: "feed_item", id: "r:r1", name: "Report for 1:00 PM", at: 0 }]);
    expect(botState().draft).toBe("");
    expect(replied).toBe(true);
    // The question box is under the reports.
    expect(screen.getByTestId("bot-composer")).toBeTruthy();
  });
});

describe("a briefing in the Reports topic (0.5.9)", () => {
  const briefing: BotReportInfo = {
    ...report,
    id: "r2",
    needs: [{ key: "asks", session_id: "s-pay", name: "Drop the payments table", at_ms: AT - 600_000 }],
    sentences: [
      { text: "shop-api waits on your answer.", cites: [0] },
      { text: "docs-site finished the search page.", cites: [1] },
    ],
    cites: [
      { kind: "session", id: "s-pay", name: "Drop the payments table" },
      { kind: "session", id: "s-search", name: "Search page" },
    ],
    groups: [
      { kind: "project", id: "proj-shop", title: "shop-api", verdict: "waiting_on_you", sentences: [0], needs: [{ key: "asks", session_id: "s-pay", name: "Drop the payments table", at_ms: AT - 600_000 }] },
      { kind: "project", id: "proj-docs", title: "docs-site", verdict: "moving", sentences: [1], needs: [], progress: { done: 12, total: 14, source: "tasks" } },
      { kind: "app", id: "app-codex", title: "Codex, no project", verdict: "quiet", sentences: [], needs: [] },
    ],
    rest: "3 other projects were quiet.",
  };

  function drawTopic(item: BotReportInfo) {
    Reflect.set(window, "__AIJ_FEED__", [feedItem({ id: `r:${item.id}`, at_ms: AT, kind: "bot_report", category: "reports", level: 1, subject: "Report for 1:00 PM", report: item })]);
    const nav: BotNav = { openRow: vi.fn(), goTo: null, openShortcut: vi.fn(), openSettings: vi.fn(), openPlace: vi.fn() };
    render(
      <BotNavContext.Provider value={nav}>
        <BotReports now={AT + 60_000} onReply={() => undefined} />
      </BotNavContext.Provider>,
    );
    return nav;
  }

  it("shows the groups in order with their verdicts, a measured figure only where measured, and the rest line last", async () => {
    drawTopic(briefing);
    const post = await screen.findByTestId("bot-report");
    const groups = within(post).getAllByTestId("report-group");
    expect(groups.map((g) => within(g).getByTestId("report-group-head").textContent)).toEqual([
      "shop-api· waiting on you",
      "docs-site· moving· 12 of 14 tasks",
      "Codex, no project· quiet",
    ]);
    expect(within(post).getAllByTestId("report-progress")).toHaveLength(1);
    expect(within(post).getByTestId("report-window").textContent).toMatch(/^From 9\sAM to 1\sPM today:$/u);
    const words = within(post).getByTestId("report-words");
    expect(words.lastElementChild?.textContent).toBe("3 other projects were quiet.");
  });

  it("a heading opens its project's or App's page, a need its session", async () => {
    const nav = drawTopic(briefing);
    const post = await screen.findByTestId("bot-report");
    fireEvent.click(within(post).getByRole("button", { name: "shop-api" }));
    expect(nav.openRow).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "project", id: "proj-shop" }));
    fireEvent.click(within(post).getByRole("button", { name: "Codex, no project" }));
    expect(nav.openRow).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "app", id: "app-codex" }));
    fireEvent.click(within(post).getByRole("button", { name: "Drop the payments table" }));
    expect(nav.openRow).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "session", id: "s-pay" }));
  });

  it("a report kept before groups shows as it always did", async () => {
    drawTopic(report);
    const post = await screen.findByTestId("bot-report");
    expect(within(post).queryByTestId("report-group")).toBeNull();
    expect(within(post).queryByTestId("report-window")).toBeNull();
    expect(within(post).getByTestId("report-sentence").textContent).toBe("api finished its test fixes.1");
  });
});
