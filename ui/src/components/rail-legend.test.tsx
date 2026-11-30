/**
 * AJ-E3603 R8: the rail's legend (the ? in its footer, `IndicatorLegend`)
 * describes the four attention levels, loudest first, and no longer says
 * "a row's left edge is its app's colour" (the calm pass took that edge
 * away: an App's colour is its 6 px dot).
 */
import { cleanup, render, within } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { IndicatorLegend } from "./indicator";

afterEach(cleanup);

it("names the four levels, loudest first, and only the top two as counted", () => {
  const view = render(<IndicatorLegend />);
  const levels = view.getByTestId("legend-levels");
  expect(levels.getAttribute("aria-label")).toBe("How loud");
  const terms = within(levels).getAllByRole("term").map((term) => term.textContent?.trim());
  expect(terms).toEqual(["Broken", "Needs you", "To review", "Calm"]);
  const marks = Array.from(levels.querySelectorAll("[data-level]")).map((mark) => mark.getAttribute("data-level"));
  expect(marks).toEqual(["3", "2", "1", "0"]);
  const meanings = within(levels).getAllByRole("definition").map((definition) => definition.textContent ?? "");
  expect(meanings.slice(0, 2).every((words) => words.includes("Counted"))).toBe(true);
  expect(meanings.slice(2).every((words) => !words.includes("Counted"))).toBe(true);
  expect(meanings[2]).toContain("not counted");
});

it("no longer says a row's left edge is its App's colour", () => {
  const view = render(<IndicatorLegend />);
  expect(view.container.textContent).not.toMatch(/left edge/i);
  expect(view.container.textContent).not.toMatch(/edge is (its|the) app/i);
});
