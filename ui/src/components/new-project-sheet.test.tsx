/**
 * AJ-E305 vitest — flow (b): the New project sheet. The preselect
 * rule (last-used → most headroom → first recipe) is pinned as a
 * PURE function; the component test walks the folder step (a tile opens
 * New session on it, 0.5.1 F68) and the no-account inline detour.
 */
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NewProjectSheet, pickRecipe } from "../screens/NewProjectSheet";
import { pickLaunch } from "../lib/launch-pick";
import type * as bridgeModule from "../lib/ipc/quota";
import * as bridgeModuleLaunch from "../lib/ipc/launch";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";

// Dialogs draw in the page body (DialogOverlay): each test starts with an empty one.
afterEach(cleanup);

const recipe = (
  id: string,
  label: string,
  overrides: Partial<LaunchRecipeInfo> = {},
): LaunchRecipeInfo => ({
  id,
  name: "Default",
  account_id: `acc-${id}`,
  account_label: label,
  provider: "claude-code",
  model: null,
  default_cwd: null,
  restart_on_crash: null,
  ...overrides,
});

const project = (root: string, used: string[]): ProjectInfo =>
  ({
    id: root,
    root,
    name: root.split("/").pop() ?? root,
    last_activity_ms: 1000,
    accounts_used: used,
    history_sessions: 2, history_last_used_ms: null, repo: null,
    active_instance: null,
    gone: false,
  }) as unknown as ProjectInfo;

/** An account's display with `left`% of its week left (`null`: not measured). */
const room = (account: string, left: number | null) =>
  ({
    account,
    weekly: left === null ? null : { state: "ok", percentage: 100 - left, resets_at_ms: null, badge: "measured" },
    five_hour: null,
    forecast: { state: "learning", badge: "learning" },
    renewal: { state: "none", label: "", entered_by_user: false },
  }) as unknown as bridgeModule.QuotaDisplayData;

describe("AJ-E305 pickRecipe — the preselect rule (Req.6)", () => {
  it("last-used on the dir wins, most recent use first", () => {
    const rows = [recipe("a", "Work"), recipe("b", "Personal"), recipe("c", "Side")];
    expect(pickRecipe(rows, project("/x", ["Work", "Personal"]), [])).toBe(rows[1]);
    expect(pickRecipe(rows, project("/x", ["Side", "Work"]), [])).toBe(rows[0]);
  });

  it("no history on the dir → the most room, as Home's Runway reads it (the one order by room)", () => {
    const rows = [recipe("a", "Work"), recipe("b", "Personal"), recipe("c", "Side")];
    const quotas = [room("acc-a", 40), room("acc-b", 88), room("acc-c", null)];
    expect(pickRecipe(rows, null, quotas)).toBe(rows[1]);
    expect(pickRecipe(rows, project("/x", []), quotas)).toBe(rows[1]);
  });

  it("F17: a pick of yours out of room gives way to the Suggested one, and says so", () => {
    const rows = [recipe("a", "Work"), recipe("b", "Personal")];
    const quotas = [room("acc-a", 0), room("acc-b", 70)];
    const pick = pickLaunch(rows, project("/x", ["Work"]), quotas);
    expect(pick?.recipe).toBe(rows[1]);
    expect(pick?.why).toBe("suggested");
    expect(pick?.passedOver).toMatchObject({ recipe: rows[0], why: "last-here" });
    // Chosen in the sheet, it's honoured even out of room.
    expect(pickLaunch(rows, project("/x", ["Work"]), quotas, [], "acc-a")?.recipe).toBe(rows[0]);
    // With room, the last one used here stays the pick, the Suggested one offered beside it.
    const roomy = pickLaunch(rows, project("/x", ["Work"]), [room("acc-a", 40), room("acc-b", 90)]);
    expect(roomy?.recipe).toBe(rows[0]);
    expect(roomy?.why).toBe("last-here");
    expect(roomy?.suggested).toBe(rows[1]);
  });

  it("no signal at all → the first recipe (most recent)", () => {
    const rows = [recipe("a", "Work"), recipe("b", "Personal")];
    expect(pickRecipe(rows, null, [])).toBe(rows[0]);
    expect(pickRecipe([], null, [])).toBe(null);
  });
});

describe("AJ-E305 NewProjectSheet — flow (b) in ≤3 clicks", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const accounts = [
    { id: "acc-a", provider: "claude-code", label: "Work", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  ];

  const mountSheet = (extra: { recipes?: LaunchRecipeInfo[]; onClose?: () => void } = {}) => {
    vi.spyOn(bridgeModuleLaunch, "launchRecipesList").mockResolvedValue(extra.recipes ?? [recipe("a", "Work")]);
    const onFolder = vi.fn();
    const mounted = render(
      <NewProjectSheet
        projects={[project("/Users/you/dev-api", ["Work"])]}
        accounts={accounts}
        initialDirectory={null}
        onClose={extra.onClose ?? (() => {})}
        onFolder={onFolder}
        openLoginTerminal={() => {}}
        onAccountsChanged={() => {}}
      />,
    );
    return { ...mounted, onFolder };
  };

  it("0.5.1 F68: on D-142's frame, it chooses only where; a tile opens New session on that folder (New session chooses the App)", async () => {
    const { onFolder } = mountSheet();
    expect(document.body.querySelector("#new-project-title")?.textContent).toBe("New project");
    expect(document.body.querySelector("[data-testid='logo-tile']")).not.toBeNull();
    // No App row, no "quota unknown", no primary mid-body: the App is New session's.
    expect(document.body.textContent).not.toMatch(/quota unknown|Start session/);
    // AJ-E3619 rank 24: one primary, in the foot, naming the folder.
    const tiles = await waitFor(() => {
      const found = document.body.querySelectorAll("[data-testid='project-tiles'] [data-kit='radio-card']");
      expect(found.length).toBeGreaterThan(0);
      return found;
    });
    expect(tiles[0]!.textContent).toContain("Last used with Work");
    // The recent folder is chosen on open; Continue takes it to New session.
    expect(tiles[0]!.querySelector("input")!.checked).toBe(true);
    expect(onFolder).not.toHaveBeenCalled();
    // AJ-E305's funnel: Continue on the folder chosen at open is the pick
    // (open → pick-dir → launch, no gap).
    const steps: string[] = [];
    const log = (event: Event) => event instanceof CustomEvent && steps.push(String(event.detail.step));
    window.addEventListener("aij:funnel", log);
    fireEvent.click(document.body.querySelector("[data-testid='new-project-continue']")!);
    window.removeEventListener("aij:funnel", log);
    await waitFor(() => expect(onFolder).toHaveBeenCalledWith("/Users/you/dev-api"));
    expect(steps).toEqual(["pick-dir"]);
  });

  it("no Account → inline flow (d) detour, and the pending directory survives it (Req.7)", async () => {
    mountSheet({ recipes: [] });
    const tiles = await waitFor(() => {
      const found = document.body.querySelectorAll("[data-testid='project-tiles'] [data-kit='radio-card']");
      expect(found.length).toBeGreaterThan(0);
      return found;
    });
    fireEvent.click(tiles[0]!.querySelector("input")!);
    fireEvent.click(document.body.querySelector("[data-testid='new-project-continue']") ?? tiles[0]!);
    await waitFor(() =>
      expect(document.body.querySelector("[data-testid='no-account-detour']")).not.toBeNull(),
    );
    fireEvent.click(
      Array.from(document.body.querySelectorAll("button")).find((button) =>
        button.textContent?.includes("Add an app"),
      )!,
    );
    // Add account opens INLINE over the sheet (AJ-E1022) — pending dir kept.
    await waitFor(() =>
      expect(document.body.querySelector("[data-testid='first-run'][data-mode='add']")).not.toBeNull(),
    );
    // The folder stays chosen (AJ-E3619 rank 24: its card, no "Starting in" line).
    expect(document.body.querySelector<HTMLInputElement>("[data-testid='project-tiles'] input:checked")?.value).toBe("/Users/you/dev-api");
  });

  it("Escape leaves the detour and keeps the sheet, the folder still chosen (Req.7)", async () => {
    const onClose = vi.fn();
    mountSheet({ recipes: [], onClose });
    const tiles = await waitFor(() => {
      const found = document.body.querySelectorAll("[data-testid='project-tiles'] [data-kit='radio-card']");
      expect(found.length).toBeGreaterThan(0);
      return found;
    });
    fireEvent.click(tiles[0]!.querySelector("input")!);
    fireEvent.click(document.body.querySelector("[data-testid='new-project-continue']") ?? tiles[0]!);
    const add = await waitFor(() => {
      const button = document.body.querySelector("[data-testid='no-account-detour'] button");
      expect(button).not.toBeNull();
      return button!;
    });
    fireEvent.click(add);
    await waitFor(() => expect(document.body.querySelector("[data-testid='first-run'][data-mode='add']")).not.toBeNull());
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(document.body.querySelector("[data-testid='first-run']")).toBeNull());
    expect(onClose).not.toHaveBeenCalled();
    // The folder stays chosen (AJ-E3619 rank 24: its card, no "Starting in" line).
    expect(document.body.querySelector<HTMLInputElement>("[data-testid='project-tiles'] input:checked")?.value).toBe("/Users/you/dev-api");
    // With the detour gone, Escape closes the sheet as before.
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
