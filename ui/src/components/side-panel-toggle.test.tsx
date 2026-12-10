/**
 * 0.5.8 — the shared side-panel toggle on every page ("any side panel
 * anywhere should be made collapsable"): one set of words with its keys,
 * as its name and in a tip drawn on hover (never a `title`); the edge's
 * visible "Show"; each page type remembers its own choice; and ⌥⌘B acts
 * on the page in front only.
 */
import { afterEach, describe, expect, it } from "vitest";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { SIDE_PANEL_ID, SideEdge, SidePanelToggle, sideToggleWords, useSideColumn } from "./SidePanelToggle";
import { forgetSide, sideInView, toggleSide, type SidePage } from "../lib/side-panel";

afterEach(() => {
  cleanup();
  localStorage.clear();
  forgetSide();
});

/** A page with a side column called "Notes" (jsdom lays nothing out, so
 * it is never too narrow). */
function Column({ page }: { page: SidePage }) {
  const [own, side] = useSideColumn(page, 500);
  return (
    <div ref={own} data-testid={`page-${page}`}>
      {side.collapsed ? <SideEdge page={page} label="Notes" /> : <div id={SIDE_PANEL_ID(page)}>Notes</div>}
    </div>
  );
}

function withToggle(name: SidePage) {
  return (
    <>
      <SidePanelToggle page={name} />
      <Column page={name} />
    </>
  );
}

describe("the shared side-panel toggle", () => {
  it("says what it does and its keys, as its name and in a tip on hover, never a title", () => {
    expect(sideToggleWords(true)).toBe("Hide the side panel (⌥⌘B)");
    expect(sideToggleWords(false)).toBe("Show the side panel (⌥⌘B)");
    render(withToggle("bot"));
    const toggle = screen.getByTestId("side-toggle");
    expect(toggle.getAttribute("aria-label")).toBe("Hide the side panel (⌥⌘B)");
    expect(toggle.getAttribute("aria-keyshortcuts")).toBe("Alt+Meta+B");
    expect(toggle.hasAttribute("title")).toBe(false);
    fireEvent.pointerEnter(toggle);
    expect(screen.getByTestId("side-toggle-tip").textContent).toBe("Hide the side panel (⌥⌘B)");
    fireEvent.pointerLeave(toggle);
    expect(screen.queryByTestId("side-toggle-tip")).toBeNull();
  });

  it("hidden, the edge says Show: its word on screen, its name and tip with the column's name", () => {
    render(withToggle("bot"));
    fireEvent.click(screen.getByTestId("side-toggle"));
    const edge = screen.getByTestId("side-edge-toggle");
    expect(edge.getAttribute("aria-label")).toBe("Show the side panel (⌥⌘B): Notes");
    expect(edge.hasAttribute("title")).toBe(false);
    expect(screen.getByTestId("side-edge-word").textContent).toBe("Show");
    fireEvent.pointerEnter(edge);
    expect(screen.getByTestId("side-edge-tip").textContent).toBe("Show the side panel (⌥⌘B)Notes");
  });

  it("each page type remembers its own choice, after a restart too", () => {
    const first = render(
      <>
        {withToggle("bot")}
        <Column page="bot-map" />
      </>,
    );
    fireEvent.click(screen.getByTestId("side-toggle"));
    expect(localStorage.getItem("aij.side.bot")).toBe("hidden");
    expect(localStorage.getItem("aij.side.bot-map")).toBeNull();
    // The map's column is untouched by the Bot page's choice.
    expect(screen.getByTestId("page-bot-map").textContent).toBe("Notes");
    expect(screen.getByTestId("page-bot").querySelector("[data-testid='side-edge']")).toBeTruthy();
    first.unmount();
    // A restart: only what was kept is read back.
    forgetSide();
    render(
      <>
        <Column page="bot" />
        <Column page="session" />
      </>,
    );
    expect(screen.getByTestId("page-bot").querySelector("[data-testid='side-edge']")).toBeTruthy();
    expect(screen.getByTestId("page-session").querySelector("[data-testid='side-edge']")).toBeNull();
  });

  it("⌥⌘B acts on the page in front only, never two at once", () => {
    const back = render(<Column page="session" />);
    expect(sideInView()).toBe("session");
    // A page coming in front while the one it replaces still counts itself.
    const front = render(<Column page="bot" />);
    expect(sideInView()).toBe("bot");
    act(() => toggleSide(sideInView()!));
    expect(localStorage.getItem("aij.side.bot")).toBe("hidden");
    expect(localStorage.getItem("aij.side.session")).toBeNull();
    front.unmount();
    expect(sideInView()).toBe("session");
    back.unmount();
    expect(sideInView()).toBeNull();
  });
});
