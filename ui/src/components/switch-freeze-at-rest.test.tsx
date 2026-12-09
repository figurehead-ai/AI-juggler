/** D-178: the stop choice keeps its place on the switch sheet; while the
 * original isn't running it is greyed, saying why. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import { SwitchFreezeChoice } from "./SwitchFreezeChoice";

describe("D-178 the stop choice", () => {
  afterEach(cleanup);

  it("is greyed with why while the original is at rest, never missing", () => {
    const onChange = vi.fn();
    render(<SwitchFreezeChoice sourceLive={false} value="finish-turn" onChange={onChange} />);
    expect(screen.getByTestId("switch-freeze")).toBeTruthy();
    expect(screen.getByTestId("switch-freeze-at-rest").textContent).toBe("It isn't running now, so there's nothing to stop: it stays as it is.");
    const radios = screen.getAllByRole("radio");
    expect(radios).toHaveLength(2);
    for (const radio of radios) expect(radio.hasAttribute("disabled")).toBe(true);
    expect(radios.some((radio) => radio.getAttribute("aria-checked") === "true" || radio.matches(":checked"))).toBe(false);
  });

  it("asks while it runs", () => {
    render(<SwitchFreezeChoice sourceLive value="finish-turn" onChange={vi.fn()} />);
    expect(screen.queryByTestId("switch-freeze-at-rest")).toBeNull();
    for (const radio of screen.getAllByRole("radio")) expect(radio.hasAttribute("disabled")).toBe(false);
  });
});
