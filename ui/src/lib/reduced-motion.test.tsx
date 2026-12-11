// 0.5.8: Reduce Motion is never missed, whenever it changes.
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useReducedMotion } from "./reduced-motion";

let reduced = false;
const listeners = new Set<() => void>();

beforeEach(() => {
  reduced = false;
  listeners.clear();
  vi.stubGlobal("matchMedia", (media: string) => ({
    media,
    get matches() {
      return reduced;
    },
    addEventListener: (_: string, listener: () => void) => listeners.add(listener),
    removeEventListener: (_: string, listener: () => void) => listeners.delete(listener),
  }));
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function Probe({ tick }: { tick: number }) {
  return <span data-testid="motion" data-tick={tick}>{useReducedMotion() ? "still" : "moving"}</span>;
}

describe("useReducedMotion", () => {
  it("follows the system's change", () => {
    render(<Probe tick={0} />);
    expect(screen.getByTestId("motion").textContent).toBe("moving");
    act(() => {
      reduced = true;
      for (const listener of listeners) listener();
    });
    expect(screen.getByTestId("motion").textContent).toBe("still");
  });

  it("reads the value again on a render, so a change whose event it missed still lands", () => {
    const view = render(<Probe tick={0} />);
    // The change happens while no listener hears it (the old hook dropped
    // and re-added its listener on every render): the next render reads it.
    reduced = true;
    view.rerender(<Probe tick={1} />);
    expect(screen.getByTestId("motion").textContent).toBe("still");
  });
});
