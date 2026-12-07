/**
 * D-178 (amends D-127): "How it continues" shows Move and Copy on every
 * switch, in the same place. Move is the default when it can run; when it
 * can't, it stays shown, disabled, with the reason in plain words and the
 * step that clears it (or why it never runs here), and a failed check
 * says so with Check again. Nothing toggles in and out.
 */
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SwitchFlow } from "./SwitchFlow";
import type { MoveOfferInfo } from "../lib/ipc/switch-move";
import { switchPreflight } from "../lib/ipc/switch-preflight";
import { EXAMPLE_MOVE_OFFER } from "../preview/switch-move";

// A failed read of the offer, when set.
const failing = vi.hoisted(() => ({ now: false }));
vi.mock("../lib/ipc/switch-move", async (original) => {
  const real = await original<typeof import("../lib/ipc/switch-move")>();
  return {
    ...real,
    switchMoveOffer: (...args: Parameters<typeof real.switchMoveOffer>) => (failing.now ? Promise.reject(new Error("the database is busy")) : real.switchMoveOffer(...args)),
  };
});

const OFFER: MoveOfferInfo = EXAMPLE_MOVE_OFFER;

afterEach(() => {
  cleanup();
  failing.now = false;
  delete window.__AIJ_MOVE_OFFER__;
  Object.assign(window, { __AIJ_SWITCH_PREFLIGHT__: undefined });
});

/** The one-click door (the preview's own sample, made one-click). */
beforeEach(async () => {
  Object.assign(window, { __AIJ_SWITCH_PREFLIGHT__: undefined });
  const sample = await switchPreflight("sess-1", "p-1");
  Object.assign(window, { __AIJ_SWITCH_PREFLIGHT__: { ...sample, door: "one-click", wizard_steps: [], wizard_reasons: [], secrets: { ...sample.secrets, asks: false } } });
});

function mount() {
  return render(<SwitchFlow sessionId="sess-1" targetProfileId="p-1" targetLabel="Personal" targetPlaceId={null} onClose={vi.fn()} onSwitched={vi.fn()} />);
}

describe("How it continues: Move and Copy, always both", () => {
  // D-178 (amends D-127): never hidden; where it can't run it says why.
  it("is shown, disabled with its reason, where moving doesn't apply: Copy is picked", async () => {
    window.__AIJ_MOVE_OFFER__ = { ...OFFER, applies: false, members: [], bytes: 0, restarts: [], not_here: "This app can't move a conversation between its accounts, so the other account gets a copy." };
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByRole("radio", { name: /^Copy/ })).toHaveProperty("checked", true);
    expect(view.getByTestId("switch-how").textContent).toContain("so the other account gets a copy.");
  });

  // D-178 (amends D-127): "How" shows both on every switch.
  it("keeps Copy one click away, saying the original stays untouched", async () => {
    window.__AIJ_MOVE_OFFER__ = OFFER;
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-move")).toBeTruthy());
    expect(view.getByTestId("switch-how-copy").closest("label")?.textContent).toContain("Makes a copy on Personal · the original stays on Work, untouched");
    fireEvent.click(view.getByRole("radio", { name: /^Copy/ }));
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    // `switch-move` is Move's own facts screen (what moves, Undo), shown
    // only while Move is the choice; the Move card itself never leaves.
    expect(view.queryByTestId("switch-move")).toBeNull();
    // The choice stays, in the same place, Move still offered.
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", false);
    expect(view.getByTestId("switch-source").textContent).toMatch(/^Makes a copy of /);
  });

  it("shows Move disabled with a plain why-not-here where no move exists, Copy picked", async () => {
    window.__AIJ_MOVE_OFFER__ = { ...OFFER, applies: false, members: [], bytes: 0, not_here: "Moving works only between accounts of the same app. Codex gets a copy." };
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByRole("radio", { name: /^Copy/ })).toHaveProperty("checked", true);
    expect(view.getByTestId("switch-how").textContent).toContain("Moving works only between accounts of the same app. Codex gets a copy.");
    expect(view.getByTestId("switch-how-move").textContent).not.toContain("Recommended");
    // Nothing to check again: this pair never moves.
    expect(view.queryByTestId("switch-how-again")).toBeNull();
    expect(view.getByTestId("switch-source").textContent).toMatch(/^Makes a copy of /);
  });

  it("can't be chosen while something works, says how it clears, and checks again", async () => {
    window.__AIJ_MOVE_OFFER__ = {
      ...OFFER,
      blocks: [{ kind: "user_can_clear", words: "2 sessions are working in Claude app · Work; Move becomes available once they finish" }],
    };
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByRole("radio", { name: /^Copy/ })).toHaveProperty("checked", true);
    expect(view.getByTestId("switch-how-move").textContent).not.toContain("Recommended");
    expect(view.getByTestId("switch-how").textContent).toContain("2 sessions are working in Claude app · Work; Move becomes available once they finish.");
    window.__AIJ_MOVE_OFFER__ = OFFER;
    fireEvent.click(view.getByTestId("switch-how-again"));
    await waitFor(() => expect(view.getByTestId("switch-move")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("checked", true);
  });

  // D-178 (amends D-127; the maintainer's 2026-12-06 sheet: a Copy screen
  // with no Move and no word why). What this setup is missing is said on
  // Move, disabled, in plain words with the step that clears it.
  it("shows Move disabled with what this setup is missing, never hidden", async () => {
    window.__AIJ_MOVE_OFFER__ = {
      ...OFFER,
      members: [],
      bytes: 0,
      blocks: [{ kind: "setup", words: "Moving needs the project's folder in Personal first: open the project there once" }],
    };
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByTestId("switch-how").textContent).toContain("Moving needs the project's folder in Personal first: open the project there once.");
    expect(view.getByTestId("switch-how").textContent).not.toMatch(/\d+\.\d+\.\d+|version|gate/i);
    // Move's card is there, disabled (above); its facts screen isn't.
    expect(view.getByTestId("switch-how-move")).toBeTruthy();
    expect(view.queryByTestId("switch-move")).toBeNull();
    expect(view.getByTestId("switch-how-again")).toBeTruthy();
  });

  it("says a failed check on Move, disabled, with Check again", async () => {
    window.__AIJ_MOVE_OFFER__ = { ...OFFER };
    failing.now = true;
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-confirm")).toBeTruthy());
    await waitFor(() => expect(view.getByTestId("switch-how").textContent).toContain("Couldn't check whether this can move."));
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByRole("radio", { name: /^Copy/ })).toHaveProperty("checked", true);
    failing.now = false;
    fireEvent.click(view.getByTestId("switch-how-again"));
    await waitFor(() => expect(view.getByTestId("switch-move")).toBeTruthy());
  });

  // D-179 / 1h: a format AI Juggler doesn't know yet is the only thing
  // in the way: Move disabled with why, and "Move anyway…" behind an alert
  // that says what isn't checked, the backup and Undo, and the risk.
  it("offers Move anyway over a format it doesn't know, behind an alert", async () => {
    window.__AIJ_MOVE_OFFER__ = {
      ...OFFER,
      anyway: true,
      unverified: ["a folder beside the records AI Juggler doesn't know (sessions.db)"],
      blocks: [{ kind: "drift", words: "the Claude app now keeps its conversations in a way AI Juggler doesn't know yet, so moving waits for an AI Juggler update" }],
    };
    window.__AIJ_MOVE_DONE__ = undefined;
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-how-anyway")).toBeTruthy());
    expect(view.getByRole("radio", { name: /^Move/ })).toHaveProperty("disabled", true);
    expect(view.getByTestId("switch-how").textContent).toContain("doesn't know yet, so moving waits for an AI Juggler update.");
    fireEvent.click(view.getByTestId("switch-how-anyway"));
    const sheet = await view.findByTestId("move-anyway-sheet");
    expect(view.getByTestId("move-anyway-unverified").textContent).toContain("sessions.db");
    expect(view.getByTestId("move-anyway-backup").textContent).toContain("Undo puts them all back exactly");
    expect(view.getByTestId("move-anyway-after").textContent).toContain("may not open on Personal until AI Juggler is updated");
    expect(sheet.textContent).toContain("stops");
    expect(sheet.textContent).toContain("Cancel");
  });

  it("offers no Move anyway when anything else is in the way", async () => {
    window.__AIJ_MOVE_OFFER__ = { ...OFFER, blocks: [{ kind: "setup", words: "a record AI Juggler can't read names this conversation" }] };
    const view = mount();
    await waitFor(() => expect(view.getByTestId("switch-how").textContent).toContain("can't read"));
    expect(view.queryByTestId("switch-how-anyway")).toBeNull();
  });
});
