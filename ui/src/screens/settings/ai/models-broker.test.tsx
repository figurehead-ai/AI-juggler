/**
 * AJ-E3835 vitest (ADR-0041 §7) — the AI broker's lines: the Models card
 * says what the model is doing and what waits by plain job names, and
 * why background work waits; Bot's header says its question waits only
 * after a second, and for what. Never a lane or an internal name.
 */
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { forgetSharedReads } from "../../../lib/shared-read";
import { resetEngineView } from "../../../lib/bot-engine";
import { resetBrokerView } from "../../../lib/ai-broker";
import { BOT_WAIT_SHOWN_MS, botWaitingLine, doingLine, pausedLines, runStateFor, waitingLine } from "../../../lib/broker-words";
import { BROKER_QUIET, type AiBrokerInfo } from "../../../lib/ipc/ai-broker";
import { engineStateWords } from "../../../lib/bot-engine-words";
import { STATES, seedModels, type ModelsState } from "../../../preview/ai-models";
import { ModelsPane } from "./ModelsPane";

const NOW = Date.UTC(2026, 10, 19, 12);

beforeEach(() => {
  vi.spyOn(Date, "now").mockReturnValue(NOW);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  forgetSharedReads();
  resetEngineView();
  resetBrokerView();
  for (const key of ["__AIJ_AI_CATALOG__", "__AIJ_AI_MODELS__", "__AIJ_AI_JOBS__", "__AIJ_AI_START__", "__AIJ_AI_ENGINE__", "__AIJ_AI_BROKER__"]) Reflect.deleteProperty(window, key);
});

async function show(state: ModelsState): Promise<HTMLElement> {
  seedModels(structuredClone(state));
  render(<ModelsPane />);
  await screen.findByTestId("models-screen");
  return screen.findByTestId("models-bot");
}

const busy = (): AiBrokerInfo => structuredClone(STATES.busy!.broker!);

describe("AJ-E3835: the Models card's broker lines", () => {
  it("names what runs and what waits, in the order it runs, by plain job names", async () => {
    const card = await show(STATES.busy!);
    await waitFor(() => expect(within(card).getByTestId("models-broker-doing").textContent).toBe("Writing a feed summary"));
    expect(within(card).getByTestId("models-broker-waiting").textContent).toBe("Waiting: a Bot question, 2 feed summaries, a Bot report");
    expect(within(card).queryByTestId("models-broker-paused")).toBeNull();
    expect(card.textContent).not.toMatch(/lane|apple_builtin|gguf/i);
  });

  it("says Running, not Answering, while the model writes for another job", async () => {
    const card = await show(STATES.busy!);
    await waitFor(() => expect(within(card).getByTestId("models-broker-doing").textContent).toBe("Writing a feed summary"));
    expect(within(card).getByTestId("models-bot-state").textContent).toMatch(/Running/);
    expect(card.textContent).not.toMatch(/Answering/);
  });

  it("shows nothing while the model is quiet", async () => {
    const card = await show(STATES.inuse!);
    await waitFor(() => expect(within(card).getByTestId("models-bot-today")).toBeTruthy());
    expect(within(card).queryByTestId("models-broker")).toBeNull();
  });

  it("says why background work waits", async () => {
    const state = structuredClone(STATES.busy!);
    state.broker = { ...busy(), running: null, waiting: busy().waiting.filter((w) => w.job !== "chat"), waiting_total: 3, paused: ["busy_mac"] };
    const card = await show(state);
    await waitFor(() => expect(within(card).getByTestId("models-broker-paused").textContent).toBe("Background work waits while this Mac is busy"));
    expect(within(card).queryByTestId("models-broker-doing")).toBeNull();
  });
});

describe("AJ-E3835: the broker's words", () => {
  it("each line, and none when quiet", () => {
    expect([doingLine(BROKER_QUIET), waitingLine(BROKER_QUIET), pausedLines(BROKER_QUIET)]).toEqual([null, null, []]);
    expect(doingLine({ ...busy(), running: { job: "chat", starting: false, since_ms: NOW } })).toBe("Answering a Bot question");
    expect(doingLine({ ...busy(), running: { job: "review", starting: true, since_ms: NOW } })).toBe("Starting the model · Reviewing a turn");
    expect(waitingLine({ ...busy(), waiting: busy().waiting.slice(0, 2), waiting_total: 9 })).toBe("Waiting: a Bot question, a feed summary, and 7 more");
    expect(pausedLines({ ...busy(), paused: ["low_power", "too_hot", "memory", "battery"] })).toEqual([
      "Background work waits while Low Power Mode or the low-battery warning is on",
      "Background work waits while this Mac cools down",
      "Background work waits while this Mac is short of memory",
      "Background work waits while the battery is low",
    ]);
  });

  it("the run state is the engine's: Answering only for the job on the model", () => {
    const broker = busy();
    expect(runStateFor("answering", broker, "chat")).toBe("running");
    expect(runStateFor("answering", broker, "feed")).toBe("answering");
    expect(runStateFor("answering", { ...broker, running: { job: "chat", starting: false, since_ms: NOW } }, "chat")).toBe("answering");
    // No broker reading yet: the engine's word stands; other states as they are.
    expect(runStateFor("answering", BROKER_QUIET, "chat")).toBe("answering");
    for (const state of ["off", "idle", "starting", "running", "failed"] as const) expect(runStateFor(state, broker, "chat")).toBe(state);
    // Bot's header words take the broker the same way.
    const answering = STATES.busy!.engine!;
    expect(engineStateWords(answering, false, broker)).toBe("Running");
    expect(engineStateWords(answering, false)).toBe("Answering…");
  });

  it("Bot's header waits a second before saying its question waits, and says for what", () => {
    const broker = busy();
    const since = broker.waiting[0]!.since_ms;
    expect(botWaitingLine(broker, true, since + BOT_WAIT_SHOWN_MS)).toBeNull();
    expect(botWaitingLine(broker, true, since + BOT_WAIT_SHOWN_MS + 1)).toBe("Waiting for the feed summary to finish");
    expect(botWaitingLine({ ...broker, running: { job: "digest", starting: false, since_ms: NOW } }, true, NOW)).toBe("Waiting for the digest to finish");
    // Not asking, nothing of Bot's waiting, or Bot's own answer running: none.
    expect(botWaitingLine(broker, false, NOW)).toBeNull();
    expect(botWaitingLine({ ...broker, waiting: broker.waiting.slice(1) }, true, NOW)).toBeNull();
    expect(botWaitingLine({ ...broker, running: { job: "chat", starting: false, since_ms: NOW } }, true, NOW)).toBeNull();
  });
});
