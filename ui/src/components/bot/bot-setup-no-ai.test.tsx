/**
 * AJ-E3871 R4 (Bot is AI only): with no AI model ready, Bot's panel is its
 * model setup and never offers the walk; the setup wizard runs as before.
 * With one ready, its start screen offers the walk.
 */
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { STATES } from "../../preview/bot";
import { openBot, resetBot } from "../../lib/bot-store";
import { resetSetup } from "../../lib/bot-setup";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => STATES.nomodel?.catalog ?? null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPanelBody } = await import("./BotDock");

function panel(name: keyof typeof STATES): void {
  const state = STATES[name]!;
  resetBot();
  resetSetup();
  window.__AIJ_BOT__ = structuredClone(state.bot);
  window.__AIJ_BOT_SETUP__ = {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
}

afterEach(() => {
  cleanup();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_BOT_SETUP__;
});

describe("the walk needs Bot's AI", () => {
  it.each(["nomodel", "setupoff", "setupblocked", "setupready"] as const)("%s: Bot's model setup, no offer, no entry, nothing kept", async (name) => {
    panel(name);
    await screen.findByTestId("bot-setup");
    expect(screen.queryByTestId("bot-setup-offer")).toBeNull();
    expect(screen.queryByTestId("bot-setup-entry")).toBeNull();
    expect(window.__AIJ_BOT_SETUP__?.calls ?? []).toEqual([]);
  });

  it("with Bot's AI ready, the start screen offers it", async () => {
    panel("empty");
    expect(await screen.findByTestId("bot-setup-offer")).toBeTruthy();
  });
});
