/**
 * ADR-0042 §10.4 — the Reports topic in Bot: the reports as Bot's own
 * posts, newest first; Reply attaches the report's chip (by id, never
 * its words) and goes to the conversation, where it is asked.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { BotReports, REPORTS } from "./BotReports";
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
