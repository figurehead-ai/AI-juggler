/**
 * AJ-E3804 R3: a running answer is shown at once (the question, then
 * "Thinking…", "Still thinking…" after 10 s, no endless animation), and
 * Stop ends it: Ask turns into Stop, Esc does the same from inside Bot
 * (the next Esc closes the panel), a second press does nothing, Stop names
 * the ask by its own id, and the turn comes back "Stopped." with nothing
 * of the answer, announced once, with Ask again.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { WORDS } from "../../lib/bot-words";
import { ask, botState, openBot, resetBot } from "../../lib/bot-store";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotDock } = await import("./BotDock");

function seed(name: keyof typeof STATES, hold = true): void {
  const state = STATES[name]!;
  window.__AIJ_BOT__ = { ...structuredClone(state.bot), hold };
  window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
}

function dock(): void {
  act(() => openBot());
  render(<BotDock />);
}

/** Asks; the answer is held (the seam) until finished or stopped. An
 * object, so awaiting this never waits for the held answer. */
async function asking(question: string): Promise<{ answer: Promise<unknown> }> {
  let answer: Promise<unknown> = Promise.resolve();
  await act(async () => {
    answer = ask(question);
    await Promise.resolve();
  });
  return { answer };
}

function calls(command: string): unknown[] {
  return (window.__AIJ_BOT__?.calls ?? []).filter(([c]) => c === command).map(([, args]) => args);
}

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_WATCH_VIEW__;
});

describe("a running answer: thinking, then Stop", () => {
  it("shows the question at once with Thinking…, and Ask is Stop", async () => {
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    const pending = screen.getByTestId("bot-pending");
    expect(pending.textContent).toContain("What needs me?");
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.thinking);
    expect(screen.getByTestId("bot-thinking").tagName).toBe("OUTPUT");
    expect(screen.queryByTestId("bot-empty")).toBeNull();
    expect(screen.queryByTestId("bot-send")).toBeNull();
    const stop = screen.getByTestId("bot-stop");
    expect(stop.getAttribute("aria-label")).toBe(WORDS.stopLabel);
    expect(stop.getAttribute("title")).toBe(WORDS.stopTip);
    // Left to finish, it answers as before and Stop turns back into Ask.
    await act(async () => {
      window.__AIJ_BOT__?.finish?.();
      await answer;
    });
    expect(screen.queryByTestId("bot-pending")).toBeNull();
    expect(screen.getByTestId("bot-send")).toBeTruthy();
    expect(screen.getByTestId("bot-turn").getAttribute("data-outcome")).toBe("dont_know");
    expect(calls("bot_stop")).toHaveLength(0);
  });

  it("says Still thinking… after 10 s, with nothing animated", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.thinking);
    act(() => {
      vi.advanceTimersByTime(9_900);
    });
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.thinking);
    act(() => {
      vi.advanceTimersByTime(100);
    });
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.stillThinking);
    expect(screen.getByTestId("bot-thinking").querySelector(".animate-spin, .animate-pulse")).toBeNull();
    await act(async () => {
      window.__AIJ_BOT__?.finish?.();
      await answer;
    });
  });

  it("Stop ends it by its own id: Stopping… once, then Stopped. with nothing of the answer", async () => {
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    const id = botState().pending?.ask;
    expect(typeof id).toBe("string");
    fireEvent.click(screen.getByTestId("bot-stop"));
    await act(async () => {
      await answer;
    });
    expect(calls("bot_stop")).toEqual([id]);
    const turn = screen.getByTestId("bot-turn");
    expect(turn.getAttribute("data-outcome")).toBe("stopped");
    expect(screen.getByTestId("bot-stopped").textContent).toContain(WORDS.stopped);
    expect(screen.queryByTestId("bot-rows")).toBeNull();
    expect(screen.queryByTestId("bot-written")).toBeNull();
    expect(screen.getByTestId("bot-announce").textContent).toBe(`Bot: ${WORDS.stopped}`);
    expect(screen.getByTestId("bot-send")).toBeTruthy();
  });

  it("Stopping… shows at once, the button off, and a second press does nothing (BTN-6)", async () => {
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    act(() => {
      fireEvent.click(screen.getByTestId("bot-stop"));
    });
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.stopping);
    expect(screen.getByTestId("bot-stop").hasAttribute("disabled")).toBe(true);
    expect(screen.getByTestId("bot-stop").getAttribute("aria-label")).toBe(WORDS.stopping);
    act(() => {
      fireEvent.click(screen.getByTestId("bot-stop"));
    });
    await act(async () => {
      await answer;
    });
    expect(calls("bot_stop")).toHaveLength(1);
  });

  it("Esc inside Bot stops the answer and leaves the panel open; the next Esc closes it", async () => {
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    screen.getByTestId("bot-input").focus();
    fireEvent.keyDown(window, { key: "Escape" });
    await act(async () => {
      await answer;
    });
    expect(calls("bot_stop")).toHaveLength(1);
    expect(screen.getByTestId("bot-turn").getAttribute("data-outcome")).toBe("stopped");
    expect(botState().mode).toBe("panel");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(botState().mode).toBe("closed");
  });

  it("Esc meant for another screen stays its own", async () => {
    seed("empty");
    dock();
    const { answer } = await asking("What needs me?");
    const elsewhere = document.createElement("input");
    document.body.append(elsewhere);
    elsewhere.focus();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(calls("bot_stop")).toHaveLength(0);
    await act(async () => {
      window.__AIJ_BOT__?.finish?.();
      await answer;
    });
    elsewhere.remove();
  });

  it("Ask again asks the stopped question once more, with its chip", async () => {
    seed("empty");
    act(() => openBot({ kind: "project", id: "p-shop", name: "shop", sessions: [] }));
    render(<BotDock />);
    const { answer } = await asking("What changed today?");
    fireEvent.click(screen.getByTestId("bot-stop"));
    await act(async () => {
      await answer;
    });
    window.__AIJ_BOT__!.hold = false;
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-ask-again"));
      await Promise.resolve();
    });
    await waitFor(() => expect(calls("bot_ask")).toHaveLength(2));
    const again = calls("bot_ask")[1];
    expect(Reflect.get(Object(again), "question")).toBe("What changed today?");
    expect(Reflect.get(Object(Reflect.get(Object(again), "scope")), "id")).toBe("p-shop");
  });
});
