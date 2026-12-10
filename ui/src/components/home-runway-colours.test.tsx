/**
 * AJ-E3701 R2 (rewritten 2026-11-28 for D-145 and PAT-COLOR's runway
 * table, `lib/runway-look`; since 0.5.8 under each App on Home's Your
 * apps card, where "Runway by account" was): the runway bar is green above 50 %
 * left, a soft teal in between, amber with "Low" at or under 25 % left
 * (`LOW_LEFT`), a red bar the whole width with the Out chip when out
 * (its tooltip and spoken name "Out of room until <time>"), no bar when
 * not measured. Colour is never alone: the words carry the same state.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { AppRunway, appRunway } from "./HomeAppRunway";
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

/** One App's runway row, on its own folder (no Account list yet: it stands for itself). */
function drawRunway(id: string, label: string, quota: QuotaDisplayData[]) {
  render(<AppRunway view={appRunway(`cli:${id}`, id, { accounts: [account({ id, label })], subscriptions: null, quota, quotaKnown: true, sessions: [] })} id={`r-${id}`} />);
  return screen.getAllByTestId("home-app-runway").at(-1)!;
}

describe("Home's Your apps rows draw it (0.5.8: each App with its Account's runway)", () => {
  it("green at 60 % left, teal at 26, amber and Low at 25, a full red bar and the Out chip when out", () => {
    const resets = NOW + 2 * 3_600_000;
    const rows = {
      Roomy: drawRunway("roomy", "Roomy", [display("roomy", 40)]),
      Middle: drawRunway("middle", "Middle", [display("middle", 74)]),
      Edge: drawRunway("edge", "Edge", [display("edge", 75)]),
      Spent: drawRunway("spent", "Spent", [display("spent", 100, resets)]),
    };
    const fill = (name: keyof typeof rows) => {
      const bar = within(rows[name]).getByTestId("home-app-runway-meter").firstElementChild;
      if (!(bar instanceof HTMLElement)) throw new Error(`${name} has no bar`);
      return bar;
    };

    expect(fill("Roomy").getAttribute("data-state")).toBe("healthy");
    expect(fill("Roomy").className).toContain("bg-success-strong");
    expect(fill("Roomy").style.width).toBe("60%");

    // 26 % left is in between: teal, and the line says no Low.
    expect(fill("Middle").getAttribute("data-state")).toBe("mid");
    expect(fill("Middle").className).toContain("bg-live-strong/50");
    expect(within(rows.Middle).getByTestId("home-app-figure").textContent).toBe("26% left");

    // 25 % left is Low (D-145): the strong amber, and the words say it.
    expect(fill("Edge").getAttribute("data-state")).toBe("low");
    expect(fill("Edge").className).toContain("bg-warning-strong");
    expect(within(rows.Edge).getByTestId("home-app-figure").textContent).toBe("Low · 25% left");

    // Out: a red bar the whole width, the Out chip, never "0% left".
    expect(fill("Spent").getAttribute("data-state")).toBe("out");
    expect(fill("Spent").className).toContain("bg-danger-strong");
    expect(fill("Spent").style.width).toBe("100%");
    const chip = within(rows.Spent).getByTestId("home-app-out");
    expect(chip.getAttribute("data-kind")).toBe("out");
    // H35: nothing runs on it, so the chip is a note (L1), its glyph quiet;
    // red only under live work (home-app-runway.test).
    expect(chip.dataset.level).toBe("1");
    expect(chip.className).not.toContain("text-danger");
    expect(rows.Spent.textContent).not.toContain("0% left");
    // The chip says when it resets, once (no line repeats it); its tooltip
    // and spoken name say until when.
    expect(chip.textContent).toMatch(/^Out · resets/);
    expect(chip.getAttribute("title")).toMatch(/^Out of room until \S/);
    expect(chip.querySelector(".sr-only")?.textContent).toBe(chip.getAttribute("title"));
    expect(within(rows.Spent).queryByTestId("home-app-fact")).toBeNull();
  });

  it("an Account not measured yet draws no bar and says so in words (its Measure is home-app-runway.test's)", () => {
    const row = drawRunway("fresh", "Fresh", []);
    expect(within(row).queryByTestId("home-app-runway-meter")).toBeNull();
    expect(row.textContent).toMatch(/Limits not measured yet/);
  });
});
