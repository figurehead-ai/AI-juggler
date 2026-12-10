/**
 * AJ-E3826 vitest — Settings › AI › Models says what Bot uses and whether
 * it runs: R1 the Bot's AI card (the choice in the accent's soft fill, its
 * live state and today's totals from the engine status, a new choice
 * through the chat job's pick), R2 Recommended only while no model is in
 * use, R3 each job's row in plain words (on, Beta with its switch, off
 * and why; never a bare "Not yet"; D-157: the four on by default with
 * their own switch, never Beta), and the audit's M2 (a job's chip lit
 * while it is on). The preview's data; the backend mocked.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { forgetSharedReads } from "../../../lib/shared-read";
import { detailOf } from "../../../test/fixtures";
import { resetEngineView } from "../../../lib/bot-engine";
import { STATES, engine, jobs, seedModels, type ModelsState } from "../../../preview/ai-models";
import { ModelsPane } from "./ModelsPane";
import { stateLine, todayLine } from "./ModelsBotCard";

const NOW = Date.UTC(2026, 10, 19, 12);

beforeEach(() => {
  vi.spyOn(Date, "now").mockReturnValue(NOW);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  forgetSharedReads();
  resetEngineView();
  for (const key of ["__AIJ_AI_CATALOG__", "__AIJ_AI_MODELS__", "__AIJ_AI_JOBS__", "__AIJ_AI_START__", "__AIJ_AI_ENGINE__", "__AIJ_OPENED__"]) Reflect.deleteProperty(window, key);
});

async function show(state: ModelsState): Promise<HTMLElement> {
  seedModels(structuredClone(state));
  render(<ModelsPane />);
  const pane = await screen.findByTestId("models-screen");
  await waitFor(() => expect(screen.getByTestId("models-installed")).toBeTruthy());
  return pane;
}

const lineOf = (job: string) => screen.getByTestId(`models-job-line-${job}`).textContent;

describe("AJ-E3826 R1: the Bot's AI card", () => {
  it("opens the page once a model is in use: the choice in the accent's soft fill, running, answered 2 min ago, today's totals with the estimate labelled", async () => {
    const pane = await show(STATES.inuse!);
    const card = screen.getByTestId("models-bot");
    // It leads: the page's first section.
    expect(pane.querySelector("section")?.id).toBe("settings-ai-bot");
    const chosen = within(card).getByTestId("models-bot-choice-apple-on-device");
    expect(chosen.dataset.chosen).toBe("true");
    expect(chosen.className).toContain("bg-accent-soft");
    await waitFor(() => expect(within(chosen).getByTestId("models-bot-state").textContent).toBe("Running · answered 2 min ago"));
    expect(within(chosen).getByTestId("models-bot-state").dataset.tone).toBe("live");
    expect(within(card).getByTestId("models-bot-today").textContent).toBe("Today · 12 answers · 8.1k tokens in · ≈ 2.3k est. out");
    // One model here: no Automatic and no radios to choose among.
    expect(within(card).queryByRole("radio")).toBeNull();
  });

  it("AJ-E3819 R2: links to What Bot remembers on Bot's page, holding no list of its own", async () => {
    await show(STATES.inuse!);
    const card = screen.getByTestId("models-bot");
    const line = within(card).getByTestId("models-bot-memories");
    expect(line.textContent).toBe("What Bot remembers · see, edit or forget it in Bot");
    const screens: string[] = [];
    let memories = 0;
    const onScreen = (event: Event) => {
      const detail = detailOf(event);
      if (typeof detail === "object" && detail !== null && "id" in detail && typeof detail.id === "string") screens.push(detail.id);
    };
    const onMemories = () => { memories += 1; };
    window.addEventListener("aij:open-screen", onScreen);
    window.addEventListener("aij:bot-memories", onMemories);
    await act(async () => fireEvent.click(within(line).getByRole("button", { name: "What Bot remembers" })));
    await waitFor(() => expect(memories).toBe(1));
    expect(screens).toEqual(["bot"]);
    window.removeEventListener("aij:open-screen", onScreen);
    window.removeEventListener("aij:bot-memories", onMemories);
  });

  it("failed: why and the fix in one line, the warning's mark, never a fill", async () => {
    await show(STATES.failed!);
    const state = await screen.findByTestId("models-bot-state");
    await waitFor(() => expect(state.textContent).toBe("Not running: Apple's on-device model took too long to answer. Try again, or ask a shorter question."));
    expect(state.dataset.tone).toBe("warn");
    expect(state.querySelector("svg")?.getAttribute("class")).toContain("text-warning");
    expect(screen.getByTestId("models-bot").innerHTML).not.toMatch(/bg-warning/);
  });

  it("several models: Automatic first, the pick chosen, and choosing another writes the chat job's pick", async () => {
    await show(STATES.installed!);
    const radios = within(screen.getByTestId("models-bot")).getAllByRole("radio");
    expect(radios.map((radio) => radio.getAttribute("aria-label"))).toEqual(["Automatic", "Apple's on-device model", "Qwen3 1.7B", "Nemotron 3 Nano 4B"]);
    expect(radios[3]!.matches(":checked")).toBe(true);
    await act(async () => fireEvent.click(radios[2]!));
    await waitFor(() => expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "chat")?.pick).toBe("qwen3-1-7b-q8"));
    await act(async () => fireEvent.click(radios[0]!));
    await waitFor(() => expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "chat")?.pick).toBeNull());
  });

  it("the state and totals in words: idle, starting, answering, off; none today; an estimate always labelled", () => {
    expect(stateLine(null, false, NOW)).toBeNull();
    expect(stateLine(engine({ state: "idle" }), false, NOW)?.words).toBe("Idle · starts when you ask Bot");
    expect(stateLine(engine({ state: "idle", answered_ms: NOW - 3 * 3_600_000 }), false, NOW)?.words).toBe("Idle · answered 3 h ago");
    expect(stateLine(engine({ state: "running" }), false, NOW)?.words).toBe("Running");
    expect(stateLine(engine({ state: "idle" }), true, NOW)?.words).toBe("Starting…");
    expect(stateLine(engine({ state: "answering" }), false, NOW)?.words).toBe("Answering…");
    expect(stateLine(engine({ state: "off" }), false, NOW)?.words).toBe("Off · turn on Bot’s AI under Each job uses");
    expect(todayLine(engine())).toBe("Today · no answers yet");
    expect(todayLine(engine({ today: { answers: 1, tokens_in: { n: 812, estimated: false }, tokens_out: { n: 18, estimated: false } } }))).toBe("Today · 1 answer · 812 tokens in · 18 out");
    expect(todayLine(engine({ today: { answers: 2, tokens_in: { n: 900, estimated: true }, tokens_out: { n: 40, estimated: true } } }))).toBe("Today · 2 answers · ≈ 900 est. tokens in · ≈ 40 est. out");
  });
});

describe("AJ-E3826 R2: Recommended for this Mac only while no model is set up", () => {
  it("nothing in use: Recommended leads with its one primary, no Bot's AI card", async () => {
    await show(STATES.models!);
    expect(screen.getByTestId("models-recommended")).toBeTruthy();
    expect(screen.queryByTestId("models-bot")).toBeNull();
  });

  for (const name of ["inuse", "failed", "approval", "offline", "installed"]) {
    it(`${name}: a model in use, so no Recommended and no "In use" beside it`, async () => {
      const pane = await show(STATES[name]!);
      expect(screen.queryByTestId("models-recommended")).toBeNull();
      expect(pane.textContent).not.toContain("Recommended for this Mac");
      expect(screen.getByTestId("models-bot")).toBeTruthy();
    });
  }
});

/** A state with these jobs switched off by the user (stored off). */
function switchedOff(state: ModelsState, ...off: string[]): ModelsState {
  return { ...state, jobs: state.jobs.map((info) => (off.includes(info.job) ? { ...info, state: info.job === "watches" ? info.state : "beta_off", beta_on: false, model_id: info.job === "watches" ? info.model_id : null, model_name: info.job === "watches" ? info.model_name : null } : info)) };
}

describe("AJ-E3826 R3: each AI job's row says its real state (D-149, D-157)", () => {
  it("0.5.2 G72: the Watches row says its card's state, on and off, never Beta (D-157)", async () => {
    await show(STATES.inuse!);
    expect(lineOf("watches")).toBe("On · Bot asks you to confirm");
    expect(screen.getByTestId("models-job-covers-watches").textContent).toBe("When Bot understood your whole request, it shows a short confirm card instead of the form. Nothing is saved until you confirm.");
    expect(screen.getByTestId("models-beta-watches").getAttribute("aria-checked")).toBe("true");
    expect(screen.getByTestId("models-job-watches").textContent).not.toMatch(/Beta/);
  });

  it("D-157 (amended): every job on by default, with its model, its tests' numbers, its own switch, and no Beta anywhere", async () => {
    await show(STATES.inuse!);
    expect(lineOf("attention")).toBe("On · Works without a model");
    for (const job of ["review", "chat", "feed", "digest"]) {
      expect(lineOf(job)).toBe("On · with Apple's on-device model");
      expect(screen.getByTestId(`models-beta-${job}`).getAttribute("aria-checked"), job).toBe("true");
    }
    // The note is the models section's, as the model the job runs on has it.
    expect(screen.getByTestId("models-job-note-review").textContent).toBe("Usually better than the plain review; about 1 in 7 has a wrong detail.");
    expect(screen.getByTestId("models-job-note-chat").textContent).toBe("Usually better than the plain answer; about 1 in 50 has a wrong detail.");
    expect(screen.getByTestId("models-job-note-feed").textContent).toBe("Often better than the plain line; about 1 line in 5 has something wrong.");
    // Beta is said nowhere on the jobs.
    expect(screen.getByTestId("models-jobs").textContent).not.toMatch(/Beta/);
    for (const toggle of screen.getAllByRole("switch")) expect(toggle.getAttribute("aria-label") ?? "").not.toMatch(/Beta/);
    // The legend says it once: on by default, This is wrong, kept here, switch off here (D-172: no AI tag).
    expect(screen.getByTestId("models-jobs-legend").textContent).toBe(
      "Every job is on by default when a model can do it; switch any off here. If an AI line is wrong, click This is wrong beside it. Your marks stay on this Mac.",
    );
    const lit = (job: string) => screen.getByTestId(`models-job-${job}`).querySelector("[data-on]") !== null;
    expect(["review", "chat", "attention", "feed", "digest", "watches"].filter(lit)).toEqual(["review", "chat", "attention", "feed", "digest", "watches"]);
    // Bot's model is chosen in the card: its row has its switch, no picker.
    expect(screen.queryByTestId("models-pick-chat")).toBeNull();
    // AJ-E3705 Part A: the review covers these tools in their apps too.
    expect(screen.getByTestId("models-job-covers-review").textContent).toBe("For sessions in Claude Code and Codex where AI Juggler can see each turn end (some tools only in their CLI apps). Needs Last messages on in Settings › Desktop apps.");
  });

  it("D-157: a job the user switched off says so, keeps its switch and its tests' numbers; Watches' card off says what Bot does instead", async () => {
    await show(switchedOff(STATES.inuse!, "review", "feed", "watches"));
    expect(lineOf("review")).toBe("Off · You switched it off");
    expect(screen.getByTestId("models-job-note-review").textContent).toBe("Usually better than the plain review; about 1 in 7 has a wrong detail.");
    expect(screen.getByTestId("models-beta-review").getAttribute("aria-checked")).toBe("false");
    expect(lineOf("feed")).toBe("Off · You switched it off");
    expect(lineOf("watches")).toBe("On · Fills in only what it understands, and you save.");
    expect(screen.getByTestId("models-job-covers-watches").textContent).toBe("Off: Bot opens the Watches form for you to fill in and save.");
  });

  it("a switch off writes the job's own switch, one job at a time", async () => {
    await show(STATES.inuse!);
    fireEvent.click(screen.getByTestId("models-beta-feed"));
    await waitFor(() => expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "feed")?.beta_on).toBe(false));
    expect(window.__AIJ_AI_JOBS__?.filter((job) => job.beta_on).map((job) => job.job)).toEqual(["review", "chat", "digest", "watches"]);
  });

  it("Bot's AI switched off: its row says so, with its switch and its numbers", async () => {
    await show(STATES.models!);
    expect(lineOf("chat")).toBe("Off · You switched it off");
    expect(screen.getByTestId("models-job-note-chat").textContent).toBe("Usually better than the plain answer; about 1 in 50 has a wrong detail.");
    expect(screen.getByTestId("models-beta-chat")).toBeTruthy();
    expect(screen.getByTestId("models-job-chat").querySelector("[data-on]")).toBeNull();
  });

  it("D-157: Use it turns back on what was switched off; the cards call a passed job Works, never Beta", async () => {
    await show(STATES.models!);
    const rec = screen.getByTestId("models-recommended");
    expect(rec.textContent).toContain("Turns Turn reviews, Bot’s AI, AI summaries in the feed and Bot reports back on. Switch any off again under Each job uses.");
    const chip = (name: string) => within(rec).getAllByRole("listitem").find((item) => item.textContent?.startsWith(name))?.textContent;
    for (const name of ["Turn reviews", "Bot’s AI", "AI summaries in the feed", "Bot reports"]) expect(chip(name), name).toBe(`${name}·Works`);
    expect(rec.textContent).not.toMatch(/Beta/);
  });

  /** A job this version hasn't built (none today; the turn review was the
   * last, until AJ-E3820) is on no card. */
  const unbuilt = (state: ModelsState): ModelsState => ({ ...state, jobs: state.jobs.map((info) => (info.job === "review" ? { ...info, state: "off", why: "not_built", covers: [] } : info)) });

  it("a job this version doesn't have is on no model card: no Turn reviews beside Use it's promise", async () => {
    await show(unbuilt(STATES.models!));
    const rec = screen.getByTestId("models-recommended");
    expect(rec.textContent).not.toContain("Turn reviews");
    expect(rec.textContent).toContain("Turns Bot’s AI, AI summaries in the feed and Bot reports back on");
    for (const card of screen.getAllByTestId("model-card")) expect(card.textContent).not.toContain("Turn reviews");
  });

  it("the second-model approval names only the jobs this version has", async () => {
    await show(unbuilt(STATES.approval!));
    const granite = screen.getAllByTestId("model-card").find((card) => card.dataset.model === "granite-4-1-3b-q4km")!;
    fireEvent.click(within(granite).getByTestId("model-download"));
    const dialog = await screen.findByTestId("models-approval");
    expect(dialog.textContent).toContain("Covers Bot’s AI and AI summaries in the feed.");
  });

  it("a download's line names what will run on it (D-157)", async () => {
    await show(unbuilt(STATES.noapple!));
    expect(screen.getByTestId("models-recommended").textContent).toContain("Once it's downloaded, Bot’s AI and AI summaries in the feed use it, including any you switched off. Switch them off again under Each job uses.");
  });

  it("a job's why is the notes of the model it runs on: Watches rides Bot's pick", async () => {
    await show(switchedOff(STATES.installed!, "watches"));
    expect(lineOf("chat")).toBe("On · your pick: Nemotron 3 Nano 4B");
    // Nemotron's note (Bot's model), not Apple's (Automatic's).
    expect(lineOf("watches")).toBe("On · Fills in what it understands from your words; you check the form and save.");
    expect(screen.getByTestId("models-job-note-digest").textContent).toBe("Often better than the plain roundup; rarely has a wrong detail.");
  });

  it("never a bare Not yet; a job stopped by an update says so, not 'not built'", async () => {
    const paused = { ...STATES.inuse!, jobs: jobs({ chat: STATES.inuse!.jobs[2], digest: { state: "off", why: null } }) };
    await show(paused);
    expect(lineOf("digest")).toBe("Off · Turned off for now by AI Juggler's online settings");
    const table = screen.getByTestId("models-jobs");
    expect(table.textContent).not.toMatch(/Not yet/);
    for (const row of within(table).getAllByRole("listitem")) expect(row.textContent).toMatch(/· /);
  });
});
