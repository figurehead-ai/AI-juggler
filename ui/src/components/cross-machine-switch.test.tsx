/**
 * AJ-E706 / AJ-E708 vitest — cross-machine switching in the UI:
 * destinations name their machine, badge and readiness in words; the
 * wizard lists preconditions before anything runs, needs a confirmed
 * mapping for another path, offers T3 (never silently) when T2 is
 * blocked, asks about secrets for T3, and sends nothing before the final
 * "Switch to <machine>…" click; switch-back previews its one delta turn,
 * and a divergence opens the conflict sheet with "Review later" focused
 * and three described choices.
 */
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RemoteSwitchTargets } from "./RemoteSwitchTargets";
import { CrossMachineSwitchFlow } from "./CrossMachineSwitchFlow";
import { CrossMachineSwitchBack } from "./CrossMachineSwitchBack";
import type { FleetSwitchBackPlanInfo } from "../types/generated/FleetSwitchBackPlanInfo";
import type { RemoteSwitchTargetInfo } from "../types/generated/RemoteSwitchTargetInfo";

const w = () => window as unknown as Record<string, unknown>;
const calls = () => (w().__AIJ_FLEET_CALLS__ as string[] | undefined) ?? [];

const target = (over: Partial<RemoteSwitchTargetInfo> = {}): RemoteSwitchTargetInfo => ({
  machine_id: "machine-studio",
  machine_label: "Studio Mac",
  recipe_id: "rec-desk",
  recipe_name: "Main",
  account_label: "Desktop Max",
  provider: "claude-code",
  mechanism: "transplant",
  readiness: "t2_ready",
  blockers: [],
  fidelity: "F3",
  badge: "Same conversation, another account · Beta",
  validated: false,
  carried: ["Conversation", "Rules"],
  regenerated: [],
  dropped: ["MCP servers"],
  same_path_project: "proj-1",
  projects: [{ project_id: "proj-1", name: "storefront", same_path: true, same_name: true }],
  replay_available: true,
  version_here: "2.1.0",
  version_there: "2.1.0",
  ...over,
});

afterEach(cleanup);
beforeEach(() => {
  delete w().__AIJ_FLEET_CALLS__;
  delete w().__AIJ_FLEET_SWITCH_OUTCOME__;
  delete w().__AIJ_FLEET_SWITCH_BACK_OUTCOMES__;
  delete w().__AIJ_FLEET_DIVERGENCES__;
});

describe("AJ-E706 destinations", () => {
  it("names the machine, the badge and the readiness in words; unavailable rows are disabled", () => {
    render(
      <RemoteSwitchTargets
        targets={[
          target(),
          target({ recipe_id: "rec-2", readiness: "t2_blocked", mechanism: "replay" }),
          target({ recipe_id: "rec-3", readiness: "unavailable", blockers: ["Studio Mac lets this computer view only — switching needs View + control (change it on Studio Mac)."] }),
        ]}
        onPick={() => {}}
      />,
    );
    const rows = document.body.querySelectorAll<HTMLButtonElement>("[data-testid='remote-switch-target']");
    expect(rows).toHaveLength(3);
    expect(document.body.textContent).toContain("On Studio Mac");
    expect(rows[0]!.textContent).toContain("Same conversation, another account · Beta");
    expect(rows[0]!.textContent).not.toMatch(/proven/i);
    expect(rows[0]!.textContent).toContain("Ready — same version, same project path");
    expect(rows[1]!.textContent).toContain("full-story replay offered");
    expect(rows[2]!.disabled).toBe(true);
    expect(rows[2]!.textContent).toContain("view only");
  });
});

describe("AJ-E706 wizard", () => {
  it("T2 at the same path: Target → What's carried → Confirm; nothing is sent before the click", async () => {
    render(<CrossMachineSwitchFlow sessionId="s1" target={target()} onClose={() => {}} />);
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    expect(q("cross-switch-preconditions")!.textContent).toContain("2.1.0 here, 2.1.0 on Studio Mac");
    expect(q("cross-switch-project")).toBeNull();
    fireEvent.click(q("cross-switch-next")!);
    expect(q("switch-carry-stays")!.textContent).toContain("MCP servers");
    // LST-3: the "Goes along" heading says it; no row repeats "It goes to …".
    expect(q("switch-carry-moves")!.textContent).not.toContain("It goes to");
    fireEvent.click(q("cross-switch-next")!);
    // J36 (DLG-11): the button names the target the title names.
    expect(q("cross-switch-title")!.textContent).toBe("Switch to Desktop Max on Studio Mac");
    expect(q("cross-switch-go")!.textContent).toBe("Switch to Desktop Max on Studio Mac");
    expect(calls()).toEqual([]);
    await act(async () => {
      fireEvent.click(q("cross-switch-go")!);
    });
    expect(calls()).toEqual(["switch:machine-studio:rec-desk:transplant:proj-1"]);
    await waitFor(() => expect(q("cross-switch-done")).not.toBeNull());
  });

  it("another path needs a chosen project AND a confirmed mapping before Next", async () => {
    render(
      <CrossMachineSwitchFlow
        sessionId="s1"
        target={target({
          readiness: "needs_mapping",
          same_path_project: null,
          projects: [
            { project_id: "proj-x", name: "other", same_path: false, same_name: false },
            { project_id: "proj-2", name: "storefront", same_path: false, same_name: true },
          ],
        })}
        onClose={() => {}}
      />,
    );
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    fireEvent.click(q("cross-switch-next")!);
    expect(q("cross-switch-project")).not.toBeNull();
    const next = q("cross-switch-next") as HTMLButtonElement;
    expect(next.disabled).toBe(true);
    const options = document.body.querySelectorAll<HTMLElement>("[data-testid='cross-switch-project-option']");
    // The same-name copy is listed first — a suggestion, never pre-picked.
    expect(options[0]!.closest("label")!.textContent).toContain("same name (suggested)");
    expect(options[0]!.querySelector("input")!.checked).toBe(false);
    fireEvent.click(options[0]!);
    expect((q("cross-switch-next") as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(q("cross-switch-confirm-mapping")!);
    expect((q("cross-switch-next") as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(q("cross-switch-next")!);
    fireEvent.click(q("cross-switch-next")!);
    await act(async () => {
      fireEvent.click(q("cross-switch-go")!);
    });
    expect(calls()).toEqual(["switch:machine-studio:rec-desk:transplant:proj-2"]);
  });

  it("blocked T2 offers T3 openly, and T3 asks how secrets are handled", async () => {
    render(
      <CrossMachineSwitchFlow
        sessionId="s1"
        target={target({
          readiness: "t2_blocked",
          mechanism: "replay",
          blockers: ["Claude Code 2.1.0 here, 2.0.9 on Studio Mac — moving the same conversation needs the same version."],
          version_there: "2.0.9",
        })}
        onClose={() => {}}
      />,
    );
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    // 0.5.0: choice cards, their radios inside.
    expect(q("cross-switch-t2")!.querySelector("input")!.disabled).toBe(true);
    expect(q("cross-switch-t3")!.querySelector("input")!.checked).toBe(true);
    expect(q("cross-switch-blockers")!.textContent).toContain("moving the same conversation needs the same version");
    fireEvent.click(q("cross-switch-next")!);
    expect((q("cross-switch-next") as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(q("cross-switch-secrets-strip")!);
    fireEvent.click(q("cross-switch-next")!);
    await act(async () => {
      fireEvent.click(q("cross-switch-go")!);
    });
    expect(calls()).toEqual(["switch:machine-studio:rec-desk:replay:proj-1"]);
  });
});

/**
 * The maintainer's walk of 0.1.8 (2026-10-27), for both switch dialogs:
 * Cancel on every step and a close ×, the buttons in a footer outside the
 * part that scrolls, the same words, Retry after a failure (focused), and
 * Esc held while the push runs.
 */
describe("AJ-E706 the shared switch frame", () => {
  const mount = (over: Partial<RemoteSwitchTargetInfo> = {}, onClose = vi.fn()) => {
    const view = render(<CrossMachineSwitchFlow sessionId="s1" target={target(over)} onClose={onClose} />);
    return { view, onClose, q: (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`) };
  };

  it("has Cancel and × on every step, Back from the second, Next naming its step", () => {
    const { q, onClose } = mount({ same_path_project: null, readiness: "needs_mapping" });
    const body = q("switch-body")!;
    for (let step = 0; step < 4; step += 1) {
      expect(q("cross-switch-cancel")!.textContent).toBe("Cancel");
      expect(q("switch-close")).not.toBeNull();
      expect(q("switch-footer")!.contains(q("cross-switch-cancel"))).toBe(true);
      expect(body.contains(q("cross-switch-cancel"))).toBe(false);
      expect(q("switch-header")!.contains(q("cross-switch-steps"))).toBe(true);
      expect(q("cross-switch-back") === null).toBe(step === 0);
      const next = q("cross-switch-next") as HTMLButtonElement | null;
      // WIZ-3: Next names where it goes.
      if (step < 3) expect(next!.textContent).toBe(`Next: ${["Project", "What's carried", "Confirm"][step]}`);
      if (step === 1) {
        fireEvent.click(q("cross-switch-project-option")!);
        fireEvent.click(q("cross-switch-confirm-mapping")!);
      }
      if (next) fireEvent.click(next);
    }
    expect(q("cross-switch-go")!.textContent).toBe("Switch to Desktop Max on Studio Mac");
    fireEvent.click(q("cross-switch-cancel")!);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("names the tool, never its id", () => {
    mount();
    expect(document.body.textContent).toContain("Claude Code 2.1.0 here");
    expect(document.body.textContent).not.toContain("claude-code");
  });

  it("holds Esc while the push runs, with no ×; Stop sending stops it", async () => {
    w().__AIJ_FLEET_SWITCH_HANG__ = true;
    const { q, onClose } = mount();
    fireEvent.click(q("cross-switch-next")!);
    fireEvent.click(q("cross-switch-next")!);
    await act(async () => {
      fireEvent.click(q("cross-switch-go")!);
    });
    expect(q("cross-switch-pushing")).not.toBeNull();
    expect(q("switch-close")).toBeNull();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).not.toHaveBeenCalled();
    expect(q("cross-switch-holding")!.textContent).toContain("Still sending");
    expect(q("cross-switch-stop")!.textContent).toBe("Stop sending");
    delete w().__AIJ_FLEET_SWITCH_HANG__;
  });

  it("offers Retry after a failure, focused, and Retry sends again", async () => {
    w().__AIJ_FLEET_SWITCH_OUTCOME__ = { accepted: false, reason_code: "launch_failed", message: "The session on Studio Mac didn't start, so nothing moved. Check that Claude Code works on Studio Mac, then try again.", instance_id: null, edge_id: null, divergence: null };
    const { q } = mount();
    fireEvent.click(q("cross-switch-next")!);
    fireEvent.click(q("cross-switch-next")!);
    await act(async () => {
      fireEvent.click(q("cross-switch-go")!);
    });
    await waitFor(() => expect(q("cross-switch-failed")).not.toBeNull());
    expect(q("cross-switch-failed-words")!.textContent).toBe("The session on Studio Mac didn't start, so nothing moved. Check that Claude Code works on Studio Mac, then try again.");
    await waitFor(() => expect(document.activeElement).toBe(q("cross-switch-retry")));
    await act(async () => {
      fireEvent.click(q("cross-switch-retry")!);
    });
    expect(calls().length).toBe(2);
  });
});

const plan: FleetSwitchBackPlanInfo = {
  original_machine_id: "machine-laptop",
  original_machine_label: "Laptop",
  original_account_label: "Work Max",
  away_account_label: "Desktop Max",
  new_turns: 2,
  delta_preview: "While you were away on Desktop Max — 2 new turns",
  blockers: [],
};

describe("AJ-E706 / AJ-E708 switch-back and the conflict sheet", () => {
  it("previews the one delta turn, then a divergence opens the sheet focused on Review later", async () => {
    w().__AIJ_FLEET_SWITCH_BACK_OUTCOMES__ = [
      {
        accepted: false,
        reason_code: "diverged",
        message: "The original moved on",
        instance_id: null,
        edge_id: "e",
        divergence: { turns_since: 1, last_activity_ms: 1_800_000_000_000, summary: "1 new turns" },
      },
    ];
    render(<CrossMachineSwitchBack sessionId="away" plan={plan} onClose={() => {}} />);
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    expect(q("cross-back-delta")!.textContent).toContain("While you were away");
    await act(async () => {
      fireEvent.click(q("cross-back-go")!);
    });
    await waitFor(() => expect(q("conflict-choices")).not.toBeNull());
    expect(document.activeElement).toBe(q("conflict-later"));
    expect(q("conflict-theirs")!.textContent).toContain("1 new turn in the original");
    expect((q("conflict-apply") as HTMLButtonElement).disabled).toBe(true);
    expect(document.body.querySelectorAll("[role='radiogroup'] input[type='radio']")).toHaveLength(3);
    fireEvent.click(q("conflict-keep_both")!);
    await act(async () => {
      fireEvent.click(q("conflict-apply")!);
    });
    expect(calls()).toEqual(["switch-back:away:", "switch-back:away:keep_both"]);
    await waitFor(() => expect(q("cross-back-done")).not.toBeNull());
  });

  it("Keep theirs sends nothing and clears the divergence", async () => {
    w().__AIJ_FLEET_DIVERGENCES__ = [
      {
        session_id: "away",
        machine_id: "machine-laptop",
        machine_label: "Laptop",
        turns_since: 1,
        last_activity_ms: null,
        summary: "1 new turns",
        at_ms: 1,
      },
    ];
    render(
      <CrossMachineSwitchBack
        sessionId="away"
        plan={plan}
        divergence={{ turns_since: 1, last_activity_ms: null, summary: "1 new turns" }}
        onClose={() => {}}
      />,
    );
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    fireEvent.click(q("conflict-keep_theirs")!);
    await act(async () => {
      fireEvent.click(q("conflict-apply")!);
    });
    expect(calls()).toEqual(["keep-theirs:away"]);
    expect(w().__AIJ_FLEET_DIVERGENCES__).toEqual([]);
    await waitFor(() => expect(q("cross-back-done")!.textContent).toContain("Nothing was sent"));
  });
});

/** 0.5.1 F71 (50-cross-switch): switch back and the "both sides moved on"
 * sheet are on the one switch frame: an icon tile and the from → to
 * strip, the update read back as turns (never raw "[user]" lines), times
 * in words, the choices as cards, one primary in the footer. */
describe("0.5.1 F71 switch back on the switch frame", () => {
  const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
  const turnsPlan: FleetSwitchBackPlanInfo = {
    ...plan,
    delta_preview:
      "While you were away on Desktop Max — 2 new turns (12 shared before the switch).\n\n- [user] add the payment form\n- [assistant] payment form added with validation\n\nThe project's files are as they were left on Desktop Max. Pick up from here.",
  };

  it("previews the update as You and Reply turns in the switch frame, never raw role tags", () => {
    render(<CrossMachineSwitchBack sessionId="away" plan={turnsPlan} onClose={() => {}} />);
    expect(q("cross-back-title")!.textContent).toBe("Switch back to Laptop");
    expect(q("cross-back-strip")!.textContent).toContain("This Mac · Desktop Max");
    expect(q("cross-back-strip")!.textContent).toContain("Laptop · Work Max");
    const delta = q("cross-back-delta")!;
    expect(delta.textContent).not.toMatch(/\[user\]|\[assistant\]|switch pack/);
    const turns = [...document.querySelectorAll("[data-testid=cross-back-turn]")].map((t) => [t.getAttribute("data-who"), t.lastElementChild?.textContent]);
    expect(turns).toEqual([
      ["You", "add the payment form"],
      ["Reply", "payment form added with validation"],
    ]);
    expect(document.querySelectorAll("[data-primary]")).toHaveLength(1);
    expect(q("cross-back-go")!.textContent).toBe("Switch back to Laptop");
  });

  it("the sheet says each side in a fact panel, the time in words, the choices as cards", async () => {
    render(<CrossMachineSwitchBack sessionId="away" plan={plan} divergence={{ turns_since: 2, last_activity_ms: Date.now() - 30 * 60_000, summary: "2 new turns" }} onClose={() => {}} />);
    expect(q("cross-back-title")!.textContent).toBe("Both sides moved on");
    const theirs = q("conflict-theirs")!.textContent;
    expect(theirs).toContain("2 new turns in the original, last active 30 min ago");
    expect(theirs).not.toMatch(/\d{1,2}:\d{2}:\d{2}/);
    expect(document.querySelectorAll("[data-testid=conflict-choices] [role=radio], [data-testid=conflict-choices] input[type=radio]")).toHaveLength(3);
    expect(q("conflict-why")!.textContent).toBe("Choose what to keep first.");
    expect(document.querySelectorAll("[data-primary]")).toHaveLength(1);
  });
});
