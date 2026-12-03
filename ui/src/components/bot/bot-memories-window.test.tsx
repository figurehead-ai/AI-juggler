/**
 * 0.5.5 J20 (step 8, A9) — What Bot remembers draws only the memories in
 * view, a page at a time, and a door's memory far down is kept and shown.
 */
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { resetBot } from "../../lib/bot-store";
import { focusMemory } from "../../lib/bot-memory-focus";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPage } = await import("./BotPage");

const MANY = 400;

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
  const full = STATES.full!;
  const bot = structuredClone(full.bot);
  const one = bot.memories!.items.find((m) => m.slot === "note") ?? bot.memories!.items[0]!;
  bot.memories!.items = Array.from({ length: MANY }, (_, n) => ({ ...one, slot: "note", key: `note:${n}`, text: `note ${n}` }));
  window.__AIJ_BOT__ = bot;
  job = full.jobs.find((info) => info.job === "chat") ?? null;
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
});

describe("What Bot remembers, windowed", () => {
  it(`draws a part of ${MANY} notes, and keeps and marks a door's note far down`, async () => {
    render(<BotPage onBack={() => undefined} />);
    await screen.findAllByTestId("bot-turn");
    focusMemory("note:300");
    act(() => void window.dispatchEvent(new Event("aij:bot-memories")));
    const memory = await screen.findByTestId("bot-memories");
    await waitFor(() => expect(within(memory).getAllByTestId("bot-memory-row").length).toBeGreaterThan(0));
    const rows = within(memory).getAllByTestId("bot-memory-row");
    expect(rows.length).toBeLessThan(MANY);
    await waitFor(() => expect(within(memory).getAllByTestId("bot-memory-row").some((li) => li.getAttribute("aria-current") === "true" && li.textContent?.includes("note 300"))).toBe(true));
  });
});
