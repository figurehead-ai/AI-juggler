/**
 * 0.5.5 J20 vitest (S4) — a call's Show all draws only the lines around
 * its view: a 50,000-line output never has 200 lines in the page, and a
 * colour set on one line goes on to the next. Counts only, no clock.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ansiRuns } from "../../lib/ansi";
import { runsByLine, WindowedLines } from "./WindowedLines";

afterEach(cleanup);

describe("J20 a call's whole output, windowed", () => {
  it("draws under 200 of 50,000 lines", () => {
    render(<WindowedLines count={50_000} className="block max-h-[480px] overflow-auto" lineClass={() => "block"} testId="all" line={(index) => `line ${index}`} />);
    const box = screen.getByTestId("all");
    expect(box.getAttribute("data-lines")).toBe("50000");
    expect(box.querySelectorAll("[data-row-key]").length).toBeLessThan(200);
  });

  it("keeps a colour across a line end", () => {
    const lines = runsByLine(ansiRuns("\u001b[31mred\nstill red\u001b[0m\nplain"));
    expect(lines).toHaveLength(3);
    expect(lines[1]![0]!.className).toBe(lines[0]![0]!.className);
    expect(lines[2]![0]!.className).toBe("");
  });
});
