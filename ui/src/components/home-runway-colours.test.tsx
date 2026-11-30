/**
 * AJ-E3701 R2 (rewritten 2026-11-28 for D-145 and PAT-COLOR's runway
 * table, `lib/runway-look`): Runway by account's bar is green above 50 %
 * left, a soft teal in between, amber with "Low" at or under 25 % left
 * (`LOW_LEFT`), a red bar the whole width with the Out chip when out
 * (its tooltip and spoken name "Out of room until <time>", the line under
 * it saying when it resets), a dashed track when not measured. Colour is
 * never alone: the figure and the facts line carry the same state.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { HomeRunway } from "./HomeRunway";
import { RUNWAY_FILL, runwayState, runwayTrack, runwayWidth } from "../lib/runway-look";
import { LOW_LEFT } from "../lib/room";
import { forecastDisplay, quotaDisplay, windowDisplay } from "../lib/wire";
import { account } from "../test/fixtures";
import type { QuotaDisplayData } from "../lib/ipc/quota";

afterEach(cleanup);

describe("the runway table (PAT-COLOR, D-145)", () => {
  it("is Low at 25 % left and under, never at 26", () => {
    expect(LOW_LEFT).toBe(25);
    const at = (left: number | null, credits = false) => runwayState(left, credits);
    expect([100, 51].map((left) => at(left))).toEqual(["healthy", "healthy"]);
    expect([50, 26].map((left) => at(left))).toEqual(["mid", "mid"]);
    expect([25, 12, 1].map((left) => at(left))).toEqual(["low", "low", "low"]);
    expect(at(0)).toBe("out");
    // Credits carry the work on past a used-up window: low, not out.
    expect(at(0, true)).toBe("low");
    expect(at(null)).toBe("unknown");
  });

  it("gives each state its one colour, Out the whole width, unknown a dashed track", () => {
    expect(RUNWAY_FILL).toEqual({ healthy: "bg-success-strong", mid: "bg-live-strong/50", low: "bg-warning-strong", out: "bg-danger-strong", unknown: "bg-transparent" });
    expect(runwayWidth(0, "out")).toBe(100);
    expect(runwayWidth(25, "low")).toBe(25);
    expect(runwayTrack("unknown")).toContain("border-dashed");
    expect(runwayTrack("low")).toBe("bg-surface-3");
  });
});

const NOW = Date.now();
const display = (folder: string, used: number, resetsAtMs: number | null = null): QuotaDisplayData => ({
  ...quotaDisplay(folder),
  five_hour: windowDisplay(used >= 100 ? "exhausted" : "tracking", { percentage: used, resets_at_ms: resetsAtMs }),
  weekly: null,
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: forecastDisplay("learning", { badge: "" }),
});

describe("Home's Runway by account draws it", () => {
  it("green at 60 % left, teal at 26, amber and Low at 25, a full red bar and the Out chip when out", async () => {
    const resets = NOW + 2 * 3_600_000;
    render(
      <HomeRunway
        accounts={[account({ id: "roomy", label: "Roomy" }), account({ id: "middle", label: "Middle" }), account({ id: "edge", label: "Edge" }), account({ id: "spent", label: "Spent" })]}
        quota={[display("roomy", 40), display("middle", 74), display("edge", 75), display("spent", 100, resets)]}
        sessions={[]}
      />,
    );
    const rows = await screen.findAllByTestId("home-runway-account");
    const row = (name: string) => rows.find((element) => element.textContent?.includes(name))!;
    const fill = (name: string) => {
      const bar = within(row(name)).getByRole("meter").firstElementChild;
      if (!(bar instanceof HTMLElement)) throw new Error(`${name} has no bar`);
      return bar;
    };

    expect(fill("Roomy").getAttribute("data-state")).toBe("healthy");
    expect(fill("Roomy").className).toContain("bg-success-strong");
    expect(fill("Roomy").style.width).toBe("60%");

    // 26 % left is in between: teal, and the facts line says no Low.
    expect(fill("Middle").getAttribute("data-state")).toBe("mid");
    expect(fill("Middle").className).toContain("bg-live-strong/50");
    expect(within(row("Middle")).getByTestId("home-runway-facts").textContent).not.toMatch(/^Low/);
    expect(row("Middle").textContent).toContain("26% left");

    // 25 % left is Low (D-145): the strong amber, and the words say it.
    expect(fill("Edge").getAttribute("data-state")).toBe("low");
    expect(fill("Edge").className).toContain("bg-warning-strong");
    expect(within(row("Edge")).getByTestId("home-runway-facts").textContent).toMatch(/^Low/);
    expect(row("Edge").textContent).toContain("25% left");

    // Out: a red bar the whole width, the Out chip in red, never "0% left".
    expect(fill("Spent").getAttribute("data-state")).toBe("out");
    expect(fill("Spent").className).toContain("bg-danger-strong");
    expect(fill("Spent").style.width).toBe("100%");
    const chip = within(row("Spent")).getByTestId("home-runway-out");
    expect(chip.getAttribute("data-kind")).toBe("out");
    // H35: nothing runs on it, so the chip is a note (L1), its glyph quiet;
    // red only under live work (home-runway-out.test).
    expect(chip.dataset.level).toBe("1");
    expect(chip.className).not.toContain("text-danger");
    expect(row("Spent").textContent).not.toContain("0% left");
    // F43: the chip says Out; its tooltip and spoken name say until when,
    // and the line under the bar says when it resets (never twice on the chip).
    expect(chip.querySelector("[aria-hidden='true'].min-w-0")?.textContent).toBe("Out");
    expect(chip.getAttribute("title")).toMatch(/^Out of room until \S/);
    expect(chip.querySelector(".sr-only")?.textContent).toBe(chip.getAttribute("title"));
    expect(within(row("Spent")).getByTestId("home-runway-facts").textContent).toMatch(/resets/i);
  });

  it("an Account not measured yet draws no coloured bar and says so in words (its Measure is home-places.test's)", async () => {
    render(<HomeRunway accounts={[account({ id: "fresh", label: "Fresh" })]} quota={[]} sessions={[]} />);
    const row = await screen.findByTestId("home-runway-account");
    expect(within(row).queryByRole("meter")).toBeNull();
    expect(row.textContent).toMatch(/Not measured yet/);
  });
});
