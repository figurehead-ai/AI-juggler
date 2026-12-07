import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SwitchFlow } from "./SwitchFlow";
import type { PreflightInfoData } from "../lib/ipc/switch-preflight";
import type { DestinationsInfo } from "../types/generated/DestinationsInfo";
import { EXAMPLE_DESTINATIONS, EXAMPLE_DESTINATIONS_DESKTOP, EXAMPLE_DESTINATIONS_NO_DESKTOP } from "../preview/switch-destinations";
import { parseSourceKey, switchSourceOf } from "../lib/ipc/conversations";
import { switchTarget } from "./switch/SwitchHeader";
import { appShortOf } from "../lib/app-name";

/**
 * Where the switched conversation continues. 0.3.5 had two cards on the
 * last screen (Desktop and CLI); AJ-E213 makes each App a row of its own
 * in the switch list, so the row picked decides it and the last screen
 * only says where (the button naming it), sends it to the switch, and
 * keeps every fold closed at first ("details on demand", 2026-11-02).
 */

const ONECLICK = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: true,
  source_keeps_running: false,
  experimental_copy: "Beta: the whole session is carried over. The source stays resumable.",
  door: "one-click",
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: { carried: [], regenerated: [], dropped: [] },
  redaction: { global: "strip", override: null, effective: "strip", source: "global", line: "" },
  redaction_items: [],
  carry_items: [
    { label: "The whole conversation", hint: "Every message from the start.", how: "moves", kind: "chat" },
    { label: "Project rules", hint: "The rule files.", how: "moves", kind: "rules" },
    { label: "The task list", hint: "From its latest version.", how: "recreated", kind: "tasks" },
  ],
  move_line: "The whole conversation is carried over — all 42 messages.",
  secrets: { asks: false, reader: "Claude Code (Anthropic)" },
  source_tool: "claude-code",
  target_tool: "claude-code",
} as unknown as PreflightInfoData;

const WIZARD = { ...ONECLICK, door: "wizard", wizard_steps: ["Target", "What's carried", "Confirm"], wizard_reasons: ["This switch is in beta with these tools."] } as PreflightInfoData;

/** A session another app (the Claude app) runs. */
const OUTSIDE = { ...ONECLICK, source_keeps_running: true, source_outside: true, source_app: "Claude" } as PreflightInfoData;

type Seams = {
  __AIJ_SWITCH_PREFLIGHT__?: unknown;
  __AIJ_SWITCH_EXECUTE_DESTINATION__?: string[];
  __AIJ_SWITCH_EXECUTE_PLACE__?: (string | null)[];
  __AIJ_SWITCH_EXECUTE_HANG__?: boolean;
  __AIJ_SWITCH_EXECUTE_NOT_SEEN__?: boolean;
};
const seams = () => window as never as Seams;

beforeEach(() => {
  delete seams().__AIJ_SWITCH_EXECUTE_DESTINATION__;
  delete seams().__AIJ_SWITCH_EXECUTE_PLACE__;
  delete seams().__AIJ_SWITCH_EXECUTE_HANG__;
  delete seams().__AIJ_SWITCH_EXECUTE_NOT_SEEN__;
});
afterEach(() => {
  cleanup();
  delete seams().__AIJ_SWITCH_PREFLIGHT__;
  localStorage.clear();
});

/** The switch flow from a row of the list: a desktop App's row carries its
 * place id (`place`), a CLI App's none (AJ-E213). */
function mount(preflight: PreflightInfoData, destinations: DestinationsInfo, onSwitched = vi.fn(), place: string | null = null) {
  seams().__AIJ_SWITCH_PREFLIGHT__ = { ...preflight, destinations };
  return render(<SwitchFlow sessionId="sess-1" targetProfileId="p-1" targetLabel="Personal" targetPlaceId={place} onClose={vi.fn()} onSwitched={onSwitched} />);
}
const PLACE = "place-claude-personal";

async function toConfirm(view: ReturnType<typeof render>) {
  await waitFor(() => expect(view.getByTestId("switch-wizard")).toBeTruthy());
  fireEvent.click(view.getByTestId("switch-continue"), { detail: 1 });
  fireEvent.click(view.getByTestId("switch-continue"), { detail: 1 });
  await waitFor(() => expect(view.getByTestId("switch-step-confirm")).toBeTruthy());
}

describe("AJ-E213 R3: the row picked decides where it continues; the confirm step only says it", () => {
  it("a Claude app profile's row continues in it: one line names it, no choice, and the button names the App the title and the chip name (J36)", async () => {
    const view = mount(OUTSIDE, EXAMPLE_DESTINATIONS_DESKTOP, vi.fn(), PLACE);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    expect(view.queryByRole("radio", { name: /^(Desktop|CLI)/ })).toBeNull();
    expect(view.getByTestId("switch-where-desktop").dataset.destination).toBe("desktop");
    expect(view.getByTestId("switch-where-name").textContent).toBe("Claude app · Personal");
    expect(view.getByTestId("switch-where").textContent).not.toContain("in a terminal");
    expect(view.getByTestId("switch-title").textContent).toBe("Switch to Personal");
    expect(view.getByTestId("switch-strip").textContent).toContain("Claude app · Personal");
    expect(view.getByTestId("switch-confirm").textContent).toBe("Switch to Personal");
    // It isn't open on Personal: one quiet line says AI Juggler opens it.
    expect(view.getByTestId("switch-where-starts").textContent).toBe("AI Juggler starts it as it switches.");
    expect(view.getByTestId("switch-outside").textContent).toBe("The original stays open in Claude app · Work, untouched. The copy continues in Claude app · Personal.");
  });

  it("a CLI App's row continues in a terminal, even where the account has a Claude app profile", async () => {
    const view = mount(OUTSIDE, EXAMPLE_DESTINATIONS_DESKTOP);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    expect(view.queryByRole("radio", { name: /^(Desktop|CLI)/ })).toBeNull();
    expect(view.getByTestId("switch-where-cli").dataset.destination).toBe("cli");
    expect(view.getByTestId("switch-where-name").textContent).toBe("Claude Code in a terminal");
    expect(view.getByTestId("switch-where").textContent).not.toContain("Claude app · Personal");
    expect(view.getByTestId("switch-strip").textContent).toContain("Claude Code CLI · Personal");
    expect(view.getByTestId("switch-confirm").textContent).toBe("Switch to Personal");
    expect(view.queryByTestId("switch-where-starts")).toBeNull();
  });

  it("a desktop row whose App is gone since the list was read says why on its face", async () => {
    const view = mount(ONECLICK, { ...EXAMPLE_DESTINATIONS_NO_DESKTOP, desktop_why_not: "The app you picked isn't on Personal any more: pick again from the list." }, vi.fn(), PLACE);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    expect(view.getByTestId("switch-where-why").textContent).toBe("The app you picked isn't on Personal any more: pick again from the list.");
  });

  it("the wizard's last step says it too, and the Target step says it's checked there", async () => {
    const view = mount(WIZARD, EXAMPLE_DESTINATIONS);
    await waitFor(() => expect(view.getByTestId("switch-step-target")).toBeTruthy());
    expect(view.getByTestId("switch-target-next").textContent).toContain("check where it continues");
    await toConfirm(view);
    expect(view.getByTestId("switch-where-name").textContent).toBe("Claude Code in a terminal");
    expect(view.queryByRole("radio", { name: /^(Desktop|CLI)/ })).toBeNull();
  });

  it("sends the App picked in the list, by its place id, and Desktop (AJ-E2317: two on one account each pickable)", async () => {
    seams().__AIJ_SWITCH_PREFLIGHT__ = { ...ONECLICK, destinations: EXAMPLE_DESTINATIONS };
    const view = render(<SwitchFlow sessionId="sess-1" targetProfileId="p-1" targetLabel="Personal" targetPlaceId="place-team" onClose={vi.fn()} onSwitched={vi.fn()} />);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(seams().__AIJ_SWITCH_EXECUTE_PLACE__).toEqual(["place-team"]));
    expect(seams().__AIJ_SWITCH_EXECUTE_DESTINATION__).toEqual(["desktop"]);
  });

  it("a CLI row sends CLI and no App", async () => {
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(seams().__AIJ_SWITCH_EXECUTE_DESTINATION__).toEqual(["cli"]));
    expect(seams().__AIJ_SWITCH_EXECUTE_PLACE__).toEqual([null]);
  });

  it("ends on Desktop with where it opened and a button to its page (the Claude app's conversation)", async () => {
    const onSwitched = vi.fn();
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS, onSwitched, PLACE);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(view.getByTestId("switch-done")).toBeTruthy());
    expect(view.getByTestId("switch-done-where").textContent).toBe("Opened in Claude app · Personal");
    // No undo window for a conversation the Claude app now holds.
    expect(onSwitched).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("button", { name: "Open its page" }));
    const [key, undo] = onSwitched.mock.calls[0]!;
    expect(key).toMatch(/^conversation:p-1:preview-/);
    expect(undo).toBeNull();
    expect(parseSourceKey(key)).toEqual({ accountId: "p-1", id: key.split(":")[2] });
  });

  it("0.5.1 F69: a copy the app took but didn't show open says Sent, never Opened, and offers Open in that App (Move's check, AJ-E2322)", async () => {
    seams().__AIJ_SWITCH_EXECUTE_NOT_SEEN__ = true;
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS, vi.fn(), PLACE);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(view.getByTestId("switch-done")).toBeTruthy());
    const where = view.getByTestId("switch-done-where");
    expect(where.textContent).toBe("Sent to Claude app · Personal");
    expect(where.getAttribute("data-seen")).toBe("false");
    expect(view.getByTestId("switch-done").textContent).not.toContain("Opened in");
    expect(view.getByTestId("switch-done-not-seen").textContent).toContain("couldn’t see it open there");
    expect(view.getByTestId("switch-done-open").textContent).toBe("Open in Claude app · Personal");
  });

  it("ends on the CLI as before: the new session, with the undo window", async () => {
    const onSwitched = vi.fn();
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS, onSwitched);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(onSwitched).toHaveBeenCalledTimes(1));
    expect(onSwitched.mock.calls[0]![0]).toMatch(/^sess-preview-/);
    expect(onSwitched.mock.calls[0]![1]?.edgeId).toMatch(/^edge-preview-/);
  });

  it("names the desktop app while it opens there", async () => {
    seams().__AIJ_SWITCH_EXECUTE_HANG__ = true;
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS, vi.fn(), PLACE);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    fireEvent.click(view.getByTestId("switch-confirm"));
    await waitFor(() => expect(view.getByTestId("switch-executing").textContent).toContain("Opening it in the Claude app on Personal"));
  });

  it("a backend that predates the destinations continues a CLI row in a terminal", async () => {
    seams().__AIJ_SWITCH_PREFLIGHT__ = { ...ONECLICK, destinations: undefined };
    const view = render(<SwitchFlow sessionId="sess-1" targetProfileId="p-1" targetLabel="Personal" onClose={vi.fn()} onSwitched={vi.fn()} />);
    await waitFor(() => expect(view.getByTestId("switch-where")).toBeTruthy());
    expect(view.getByTestId("switch-where-name").textContent).toBe("Claude Code in a terminal");
    expect(view.getByTestId("switch-confirm").textContent).toBe("Switch to Personal");
  });
});

describe("0.3.5 simple by default, details on demand", () => {
  it("keeps Details and every 'What does this mean?' closed at first, even after Details was opened before", async () => {
    localStorage.setItem("aij.switch.details", "open");
    const view = mount(OUTSIDE, EXAMPLE_DESTINATIONS_DESKTOP);
    await waitFor(() => expect(view.getByTestId("switch-details")).toBeTruthy());
    expect(view.getByTestId("switch-details-toggle").getAttribute("aria-expanded")).toBe("false");
    // Every fold is the app's disclosure, a button (the 0.4.6 rc2 walk P9), each closed.
    const folds = [...view.getByTestId("switch-flow").querySelectorAll("[data-disclosure] > button")];
    expect(folds.length).toBeGreaterThan(1);
    for (const fold of folds) expect(fold.getAttribute("aria-expanded")).toBe("false");
  });

  it("says what goes along in one line that opens to the list, chips neutral with an icon each in its hue", async () => {
    const view = mount(ONECLICK, EXAMPLE_DESTINATIONS);
    await waitFor(() => expect(view.getByTestId("switch-carry-summary")).toBeTruthy());
    const summary = view.getByTestId("switch-carry-summary");
    const fold = within(summary).getByRole("button", { name: "Nothing stays behind · 2 go along · 1 recreated" });
    expect(fold.getAttribute("aria-expanded")).toBe("false");
    expect(within(summary).getByTestId("switch-carry-words").textContent).toBe("Nothing stays behind · 2 go along · 1 recreated");
    const moves = within(summary).getByTestId("switch-carry-moves");
    expect(moves.querySelectorAll("svg").length).toBe(2);
    // AJ-E3614: one neutral tile, the hue on the icon only (never a tint).
    expect(moves.querySelector("span")!.className).toContain("bg-surface-3");
    expect(moves.querySelector("span svg")!.getAttribute("class")).toContain("text-success");
    expect(within(summary).getByTestId("switch-carry-recreated").querySelector("span")!.className).toContain("bg-surface-3");
  });

  it("says what stays behind as a fact, neutral, never amber (COL-4)", async () => {
    const view = mount({ ...ONECLICK, carry_items: [...ONECLICK.carry_items.slice(0, 2), { label: "The task list", hint: "It doesn't go along.", how: "stays", kind: "tasks" }] } as PreflightInfoData, EXAMPLE_DESTINATIONS);
    await waitFor(() => expect(view.getByTestId("switch-carry-summary")).toBeTruthy());
    expect(view.getByTestId("switch-carry-words").textContent).toBe("2 go along · 1 stays behind");
    const stays = view.getByTestId("switch-carry-stays");
    expect(stays.querySelector("span")!.className).toContain("bg-surface-3");
    // The group's heading says it once, with its count (LST-3), no tag per row.
    expect(view.getByTestId("switch-carry-dropped").querySelector("h4")!.textContent).toBe("Stays behind · 1");
    expect(stays.textContent).not.toContain("Stays behind");
  });

  // 0.5.0 (WIZ-1, D-126: progress is the accent's): the current step's dot
  // filled in the accent and its name semibold, the done ones ticked on
  // the accent's tint.
  it("marks the steps: done ticked on the accent's tint, the current one in the accent", async () => {
    const view = mount(WIZARD, EXAMPLE_DESTINATIONS);
    await toConfirm(view);
    const marks = view.getByTestId("switch-steps").querySelectorAll("li");
    expect(marks[0]!.dataset.done).toBe("true");
    expect(marks[0]!.querySelector("span[aria-hidden]")!.className).toContain("bg-accent-soft");
    expect(marks[0]!.querySelector("svg")).toBeTruthy();
    expect(marks[2]!.getAttribute("aria-current")).toBe("step");
    expect(marks[2]!.querySelector("span[aria-hidden]:not(.h-px)")!.className).toContain("bg-accent-fill");
    expect(marks[2]!.lastElementChild!.className).toContain("font-semibold");
  });
});

describe("0.3.5 never 'here in AI Juggler'", () => {
  // A word of its own ("Where in AI Juggler's code", a crash report's field, is fine).
  const PHRASE = /\bhere in AI Juggler/i;

  it("on no switch screen, from the first step to done, for a session another app runs and one AI Juggler runs", async () => {
    for (const preflight of [{ ...WIZARD, source_outside: true, source_app: "Claude", source_keeps_running: true }, WIZARD] as PreflightInfoData[]) {
      const view = mount(preflight, EXAMPLE_DESTINATIONS_DESKTOP);
      await waitFor(() => expect(view.getByTestId("switch-wizard")).toBeTruthy());
      for (const _ of preflight.wizard_steps) {
        expect(view.getByTestId("switch-flow").textContent).not.toMatch(PHRASE);
        const next = view.queryByTestId("switch-continue");
        if (next) fireEvent.click(next, { detail: 1 });
      }
      for (const fold of view.getByTestId("switch-flow").querySelectorAll<HTMLButtonElement>("[data-disclosure] > button[aria-expanded='false']")) fireEvent.click(fold);
      expect(view.getByTestId("switch-flow").textContent).not.toMatch(PHRASE);
      fireEvent.click(view.getByTestId("switch-confirm"), { detail: 1 });
      await waitFor(() => expect(view.getByTestId("switch-done")).toBeTruthy());
      expect(view.getByTestId("switch-flow").textContent).not.toMatch(PHRASE);
      cleanup();
    }
  });

  it("in no source file the app ships", () => {
    const sources = import.meta.glob("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    const hits = Object.entries(sources)
      .filter(([path]) => !/\.test\.tsx?$/.test(path))
      .filter(([, text]) => PHRASE.test(text))
      .map(([path]) => path);
    expect(hits).toEqual([]);
  });

  it("reads a conversation's key back as switchSourceOf writes it", () => {
    const key = switchSourceOf({ session_id: null, account_id: "claude-east", id: "abc:def" });
    expect(parseSourceKey(key)).toEqual({ accountId: "claude-east", id: "abc:def" });
    expect(parseSourceKey("sess-1")).toBeNull();
  });
});

// J36 (0.5.5, DESIGN-SYSTEM DLG-11): the title said "Switch to Personal"
// while the button said "Switch to CLI" (both sides CLI), and a profile's
// row said Work Max in the title and Claude app · Personal on the chip.
describe("J36 the title, the chip and the button name one target", () => {
  it("names the App once: its full name on the chip, its short name in the title and on the button", () => {
    const cli = { target_tool: "claude-code", destinations: EXAMPLE_DESTINATIONS };
    expect(switchTarget(cli, "Personal", "cli")).toEqual({ app: "Claude Code CLI · Personal", name: "Personal" });
    const desktop = { target_tool: "claude-code", destinations: { ...EXAMPLE_DESTINATIONS_DESKTOP, desktop: { ...EXAMPLE_DESTINATIONS_DESKTOP.desktop!, name: "Claude app · b-lab" } } };
    expect(switchTarget(desktop, "Personal", "desktop")).toEqual({ app: "Claude app · b-lab", name: "b-lab" });
    // Move names the App its offer restarts.
    expect(switchTarget(cli, "Personal", "cli", "Claude app · Personal")).toEqual({ app: "Claude app · Personal", name: "Personal" });
    // Before the check answers: the target alone.
    expect(switchTarget(null, "Personal", "cli")).toEqual({ app: "Personal", name: "Personal" });
    expect(appShortOf("ChatGPT")).toBe("ChatGPT");
    expect(appShortOf("Codex · ~/.codex")).toBe("~/.codex");
  });

  it("a profile named apart from its account: every place says that App, never Desktop or CLI", async () => {
    const view = mount(WIZARD, { ...EXAMPLE_DESTINATIONS_DESKTOP, desktop: { ...EXAMPLE_DESTINATIONS_DESKTOP.desktop!, name: "Claude app · b-lab" } }, vi.fn(), PLACE);
    await toConfirm(view);
    expect(view.getByTestId("switch-title").textContent).toBe("Switch to b-lab");
    expect(view.getByTestId("switch-strip").textContent).toContain("Claude app · b-lab");
    expect(view.getByTestId("switch-step-confirm").textContent).toContain("Ready to switch to b-lab");
    expect(view.getByTestId("switch-confirm").textContent).toBe("Switch to b-lab");
    // The dialog is named by its title (DLG-7).
    expect(view.getByRole("dialog").getAttribute("aria-label")).toBe("Switch to b-lab");
  });

  it("each confirm's button names the target its title names", async () => {
    for (const [destinations, place] of [[EXAMPLE_DESTINATIONS, null], [EXAMPLE_DESTINATIONS_DESKTOP, PLACE], [EXAMPLE_DESTINATIONS_NO_DESKTOP, null]] as const) {
      const view = mount(ONECLICK, destinations, vi.fn(), place);
      await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
      const title = view.getByTestId("switch-title").textContent ?? "";
      expect(title).toMatch(/^Switch to /);
      expect(view.getByTestId("switch-confirm").textContent).toBe(title);
      expect(view.getByTestId("switch-strip").textContent).toContain(title.replace(/^Switch to /, ""));
      cleanup();
    }
  });
});
