/**
 * AJ-E3812 vitest — Settings › AI › Models in each state (none installed,
 * one installed, downloading, withdrawn, no list, offline, not enough
 * disk), on the preview's data with the backend mocked: nothing is ever
 * downloaded. Also the maintainer's three fixes: no Attention hints on a
 * model card, memory minimums from the list, and the guide's "What the
 * figures mean" link (D-168: no line on how anything was tested); one
 * filled primary per view; and the
 * clicks (Use it, the second-model approval, Remove, a job's pick).
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { forgetSharedReads } from "../../../lib/shared-read";
import { resetEngineView } from "../../../lib/bot-engine";
import { primariesIn } from "../../../components/primitives";
import { GEMMA, STATES, catalog, jobs, seedModels, type ModelsState } from "../../../preview/ai-models";
import type { OsPromptInfo } from "../../../lib/ipc/os-prompts";
import { ModelsPane } from "./ModelsPane";
import { recommended } from "./models-view";

const INTERNAL = [/\bpacks?\b/i, /harness/i, /gguf/i, /apple_builtin/i, /not_yet/, /beta_off/, /\bundefined\b/, /\bnull\b/, /NaN/];

afterEach(() => {
  cleanup();
  forgetSharedReads();
  resetEngineView();
  for (const key of ["__AIJ_AI_CATALOG__", "__AIJ_AI_MODELS__", "__AIJ_AI_JOBS__", "__AIJ_AI_START__", "__AIJ_AI_ENGINE__", "__AIJ_OPENED__", "__AIJ_OS_PROMPTS__"]) Reflect.deleteProperty(window, key);
});

async function show(state: ModelsState): Promise<HTMLElement> {
  seedModels(structuredClone(state));
  render(<ModelsPane />);
  const pane = await screen.findByTestId("models-screen");
  await waitFor(() => expect(screen.queryByTestId("models-skeleton")).toBeNull());
  await waitFor(() => expect(screen.getByTestId("models-installed")).toBeTruthy());
  return pane;
}

function plain(text: string): void {
  for (const word of INTERNAL) expect(text, `"${word}" on screen`).not.toMatch(word);
}

describe("AJ-E3812 Settings › AI › Models", () => {
  it("none installed: Apple's model recommended with Use it, four listed models, nothing downloaded", async () => {
    const pane = await show(STATES.models!);
    const rec = screen.getByTestId("models-recommended");
    expect(rec.textContent).toContain("Apple's on-device model");
    expect(rec.textContent).toContain("no download, no disk");
    expect(within(rec).getByTestId("models-recommended-action").textContent).toBe("Use it");
    // AJ-E3826: only the Beta jobs this version has (the turn review isn't built yet).
    expect(rec.textContent).toContain("Turns Turn reviews, Bot’s AI, AI summaries in the feed and Bot reports back on. Switch any off again under Each job uses.");
    expect(screen.getAllByTestId("model-card").map((card) => card.dataset.model)).toEqual(["qwen3-1-7b-q8", "granite-4-1-3b-q4km", "nemotron-3-nano-4b-q4km", "gemma-4-e2b-q4-0"]);
    expect(screen.getByTestId("models-total").textContent).toBe("0 GB");
    expect(document.getElementById("settings-ai-installed")?.textContent).toContain("Nothing downloaded yet");
    // D-126: one filled primary in the view.
    expect(primariesIn(pane)).toHaveLength(1);
    plain(pane.textContent ?? "");
  });

  it("AJ-E1548 #7: the lead says what ships", async () => {
    const pane = await show(STATES.models!);
    expect(pane.textContent).not.toContain("Beta reviews");
    const { PAGE } = await import("./models-words");
    // D-157: the jobs on by default are named too.
    expect(PAGE.lead).toMatch(/^AI Juggler's AI writes Bot's answers, feed summaries, turn reviews and Bot reports\./);
  });

  it("fix 2: each card's memory is the list's own minimum (8 GB, Gemma 16 GB), never a flat figure", async () => {
    const state = STATES.models!;
    const bigger = { ...GEMMA, min_memory_gb: 24 };
    await show({ ...state, catalog: catalog(state.catalog.mac!, state.catalog.recommendation!, state.catalog.models.map((m) => (m.id === GEMMA.id ? bigger : m))) });
    const gemma = screen.getAllByTestId("model-card").find((card) => card.dataset.model === GEMMA.id)!;
    expect(within(gemma).getByTestId("model-facts").textContent).toContain("24 GB");
    expect(within(gemma).getByTestId("model-facts").textContent).toContain("24 GBor more");
    const qwen = screen.getAllByTestId("model-card")[0]!;
    expect(within(qwen).getByTestId("model-facts").textContent).toContain("8 GB");
  });

  it("D-168: no line says how the figures were tested; the lead opens What the figures mean", async () => {
    await show(STATES.models!);
    expect(screen.queryByTestId("models-honesty")).toBeNull();
    expect(document.body.textContent).not.toMatch(/tested|sample work|real messages|our tests?/i);
    fireEvent.click(screen.getByRole("button", { name: "What the figures mean" }));
    expect(window.__AIJ_OPENED__).toContainEqual({ kind: "guide", id: "ai-models#what-the-figures-mean" });
  });

  it("Use it turns back on the jobs the model passed that were switched off (D-157)", async () => {
    await show(STATES.models!);
    fireEvent.click(screen.getByTestId("models-recommended-action"));
    await waitFor(() => expect(window.__AIJ_AI_JOBS__?.filter((job) => job.beta_on).map((job) => job.job)).toEqual(["feed", "review", "chat", "digest", "watches"]));
  });

  it("a download recommended where Apple's AI can't run: Download names it, its size and what it needs", async () => {
    await show(STATES.noapple!);
    expect(screen.getByTestId("models-recommended-action").textContent).toBe("Download Qwen3 1.7B · 1.8 GB");
    expect(screen.getByTestId("models-fit").textContent).toContain("48 GB · needs 11.8 GB");
    expect(screen.queryByTestId("models-apple-tip")).toBeNull();
    expect(screen.queryByTestId("engine-setup")).toBeNull();
    expect(screen.queryByTestId("models-jobs")).toBeNull();
  });

  // AJ-E3823: Apple's AI off, unanswered or blocked: the setup guide leads
  // in the Recommended card's place; never a download recommended, and the
  // AI it names isn't listed twice.
  for (const [name, apple] of [
    ["appleoff", "off"],
    ["noanswer", "no_answer"],
    ["blocked", "blocked"],
  ] as const) {
    it(`${name}: the setup guide on top, no download recommended, nothing shown twice`, async () => {
      const pane = await show(STATES[name]!);
      const setup = await screen.findByTestId("engine-setup");
      expect(setup.dataset.place).toBe("models");
      expect(setup.dataset.apple).toBe(apple);
      expect(screen.queryByTestId("models-recommended")).toBeNull();
      expect(screen.queryByTestId("models-nothing")).toBeNull();
      expect(screen.queryByTestId("models-apple-tip")).toBeNull();
      expect(within(setup).getByTestId("setup-download-card").dataset.recommended).toBeUndefined();
      const cards = screen.getAllByTestId("model-card").map((card) => card.dataset.model);
      expect(cards).not.toContain("qwen3-1-7b-q8");
      expect(primariesIn(pane)).toHaveLength(1);
      plain(pane.textContent ?? "");
    });
  }

  it("downloading: progress, the size done, Cancel, how it's checked", async () => {
    await show(STATES.downloading!);
    const box = screen.getByTestId("models-downloading");
    expect(box.textContent).toContain("0.7 GB of 1.8 GB");
    expect(within(box).getByRole("progressbar").getAttribute("value")).toBe("38");
    expect(box.textContent).toContain("Cancel deletes what was downloaded.");
    // One download at a time: every card's Download waits for this one.
    for (const card of screen.getAllByTestId("model-card")) expect(within(card).getByTestId("model-download").hasAttribute("disabled")).toBe(true);
    fireEvent.click(within(box).getByTestId("models-cancel"));
    await waitFor(() => expect(window.__AIJ_AI_MODELS__?.download?.state).toBe("cancelled"));
    await waitFor(() => expect(screen.getByTestId("models-recommended-action").textContent).toBe("Download Qwen3 1.7B · 1.8 GB"));
  });

  it("one installed and in use: Bot's AI leads, and a second model asks for approval every time", async () => {
    await show(STATES.approval!);
    expect(screen.queryByTestId("models-recommended")).toBeNull();
    expect(screen.getByTestId("models-bot").textContent).toContain("Qwen3 1.7B");
    const granite = screen.getAllByTestId("model-card").find((card) => card.dataset.model === "granite-4-1-3b-q4km")!;
    fireEvent.click(within(granite).getByTestId("model-download"));
    const dialog = await screen.findByTestId("models-approval");
    expect(dialog.textContent).toContain("You already have Qwen3 1.7B");
    expect(dialog.textContent).toContain("3.9 GB");
    expect(dialog.textContent).toContain("Stays on this Mac.");
    expect(dialog.textContent).toContain("AI Juggler asks before every extra model.");
    expect(document.activeElement?.textContent).toBe("Not now");
    fireEvent.click(within(dialog).getByTestId("models-approval-download"));
    await waitFor(() => expect(window.__AIJ_AI_MODELS__?.download?.id).toBe("granite-4-1-3b-q4km"));
    expect(screen.queryByTestId("models-approval")).toBeNull();
  });

  it("Not now is remembered", async () => {
    await show(STATES.approval!);
    const granite = screen.getAllByTestId("model-card").find((card) => card.dataset.model === "granite-4-1-3b-q4km")!;
    fireEvent.click(within(granite).getByTestId("model-download"));
    fireEvent.click(await screen.findByTestId("models-approval-not-now"));
    await waitFor(() => expect(window.__AIJ_AI_MODELS__?.declined).toEqual(["granite-4-1-3b-q4km"]));
    // Not now starts nothing: no download, the installed one alone.
    expect(window.__AIJ_AI_MODELS__?.download).toBeNull();
    expect(screen.queryByTestId("models-approval")).toBeNull();
  });

  it("not enough disk: the exact numbers, a way to fix it, Download held on every card", async () => {
    await show(STATES.nodisk!);
    const alert = screen.getByTestId("models-no-disk");
    expect(alert.textContent).toContain("A download needs its 1.8 GB plus 10 GB kept free for your work: 11.8 GB. This Mac has 11.2 GB free, so free up 0.6 GB");
    expect(screen.getByTestId("models-fit").textContent).toContain("What it needs");
    fireEvent.click(within(alert).getByRole("button", { name: "Open Storage settings" }));
    expect(window.__AIJ_OPENED__).toContainEqual({ kind: "system", id: "storage" });
    for (const card of screen.getAllByTestId("model-card")) {
      expect(within(card).getByTestId("model-download").hasAttribute("disabled")).toBe(true);
      expect(card.textContent).toMatch(/Needs \d+(\.\d)? GB free first/);
    }
  });

  it("offline: Apple's model still in use, the list unreachable, the installed one working", async () => {
    await show(STATES.offline!);
    expect(screen.queryByTestId("models-recommended")).toBeNull();
    // Two models can write Bot's answers here: Automatic first, and chosen.
    const automatic = screen.getByTestId("models-bot-choice-automatic");
    expect(automatic.dataset.chosen).toBe("true");
    await waitFor(() => expect(within(automatic).getByTestId("models-bot-state").textContent).toBe("Apple's on-device model · Idle · starts when you ask Bot"));
    expect(screen.getByTestId("models-unread").textContent).toContain("Can't read the list of models");
    expect(screen.queryAllByTestId("model-card")).toHaveLength(0);
    expect(screen.getByTestId("models-installed").textContent).toContain("Qwen3 1.7B");
    expect(document.getElementById("settings-ai-installed")?.textContent).toContain("1 downloaded · works offline");
    expect(screen.queryByTestId("models-withdrawn")).toBeNull();
  });

  it("no list on a Mac with nothing to recommend: says why, with no button", async () => {
    const pane = await show(STATES.nolist!);
    expect(screen.getByTestId("models-nothing").textContent).toContain("Without a model, Bot can't answer; the feed, turn reviews and Bot reports use AI Juggler's own lines.");
    expect(primariesIn(pane)).toHaveLength(0);
    expect(screen.getByTestId("models-unread").textContent).toContain("No model shows until");
  });

  it("withdrawn: kept with its note; Remove says what it frees and that it can't come back", async () => {
    await show(STATES.installed!);
    expect(screen.getByTestId("models-total").textContent).toBe("4.7 GB");
    expect(screen.getByTestId("models-withdrawn").textContent).toBe("We no longer list this model. It keeps working until you remove it.");
    fireEvent.click(screen.getAllByTestId("models-remove")[1]!);
    const confirm = screen.getByTestId("models-remove-confirm");
    expect(confirm.textContent).toContain("Remove Nemotron 3 Nano 4B? Frees 2.8 GB. Bot’s AI goes back to Automatic (Apple's on-device model). You can't download it again: we no longer list it.");
    fireEvent.click(within(confirm).getByTestId("models-remove-confirmed"));
    await waitFor(() => expect(window.__AIJ_AI_MODELS__?.installed.map((m) => m.id)).toEqual(["qwen3-1-7b-q8"]));
  });

  it("a job's picker: Automatic first, then only installed models that passed it, each with its icon (M1)", async () => {
    await show(STATES.installed!);
    fireEvent.click(screen.getByTestId("models-pick-digest"));
    const menu = await screen.findByRole("menu");
    const items = within(menu).getAllByRole("menuitemradio");
    expect(items[0]!.textContent).toMatch(/^Automatic/);
    // D-157: a job on by default calls a passed model "Works", never Beta.
    expect(items.slice(1).map((line) => (line.textContent ?? "").split("Works")[0])).toEqual(["Apple's on-device model"]);
    expect(within(menu).queryByText(/Beta/)).toBeNull();
    for (const item of items) expect(item.querySelector("svg"), `${item.textContent}: its icon`).not.toBeNull();
    // The chosen one's icon is in the field.
    expect(screen.getByTestId("models-pick-digest").querySelector("svg:not(:last-child)")).not.toBeNull();
    await act(async () => fireEvent.click(items[1]!));
    await waitFor(() => expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "digest")?.pick).toBe("apple-on-device"));
  });

  it("paints the last answer at once when opened again", async () => {
    await show(STATES.models!);
    cleanup();
    render(<ModelsPane />);
    expect(screen.getByTestId("models-recommended")).toBeTruthy();
  });
});

/** H42 (the 0.5.4 lab walk): Qwen3 1.7B downloaded, Apple's AI never
 * checked, and every engine's state unknown because nothing was asked. */
function walked(): ModelsState {
  const base = STATES.approval!;
  const unknown = { state: "no_engine", why: "unknown", beta_on: true } as const;
  return {
    catalog: catalog({ ...base.catalog.mac!, apple_ai: "unchecked" }, base.catalog.recommendation!, base.catalog.models),
    models: base.models,
    jobs: jobs({ review: unknown, chat: unknown, feed: unknown, digest: unknown }),
  };
}

/** Bot's AI helper's system-prompt entry: set up (primed) or not. */
function helper(primed: boolean): void {
  const entry: OsPromptInfo = { id: "helper", title: "Start Bot's AI", why: "", system_says: "", click: "", if_declined: "", offered_again: "", needed: true, status: primed ? "asked" : "not_asked", primed, change_later: null, background: "", never_shown: false, dialog: null, dialog_follows: false, places: [] };
  window.__AIJ_OS_PROMPTS__ = [entry];
}

const ROUTED = ["review", "chat", "feed", "digest", "watches"] as const;
const lineOf = (job: string) => screen.getByTestId(`models-job-line-${job}`).textContent;

describe("H42 the jobs before Bot's AI helper is set up", () => {
  it("not set up: every routed job waits for Check this Mac, no picker, and the card offers that check instead of In use", async () => {
    helper(false);
    const pane = await show(walked());
    await waitFor(() => expect(lineOf("review")).toBe("Waiting · Starts once AI Juggler checks this Mac: click Check this Mac above"));
    for (const job of ROUTED) {
      expect(lineOf(job), job).toBe("Waiting · Starts once AI Juggler checks this Mac: click Check this Mac above");
      expect(screen.queryByTestId(`models-pick-${job}`), `${job}: no picker before the check`).toBeNull();
      expect(screen.queryByTestId(`models-beta-${job}`), `${job}: no switch`).toBeNull();
    }
    expect(lineOf("attention")).toBe("On · Works without a model");
    expect(pane.textContent).not.toContain("couldn’t be read");
    const rec = screen.getByTestId("models-recommended");
    expect(rec.textContent).not.toContain("In use");
    expect(within(rec).getByTestId("models-recommended-state").dataset.action).toBe("check");
    expect(within(rec).getByTestId("models-recommended-action").textContent).toBe("Check this Mac");
    expect(rec.textContent).toContain("Downloaded. Its jobs start when you click Check this Mac, which starts a small helper inside AI Juggler. AI Juggler explains first; macOS asks nothing the first time.");
    // The Installed row agrees: nothing runs on it yet.
    expect(screen.getByTestId("models-installed-row").textContent).toContain("not in use");
    expect(primariesIn(pane).map((button) => button.textContent)).toEqual(["Check this Mac"]);
    plain(pane.textContent ?? "");
    // The check goes through the helper's gate, then asks the engines; nothing is downloaded.
    fireEvent.click(within(rec).getByTestId("models-recommended-action"));
    await waitFor(() => expect(within(rec).getByTestId("models-recommended-action").hasAttribute("disabled")).toBe(false));
    expect(window.__AIJ_AI_MODELS__?.download).toBeNull();
  });

  it("set up, but the engine didn't answer: the old words, and the card says Check again, never In use", async () => {
    helper(true);
    const pane = await show(walked());
    await waitFor(() => expect(screen.getByTestId("models-recommended-state").dataset.action).toBe("unread"));
    for (const job of ["review", "chat", "feed", "digest"]) expect(lineOf(job), job).toBe("Off · Its state couldn’t be read");
    expect(lineOf("watches")).toBe("Off · Uses Bot’s AI: turn it on above");
    expect(pane.textContent).not.toContain("Check this Mac above");
    expect(screen.getByTestId("models-recommended").textContent).not.toContain("In use");
    expect(screen.getByTestId("models-recommended-action").textContent).toBe("Check again");
  });

  it("In use only when a job runs on the model; else a quiet Downloaded", () => {
    const state = walked();
    const qwen = state.catalog.models[0]!;
    const ready = state.jobs.map((info) => (info.job === "chat" ? { ...info, state: "ready" as const, why: "recommended" as const, model_id: qwen.id, model_name: qwen.name } : info));
    expect(recommended(state.catalog, state.models, ready)?.action).toBe("in-use");
    expect(recommended(state.catalog, state.models, state.jobs, true)?.action).toBe("check");
    expect(recommended(state.catalog, state.models, state.jobs, false)?.action).toBe("unread");
    const nothingRuns = state.jobs.map((info) => ({ ...info, why: null }));
    expect(recommended(state.catalog, state.models, nothingRuns)?.action).toBe("here");
  });
});
