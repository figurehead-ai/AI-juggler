/**
 * The R5 critique (AJ-E3835's design review, fixed in 0.5.4): while Bot's
 * question waits behind other work, Bot's header and the thread say the
 * same ("Waiting for the feed summary to finish"), never "Thinking…"
 * beside it; and while the model writes for another job, the header's
 * state is "Running", not "Answering…". Today's single-turn Bot.
 */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetBrokerView } from "../../lib/ai-broker";
import { refreshEngine, resetEngineView } from "../../lib/bot-engine";
import { engineStateWords } from "../../lib/bot-engine-words";
import type { AiBrokerInfo } from "../../lib/ipc/ai-broker";
import { ENGINE_OFF } from "../../lib/ai-engine-off";
import type { AiEngineStatusInfo } from "../../types/generated/AiEngineStatusInfo";
import { BotPendingTurn } from "./BotTurn";
import { BotEngineBadge } from "./BotHead";

const NOW = Date.UTC(2026, 10, 30, 12);

const busy = (chatSince: number): AiBrokerInfo => ({
  running: { job: "feed", starting: false, since_ms: NOW - 900 },
  waiting: [
    { job: "chat", since_ms: chatSince },
    { job: "feed", since_ms: NOW - 6_000 },
  ],
  waiting_total: 2,
  paused: [],
});

const answering: AiEngineStatusInfo = { ...ENGINE_OFF, state: "answering", model_name: "Apple's on-device model", short_name: "Apple on-device", engine: "apple_builtin" };

const pending = { ask: "ask-1", question: "what is api doing", scope: null, refs: [], at_ms: NOW, stopping: false };

beforeEach(() => {
  vi.spyOn(Date, "now").mockReturnValue(NOW);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  resetBrokerView();
  resetEngineView();
  Reflect.deleteProperty(window, "__AIJ_AI_BROKER__");
  Reflect.deleteProperty(window, "__AIJ_AI_ENGINE__");
});

describe("Bot's header and thread agree while the question waits", () => {
  it("the thread says what the question waits for, as the header does", async () => {
    window.__AIJ_AI_BROKER__ = busy(NOW - 5_000);
    render(<BotPendingTurn pending={pending} />);
    await waitFor(() => expect(screen.getByTestId("bot-thinking").textContent).toBe("Waiting for the feed summary to finish"));
    expect(screen.getByTestId("bot-thinking").textContent).not.toMatch(/Thinking/);
  });

  it("says Thinking… once nothing else holds the model, or before a second has passed", async () => {
    window.__AIJ_AI_BROKER__ = busy(NOW - 300);
    render(<BotPendingTurn pending={pending} />);
    await waitFor(() => expect(screen.getByTestId("bot-thinking").textContent).toBe("Thinking…"));
  });

  it("says Stopping… once Stop is pressed, whatever waits", async () => {
    window.__AIJ_AI_BROKER__ = busy(NOW - 5_000);
    render(<BotPendingTurn pending={{ ...pending, stopping: true }} />);
    await waitFor(() => expect(screen.getByTestId("bot-thinking").textContent).toBe("Stopping…"));
  });

  it("the header's state reads the broker: Running while the model writes for another job", () => {
    expect(engineStateWords(answering, false, busy(NOW - 5_000))).toBe("Running");
    expect(engineStateWords(answering, false)).toBe("Answering…");
  });

  it("Bot's header passes the broker: the badge says Running, not Answering…", async () => {
    window.__AIJ_AI_BROKER__ = busy(NOW - 5_000);
    window.__AIJ_AI_ENGINE__ = answering;
    await refreshEngine();
    render(<BotEngineBadge />);
    await waitFor(() => expect(screen.getByTestId("bot-engine").textContent).toMatch(/Running/));
    expect(screen.getByTestId("bot-engine").textContent).not.toMatch(/Answering/);
  });
});
