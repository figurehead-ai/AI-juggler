import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SwitchFlow } from "./SwitchFlow";
import type { PreflightInfoData } from "../lib/ipc/switch-preflight";
import type { SetupCheckInfo } from "../lib/ipc/switchSetup";
import { EXAMPLE_DESTINATIONS_DESKTOP } from "../preview/switch-destinations";
import { EXAMPLE_SETUP_NOTES } from "../preview/switch-setup";

/**
 * J36 follow-up (0.5.5 pass 4): every sentence of a switch's confirm names
 * the source and the target the right way round. The source (Alpha) and
 * the target (Beta) are named apart, so a sentence that swaps them, or
 * names the source where the target belongs, fails here: the title, the
 * strip (from → to), "Ready to switch to", what is copied from where,
 * "Set up first" with its summary and the notes' question, and the button.
 */

const SOURCE = "Alpha";
const TARGET = "Beta";
const DESKTOP = { place_id: "place-claude-beta", name: `Claude app · ${TARGET}`, app_id: "claude-app", running: true };

const PREFLIGHT: PreflightInfoData = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: true,
  source_keeps_running: true,
  source_outside: true,
  source_app: "Claude",
  source_title: "Fix the checkout flow",
  source_account: SOURCE,
  experimental_copy: "Beta: the whole session is carried over. The source stays resumable.",
  door: "wizard",
  wizard_steps: ["Target", "What's carried", "Confirm"],
  wizard_reasons: ["This switch is in beta with these tools."],
  usual_account: true,
  carry: { carried: [], regenerated: [], dropped: [] },
  redaction: { global: "strip", override: null, effective: "strip", source: "global", line: "" },
  redaction_items: [],
  carry_items: [{ label: "The whole conversation", hint: "Every message from the start.", how: "moves", kind: "chat" }],
  move_line: "The whole conversation is carried over — all 42 messages.",
  secrets: { asks: false, reader: "Claude Code (Anthropic)" },
  source_tool: "claude-code",
  target_tool: "claude-code",
  destinations: { ...EXAMPLE_DESTINATIONS_DESKTOP, desktop: DESKTOP },
};

/** What the backend answers for this switch: `from` the source's account,
 * `to` the target's (switch_setup::check_impl), lacking only its notes. */
const SETUP: SetupCheckInfo = {
  ...EXAMPLE_SETUP_NOTES,
  from: SOURCE,
  to: TARGET,
  offers: EXAMPLE_SETUP_NOTES.offers.filter((offer) => offer.kind === "memory").map((offer) => ({ ...offer, note: null })),
};

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_SWITCH_PREFLIGHT__");
  Reflect.deleteProperty(window, "__AIJ_SWITCH_SETUP__");
});

async function confirmStep() {
  Object.assign(window, { __AIJ_SWITCH_PREFLIGHT__: PREFLIGHT, __AIJ_SWITCH_SETUP__: SETUP });
  const view = render(<SwitchFlow sessionId="sess-1" targetProfileId="p-beta" targetLabel={TARGET} targetPlaceId="place-claude-beta" onClose={vi.fn()} onSwitched={vi.fn()} />);
  await waitFor(() => expect(view.getByTestId("switch-wizard")).toBeTruthy());
  fireEvent.click(view.getByTestId("switch-continue"), { detail: 1 });
  fireEvent.click(view.getByTestId("switch-continue"), { detail: 1 });
  await waitFor(() => expect(view.getByTestId("switch-step-confirm")).toBeTruthy());
  await waitFor(() => expect(view.getByTestId("switch-notes-question")).toBeTruthy());
  return view;
}

describe("J36 follow-up: a switch's sentences name source and target the right way round", () => {
  it("each sentence names the target where it goes and the source where it comes from", async () => {
    const view = await confirmStep();
    expect(view.getByTestId("switch-title").textContent).toBe(`Switch to ${TARGET}`);
    const strip = view.getByTestId("switch-strip").textContent ?? "";
    expect(strip.indexOf(SOURCE), "the strip reads from → to").toBeLessThan(strip.indexOf(`Claude app · ${TARGET}`));
    expect(view.getByTestId("switch-step-confirm").textContent).toContain(`Ready to switch to ${TARGET}`);
    expect(view.getByTestId("switch-step-confirm").textContent).toContain(`from ${SOURCE}`);
    expect(view.getByTestId("switch-step-confirm").textContent).toContain(`What ${TARGET} doesn't have yet`);
    expect(view.getByTestId("switch-setup-summary").textContent).toBe(`${TARGET} has everything else ${SOURCE} has set up.`);
    expect(view.getByTestId("switch-notes-question").textContent).toBe(`${SOURCE}'s notes for this project (3) aren't on ${TARGET}: copy them?`);
    expect(view.getByTestId("switch-confirm").textContent).toBe(`Switch to ${TARGET}`);
  });

  it("no sentence names the source as where it goes", async () => {
    const view = await confirmStep();
    const text = view.getByTestId("switch-flow").textContent ?? "";
    const reversed = [
      new RegExp(`(?:Switch|switch) to ${SOURCE}\\b`),
      new RegExp(`What ${SOURCE} doesn't have`),
      new RegExp(`${SOURCE} (?:already )?has everything`),
      new RegExp(`(?:aren't|isn't) on ${SOURCE}\\b`),
      new RegExp(`${TARGET}'s notes`),
      new RegExp(`from ${TARGET}\\b`),
    ];
    expect(reversed.filter((pattern) => pattern.test(text)).map(String)).toEqual([]);
  });
});
