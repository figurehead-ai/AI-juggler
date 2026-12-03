/**
 * ADR-0042 §6.2 and §7.4 — the report-preferences card: Make it a rule
 * on What Bot noticed opens it filled from the item, Edit opens it with
 * Change… open, only Save writes (`reports_prefs_save`, with what the card
 * holds, changed or not), Cancel writes nothing; an item no report
 * preference can hold has neither button (D-127).
 */
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { BotNoticed } from "./BotNoticed";
import { BotReportCard, REPORT_CARD } from "./BotReportCard";
import { seedLearning } from "../../lib/ipc/learning";
import type { BotCard } from "../../lib/ipc/bot-cards";

const less: BotCard = { card: "report_prefs", changes: [{ slot: "emphasis", subject: null, value: { less: ["usage"] } }], labels: ["Reports with less about usage"] };
const items = [
  { key: "observed:group:usage:usage", label: "You skip usage posts", why: "You asked for less like 6 in the last 2 weeks", band: "clear", stance: "dislikes", at_ms: 1 },
  { key: "observed:session:s1:-", label: "You open api often", why: "You opened it 9 times", band: "early", stance: "likes", at_ms: 2 },
];
const calls = () => window.__AIJ_BOT_CARDS__?.calls ?? [];

beforeEach(() => {
  window.__AIJ_BOT_CARDS__ = { rules: { "observed:group:usage:usage": less }, saved: [{ key: "report:emphasis:all", label: "Reports with less about usage" }] };
});
afterEach(() => {
  cleanup();
  delete window.__AIJ_BOT_CARDS__;
});

describe("Make it a rule and Edit", () => {
  it("Make it a rule opens the card filled from the item; Save writes it and How Bot reports shows it", async () => {
    seedLearning({ on: true, items });
    render(<BotNoticed />);
    const rows = await screen.findAllByTestId("noticed-row");
    // D-127: a session no report setting holds offers neither.
    expect(within(rows[1]!).queryByTestId("noticed-make-rule")).toBeNull();
    await act(async () => {
      fireEvent.click(within(rows[0]!).getByTestId("noticed-make-rule"));
    });
    const card = screen.getByTestId("bot-report-card");
    expect(card.textContent).toContain("Reports with less about usage");
    expect(calls()).toEqual([]);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-report-card-confirm"));
    });
    expect(calls()).toEqual([["reports_prefs_save", less.changes]]);
    expect(screen.getByTestId("bot-report-card-done").textContent).toBe(REPORT_CARD.saved(1));
    expect(screen.getByTestId("report-pref-row").textContent).toContain("Reports with less about usage");
  });

  it("Edit opens the same card with Change… open; what is saved is what the card holds", async () => {
    seedLearning({ on: true, items });
    render(<BotNoticed />);
    const rows = await screen.findAllByTestId("noticed-row");
    await act(async () => {
      fireEvent.click(within(rows[0]!).getByTestId("noticed-edit"));
    });
    expect(screen.getByTestId("bot-report-card-change").getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(screen.getByRole("radio", { name: REPORT_CARD.more }));
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-report-card-confirm"));
    });
    expect(calls()).toEqual([["reports_prefs_save", [{ slot: "emphasis", subject: null, value: { more: ["usage"] } }]]]);
    expect(screen.getByTestId("bot-report-card-done").textContent).toBe(REPORT_CARD.changed);
  });

  it("Cancel writes nothing", () => {
    let closed = false;
    render(<BotReportCard changes={[{ slot: "length", subject: null, value: "short" }]} labels={["Short reports"]} onClose={() => (closed = true)} />);
    fireEvent.click(screen.getByTestId("bot-report-card-cancel"));
    expect(closed).toBe(true);
    expect(calls()).toEqual([]);
  });
});
