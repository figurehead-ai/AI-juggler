/**
 * AJ-E2114 on a session page: the page's own width decides (H17: Bot
 * docked never stacks the column under the conversation); hidden by its
 * own toggle (0.5.10: inside the column, starting its top row beside
 * Switch account…) it leaves a slim edge with the column's loudest mark;
 * too narrow, the edge floats the column, which Esc, a press outside and
 * its × dismiss. One toggle per state (the coordinator's review): the
 * column's while it is beside the content, the edge's while it's folded;
 * one state, aria-expanded alike, and focus goes to the toggle on screen
 * after a press.
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { SessionColumns } from "./SessionColumns";
import { SidePanelToggle } from "../../components/SidePanelToggle";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
});

/** Every box `px` wide (jsdom lays nothing out). */
function wide(px: number): void {
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(px);
}

function page(mark: "danger" | "warning" | null = null, lead = true) {
  return render(<SessionColumns main={<p>its conversation</p>} side={<p>Where it runs</p>} lead={lead ? <button type="button">Switch account…</button> : undefined} mark={mark} />);
}

describe("AJ-E2114 a session page's side column", () => {
  it("wide enough: beside the conversation; the toggle hides it to an edge, remembered, and focus stays on it", async () => {
    wide(1100);
    page();
    const toggle = await screen.findByTestId("side-toggle");
    expect(screen.getByTestId("session-side").textContent).toContain("Where it runs");
    // Inside the column, the first thing in its top row, before Switch account….
    const column = screen.getByTestId("session-column");
    expect(toggle.closest("[data-side-panel='session']")).toBe(column);
    expect(screen.getByTestId("session-lead").firstElementChild).toBe(toggle);
    expect(toggle.compareDocumentPosition(screen.getByRole("button", { name: "Switch account…" })) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    expect(toggle.getAttribute("aria-label")).toBe("Hide the side panel (⌥⌘B)");
    expect(document.getElementById(toggle.getAttribute("aria-controls")!)).toBe(screen.getByTestId("session-side"));
    toggle.focus();
    fireEvent.click(toggle);
    // Kept but not shown (D-143: its switch list still hears Switch account…).
    expect(screen.getByText("Where it runs").closest("[hidden]")).toBe(screen.getByTestId("session-side-parked"));
    expect(screen.getByTestId("side-edge")).toBeTruthy();
    expect(screen.getByText("its conversation")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Switch account…" })).toBeTruthy();
    // Folded: the edge's toggle is the one control, and focus is on it.
    expect(screen.queryByTestId("side-toggle")).toBeNull();
    const edge = screen.getByTestId("side-edge-toggle");
    expect(edge.getAttribute("aria-expanded")).toBe("false");
    // At the top of the edge left in the column's place.
    expect(screen.getByTestId("side-edge").firstElementChild).toBe(edge);
    await waitFor(() => expect(document.activeElement).toBe(edge));
    expect(localStorage.getItem("aij.side.session")).toBe("hidden");
    // The edge brings it back, the same state, and the column's toggle takes focus.
    fireEvent.click(edge);
    expect(screen.getByTestId("session-side").textContent).toContain("Where it runs");
    expect(screen.queryByTestId("side-edge")).toBeNull();
    const back = screen.getByTestId("side-toggle");
    expect(back.getAttribute("aria-expanded")).toBe("true");
    await waitFor(() => expect(document.activeElement).toBe(back));
  });

  it("too narrow (Bot docked, H17): never stacked; the edge floats it, Esc dismisses it", async () => {
    wide(760);
    page();
    const root = await screen.findByTestId("session-overview");
    await waitFor(() => expect(root.dataset.side).toBe("collapsed"));
    // Kept but not shown (D-143: its switch list still hears Switch account…).
    expect(screen.getByText("Where it runs").closest("[hidden]")).toBe(screen.getByTestId("session-side-parked"));
    const edge = screen.getByTestId("side-edge-toggle");
    expect(edge.getAttribute("aria-label")).toBe("Show the side panel (⌥⌘B): About this session");
    fireEvent.click(edge);
    const float = screen.getByTestId("side-float");
    expect(within(float).getByText("Where it runs")).toBeTruthy();
    expect(float.tagName).toBe("SECTION");
    expect(screen.getByRole("region", { name: "About this session" })).toBe(float);
    expect(screen.queryByTestId("side-toggle")).toBeNull();
    expect(edge.getAttribute("aria-expanded")).toBe("true");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByTestId("side-float")).toBeNull();
    // Nothing was remembered: the room decides again.
    expect(localStorage.getItem("aij.side.session")).toBeNull();
  });

  it("a press outside, or its ×, dismisses the floated column", async () => {
    wide(760);
    page();
    fireEvent.click(await screen.findByTestId("side-edge-toggle"));
    fireEvent.pointerDown(screen.getByText("its conversation"));
    expect(screen.queryByTestId("side-float")).toBeNull();
    fireEvent.click(screen.getByTestId("side-edge-toggle"));
    fireEvent.click(screen.getByRole("button", { name: "Close About this session" }));
    expect(screen.queryByTestId("side-float")).toBeNull();
  });

  it("the edge carries the column's loudest mark, so a need is never hidden silently", async () => {
    wide(760);
    page("danger");
    const mark = await screen.findByTestId("side-edge-mark");
    expect(mark.dataset.mark).toBe("danger");
    expect(screen.getByTestId("side-edge-toggle").getAttribute("aria-label")).toBe("Show the side panel (⌥⌘B): About this session, something here needs you");
  });

  it("with no Switch account… (another Mac's session), the column's top row holds its toggle alone", async () => {
    wide(1100);
    page(null, false);
    const toggle = await screen.findByTestId("side-toggle");
    expect(toggle.closest("[data-side-panel='session']")).toBe(screen.getByTestId("session-column"));
    expect(screen.getByTestId("session-lead").children).toHaveLength(1);
  });

  it("a page with no side column has no toggle", () => {
    render(<SidePanelToggle page="session" />);
    expect(screen.queryByTestId("side-toggle")).toBeNull();
  });
});
