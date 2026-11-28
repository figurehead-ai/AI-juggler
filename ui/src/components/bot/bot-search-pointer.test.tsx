/**
 * AJ-E3805 R4 (D-144): when the look-ups find nothing, the AI's answer
 * (or its "I don't know") says what it checked and points to Search (⌘K)
 * for finding records: one click puts the caret in the rail's search,
 * closing the narrow sheet first. An answer that found records has no
 * pointer.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import { BOT_NOW, R, STATES } from "../../preview/bot";
import { botState, openBot, resetBot } from "../../lib/bot-store";
import { FOCUS_SEARCH_EVENT } from "../../lib/rail-view";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPanelBody } = await import("./BotDock");

function answered(over: Partial<BotTurnInfo>): BotTurnInfo {
  return {
    id: "t-none",
    at_ms: BOT_NOW - 60_000,
    question: "Is my billing session stuck?",
    lang: "en",
    outcome: "answered",
    scope: null,
    rows: [],
    total: 0,
    tallies: [],
    unknown: null,
    shortcut: null,
    looked: { reach: "searched", scope: null, memories: 0 },
    written: { parts: [{ text: "Nothing matches “billing”.", cites: [] }], model_name: "Apple’s built-in AI", on_this_mac: true },
    memory: null,
    used: [],
    live: true,
    redacted: false,
    flagged: false,
    ...over,
  };
}

function show(turns: BotTurnInfo[]): void {
  window.__AIJ_BOT__ = { turns };
  job = STATES.beta!.jobs.find((info) => info.job === "chat") ?? null;
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
}

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
  document.querySelector("[data-testid=bot-panel]")?.remove();
});

describe("nothing found points to Search (⌘K)", () => {
  it("under the AI's answer that found nothing, with what it checked", async () => {
    show([answered({})]);
    expect((await screen.findByTestId("bot-search-pointer")).textContent).toBe("To find records yourself, use Search (⌘K)");
    expect(screen.getByTestId("bot-looked")).toBeTruthy();
    expect(screen.getByTestId("bot-open-search").getAttribute("aria-keyshortcuts")).toBe("Meta+K");
  });

  it("not under an answer that found records", async () => {
    show([answered({ rows: [R.loginDone], total: 1, written: { parts: [{ text: "“Fix the login redirect” finished.", cites: [1] }], model_name: "m", on_this_mac: true } })]);
    await screen.findByTestId("bot-turn");
    expect(screen.queryByTestId("bot-search-pointer")).toBeNull();
  });

  it("one click puts the caret in Search; over the narrow sheet, Bot closes first", async () => {
    const focused = vi.fn();
    window.addEventListener(FOCUS_SEARCH_EVENT, focused);
    vi.spyOn(window, "requestAnimationFrame").mockImplementation((run) => {
      run(0);
      return 0;
    });
    show([answered({})]);
    fireEvent.click(await screen.findByTestId("bot-open-search"));
    expect(focused).toHaveBeenCalledTimes(1);
    expect(botState().mode).toBe("panel");
    const sheet = document.createElement("aside");
    sheet.dataset.testid = "bot-panel";
    sheet.dataset.sheet = "1";
    document.body.append(sheet);
    fireEvent.click(screen.getByTestId("bot-open-search"));
    expect(botState().mode).toBe("closed");
    expect(focused).toHaveBeenCalledTimes(2);
    window.removeEventListener(FOCUS_SEARCH_EVENT, focused);
  });
});
