/**
 * 0.5.11 — Keep it on a forget card is kept on the turn, not only by the
 * window: the click tells the backend, which drops the card from the
 * saved turn, so a later "ok" or "sure" can't answer a card the user
 * already closed (after a restart too).
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { openBot, resetBot } from "../../lib/bot-store";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));
vi.mock("../../lib/ipc/bot-memory-screen", async (actual) => ({
  ...(await actual<typeof import("../../lib/ipc/bot-memory-screen")>()),
  memoryDetail: async (key: string) => ({ item: { memory: { key, text: "the release goes out on fridays" } } }),
}));

let failSave = false;
vi.mock("../../lib/ipc/bot", async (actual) => {
  const real = await actual<typeof import("../../lib/ipc/bot")>();
  return {
    ...real,
    botCardClosed: async (turn: string) => {
      if (failSave) throw new Error("storage is busy");
      return real.botCardClosed(turn);
    },
  };
});

const { BotPanelBody } = await import("./BotDock");

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  failSave = false;
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_WATCH_VIEW__;
});

function seeded(): { id: string } {
  const state = STATES.beta!;
  window.__AIJ_BOT__ = structuredClone(state.bot);
  window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
  const asked = window.__AIJ_BOT__.turns![0]!;
  asked.card = { card: "forget", keys: ["note:release"], more: 0 };
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
  return asked;
}

describe("Keep it on the forget card", () => {
  it("stays open with a plain error when the save fails, and the same button tries again", async () => {
    failSave = true;
    const asked = seeded();
    fireEvent.click(await screen.findByTestId("bot-forget-keep"));
    expect((await screen.findByTestId("bot-forget-unsaved")).textContent).toBe("Couldn’t save your choice, so the card stays open. Try again.");
    expect(screen.getByTestId("bot-forget-card")).toBeTruthy();
    expect(window.__AIJ_BOT__?.turns?.[0]?.card).toBeTruthy();
    failSave = false;
    fireEvent.click(screen.getByTestId("bot-forget-keep"));
    await waitFor(() => expect(screen.queryByTestId("bot-forget-card")).toBeNull());
    expect(window.__AIJ_BOT__?.calls).toContainEqual(["bot_card_closed", { turn: asked.id }]);
  });

  it("is saved on the turn, so nothing on it is open any more", async () => {
    const state = STATES.beta!;
    window.__AIJ_BOT__ = structuredClone(state.bot);
    window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
    job = state.jobs.find((info) => info.job === "chat") ?? null;
    const asked = window.__AIJ_BOT__.turns![0]!;
    asked.card = { card: "forget", keys: ["note:release"], more: 0 };
    act(() => openBot());
    render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
    fireEvent.click(await screen.findByTestId("bot-forget-keep"));
    await waitFor(() => expect(window.__AIJ_BOT__?.calls).toContainEqual(["bot_card_closed", { turn: asked.id }]));
    expect(screen.queryByTestId("bot-forget-card")).toBeNull();
    expect(window.__AIJ_BOT__?.turns?.[0]?.card ?? null).toBeNull();
  });
});
