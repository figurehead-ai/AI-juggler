/**
 * The 0.2 walk, F1/F12/F17 — the switch and New session rank by room as
 * Home does, mark the same account Suggested, and never offer an account
 * out of room as if it had some: it's listed last, says until when and
 * what picking it does, and the switch's last button reads "Switch
 * anyway". "What's carried" and Confirm agree on what the other account
 * has (one source: the set-up check).
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { focusHandover } from "../lib/handover-focus";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as bridge from "../lib/ipc/switch-targets";
import * as bridgeLaunchRecipeInfo from "../types/generated/LaunchRecipeInfo";
import * as setup from "../lib/ipc/switchSetup";
import * as subscriptions from "../lib/subscriptions";
import * as data from "../pages/session/data";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { PreflightInfoData } from "../lib/ipc/switch-preflight";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import type { SwitchTargetData } from "../lib/ipc/switch-targets";
import type { SetupCheckInfo } from "../lib/ipc/switchSetup";
import { accountAdvice } from "./HomeRunway";
import { rankByRoom } from "../lib/room";
import { rankTargets } from "../lib/room-targets";
import { ContinueOn } from "../pages/session/ContinueOn";
import { fromInstance } from "../pages/session/model";
import { SwitchFlow } from "./SwitchFlow";
import { CarryList, withSetup } from "./switch/CarryList";
import { appGroups, appsByRoom, appWhyWords, chooseApp } from "../lib/new-session-choice";
import { resetToasts } from "./Toast";

// A week ahead of the clock the test runs at: a reading whose reset has
// passed is history, never out (F-rc3c-1), so a fixed date ran out.
const RESET = Date.now() + 7 * 86_400_000;

/** A profile's display with `left`% of its week left (`null`: not measured). */
const display = (account: string, left: number | null): QuotaDisplayData =>
  ({
    account,
    weekly: left === null ? null : { state: left === 0 ? "exhausted" : "ok", percentage: 100 - left, resets_at_ms: RESET, badge: "measured" },
    five_hour: null,
    forecast: { state: "learning", badge: "learning" },
    renewal: { state: "none", label: "", entered_by_user: false },
  }) as unknown as QuotaDisplayData;

const profile = (id: string, label: string): AccountInfo => ({ id, label, login_state: "logged_in", provider: "claude-code" }) as unknown as AccountInfo;

const target = (account_id: string, account_label: string, extra: Partial<SwitchTargetData> = {}): SwitchTargetData => ({
  recipe_id: `r-${account_id}`,
  provider: "claude-code",
  account_id,
  account_label,
  badge: "Same conversation, another account · Beta",
  validated: false,
  cross_provider: false,
  drops: [],
  score: null,
  filtered_reason: null,
  top_factors: [],
  factors: [],
  confidence: "Measured",
  tte_min: null,
  suggested: false,
  ...extra,
});

// The walk's case: 75, 98, 76, 66, 0 and 91 % left, in the order added.
const LEFT: Record<string, number> = { a: 75, b: 98, c: 76, d: 66, f: 0, g: 91 };
const DISPLAYS = Object.entries(LEFT).map(([id, left]) => display(id, left));
const TARGETS = Object.keys(LEFT).map((id) => target(id, `Account ${id.toUpperCase()}`));

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  resetToasts();
});

describe("F1 one order by room", () => {
  it("ranks most room first, unmeasured before low, out of room last, and suggests only one with room", () => {
    const ranked = rankByRoom([["low", 10], ["out", 0], ["none", null], ["most", 90], ["some", 40]] as const, ([, left]) => left);
    expect(ranked.map((row) => row.item[0])).toEqual(["most", "some", "none", "low", "out"]);
    expect(ranked.filter((row) => row.suggested).map((row) => row.item[0])).toEqual(["most"]);
    // Nothing over 25% left: nothing suggested.
    expect(rankByRoom([10, 0, null], (left) => left).some((row) => row.suggested)).toBe(false);
  });

  it("the switch suggests the account Home calls Best for new work", () => {
    const profiles = Object.keys(LEFT).map((id) => profile(id, `Account ${id.toUpperCase()}`));
    const home = accountAdvice(profiles, null, DISPLAYS, []);
    expect(home.words).toBe("Best for new work: Account B, 98% left.");
    const ranked = rankTargets(TARGETS, null, DISPLAYS, "src");
    expect(ranked.map((row) => row.room.left)).toEqual([98, 91, 76, 75, 66, 0]);
    expect(ranked.find((row) => row.suggested)?.account_label).toBe("Account B");
    expect(ranked.at(-1)?.room.kind).toBe("out");
  });
});

describe("0.3.4 a switch: same tool first, never a target it would refuse", () => {
  it("suggests the same tool while one has room, ahead of another tool with more", () => {
    const codex = target("x", "Codex", { provider: "codex", cross_provider: true });
    const low = target("l", "Low", {});
    const ranked = rankTargets([codex, target("d", "Default"), low], null, [display("x", 100), display("d", 98), display("l", 20)], "src");
    expect(ranked.map((row) => row.account_label)).toEqual(["Default", "Codex", "Low"]);
    expect(ranked.find((row) => row.suggested)?.account_label).toBe("Default");
    // None of the same tool has room: the other tool's room wins.
    const only = rankTargets([codex, low], null, [display("x", 100), display("l", 20)], "src");
    expect(only.find((row) => row.suggested)?.account_label).toBe("Codex");
  });

  it("a target whose setup isn't done is held back, never Suggested, with a way to finish it", async () => {
    const words = "Claude Code hasn't done its first-run setup in a terminal on this account. Sessions in the Claude app don't do it, and a sign-in change asks again. Start a session on it once here and answer its setup questions, then switch.";
    vi.spyOn(setup, "switchSetupCheck").mockResolvedValue({ from: "Work", to: "x", already_there: 0, offers: [] });
    vi.spyOn(bridge, "switchTargets").mockResolvedValue([target("p", "acme-max", { filtered_reason: words, held_back: "set_up" }), target("d", "Default")]);
    const asked = vi.fn();
    window.addEventListener("aij:new-session", asked);
    const model = fromInstance({ id: "s-1", provider: "claude-code", account_id: "src", account_label: "Source", conversation_id: "c", status: "running", cwd: "/w" } as unknown as InstanceInfo);
    render(<ContinueOn model={model} accounts={[]} displays={[display("p", 62), display("d", 30)]} onPick={vi.fn()} />);
    await waitFor(() => expect(screen.getAllByTestId("continue-target").length).toBe(2));
    const [first, second] = screen.getAllByTestId("continue-target") as HTMLButtonElement[];
    expect(first!.textContent).toContain("Default");
    expect(first!.textContent).toContain("Recommended");
    expect(second!.disabled).toBe(true);
    expect(screen.getByText(words)).toBeTruthy();
    fireEvent.click(screen.getByTestId("continue-set-up"));
    expect((asked.mock.calls[0]![0] as CustomEvent).detail).toEqual({ accountId: "p" });
    window.removeEventListener("aij:new-session", asked);
  });
});

describe("F1 Continue on another account", () => {
  beforeEach(() => {
    vi.spyOn(setup, "switchSetupCheck").mockResolvedValue({ from: "Work", to: "x", already_there: 0, offers: [] });
    vi.spyOn(bridge, "switchTargets").mockResolvedValue(TARGETS);
  });

  it("lists by room, marks the best Suggested and keeps the account out of room, last, saying why", async () => {
    const model = fromInstance({ id: "s-1", provider: "claude-code", account_id: "src", account_label: "Source", conversation_id: "c", status: "running", cwd: "/w" } as unknown as InstanceInfo);
    render(<ContinueOn model={model} accounts={[]} displays={DISPLAYS} onPick={vi.fn()} />);
    await waitFor(() => expect(screen.getAllByTestId("continue-target").length).toBe(6));
    const names = screen.getAllByTestId("continue-target").map((row) => row.textContent);
    expect(names[0]).toContain("Account B");
    expect(names[0]).toContain("Recommended");
    expect(screen.getAllByTestId("suggested-mark")).toHaveLength(1);
    const last = screen.getAllByTestId("continue-account").at(-1)!;
    expect(last.dataset.room).toBe("out");
    expect(within(last).getByTestId("continue-room").textContent).toMatch(/Out of room until .+You can still pick it, but the conversation stops at Account F's limit straight away/);
    // Not hidden, not greyed: the user may still pick it.
    expect((within(last).getByTestId("continue-target") as HTMLButtonElement).disabled).toBe(false);
  });

  it("F8, 0.3.2: ⌘⇧H opens the list in a dialog; while it loads the dialog holds the keyboard, then the Suggested one takes it", async () => {
    let resolve!: (rows: SwitchTargetData[]) => void;
    vi.mocked(bridge.switchTargets).mockReturnValue(new Promise((done) => (resolve = done)));
    const model = fromInstance({ id: "s-1", provider: "claude-code", account_id: "src", account_label: "Source", conversation_id: "c", status: "running", cwd: "/w" } as unknown as InstanceInfo);
    render(<ContinueOn model={model} accounts={[]} displays={DISPLAYS} onPick={vi.fn()} />);
    act(() => void focusHandover());
    expect(document.activeElement?.getAttribute("data-testid")).toBe("continue-dialog");
    expect(screen.getByTestId("continue-in-dialog").textContent).toContain("dialog");
    await act(async () => resolve(TARGETS));
    await waitFor(() => expect(document.activeElement?.getAttribute("data-suggested")).toBe("true"));
    expect(document.activeElement?.textContent).toContain("Account B");
    expect(screen.getByTestId("continue-dialog").contains(document.activeElement)).toBe(true);
    // Esc closes it, nothing picked; the list is back on the page.
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByTestId("continue-dialog")).toBeNull();
    expect(screen.getAllByTestId("continue-target").length).toBeGreaterThan(0);
  });

  it("0.3.2: picking an account in the dialog closes it and opens the switch screen", async () => {
    vi.mocked(bridge.switchTargets).mockResolvedValue(TARGETS);
    const onPick = vi.fn();
    const model = fromInstance({ id: "s-1", provider: "claude-code", account_id: "src", account_label: "Source", conversation_id: "c", status: "running", cwd: "/w" } as unknown as InstanceInfo);
    render(<ContinueOn model={model} accounts={[]} displays={DISPLAYS} onPick={onPick} />);
    act(() => void focusHandover());
    const dialog = await screen.findByTestId("continue-dialog");
    const best = await waitFor(() => {
      const button = dialog.querySelector<HTMLButtonElement>("[data-suggested='true']");
      expect(button).not.toBeNull();
      return button!;
    });
    fireEvent.click(best);
    expect(onPick).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId("continue-dialog")).toBeNull();
  });
});

const ONECLICK = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: false,
  source_keeps_running: false,
  source_outside: false,
  experimental_copy: "Continues with the full conversation.",
  door: "one-click",
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: false,
  carry: { carried: [], regenerated: [], dropped: [] },
  redaction: { global: "strip", override: null, effective: "strip", source: "global", line: "" },
  redaction_items: [],
  carry_items: [
    { label: "The whole conversation", hint: "Every message.", how: "moves", kind: "chat" },
    { label: "Connected tools (MCP servers)", hint: "The servers.", how: "moves", kind: "mcp" },
  ],
  move_line: "The whole conversation is carried over — all 31,009 messages.",
  secrets: { asks: false, reader: "Claude Code (Anthropic)" },
  source_tool: "claude-code",
  target_tool: "claude-code",
  target_account: "f",
} as unknown as PreflightInfoData;

describe("F1 the switch dialog says the target's room", () => {
  beforeEach(() => {
    vi.spyOn(data, "useRunways").mockReturnValue(DISPLAYS);
    vi.spyOn(subscriptions, "useSubscriptions").mockReturnValue(null);
  });
  afterEach(() => {
    delete (window as never as { __AIJ_SWITCH_PREFLIGHT__?: unknown }).__AIJ_SWITCH_PREFLIGHT__;
  });
  const open = (preflight: PreflightInfoData) => {
    (window as never as { __AIJ_SWITCH_PREFLIGHT__?: unknown }).__AIJ_SWITCH_PREFLIGHT__ = preflight;
    return render(<SwitchFlow sessionId="s-1" targetProfileId="r-f" targetLabel="Account F" onClose={vi.fn()} onSwitched={vi.fn()} />);
  };

  it("an account out of room: Confirm says so, explained, never 'Nothing needs you', and the button is Switch to Account F anyway", async () => {
    open(ONECLICK);
    const room = await screen.findByTestId("switch-room");
    expect(room.dataset.room).toBe("out");
    expect(room.textContent).toMatch(/Account F: Out of room until/);
    expect(room.textContent).toContain("stops at Account F's limit straight away");
    expect(within(room).getByTestId("switch-room-explain").textContent).toContain("What does this mean?");
    expect(screen.getByTestId("switch-summary-room").textContent).toBe("Account F is out of room: see above before you switch.");
    // 0.3.5: nothing needing you says nothing (no "Nothing needs you" beside the warning).
    expect(screen.getByTestId("switch-step-confirm").textContent).not.toContain("Nothing needs you");
    expect(screen.getByTestId("switch-confirm").textContent).toBe("Switch to Account F anyway");
  });

  it("D-62: the room is the Account's, so the warning names the Account; the target stays the App", async () => {
    vi.mocked(subscriptions.useSubscriptions).mockReturnValue([
      {
        key: "k-f", account_id: "acct:anthropic:f", name: null, display_name: "Claude Max 20x", tool: "claude-code", state: "signed_in",
        email: null, organisation: null, reason: null, plan: "max-20x", renewal_date: null, fee_usd: null, differs: [], choices: [],
        profiles: [{ id: "f", label: "Account F", folder: "~/.claude-f", plan: null, renewal_date: null, fee_usd: null }],
      },
    ]);
    open(ONECLICK);
    const room = await screen.findByTestId("switch-room");
    expect(room.textContent).toMatch(/Claude Max 20x: Out of room until/);
    expect(room.textContent).toContain("stops at Claude Max 20x's limit straight away");
    expect(screen.getByTestId("switch-summary-room").textContent).toBe("Claude Max 20x is out of room: see above before you switch.");
    expect(screen.getByTestId("switch-step-confirm").textContent).toContain("Ready to switch to Account F");
  });

  it("an account with room: its room in words on the Target step, and Switch to Account F", async () => {
    open({ ...ONECLICK, door: "wizard", wizard_steps: ["Target", "Confirm"], target_account: "b" } as PreflightInfoData);
    const room = await screen.findByTestId("switch-room");
    // 0.5.0: a fact row of the Target step's panel, "Room" its label.
    expect(room.textContent).toBe("RoomAccount F: 98% left this week · Week resets " + room.textContent!.split("Week resets ")[1]);
    expect(screen.getByTestId("switch-step-target").textContent).toContain("Nothing changes until the last step, where you check where it continues and switch.");
    // deep/11 §9, 0.5.1 F75: each step starts the keyboard on its first
    // control (its choice, else its primary), never × (⏎ closed it) nor a
    // heading (a ring round words that aren't a control).
    const inBody = () => {
      const at = document.activeElement;
      return Boolean(at?.closest("[data-testid=switch-body], [data-testid=switch-footer]")) && at?.getAttribute("data-testid") !== "switch-close" && !/^H[1-6]$/.test(at?.tagName ?? "");
    };
    await waitFor(() => expect(inBody()).toBe(true));
    fireEvent.click(screen.getByTestId("switch-continue"));
    await waitFor(() => expect(screen.getByTestId("switch-step-confirm")).toBeTruthy());
    await waitFor(() => expect(inBody()).toBe(true));

    expect(screen.getByTestId("switch-confirm").textContent).toBe("Switch to Account F");
  });
});

describe("F12 what's carried agrees with the set-up check", () => {
  const items = ONECLICK.carry_items;
  const offer = (used: boolean | null) => ({ id: `o-${String(used)}`, kind: "mcp-server", name: "x", scope: "user", verdict: "copy", note: null, suggested: true, about: null, used, origin: "own", provided_by: null, get_it: null, can_copy: true });
  const check = (offers: ReturnType<typeof offer>[]): SetupCheckInfo => ({ from: "A", to: "B", already_there: 2, offers }) as unknown as SetupCheckInfo;

  it("never says MCP servers go along while the check lists ones the other account lacks", () => {
    const lacking = withSetup(items, check([offer(true), offer(null)]), "Account B");
    expect(lacking.items.map((item) => item.kind)).toEqual(["chat"]);
    expect(lacking.missing[0]!.hint).toBe("2 this conversation used aren't set up on Account B yet: pick them on the last step to set them up first.");
    expect(withSetup(items, check([]), "Account B").items[1]!.hint).toBe("Account B has the same ones set up.");
    expect(withSetup(items, check([offer(false)]), "Account B").items[1]!.hint).toContain("none of them used in this conversation");
    render(<CarryList items={items} target="Account B" tool="Claude Code" setup={check([offer(true)])} />);
    expect(screen.getByTestId("switch-carry-missing").textContent).toContain("Not on Account B yet");
    expect(screen.getByTestId("switch-carry-moves").textContent).not.toContain("MCP");
  });
});

describe("F17 New session's pick says why, and offers the Suggested one (AJ-E3207)", () => {
  const recipe = (account: string, label: string) => ({ id: `r-${account}`, name: "Default", account_id: account, account_label: label, provider: "claude-code", model: null, default_cwd: null, restart_on_crash: null }) as unknown as bridgeLaunchRecipeInfo.LaunchRecipeInfo;
  const recipes = [recipe("g", "Account G"), recipe("b", "Account B")];
  const accounts = [{ ...profile("g", "Account G"), is_default: true }, profile("b", "Account B")] as AccountInfo[];
  const roomOf = (left: Record<string, number>) => (id: string) => ({ left: left[id] ?? null, resetsAtMs: null, credits: false });

  it("your default with room stays the pick; the most room is Suggested beside it", () => {
    const choice = chooseApp({ recipes, project: null, folders: accounts, roomOf: roomOf({ g: 75, b: 98 }) })!;
    expect(choice).toMatchObject({ why: "your-default", kind: "room", roomier: null });
    expect(appWhyWords(choice.why)).toBe("your default");
    const ranked = appsByRoom({ recipes, folders: accounts, roomOf: roomOf({ g: 75, b: 98 }) });
    expect(appGroups(choice, ranked, null)[0]).toEqual({ label: "Suggested", values: ["g", "b"] });
  });

  it("your default out of room stays the pick, said so, and the one with room is offered (D-31)", () => {
    const choice = chooseApp({ recipes, project: null, folders: accounts, roomOf: roomOf({ g: 0, b: 98 }) })!;
    expect(choice.recipe.account_id).toBe("g");
    expect(choice).toMatchObject({ why: "your-default", kind: "out" });
    expect(choice.roomier?.account_id).toBe("b");
  });
});
