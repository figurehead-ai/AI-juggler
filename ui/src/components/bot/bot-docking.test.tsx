/**
 * AJ-E3834 — Bot's two modes: docked while the page keeps 640 px beside
 * it (the coordinator's accepted rule), else floating over the page as a
 * non-modal dialog; the pin is the user's pick, remembered, and it wins.
 * Floating, Esc or a press outside closes it. The first time it floats by
 * itself, a hint at the pin says it can stay; once only.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DOCK_ROOM, botState, dockingFor, openBot, resetBot, setDraft } from "../../lib/bot-store";

vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => null, useAiJobs: () => [], isShown: () => false, useBotReady: () => false }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));
const { BotDock } = await import("./BotDock");

function room(px: number): void {
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(px);
}

function dock() {
  act(() => openBot());
  return render(
    <div>
      <p>the page</p>
      <BotDock />
    </div>,
  );
}

beforeEach(() => {
  localStorage.clear();
  resetBot();
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("AJ-E3834 Bot docked or floating", () => {
  it("the default follows the room left beside Bot", () => {
    expect(DOCK_ROOM).toBe(640);
    expect(dockingFor(null, 1440 - 264, 400)).toBe("docked"); // 776 left
    expect(dockingFor(null, 1280 - 264, 400)).toBe("overlay"); // 616 left
    expect(dockingFor("docked", 600, 400)).toBe("docked");
    expect(dockingFor("overlay", 2000, 400)).toBe("overlay");
  });

  it("with room, docked: the pin pressed, no dialog, no hint", () => {
    room(1176);
    dock();
    const panel = screen.getByTestId("bot-panel");
    expect(panel.dataset.docking).toBe("docked");
    expect(panel.getAttribute("role")).toBeNull();
    const pin = screen.getByTestId("bot-pin");
    expect(pin.getAttribute("aria-pressed")).toBe("true");
    expect(pin.getAttribute("title")).toBe("Float Bot over the page");
    expect(screen.queryByTestId("bot-pin-hint")).toBeNull();
  });

  it("short of room, floating: a labelled non-modal dialog, the hint at the pin the first time only", () => {
    room(1016);
    const first = dock();
    const panel = screen.getByTestId("bot-panel");
    expect(panel.dataset.docking).toBe("overlay");
    expect(panel.getAttribute("role")).toBe("dialog");
    expect(panel.getAttribute("aria-modal")).toBe("false");
    expect(panel.getAttribute("aria-label")).toBe("Bot");
    expect(screen.getByTestId("bot-pin").getAttribute("aria-pressed")).toBe("false");
    expect(screen.getByTestId("bot-pin-hint").textContent).toContain("Pin to keep Bot beside the page.");
    first.unmount();
    resetBot();
    dock();
    expect(screen.queryByTestId("bot-pin-hint")).toBeNull();
  });

  it("the pin docks it, remembered, and the pick wins over the room", () => {
    room(1016);
    dock();
    fireEvent.click(screen.getByTestId("bot-pin"));
    expect(screen.getByTestId("bot-panel").dataset.docking).toBe("docked");
    expect(localStorage.getItem("aij.bot.dock")).toBe("docked");
    expect(botState().docking).toBe("docked");
  });

  it("switching modes keeps the conversation's draft: one panel, two placements (R5)", () => {
    room(1016);
    dock();
    act(() => setDraft("what needs me?"));
    fireEvent.click(screen.getByTestId("bot-pin"));
    expect(screen.getByTestId("bot-panel").dataset.docking).toBe("docked");
    expect(botState().draft).toBe("what needs me?");
    fireEvent.click(screen.getByTestId("bot-pin"));
    expect(botState().draft).toBe("what needs me?");
  });

  it("floating, a press outside closes it; Esc too; docked, a press outside leaves it", () => {
    room(1016);
    dock();
    fireEvent.pointerDown(screen.getByText("the page"));
    expect(botState().mode).toBe("closed");
    act(() => openBot());
    fireEvent.keyDown(window, { key: "Escape" });
    expect(botState().mode).toBe("closed");
    cleanup();
    vi.restoreAllMocks();
    room(1176);
    dock();
    fireEvent.pointerDown(screen.getByText("the page"));
    expect(botState().mode).toBe("panel");
  });
});

describe("the R5 critique: the pin's hint never covers a message", () => {
  it("is a row of Bot's head, in its flow, not laid over the thread", () => {
    room(1016);
    dock();
    const hint = screen.getByTestId("bot-pin-hint");
    expect(hint.parentElement).toBe(screen.getByTestId("bot-head"));
    expect(hint.className).not.toMatch(/\babsolute\b|\bfixed\b/);
    expect(hint.className).toMatch(/\bcol-span-2\b/);
  });
});
