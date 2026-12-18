/**
 * The standing loading rule (maintainer, 2026-12-18: "current loader is
 * very poor … very amateurish"), on the screen it was said about: while
 * Usage's first read runs, every tile, chart, card and list is its
 * skeleton shaped like what lands, with no "—" and no "Reading usage…";
 * one hidden status line says what loads; a slow read says what it does,
 * once, inside the chart; and the real figures take the same places.
 */
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import { SLOW_MS } from "../../lib/loading";
import { expectDesignedSkeleton, shownWords } from "../../test/loading-kit";

const hang = vi.hoisted(() => ({ on: true }));

vi.mock("../../lib/ipc/usageHistory", async (original) => {
  const real = await original<typeof import("../../lib/ipc/usageHistory")>();
  const preview = await import("../../preview/usage-history");
  const cuts = await import("../../preview/usage-cuts");
  const never = <T,>() => new Promise<T>(() => {});
  return {
    ...real,
    usageHistory: (input: Parameters<typeof real.usageHistory>[0]) => (hang.on ? never() : preview.previewHistory(input)),
    usageHistoryCuts: (input: Parameters<typeof real.usageHistoryCuts>[0]) => (hang.on ? never() : cuts.previewCuts(input)),
  };
});

const ACCOUNTS = [
  { id: "claude-work", provider: "claude-code", label: "Work", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  { id: "codex-home", provider: "codex", label: "Home", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
] as unknown as AccountInfo[];

beforeEach(() => {
  hang.on = true;
  // Each read is new: nothing kept from another test's range.
  sessionStorage.clear();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("Usage while its first read runs (the standing loading rule)", () => {
  it("every tile, chart, card and list is its skeleton: busy, bones, no bare dash or Reading line", async () => {
    const { UsageDashboard } = await import("./Dashboard");
    render(<UsageDashboard kind="all" scope={{}} range="30d" accounts={ACCOUNTS} />);
    const dashboard = screen.getByTestId("usage-dashboard");
    expectDesignedSkeleton(dashboard);
    // One hidden status line says what loads.
    expect(within(dashboard).getAllByRole("status").map((node) => node.textContent)).toContain("Loading usage");
    // Each tile: its label real, its figure a bone.
    for (const tile of ["tile-tokens", "tile-cost", "tile-sessions", "tile-hours"]) {
      const node = within(dashboard).getByTestId(tile);
      expect(node.getAttribute("aria-busy"), tile).toBe("true");
      expect(within(node).getByTestId("stat-hold"), tile).toBeTruthy();
      expect(within(node).queryByTestId("stat-value"), tile).toBeNull();
    }
    // Each chart in its own shape.
    expect(within(within(dashboard).getByTestId("usage-over-time")).getByTestId("chart-skeleton")).toBeTruthy();
    expect(within(within(dashboard).getByTestId("usage-by-who")).getByTestId("donut-skeleton")).toBeTruthy();
    expect(within(within(dashboard).getByTestId("usage-by-model")).getByTestId("donut-skeleton")).toBeTruthy();
    expect(within(within(dashboard).getByTestId("usage-heatmap")).getByTestId("heatmap-skeleton")).toBeTruthy();
    expect(within(within(dashboard).getByTestId("usage-sessions-chart")).getByTestId("chart-skeleton")).toBeTruthy();
    expect(within(dashboard).getAllByTestId("top-project-skeleton").length).toBeGreaterThan(0);
    expect(within(dashboard).getAllByTestId("top-session-skeleton").length).toBeGreaterThan(0);
    expect(within(dashboard).queryByTestId("chart-empty")).toBeNull();
    expect(shownWords(dashboard).join(" ")).not.toMatch(/—|Reading usage/);
  });

  it("a slow read says what it is doing, once, inside the chart, with how many apps it reads", async () => {
    vi.useFakeTimers();
    const { UsageDashboard } = await import("./Dashboard");
    render(<UsageDashboard kind="all" scope={{}} range="30d" accounts={ACCOUNTS} />);
    expect(screen.queryByTestId("loading-slow")).toBeNull();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(SLOW_MS);
    });
    const slow = screen.getAllByTestId("loading-slow");
    expect(slow.map((node) => node.textContent)).toEqual(["Reading 2 apps' session files…"]);
    expect(within(screen.getByTestId("usage-over-time")).getByTestId("loading-slow")).toBeTruthy();
  });

  it("the figures take the skeletons' places when they come", async () => {
    hang.on = false;
    const { UsageDashboard } = await import("./Dashboard");
    render(<UsageDashboard kind="all" scope={{}} range="7d" accounts={ACCOUNTS} />);
    await waitFor(() => expect(within(screen.getByTestId("tile-tokens")).getByTestId("stat-value")).toBeTruthy());
    // (An app's icon is its own bone while its picture is read.)
    expect(screen.getByTestId("usage-dashboard").querySelectorAll("[data-bone]:not([data-testid='app-icon'])")).toHaveLength(0);
  });

  it("the cost area's tiles and table are skeletons too", async () => {
    const { UsageScreen } = await import("../../screens/Usage");
    render(<UsageScreen accounts={ACCOUNTS} sessions={[]} onAddAccounts={() => {}} />);
    const cuts = screen.getByTestId("usage-cuts");
    expectDesignedSkeleton(cuts);
    expect(within(cuts).getByTestId("cost-by-account-skeleton")).toBeTruthy();
    expect(shownWords(cuts).join(" ")).not.toMatch(/—|Reading usage/);
  });
});
