/**
 * 0.5.6 finding 6 vitest — This Mac at the extremes: one process at 60 GB,
 * 3,000 processes, 3,000 other apps and 3,000 outsized ones (twenty shown)
 * render without a crash or a duplicate key, the sizes read in plain words,
 * and the "Too big" list says what it held back and why one isn't counted.
 */
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ThisMacScreen } from "./ThisMacScreen";
import { OutsizedList } from "../components/this-mac-outsized";
import { ThisMacContext, bytesWords, type ThisMacInfo, type ToolTreeInfo } from "../lib/machine";
import { mockMachineHealth } from "../preview/machine";
import type { OutsizedInfo } from "../types/generated/OutsizedInfo";

const NOW = 1_728_800_000_000;
const GIB = 1024 ** 3;
const COUNT = 3_000;

const big = (n: number, extra: Partial<OutsizedInfo> = {}): OutsizedInfo => ({
  key: `p:${10_000 + n}:${n}`,
  pid: 10_000 + n,
  start_time: n,
  name: "next-server",
  rss_bytes: 60 * GIB,
  cpu_pct: 812,
  why: "Using 60 GB of memory",
  place: "No session AI Juggler knows started it",
  project_id: null,
  counted: true,
  stop_reason: null,
  ...extra,
});

const tree = (n: number): ToolTreeInfo => ({
  root_pid: 20_000 + n,
  session_id: `s-${n}`,
  place: null,
  label: null,
  tool: "claude-code",
  group: "claude-code",
  account_label: "Work",
  cpu_pct: 400,
  rss_bytes: 60 * GIB,
  helpers: 3,
  heavy_note: n < 5 ? "Using 60 GB" : null,
  memory_estimate: false,
});

function extremes(): ThisMacInfo {
  const trees = Array.from({ length: COUNT }, (_, n) => tree(n));
  const totals = { count: COUNT, cpu_pct: 400 * COUNT, rss_bytes: 60 * GIB * COUNT, memory_estimate: false };
  return {
    machine: mockMachineHealth("tight", NOW),
    tools: totals,
    ours: totals,
    theirs: { count: 0, cpu_pct: 0, rss_bytes: 0, memory_estimate: false },
    by_tool: [{ tool: "claude-code", label: "Claude Code", who: null, ours: true, totals, cpu_one_core_pct: 400 }],
    top: trees.slice(0, 3),
    others: trees.slice(3),
    heavy: trees.filter((t) => t.heavy_note),
    other_apps: Array.from({ length: COUNT }, (_, n) => ({ name: `App ${n}`, rss_bytes: 60 * GIB, processes: 3 })),
    leftover_processes: COUNT,
    leftover_ports: COUNT,
    outsized: Array.from({ length: 20 }, (_, n) => big(n)),
    outsized_total: COUNT,
    scanned: true,
    alerts: [],
    recommendations: [],
    awake: { working: COUNT, kept_awake: true, on_battery: false },
    own: { rss_bytes: 214_000_000, watchdog: true, opens_at_login: false },
  };
}

afterEach(cleanup);

describe("This Mac at the extremes (0.5.6 finding 6)", () => {
  it("says 60 GB and 180 TB in plain words", () => {
    expect(bytesWords(60 * GIB)).toBe("60 GB");
    expect(bytesWords(60 * GIB * COUNT)).toMatch(/^\d+(\.\d)? TB$/);
    expect(bytesWords(0)).toBe("under 1 MB");
  });

  it("renders 3,000 processes at 60 GB with no crash and no duplicate key", () => {
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});
    const onOpenCleanup = vi.fn();
    render(
      <ThisMacContext.Provider value={extremes()}>
        <ThisMacScreen nameOf={(id) => `branch-${id}`} onOpenSession={vi.fn()} onOpenCleanup={onOpenCleanup} />
      </ThisMacContext.Provider>,
    );
    const section = screen.getByTestId("this-mac-outsized");
    const rows = within(section).getAllByTestId("this-mac-outsized-row");
    expect(rows).toHaveLength(20);
    expect(rows[0]?.textContent).toContain("60 GB");
    expect(rows[0]?.textContent).toContain("Using 60 GB of memory · No session AI Juggler knows started it");
    expect(within(section).getByTestId("this-mac-outsized-more").textContent).toBe(`and ${(COUNT - 20).toLocaleString()} more in Clean up`);
    fireEvent.click(within(section).getByRole("button", { name: "Clean up" }));
    expect(onOpenCleanup).toHaveBeenCalledTimes(1);
    const keyWarnings = errors.mock.calls.filter((call) => String(call[0]).includes("same key"));
    expect(keyWarnings).toEqual([]);
    errors.mockRestore();
  });

  it("says why one isn't counted, and offers no Clean up when none is", () => {
    render(
      <OutsizedList
        rows={[big(0, { counted: false, stop_reason: "Another user's process" }), big(1, { counted: false, stop_reason: null })]}
        total={2}
        onOpenCleanup={vi.fn()}
      />,
    );
    expect(screen.getByText("Another user's process")).toBeTruthy();
    expect(screen.getByText("You chose to keep it")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Clean up" })).toBeNull();
    expect(screen.queryByTestId("this-mac-outsized-more")).toBeNull();
    for (const row of screen.getAllByTestId("this-mac-outsized-row")) expect(row.dataset.counted).toBe("false");
  });
});
