/**
 * 0.5.5 J23 — an answer is at most three rows: the response; one small
 * status line whose headline holds the most important parts and opens
 * to everything else (a button with aria-expanded, read by its headline,
 * keeping focus); and an action line only when there is something to do.
 * While Bot works, row 2 is the working line, folded into the headline
 * once the answer lands.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import type { BotDetails } from "../../types/generated/BotDetails";
import type { BotSeam } from "../../lib/ipc/bot";
import type { BotScope } from "../../types/generated/BotScope";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import type { BotStepLineInfo } from "../../types/generated/BotStepLineInfo";
import { BOT_NOW, R, STATES } from "../../preview/bot";
import { WORDS } from "../../lib/bot-words";
import { ask, openBot, resetBot } from "../../lib/bot-store";
import { headlineParts, stepWords } from "../../lib/bot-status-words";

let job: AiJobInfo | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => null, useModelsInstalled: () => null, refreshModels: () => undefined }));

const STEPS: BotStepLineInfo[] = [
  { seq: 0, kind: "model", key: "thinking", args: [], count: null, ms: 900 },
  { seq: 1, kind: "tool", key: "read_post", args: ["You answered Login refactor"], count: 1, ms: 20 },
  { seq: 2, kind: "tool", key: "searched", args: ["web-app", "session"], count: 3, ms: 30 },
  { seq: 3, kind: "sub", key: "asked_helper", args: ["the last 3 sessions of web-app"], count: null, ms: 4000 },
  { seq: 4, kind: "answer", key: "answered", args: [], count: null, ms: 0 },
];
const runSteps = vi.fn(async (_run: string) => ({ items: STEPS, next_cursor: null, total: STEPS.length }));
vi.mock("../../lib/ipc/bot", async (actual) => ({ ...(await actual<typeof import("../../lib/ipc/bot")>()), botRunSteps: (run: string) => runSteps(run) }));

const { BotPanelBody } = await import("./BotDock");

const DETAILS: BotDetails = {
  model_name: "Apple's on-device model",
  tokens_in: { n: 3200, estimated: false },
  tokens_out: { n: 142, estimated: false },
  ms: 1800,
  records: 2,
  context: { used: { n: 812, estimated: false }, window: 4096, answer_room: 1000, parts: [] },
  memory: [],
  world: [],
};

function answered(over: Partial<BotTurnInfo> = {}): BotTurnInfo {
  return {
    id: "t-j23", cursor: "t-j23",
    at_ms: BOT_NOW - 60_000,
    question: "What did web change?",
    lang: "en",
    outcome: "answered",
    scope: null,
    rows: [R.loginDone, R.docs],
    total: 2,
    tallies: [],
    unknown: null,
    shortcut: null,
    looked: { reach: "run", scope: null, memories: 0, run: "run-1", steps: 3, records: 16 },
    written: { parts: [{ text: "“Fix the login redirect” finished.", cites: [1] }, { text: "“Draft the settings page” finished too.", cites: [2] }], model_name: "Apple's on-device model", on_this_mac: true },
    memory: null,
    used: [],
    live: true,
    redacted: false,
    flagged: false,
    details: DETAILS,
    ...over,
  };
}

function show(turns: BotTurnInfo[], extra: BotSeam = {}): void {
  window.__AIJ_BOT__ = { turns, ...extra };
  job = STATES.beta!.jobs.find((info) => info.job === "chat") ?? null;
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
}

beforeEach(() => {
  resetBot();
  runSteps.mockClear();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
});

describe("an answer's three rows (J23)", () => {
  it("collapsed: the words, then one status line whose headline holds the most important parts", async () => {
    show([answered()]);
    const answer = await screen.findByTestId("bot-answer");
    // Its headline is its name, the dots read as pauses.
    const toggle = within(answer).getByRole("button", { name: "About this answer: checked, 16 records, 3 steps, 1.8 s" });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    // Nothing else stacks under the words while it is folded.
    for (const gone of ["bot-details", "bot-looked", "bot-search-pointer", "bot-usage", "bot-how-made", "bot-wrong", "bot-cites", "bot-steps"]) expect(screen.queryByTestId(gone)).toBeNull();
    expect(document.getElementById(toggle.getAttribute("aria-controls")!)?.hidden).toBe(true);
    // No subject and something found: two rows, no action line.
    expect(screen.queryByTestId("bot-actions")).toBeNull();
    expect(answer.children).toHaveLength(2);
    expect(runSteps).not.toHaveBeenCalled();
  });

  it("expanded: the model line, Checked against N with its citations, the finished steps, Looked at, the topic, Search, This is wrong, Copy and How this was made; focus stays on the headline", async () => {
    show([answered()], { usage: { answers: 1, tokens_in: { n: 1600, estimated: true }, tokens_out: { n: 100, estimated: true }, latest: DETAILS } });
    const user = userEvent.setup();
    const toggle = await screen.findByTestId("bot-status-toggle");
    toggle.focus();
    await user.keyboard("{Enter}");
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    expect(document.activeElement).toBe(toggle);
    const inside = screen.getByTestId("bot-status-inside");
    expect(document.getElementById(toggle.getAttribute("aria-controls")!)?.contains(inside)).toBe(true);
    // D-172: the model as plain information, no "Written by AI" label.
    expect(screen.getByTestId("bot-model").textContent).toBe("Apple's on-device model · 3.2k in · 142 out · 1.8 s");
    expect(inside.textContent).not.toContain("Written by AI");
    expect(screen.getByTestId("bot-checked").textContent).toContain("Checked against 16 records every name and number; it cites 2");
    expect(within(screen.getByRole("list", { name: "Records it cites" })).getAllByRole("button").map((b) => b.textContent)).toEqual(["Fix the login redirect", "Draft the settings page"]);
    // The run's finished steps, read when opened: what read or delegated.
    expect(runSteps).toHaveBeenCalledWith("run-1");
    const steps = await screen.findByRole("list", { name: "What Bot did" });
    expect(within(steps).getAllByRole("listitem").map((li) => li.textContent)).toEqual([
      "Read the post “You answered Login refactor” · 1 found",
      "Searched for “web-app” in sessions · 3 found",
      "Looked into “the last 3 sessions of web-app” on its own",
    ]);
    expect(screen.getByTestId("bot-looked").textContent).toContain("Looked at 16 records in 3 steps · just now");
    await waitFor(() => expect(screen.getByTestId("bot-topic-tokens").textContent).toBe("This topic ≈ 1.7k est. tokens"));
    expect(screen.getByTestId("bot-search-pointer").textContent).toBe("To find records yourself, use Search (⌘K)");
    expect(screen.getByRole("button", { name: WORDS.wrong })).toBeTruthy();
    expect(screen.getByRole("button", { name: WORDS.copy })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: WORDS.howMade }));
    expect(screen.getByTestId("bot-made").textContent).toContain("Apple's on-device model, on this Mac.");
    // Folds again from the keyboard.
    await user.keyboard("{Enter}");
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByTestId("bot-status-inside")).toBeNull();
  });

  it("with an action row: the record it is about opens, and a session can be watched", async () => {
    const scope: BotScope = { kind: "session", id: R.loginDone.id, name: R.loginDone.title, sessions: [] };
    show([answered({ scope })]);
    const actions = await screen.findByRole("group", { name: "What you can do" });
    expect(within(actions).getAllByRole("button").map((b) => b.textContent)).toEqual(["Open Fix the login redirect", "Watch…"]);
    expect(screen.getByTestId("bot-answer").children).toHaveLength(3);
    fireEvent.click(screen.getByTestId("bot-action-watch"));
    expect(await screen.findByTestId("bot-watch-card")).toBeTruthy();
  });

  it("without an action row: an answer with nothing to do has two rows", async () => {
    show([answered({ looked: { reach: "everything", scope: null, memories: 0 }, details: null })]);
    const answer = await screen.findByTestId("bot-answer");
    expect(within(answer).queryByRole("group")).toBeNull();
    expect(answer.children).toHaveLength(2);
    expect(screen.getByTestId("bot-status-toggle").textContent).toContain("looked at every session, task and pool");
  });

  it("working, then folded: row 2 is the working line while Bot works, and the answer lands folded", async () => {
    show([], { hold: true, answers: { "What did web change?": answered() } });
    let landed: Promise<unknown> = Promise.resolve();
    await act(async () => {
      landed = ask("What did web change?");
      await Promise.resolve();
    });
    const working = screen.getByTestId("bot-working");
    expect(working.textContent).toContain("Working");
    expect(working.textContent).toContain("0 s");
    expect(within(working).getByRole("list", { name: "What Bot is doing" })).toBeTruthy();
    expect(screen.getByTestId("bot-thinking").textContent).toBe(WORDS.thinking);
    expect(screen.queryByTestId("bot-status")).toBeNull();
    await act(async () => {
      window.__AIJ_BOT__?.finish?.();
      await landed;
    });
    expect(screen.queryByTestId("bot-working")).toBeNull();
    expect(screen.getByTestId("bot-status-toggle").getAttribute("aria-expanded")).toBe("false");
  });
});

describe("the status line's words", () => {
  it("a run says its records and steps; a look-up what it looked at; the time when the AI wrote it", () => {
    expect(headlineParts(answered(), BOT_NOW)).toEqual(["16 records", "3 steps", "1.8 s"]);
    expect(headlineParts(answered({ looked: { reach: "accounts", scope: null, memories: 0 } }), BOT_NOW)).toEqual(["looked at every account", "1.8 s"]);
  });

  it("words a step from its key and arguments, never model text", () => {
    expect(stepWords({ seq: 1, kind: "tool", key: "read_turns", args: ["web"], count: 12, ms: 1 })).toBe("Read the turns of “web” · 12 found");
    expect(stepWords({ seq: 1, kind: "tool", key: "read_machine", args: [], count: null, ms: 1 })).toBe("Read how this Mac is doing");
    expect(stepWords({ seq: 1, kind: "note", key: "noted", args: [], count: null, ms: 1 })).toBe("Noted something");
    // 0.5.10 (the 60 s bar): a redraft says so as it starts.
    expect(stepWords({ seq: 1, kind: "note", key: "redrafting", args: [], count: null, ms: 0 })).toBe("Checking the answer and writing it again");
    expect(stepWords({ seq: 1, kind: "tool", key: "something_new", args: [], count: null, ms: 1 })).toBe("Read your records");
    // 0.5.10 (AJ-E3885): what the smart context couldn't read now is said, counted and named.
    expect(stepWords({ seq: 1, kind: "tool", key: "seeded_skipped", args: ["4", "Session “old-branch”", "Pool “night”"], count: null, ms: 1 })).toBe(
      "Left out 4 linked records it couldn’t read now (Session “old-branch”, Pool “night”)",
    );
    expect(stepWords({ seq: 1, kind: "tool", key: "seeded_skipped", args: ["1"], count: null, ms: 1 })).toBe("Left out 1 linked record it couldn’t read now");
  });
});
