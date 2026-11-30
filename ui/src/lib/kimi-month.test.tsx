/**
 * AJ-E1603 R3: a Kimi Code membership's month, read from Kimi Code's own
 * local server, shows as its own limit beside the 5 hours ("This month"),
 * on the Usage panel and the account's lines alike; a tool that reports
 * no month shows none (D-127: never an empty month row).
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { QuotaDisplayData, WindowDisplay } from "./ipc/quota";
import { limitWindows } from "./quotaWindow";
import { runwayLines } from "../components/AccountRunway";
import { RunwayPanel } from "../components/usage/Runway";

const NOW = Date.now();
const MIN = 60_000;
const DAY = 86_400_000;

function win(over: Partial<WindowDisplay>): WindowDisplay {
  return {
    state: "tracking",
    percentage: 42,
    badge: "measured",
    stale_note_ms: null,
    resets_at_ms: NOW + 2 * 3_600_000,
    reset_basis: "measured",
    measured_at_ms: NOW - 5 * MIN,
    burned_tokens: 0,
    burned_credits: null,
    headroom_tokens: null,
    source: "local_server",
    source_words: "Kimi Code's own local server (experimental)",
    ...over,
  };
}

function kimi(over: Partial<QuotaDisplayData> = {}): QuotaDisplayData {
  return {
    account: "kimi-a",
    five_hour: win({}),
    five_hour_omitted_reason: null,
    weekly: null,
    weekly_omitted_reason: "Kimi Code reports no weekly limit for this account",
    renewal: { state: "none", label: "", entered_by_user: false },
    forecast: { state: "learning", tte_min: null, range_min: null, range_max: null, badge: "estimated" },
    unavailable_reason: null,
    credits: null,
    model_weeks: [],
    monthly: win({ percentage: 20, resets_at_ms: NOW + 12 * DAY }),
    ...over,
  };
}

afterEach(cleanup);

describe("a Kimi Code month", () => {
  it("is a limit of its own, after the 5 hours and the week, only when read", () => {
    expect(limitWindows(kimi()).map((entry) => entry.label)).toEqual(["5-hour window", "This week", "This month"]);
    expect(limitWindows(kimi({ monthly: null })).map((entry) => entry.label)).toEqual(["5-hour window", "This week"]);
    // An older backend that doesn't send it.
    const older: QuotaDisplayData = { ...kimi() };
    delete older.monthly;
    expect(limitWindows(older)).toHaveLength(2);
  });

  it("reads as every window does: what's left and when it resets", () => {
    const month = runwayLines(kimi(), [], NOW).find((line) => line.label === "This month");
    expect(month?.left).toBe(80);
    expect(month?.tone).toBe("ok");
    const used = runwayLines(kimi({ monthly: win({ percentage: 100, resets_at_ms: NOW + 3 * DAY }) }), [], NOW).find((line) => line.label === "This month");
    expect(used?.left).toBe(0);
    expect(used?.tone).toBe("out");
  });

  it("gets its own gauge on the Usage panel, its source named once", () => {
    render(<RunwayPanel display={kimi()} limitsProfile={null} usage={null} usageTotal={null} color="#888" name="Kimi" now={NOW} />);
    const gauges = screen.getAllByTestId("window-gauge");
    expect(gauges).toHaveLength(3);
    expect(gauges[2]!.textContent).toContain("This month");
    expect(screen.getByText(/Limits read from Kimi Code's own local server \(experimental\)/)).toBeTruthy();
  });
});
