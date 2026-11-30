/**
 * AJ-E805 R3 (idle CPU, 0.5.3): an Account's runway row draws again only
 * when what it shows changed. Home draws again on every list read (with
 * ten sessions at work, every few seconds), and the probe of the 0.5.3
 * build counted every runway row drawn with it, about 300 a minute.
 *
 * Draws are counted through the row's Account disc (`AccountAvatar`),
 * drawn once per row draw.
 */
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { HomeRunway } from "./HomeRunway";
import { forecastDisplay, quotaDisplay, windowDisplay } from "../lib/wire";
import { account } from "../test/fixtures";
import type { QuotaDisplayData } from "../lib/ipc/quota";

const draws = vi.hoisted(() => ({ row: 0 }));
vi.mock("./Avatar", async (original) => {
  const real = await original<typeof import("./Avatar")>();
  return {
    ...real,
    AccountAvatar: (props: Parameters<typeof real.AccountAvatar>[0]) => {
      draws.row += 1;
      return real.AccountAvatar(props);
    },
  };
});

afterEach(cleanup);

const display = (folder: string, used: number): QuotaDisplayData => ({
  ...quotaDisplay(folder),
  five_hour: windowDisplay("tracking", { percentage: used, resets_at_ms: null }),
  weekly: null,
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: forecastDisplay("learning", { badge: "" }),
});

describe("AJ-E805 R3 — a runway row draws only when what it shows changed", () => {
  it("Home drawing again with equal answers draws no row again; a changed reading draws its row", () => {
    // Every draw of Home hands the runway new arrays with the same data.
    const at = (used: number) => (
      <HomeRunway accounts={[account({ id: "a1", label: "Work" }), account({ id: "a2", label: "Home" })]} quota={[display("a1", 40), display("a2", used)]} sessions={[]} />
    );
    const view = render(at(10));
    expect(screen.getAllByTestId("home-runway-account")).toHaveLength(2);
    const settled = draws.row;
    expect(settled).toBe(2);
    for (let i = 0; i < 5; i++) act(() => view.rerender(at(10)));
    expect(draws.row).toBe(settled);
    // The second Account's reading moves: only its row draws.
    act(() => view.rerender(at(30)));
    expect(draws.row).toBe(settled + 1);
    expect(screen.getAllByTestId("home-runway-account")[1]!.textContent).toContain("70% left");
  });
});
