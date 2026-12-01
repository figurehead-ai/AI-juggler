/**
 * AJ-E2803 R4: the window's title says the screen, "AI Juggler · Projects".
 */
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { useWindowTitle, windowTitle } from "./window-title";

afterEach(cleanup);

function Shows({ screen, needs = 0 }: { screen: string; needs?: number }) {
  useWindowTitle(screen, needs);
  return null;
}

describe("the window's title (AJ-E2803 R4)", () => {
  it("is AI Juggler and the screen, and follows it", () => {
    expect(windowTitle("Projects")).toBe("AI Juggler · Projects");
    expect(windowTitle("")).toBe("AI Juggler");
    const view = render(<Shows screen="Projects" />);
    expect(document.title).toBe("AI Juggler · Projects");
    view.rerender(<Shows screen="Tasks" />);
    expect(document.title).toBe("AI Juggler · Tasks");
  });

  it("ends with the one count while something needs you (AJ-E3602 R1)", () => {
    expect(windowTitle("Home", 3)).toBe("AI Juggler · Home — 3 need you");
    expect(windowTitle("Home", 1)).toBe("AI Juggler · Home — 1 needs you");
    expect(windowTitle("", 2)).toBe("AI Juggler — 2 need you");
    expect(windowTitle("Home", 0)).toBe("AI Juggler · Home");
    const view = render(<Shows screen="Home" needs={2} />);
    expect(document.title).toBe("AI Juggler · Home — 2 need you");
    view.rerender(<Shows screen="Home" needs={0} />);
    expect(document.title).toBe("AI Juggler · Home");
  });
});
