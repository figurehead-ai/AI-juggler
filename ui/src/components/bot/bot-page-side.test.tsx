/**
 * 0.5.8 — the Bot page's side column hides and shows like every page's
 * (the maintainer: "any side panel anywhere should be made collapsable"):
 * its own toggle (0.5.10: inside the column, at its first card's head),
 * ⌥⌘B, its slim edge, remembered for the Bot page; a tab with no column
 * has no toggle.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { resetBot } from "../../lib/bot-store";
import { forgetSide } from "../../lib/side-panel";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPage } = await import("./BotPage");

function seed(name: keyof typeof STATES): void {
  const state = STATES[name]!;
  window.__AIJ_BOT__ = structuredClone(state.bot);
  window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
}

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  forgetSide();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_WATCH_VIEW__;
});

describe("the Bot page's side column", () => {
  it("0.5.8: the side column hides and shows like every page's: its own toggle inside it, its edge, remembered", async () => {
    seed("full");
    render(<BotPage onBack={() => undefined} />);
    await screen.findAllByTestId("bot-turn");
    const toggle = await screen.findByTestId("side-toggle");
    expect(toggle.getAttribute("aria-label")).toBe("Hide the side panel (⌥⌘B)");
    expect(document.getElementById(toggle.getAttribute("aria-controls")!)).toBe(screen.getByTestId("bot-page-side"));
    // Inside the column, never in the page's header.
    expect(toggle.closest("[data-side-panel='bot']")).toBe(screen.getByTestId("bot-page-side"));
    fireEvent.click(toggle);
    expect(screen.queryByTestId("bot-page-side")).toBeNull();
    expect(screen.getByTestId("bot-page-columns").dataset.side).toBe("collapsed");
    expect(screen.getByTestId("side-edge-toggle").getAttribute("aria-label")).toBe("Show the side panel (⌥⌘B): Memory and watches");
    expect(localStorage.getItem("aij.side.bot")).toBe("hidden");
    fireEvent.click(screen.getByTestId("side-edge-toggle"));
    expect(screen.getByTestId("bot-page-side")).toBeTruthy();
    expect(localStorage.getItem("aij.side.bot")).toBe("shown");
    // 0.5.10: the memory tab has its own column (what its memories are
    // about): the one toggle is that column's, never the conversation's.
    fireEvent.click(screen.getByRole("radio", { name: /What Bot remembers/ }));
    await screen.findByTestId("bot-memories");
    await waitFor(() => expect(screen.getAllByTestId("side-toggle").map((t) => t.getAttribute("aria-controls"))).toEqual(["side-panel-bot-memory"]));
    expect(screen.getByTestId("side-toggle").closest("[data-side-panel='bot-memory']")).toBe(screen.getByTestId("bot-memory-side"));
  });
});
