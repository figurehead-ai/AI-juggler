/**
 * D-117 (AJ-E3607, Accounts and Apps, calm): the runway meter that Usage,
 * the Accounts cards and the Account and App pages share draws the room's
 * colour (PAT-COLOR, `lib/runway-look`), never the accent; its words take
 * the level (amber at 10 % or less under live work, red when out under
 * live work); Out and low with nothing running are notes; a renewal is a
 * note; the Out line is tinted only while work runs on the Account.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { Gauge, gaugeTone, Ring } from "../../components/charts/Gauge";
import { windowLevel } from "../../components/usage/Runway";
import { RoomChip, roomLevel } from "../../components/RoomChip";
import { RenewalChip } from "../../components/RenewalChip";
import { roomMarkFrom } from "../../lib/room-mark";
import type { RenewalLabel } from "../../lib/renewal";
import { attentionLevel } from "../../lib/attention";
import { OutLine } from "./OutFilter";

afterEach(cleanup);

const NOW = Date.UTC(2026, 10, 30, 12);

describe("the runway ring (one rule on every screen)", () => {
  it("is the room's colour: green, teal, amber, red; never the accent", () => {
    expect(gaugeTone(62)).toBe("var(--color-success-strong)");
    expect(gaugeTone(40)).toContain("--color-live-strong");
    expect(gaugeTone(20)).toBe("var(--color-warning-strong)");
    expect(gaugeTone(8)).toBe("var(--color-warning-strong)");
    expect(gaugeTone(0)).toBe("var(--color-danger-strong)");
    expect(gaugeTone(0, true)).toBe("var(--color-warning-strong)");
    for (const left of [100, 62, 40, 20, 8, 0]) expect(gaugeTone(left)).not.toContain("accent");
  });

  it("draws Out as the whole ring in red, never an empty groove", () => {
    const { container } = render(<Ring left={0} />);
    const fill = container.querySelector("circle[stroke-dasharray]")!;
    expect(fill.getAttribute("stroke")).toBe("var(--color-danger-strong)");
    const [drawn, whole] = fill.getAttribute("stroke-dasharray")!.split(" ").map(Number);
    expect(drawn).toBeCloseTo(whole!, 3);
    expect(container.querySelector("svg")!.dataset.tone).toBe("out");
  });

  it("used up on credits leaves the groove amber, nothing filled", () => {
    const { container } = render(<Ring left={0} onCredits />);
    expect(container.querySelector("circle[stroke-dasharray]")).toBeNull();
    expect(container.querySelector("circle")!.getAttribute("stroke")).toContain("--color-warning");
  });
});

describe("a window's words take its level", () => {
  it("amber at L2, red at L3, ink otherwise", () => {
    render(<Gauge name="5-hour window" left={8} level={2} testId="g2" />);
    expect(screen.getByTestId("g2").dataset.level).toBe("2");
    expect(screen.getByTestId("g2").querySelector("[data-testid='gauge-left']")!.className).toContain("text-warning");
    cleanup();
    render(<Gauge name="5-hour window" left={0} level={3} testId="g3" />);
    expect(screen.getByTestId("g3").querySelector("[data-testid='gauge-left']")!.className).toContain("text-danger");
    cleanup();
    render(<Gauge name="This week" left={20} level={1} testId="g1" />);
    expect(screen.getByTestId("g1").dataset.level).toBeUndefined();
    expect(screen.getByTestId("g1").querySelector("[data-testid='gauge-left']")!.className).toContain("text-ink");
  });

  it("is attentionLevel()'s quota rule, with the live sessions on its Account", () => {
    expect(windowLevel(8, 1)).toBe(2);
    expect(windowLevel(8, 0)).toBe(1);
    expect(windowLevel(20, 3)).toBe(1);
    expect(windowLevel(0, 2)).toBe(3);
    expect(windowLevel(0, 0)).toBe(1);
    for (const [left, live] of [[8, 1], [0, 2], [40, 0]] as const) expect(windowLevel(left, live)).toBe(attentionLevel({ need: "quota", left, liveSessions: live }));
    // Unknown live work: calm; credits stop nothing; an Out line beside it says Out once.
    expect(windowLevel(0, null)).toBe(0);
    expect(windowLevel(0, 1, true)).toBe(1);
    expect(windowLevel(0, 1, false, true)).toBe(1);
  });
});

describe("the room chip by its live work", () => {
  const out = roomMarkFrom(0, NOW + 3_600_000, false, NOW)!;
  const low20 = roomMarkFrom(20, NOW + 3_600_000, false, NOW)!;
  const low8 = roomMarkFrom(8, NOW + 3_600_000, false, NOW)!;

  it("Out under live work is the red chip; with nothing running a note, its glyph quiet (H35)", () => {
    render(<RoomChip mark={out} live={2} testId="loud" />);
    expect(screen.getByTestId("loud").className).toContain("text-danger");
    expect(screen.getByTestId("loud").dataset.level).toBe("3");
    cleanup();
    render(<RoomChip mark={out} live={0} testId="note" />);
    const note = screen.getByTestId("note");
    expect(note.className).not.toMatch(/text-danger|danger-soft/);
    expect(note.className).toContain("text-ink-2");
    // H35: an L1 note's icon is quiet everywhere (D-117's L1), never red.
    expect(screen.getByTestId("note-glyph").className).toContain("text-muted");
    expect(screen.getByTestId("note-glyph").className).not.toContain("text-danger");
    expect(note.textContent).toContain("Out");
  });

  it("low is amber only at 10 % or less under live work", () => {
    expect(roomLevel(low8, 1)).toBe(2);
    expect(roomLevel(low20, 1)).toBe(1);
    render(<RoomChip mark={low8} live={1} testId="l2" />);
    expect(screen.getByTestId("l2").className).toContain("text-warning");
    cleanup();
    render(<RoomChip mark={low20} live={1} testId="l1" />);
    expect(screen.getByTestId("l1").className).not.toContain("text-warning");
    expect(screen.getByTestId("l1-glyph").className).toContain("text-muted");
  });

  it("without the live count it draws as before (the rail, Home, the switch)", () => {
    render(<RoomChip mark={out} testId="as-before" />);
    expect(screen.getByTestId("as-before").className).toContain("text-danger");
    expect(screen.getByTestId("as-before").dataset.level).toBeUndefined();
  });
});

describe("notes stay quiet", () => {
  it("a renewal within 7 days, or passed, is the neutral chip with its glyph", () => {
    for (const tier of ["warning", "danger"] as const) {
      render(<RenewalChip renewal={{ tier, text: tier === "danger" ? "Renewal date passed" : "Renews in 3 days" } satisfies RenewalLabel} />);
      const chip = screen.getByTestId("renewal-chip");
      expect(chip.innerHTML).not.toMatch(/text-warning|text-danger|warning-soft|danger-soft/);
      // H35: its glyph quiet, never a colour emoji (⛔ drew red whatever its class).
      expect(screen.getByTestId("renewal-glyph").getAttribute("class")).toContain("text-muted");
      expect(chip.textContent).not.toMatch(/[⛔⚠]/u);
      cleanup();
    }
  });

  it("the Out line is tinted only while work runs on the Account", () => {
    const mark = roomMarkFrom(0, NOW + 3_600_000, false, NOW);
    render(<OutLine mark={mark} target={{ name: "Claude Max 20x", folderId: "claude-work", left: 55 }} self="Claude Pro" live />);
    expect(screen.getByTestId("account-out").className).toContain("bg-danger-soft");
    expect(screen.getByTestId("account-out-mark").className).toContain("text-danger");
    cleanup();
    render(<OutLine mark={mark} target={{ name: "Claude Max 20x", folderId: "claude-work", left: 55 }} self="Side project" />);
    expect(screen.getByTestId("account-out").className).not.toContain("danger");
    expect(screen.getByTestId("account-out-mark").className).not.toContain("text-danger");
    expect(screen.getByTestId("account-out").className).not.toMatch(/\bborder-b\b/);
  });
});
