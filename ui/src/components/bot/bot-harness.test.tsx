/**
 * AJ-E3836 steps 17–19 (ADR-0040 §6, §7, §10) — the harness in Bot's
 * window: "Ask Bot" on a post attaches its chip and none of its words;
 * `＠` opens the picker (Suggested, then All; typing searches; ↩
 * attaches); the chips ride on the question by kind and id; while Bot
 * works, the steps the run ends are listed under the question; an answer
 * whose run ran out of room offers the background job, Start starts it
 * for that turn, and the running job shows in that row with Stop and in
 * the header ("1 job running").
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import { BOT_NOW, STATES } from "../../preview/bot";
import { ask, attachRef, botState, openBot, resetBot } from "../../lib/bot-store";
import { heard, readJobs, resetHarness } from "../../lib/bot-harness";
import { feedItem } from "../../preview/feed";
import type { BotMentionInfo } from "../../lib/ipc/bot-jobs";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPanelBody } = await import("./BotDock");
const { GestureBar } = await import("../HomeFeedGestures");

function seed(name: keyof typeof STATES): void {
  const state = STATES[name]!;
  window.__AIJ_BOT__ = structuredClone(state.bot);
  window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
}

const line = (kind: BotMentionInfo["kind"], id: string, name: string, place: string | null, suggested = false): BotMentionInfo => ({ kind, id, name, place, suggested, app_id: null, provider: null, desktop: false });

function panel(): void {
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
}

const asked = (): unknown => window.__AIJ_BOT__?.calls?.filter(([c]) => c === "bot_ask").at(-1)?.[1];

beforeEach(() => {
  resetBot();
  resetHarness();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
  window.__AIJ_BOT_HARNESS__ = {
    mentions: [line("session", "s-cart", "Cart endpoints", "Claude app · web-app", true), line("project", "p-web", "web-app", null), line("account", "a-max", "Work Max", "61% left · 5-hour"), line("session", "s-login", "Login refactor", "Claude app · web-app")],
    jobs: [],
  };
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_WATCH_VIEW__;
  delete window.__AIJ_BOT_HARNESS__;
});

describe("step 17: chips and ＠", () => {
  it("Ask Bot on a post attaches the post's chip and none of its words", () => {
    seed("lookup");
    const item = feedItem({ id: "n:12", at_ms: BOT_NOW - 60_000, kind: "finished", category: "finished", level: 1, coalesce: "s:a", subject: "Login refactor", facts: { project: "web-app", project_id: "p-web" }, target: { session_id: "s-login", project_id: "p-web" } });
    render(<GestureBar item={item} parts={[{ text: "You answered Login refactor" }]} why={false} onOpen={() => undefined} onLeaned={() => undefined} onWhy={() => undefined} />);
    fireEvent.click(screen.getByTestId("feed-ask-bot"));
    expect(botState().draft).toBe("");
    expect(botState().refs).toEqual([{ kind: "feed_item", id: "n:12", name: "You answered Login refactor", at: 0 }]);
  });

  it("＠ lists Suggested then All; typing searches; ↩ attaches the chip and keeps the name as words", async () => {
    seed("lookup");
    panel();
    const box = screen.getByTestId("bot-input");
    fireEvent.change(box, { target: { value: "What did @", selectionStart: 10 } });
    await screen.findByTestId("bot-ref-picker");
    expect(screen.getByRole("list", { name: "Suggested" }).textContent).toContain("Cart endpoints");
    expect(screen.getByRole("list", { name: "All" }).textContent).toContain("Work Max");
    expect(screen.getByRole("list", { name: "All" }).textContent).toContain("61% left · 5-hour");
    fireEvent.change(box, { target: { value: "What did @log", selectionStart: 13 } });
    await waitFor(() => expect(screen.getAllByTestId("bot-ref-option").map((o) => o.getAttribute("data-ref"))).toEqual(["session:s-login"]));
    expect(screen.getByTestId("bot-ref-active").textContent).toBe("Login refactor, Session, Claude app · web-app");
    fireEvent.keyDown(box, { key: "Enter" });
    expect(screen.queryByTestId("bot-ref-picker")).toBeNull();
    expect(botState().draft).toBe("What did Login refactor ");
    expect(botState().refs).toEqual([{ kind: "session", id: "s-login", name: "Login refactor", at: 9 }]);
    expect(screen.getByTestId("bot-ref-chip").getAttribute("data-ref")).toBe("session:s-login");
  });

  it("the chips ride on the question by kind and id, show above its bubble, and leave the box", async () => {
    seed("lookup");
    panel();
    act(() => attachRef({ kind: "project", id: "p-web", name: "web-app", at: 0 }));
    await act(async () => {
      await ask("What changed?");
    });
    expect(Reflect.get(Object(asked()), "refs")).toEqual([{ kind: "project", id: "p-web", name: "web-app", at: 0 }]);
    expect(botState().refs).toEqual([]);
  });

  it("× and Backspace remove a chip; Backspace in an empty box steps onto the last chip", () => {
    seed("lookup");
    panel();
    act(() => {
      attachRef({ kind: "project", id: "p-web", name: "web-app", at: 0 });
      attachRef({ kind: "account", id: "a-max", name: "Work Max", at: 0 });
    });
    const box = screen.getByTestId("bot-input");
    fireEvent.keyDown(box, { key: "Backspace" });
    const xs = screen.getAllByTestId("bot-ref-x");
    expect(document.activeElement).toBe(xs[1]);
    fireEvent.keyDown(xs[1]!, { key: "Backspace" });
    expect(botState().refs.map((r) => r.id)).toEqual(["p-web"]);
    fireEvent.click(screen.getByTestId("bot-ref-x"));
    expect(botState().refs).toEqual([]);
  });
});

describe("step 18: the live step list", () => {
  it("lists the steps the run ends under the question while Bot works", async () => {
    seed("lookup");
    window.__AIJ_BOT__!.hold = true;
    panel();
    let answer: Promise<unknown> = Promise.resolve();
    act(() => {
      answer = ask("What did web-app do today?");
    });
    const run = botState().pending!.ask;
    act(() => {
      heard({ run_id: run, conversation_id: "c", state: "running", step: { seq: 1, kind: "tool", key: "searched", args: ["web-app", "session"], count: 3, ms: 40 } });
      heard({ run_id: run, conversation_id: "c", state: "running", step: { seq: 2, kind: "model", key: "thinking", args: [], count: null, ms: 900 } });
    });
    expect(screen.getAllByTestId("bot-working-step").map((s) => s.textContent)).toEqual(["Searched for “web-app” in sessions · 3 found"]);
    expect(screen.getByTestId("bot-working-done").textContent).toBe("1 done");
    await act(async () => {
      window.__AIJ_BOT__!.finish?.();
      await answer;
    });
    expect(screen.queryByTestId("bot-working")).toBeNull();
  });
});

describe("step 19: the background job", () => {
  const offering = (): BotTurnInfo => ({
    id: "t-long",
    cursor: "t-long",
    at_ms: BOT_NOW - 5_000,
    question: "Go through every web-app session this week",
    lang: "en",
    outcome: "dont_know",
    scope: null,
    rows: [],
    total: 0,
    tallies: [],
    unknown: "unverified",
    shortcut: null,
    looked: { reach: "run", scope: null, memories: 0, run: "r1", steps: 7, records: 12 },
    written: null,
    memory: null,
    used: [],
    live: true,
    redacted: false,
    flagged: false,
    card: { card: "background_job" },
  });

  it("offers the job on its newest answer; Start starts it for that turn; the job shows there and in the header; Stop names it", async () => {
    seed("lookup");
    window.__AIJ_BOT__!.turns = [offering()];
    panel();
    await screen.findByTestId("bot-job-offer");
    expect(screen.getByTestId("bot-answer").textContent).toContain("Keep working on it in the background?");
    // Three rows: the offer replaces the action row.
    expect(screen.queryByTestId("bot-actions")).toBeNull();
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-job-start"));
    });
    expect(window.__AIJ_BOT_HARNESS__?.calls).toEqual([["bot_job_start", "t-long"]]);
    // As the backend lists it once Bot reads the live jobs again.
    window.__AIJ_BOT_HARNESS__!.jobs = window.__AIJ_BOT_HARNESS__!.jobs!.map((one) => ({ ...one, goal: "Go through every web-app session this week", state: "running", steps: 3, records: 12 }));
    await act(async () => {
      await readJobs();
    });
    const card = await screen.findByTestId("bot-job");
    expect(card.textContent).toContain("Go through every web-app session this week");
    expect(screen.getByTestId("bot-jobs-running").textContent).toBe("1 job running");
    act(() => heard({ run_id: "job-t-long", conversation_id: "c", state: "paused", step: null }));
    expect(screen.getByTestId("bot-job-now").textContent).toBe("Paused while your Mac is busy");
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-job-stop"));
    });
    expect(window.__AIJ_BOT_HARNESS__?.calls?.at(-1)).toEqual(["bot_job_stop", "job-t-long"]);
    act(() => heard({ run_id: "job-t-long", conversation_id: "c", state: "stopped", step: null }));
    expect(screen.queryByTestId("bot-jobs-running")).toBeNull();
  });

  it("No thanks leaves it; an older answer never offers it again", async () => {
    seed("lookup");
    window.__AIJ_BOT__!.turns = [offering()];
    panel();
    fireEvent.click(await screen.findByTestId("bot-job-decline"));
    expect(screen.queryByTestId("bot-job-offer")).toBeNull();
    expect(window.__AIJ_BOT_HARNESS__?.calls ?? []).toEqual([]);
  });
});
