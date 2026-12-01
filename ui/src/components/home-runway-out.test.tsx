/**
 * 0.4.1 (the maintainer's "Out" everywhere): Home's Runway by account says
 * Out for an Account with nothing left, as the App and Account pages and
 * the rail do; a low one keeps its figure.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { HomeRunway } from "./HomeRunway";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import { forecastDisplay, quotaDisplay, windowDisplay } from "../lib/wire";
import { instance } from "../test/fixtures";

afterEach(cleanup);

const folder = (id: string, label: string): AccountInfo => ({
  id,
  provider: "claude-code",
  label,
  plan: null,
  login_state: "logged_in",
  cleanup_opt_in: false,
  renewal_date: null,
  preview_opt_in: false,
  in_place: false,
});
const display = (account: string, used: number): QuotaDisplayData => ({
  ...quotaDisplay(account),
  five_hour: windowDisplay(used >= 100 ? "exhausted" : "tracking", {
    percentage: used,
  }),
  weekly: null,
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: forecastDisplay("learning", { badge: "" }),
});

describe("Home's runway says Out", () => {
  it('an Account with nothing left says Out in its figure\'s place, not "0% left"; a low one keeps its figure', async () => {
    render(
      <HomeRunway
        accounts={[folder("work", "Work"), folder("side", "Side")]}
        quota={[display("work", 100), display("side", 85)]}
        sessions={[]}
      />,
    );
    const rows = await screen.findAllByTestId("home-runway-account");
    const work = rows.find((row) => row.textContent?.includes("Work"))!;
    const side = rows.find((row) => row.textContent?.includes("Side"))!;
    expect(within(work).getByTestId("home-runway-out").textContent).toContain(
      "Out",
    );
    // AJ-E1550 req 5 (PAT-COLOR): its bar a full red one, whatever runs on
    // it. H35 (D-117): with nothing running the Out chip is a note (L1):
    // ink-2 words, its glyph muted, never red.
    const note = within(work).getByTestId("home-runway-out");
    expect(note.getAttribute("data-kind")).toBe("out");
    expect(note.dataset.level).toBe("1");
    expect(note.className).not.toMatch(/text-danger|danger-soft/);
    expect(within(note).getByTestId("home-runway-out-glyph").className).toContain("text-muted");
    expect(within(work).getByRole("meter").firstElementChild!.getAttribute("data-state")).toBe("out");
    // Low is amber: its bar in the strong amber.
    expect(within(side).getByRole("meter").firstElementChild!.getAttribute("data-state")).toBe("low");
    expect(within(work).queryByText("0% left", { exact: true })).toBeNull();
    expect(within(side).queryByTestId("home-runway-out")).toBeNull();
    expect(side.textContent).toContain("15% left");
    // At 25 % or less the facts line says Low.
    expect(within(side).getByTestId("home-runway-facts").textContent).toMatch(/^Low/);
  });
});

describe("H35: Home's Out chip by the work on it", () => {
  it("is the red chip (L3) while a session works on the Account, a quiet note (L1) with none", async () => {
    const accounts = [folder("work", "Work")];
    const quota = [display("work", 100)];
    const { rerender } = render(<HomeRunway accounts={accounts} quota={quota} sessions={[instance({ account_id: "work", status: "running" })]} />);
    const loud = await screen.findByTestId("home-runway-out");
    expect(loud.dataset.level).toBe("3");
    expect(loud.className).toContain("text-danger");
    expect(loud.className).toContain("bg-danger-soft");
    // A session that ended is no work on it: the note again.
    rerender(<HomeRunway accounts={accounts} quota={quota} sessions={[instance({ account_id: "work", status: "finished" })]} />);
    const note = screen.getByTestId("home-runway-out");
    expect(note.dataset.level).toBe("1");
    expect(note.className).not.toContain("text-danger");
    expect(within(note).getByTestId("home-runway-out-glyph").className).toContain("text-muted");
  });
});

describe("the runway's facts line (D-118's mock)", () => {
  it("says Low at 25 % or less, when it resets, and the sessions on it, never the figure twice", async () => {
    const { runwayFacts } = await import("./HomeRunway");
    expect(runwayFacts({ left: 12, words: "12% left in the 5-hour window", resets: "5-hour window resets at 3:13 PM" }, 2)).toBe("Low · 5-hour window resets at 3:13 PM · 2 sessions on it");
    expect(runwayFacts({ left: 64, words: "64% left in the 5-hour window", resets: "Resets at 8:13 PM" }, 0)).toBe("Resets at 8:13 PM");
    expect(runwayFacts({ left: 58, words: "58% left, from its latest session", resets: null }, 1)).toBe("From its latest session · 1 session on it");
    expect(runwayFacts({ left: 0, words: "0% left in the 5-hour window", resets: "Resets at 4:13 AM" }, 0)).toBe("Resets at 4:13 AM");
  });
});

describe("0.5.1 F43: the Out chip never says its reset twice", () => {
  it('says "Out" alone when the line under it says when it resets, the whole of it in its tooltip; its words when the line can\'t', async () => {
    const { outChipBrief } = await import("./HomeRunway");
    expect(outChipBrief({ resets: "5-hour window resets at 10:00 AM tomorrow" })).toBe(true);
    expect(outChipBrief({ resets: null })).toBe(false);
    const { RoomChip } = await import("./RoomChip");
    const { roomMarkFrom } = await import("../lib/room-mark");
    const now = Date.now();
    const mark = roomMarkFrom(0, now + 3_600_000, false, now)!;
    render(<RoomChip mark={mark} brief testId="brief" />);
    const chip = screen.getByTestId("brief");
    expect(chip.querySelector("[aria-hidden='true'].min-w-0")?.textContent).toBe("Out");
    expect(chip.getAttribute("title")).toMatch(/^Out of room until /);
  });
});
