/**
 * 0.5.5 J20 stress (docs/qa/evidence/0.5.5-J20/stress.md, finding 1):
 * Bot's thread past BOT_KEPT (200) turns, in the real component. The
 * rows here have heights (jsdom has no layout: a row is as tall as its
 * styled height, else 100 px), so the window measures them as Chromium
 * did. It crashed with React's update-depth error once turns were let go
 * below (the row standing for them was drawn at its measured height minus
 * the gap, the last row has none after it, so it shrank each commit); an
 * Earlier read from far down was let go as it came; and turns let go
 * above were stranded (`more` false).
 */
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { BOT_KEPT } from "../../lib/bot-kept";
import { botState, loadEarlier, loadLater, patchBot, resetBot } from "../../lib/bot-store";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPage } = await import("./BotPage");

/** `count` turns, newest first (the seam's order), a minute apart. */
function turns(count: number): BotTurnInfo[] {
  const one = STATES.full!.bot.turns![0]!;
  return Array.from({ length: count }, (_, n) => {
    const id = `t${count - n}`;
    return { ...one, id, cursor: id, at_ms: BOT_NOW - n * 60_000, question: `Question ${count - n}`, rows: [], total: 0 };
  });
}

// A row is as tall as its child's styled height (the turns let go below),
// else 100 px; the scroller as tall as the window.
const height = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetHeight")!;
beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", {
    configurable: true,
    get(this: HTMLElement) {
      if (this.dataset.rowKey === undefined) return 0;
      const child = this.firstElementChild;
      const styled = child instanceof HTMLElement ? child.style.height : "";
      return styled ? Number.parseFloat(styled) : 100;
    },
  });
});
afterAll(() => Object.defineProperty(HTMLElement.prototype, "offsetHeight", height));

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
  const full = STATES.full!;
  job = full.jobs.find((info) => info.job === "chat") ?? null;
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
});

describe("Bot's thread past 200 turns, mounted", () => {
  it.each([201, 1_000, 5_000])("reads %i turns back to the first and down again: never a crash, never more than 200 kept, none stranded", async (count) => {
    window.__AIJ_BOT__ = { ...structuredClone(STATES.full!.bot), turns: turns(count), topics: [] };
    const reads = Math.ceil(count / 20) + 5;
    const errors = vi.spyOn(console, "error").mockImplementation(() => undefined);
    render(<BotPage onBack={() => undefined} />);
    await screen.findAllByTestId("bot-turn");
    // Up: Earlier until the first turn, the reader far down (at the newest).
    for (let read = 0; read < reads && botState().more; read += 1) {
      patchBot({ anchor: botState().turns.at(-1)?.id ?? null });
      await act(async () => loadEarlier());
      expect(botState().turns.length).toBeLessThanOrEqual(BOT_KEPT);
    }
    expect(screen.queryByText(/couldn't be shown/)).toBeNull();
    expect(botState().turns[0]?.id, "the first turn reached (none stranded above)").toBe("t1");
    expect(botState().above).toBe(0);
    // Turns were let go below: their row is drawn, and stays drawn.
    expect(botState().gap.length).toBeGreaterThan(0);
    await waitFor(() => expect(screen.getByTestId("bot-later-gap")).toBeTruthy());
    // Down: each page let go below, read again, the reader at the top.
    for (let read = 0; read < reads && botState().gap.length > 0; read += 1) {
      patchBot({ anchor: botState().turns[0]?.id ?? null });
      await act(async () => loadLater());
      expect(botState().turns.length).toBeLessThanOrEqual(BOT_KEPT);
    }
    expect(botState().turns.at(-1)?.id).toBe(`t${count}`);
    expect(botState().more, "turns let go above can be read again").toBe(true);
    expect(screen.queryByText(/couldn't be shown/)).toBeNull();
    expect(errors.mock.calls.some((call) => /Maximum update depth/.test(String(call[0])))).toBe(false);
  }, 120_000);
});
