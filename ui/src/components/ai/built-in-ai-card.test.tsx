/**
 * 0.5.4 B9 (H22) — the announced first check of the Mac's built-in AI:
 * offered once (helper not set up, Apple's AI not checked, never
 * answered), in the coordinator's words; Not now puts it away for good;
 * Turn on primes the helper and checks in one call, switches Bot on where
 * Apple's AI is ready, and says what came of it in place. Qwen is offered,
 * with its size, only where Apple's AI can't run.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { forgetSharedReads } from "../../lib/shared-read";
import { STATES, catalog, seedModels, type ModelsState } from "../../preview/ai-models";
import type { MacInfo } from "../../types/generated/MacInfo";
import { primariesIn } from "../primitives";
import { BuiltInAiHome } from "./BuiltInAiCard";
import { MeetBotStep } from "../setup/MeetBotStep";

const HELPER = (primed: boolean) => ({
  id: "helper", title: "Start Bot's AI", why: "", system_says: "", click: "", if_declined: "", offered_again: "", needed: true,
  status: "not_asked", primed, change_later: null, background: "", never_shown: false, dialog: null, dialog_follows: false, places: [],
});

function withApple(apple: MacInfo["apple_ai"], base: ModelsState = STATES.appleoff!): ModelsState {
  const c = base.catalog;
  return { ...base, catalog: catalog({ ...c.mac!, apple_ai: apple }, c.recommendation!, c.models, c.listed) };
}

function seed(apple: MacInfo["apple_ai"], primed = false): void {
  const state = structuredClone(withApple(apple));
  state.jobs = state.jobs.map((job) => (job.job === "chat" ? { ...job, beta_on: false } : job));
  seedModels(state);
  window.__AIJ_OS_PROMPTS__ = [HELPER(primed)];
}

/** The check answers `apple` from now on (the click's own check). */
function checkFinds(apple: MacInfo["apple_ai"], base?: ModelsState): void {
  window.__AIJ_AI_CATALOG__ = withApple(apple, base).catalog;
}

beforeEach(() => localStorage.clear());
afterEach(() => {
  cleanup();
  forgetSharedReads();
  for (const key of ["__AIJ_AI_CATALOG__", "__AIJ_AI_MODELS__", "__AIJ_AI_JOBS__", "__AIJ_OS_PROMPTS__"]) Reflect.deleteProperty(window, key);
});

describe("0.5.4 B9 — Home's one-time card", () => {
  it("offered on a fresh install, in plain words, Turn on the one primary", async () => {
    seed("unchecked");
    render(<BuiltInAiHome />);
    const card = await screen.findByTestId("built-in-ai-card");
    expect(card.textContent).toContain("Use Apple's on-device model");
    expect(card.textContent).toContain("AI Juggler can use Apple's on-device model, part of macOS, for summaries and Bot. macOS may ask once.");
    expect(primariesIn(card).map((b) => b.textContent)).toEqual(["Turn on"]);
    expect(screen.getByRole("button", { name: "Not now" })).toBeTruthy();
  });

  it("not offered once the helper is set up, once Apple's AI is known, or once answered", async () => {
    seed("unchecked", true);
    const primed = render(<BuiltInAiHome />);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
    primed.unmount();
    forgetSharedReads();

    seed("on");
    const known = render(<BuiltInAiHome />);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
    known.unmount();
    forgetSharedReads();

    seed("unchecked");
    localStorage.setItem("aij.ai.firstCheck", "not-now");
    render(<BuiltInAiHome />);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
  });

  it("Not now puts it away for good", async () => {
    seed("unchecked");
    const first = render(<BuiltInAiHome />);
    fireEvent.click(await screen.findByTestId("built-in-ai-not-now"));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
    expect(localStorage.getItem("aij.ai.firstCheck")).toBe("not-now");
    first.unmount();
    forgetSharedReads();
    render(<BuiltInAiHome />);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
  });

  it("Turn on with Apple's AI ready: checked, Bot switched on, said in place; Done puts it away", async () => {
    seed("unchecked");
    render(<BuiltInAiHome />);
    const turnOn = await screen.findByTestId("built-in-ai-turn-on");
    checkFinds("on");
    fireEvent.click(turnOn);
    // AJ-E3613: while it checks, a still dot (three breaths), never a spinner (nothing loops).
    expect(screen.getByTestId("built-in-ai-checking").querySelector(".animate-spin")).toBeNull();
    expect(screen.getByTestId("checking-mark").className).toContain("dot-live");
    const result = await screen.findByTestId("built-in-ai-result");
    expect(result.dataset.apple).toBe("ready");
    expect(result.textContent).toBe("Turned on: summaries and Bot use Apple's on-device model.");
    expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "chat")?.beta_on).toBe(true);
    expect(localStorage.getItem("aij.ai.firstCheck")).toBe("on");
    fireEvent.click(screen.getByTestId("built-in-ai-done"));
    expect(screen.queryByTestId("built-in-ai-card")).toBeNull();
  });

  it("Turn on where Apple's AI can't run: says so, offers Qwen with its size, switches nothing on", async () => {
    seed("unchecked");
    render(<BuiltInAiHome />);
    const turnOn = await screen.findByTestId("built-in-ai-turn-on");
    checkFinds("unavailable", STATES.noapple);
    fireEvent.click(turnOn);
    const result = await screen.findByTestId("built-in-ai-result");
    expect(result.dataset.apple).toBe("cant_run");
    expect(screen.getByRole("button", { name: "See Qwen3 1.7B (1.8 GB) in Settings › AI" })).toBeTruthy();
    expect(window.__AIJ_AI_JOBS__?.find((job) => job.job === "chat")?.beta_on).toBe(false);
    expect(window.__AIJ_AI_MODELS__?.download).toBeNull();
  });

  it("Turn on with Apple Intelligence off: says how, no download offered", async () => {
    seed("unchecked");
    render(<BuiltInAiHome />);
    const turnOn = await screen.findByTestId("built-in-ai-turn-on");
    checkFinds("off");
    fireEvent.click(turnOn);
    expect((await screen.findByTestId("built-in-ai-result")).dataset.apple).toBe("off");
    expect(screen.getByRole("button", { name: "Open Apple Intelligence settings" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Qwen/u })).toBeNull();
  });
});

describe("0.5.4 B9 — the wizard's Meet Bot step", () => {
  it("leads with the announced check, then the guide says what came of it", async () => {
    seed("unchecked");
    render(<MeetBotStep onSkip={() => undefined} onChosen={() => undefined} />);
    const turnOn = await screen.findByTestId("built-in-ai-turn-on");
    expect(screen.queryByTestId("engine-setup")).toBeNull();
    checkFinds("off");
    fireEvent.click(turnOn);
    await waitFor(() => expect(screen.queryByTestId("built-in-ai-card")).toBeNull());
    expect(await screen.findByTestId("setup-bot-engine")).toBeTruthy();
  });

  it("Not now: the guide shows, with its Skip", async () => {
    seed("unchecked");
    render(<MeetBotStep onSkip={() => undefined} onChosen={() => undefined} />);
    fireEvent.click(await screen.findByTestId("built-in-ai-not-now"));
    expect(await screen.findByTestId("engine-setup")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Skip this step" })).toBeTruthy();
  });
});
