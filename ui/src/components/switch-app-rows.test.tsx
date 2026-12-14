/**
 * AJ-E213 — the switch list lists each App with its own sign-in: a Claude
 * app profile and a CLI folder on one account are two rows, each named as
 * its App, each with its own room or "Not signed in"; an Account's Apps
 * rank together, the signed-in one first; the row picked decides where it
 * continues (`switch-where.test.tsx`), and Move works from a profile's
 * row. The 0.4.1 qualifier is gone.
 */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SwitchTargetRows } from "./SwitchTargetRows";
import { SwitchFlow } from "./SwitchFlow";
import * as move from "../lib/ipc/switch-move";
import { targetApp, type FolderTarget } from "../lib/apps";
import { accountOfTarget, NOT_SIGNED_IN, rankTargets } from "../lib/room-targets";
import { targetsOf } from "../pages/session/ContinueOn";
import { previewNamed } from "../preview/names";
import type { StoredAppInfo } from "../lib/ipc/apps";
import type { KnownPlaceInfo } from "../lib/ipc/places";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import type { SwitchTargetData } from "../lib/ipc/switch-targets";
import type { SubscriptionInfo } from "../lib/subscriptions";
import { setToolsForTests } from "../lib/tools";
import { PREVIEW_TOOLS } from "../preview/tools";

setToolsForTests(PREVIEW_TOOLS);

const NOW = Date.now();
const APP = "app:claude-app:/p/team-a";

// A Claude app profile "team-a" on its own folder "f-team", and that
// folder's CLI App (something ran in a terminal there).
const PLACES: KnownPlaceInfo[] = [
  {
    id: APP, app_id: "claude-app", app: "Claude", instance: "team-a", profile: "team-a", label: "Claude · team-a", app_pid: null, lost: false,
    keep_alive: false, paused: null, account_id: "f-team", seen_ms: NOW, cannot_start: null, recent: [], found: false,
  },
];
const stored = (id: string, folder_id: string): StoredAppInfo => ({ id, kind: id.startsWith("cli:") ? "cli" : "desktop", tool: "claude-code", host_app_id: null, label: null, folder_id, account_id: null, last_seen_ms: 0, connector: false });
const STORED = [stored("cli:f-team", "f-team"), stored(APP, "f-team"), stored("cli:f-work", "f-work")];

vi.mock("../lib/apps", async (original) => {
  const real = await original<typeof import("../lib/apps")>();
  const appOf = (target: FolderTarget) => real.targetApp(target, { stored: STORED, places: PLACES, listed: true });
  return { ...real, useTargetApp: () => appOf };
});

const target = (folder: string, extra: Partial<SwitchTargetData> = {}): SwitchTargetData => ({
  recipe_id: `r-${folder}`,
  provider: "claude-code",
  account_id: folder,
  account_label: folder === "f-team" ? "team-a" : "work",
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
  app_id: `cli:${folder}`,
  ...extra,
});
const PROFILE_ROW = target("f-team", { place_id: APP, app_id: APP });
const TERMINAL_ROW = target("f-team", { signed_out: true });

const account = (key: string, folders: string[], apps: string[]): SubscriptionInfo =>
  previewNamed([
    {
      key, tool: "claude-code", state: "signed_in", email: null, organisation: null, reason: null,
      profiles: folders.map((id) => ({ id, label: id, folder: `~/p/${id}`, plan: null, renewal_date: null, fee_usd: null })),
      plan: "Max", renewal_date: null, fee_usd: null, differs: [], choices: [], apps,
    },
  ])[0]!;
const display = (id: string, left: number): QuotaDisplayData => ({
  account: id,
  weekly: { state: "tracking", percentage: 100 - left, badge: "measured", stale_note_ms: null, resets_at_ms: null, reset_basis: null, measured_at_ms: null, burned_tokens: 0, burned_credits: null, headroom_tokens: null },
  weekly_omitted_reason: null, five_hour: null, five_hour_omitted_reason: null,
  forecast: { state: "learning", tte_min: null, range_min: null, range_max: null, badge: "learning" },
  renewal: { state: "none", label: "", entered_by_user: false }, unavailable_reason: null, credits: null,
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_MOVE_OFFER__;
  Object.assign(window, { __AIJ_SWITCH_PREFLIGHT__: undefined });
});

describe("AJ-E213 R1: one row per App, named as its App", () => {
  it("a profile and its folder's CLI App are two rows: Claude app · team-a and Claude Code CLI · team-a", () => {
    render(<SwitchTargetRows targets={[PROFILE_ROW, TERMINAL_ROW]} onPick={() => {}} />);
    const rows = screen.getAllByRole("button").filter((button) => button.hasAttribute("data-row"));
    expect(rows).toHaveLength(2);
    expect(rows[0]!.textContent).toMatch(/^Claude app · team-a/);
    expect(rows[1]!.textContent).toMatch(/^Claude Code CLI · team-a/);
  });

  it("the session page's card names them the same, each its App by id", () => {
    const rows = targetsOf([PROFILE_ROW, TERMINAL_ROW], "f-work", (one) => targetApp(one, { stored: STORED, places: PLACES, listed: true }));
    expect(rows.map((row) => [row.name, row.appId, row.placeId])).toEqual([
      ["Claude app · team-a", APP, APP],
      ["Claude Code CLI · team-a", "cli:f-team", null],
    ]);
  });
});

describe("AJ-E213 R2, R4: each row's own sign-in and room; an Account's Apps together", () => {
  // Team holds the profile and the signed-out terminal; Work has less room.
  const ACCOUNTS = [account("acct-team", ["f-team"], [APP, "cli:f-team"]), account("acct-work", ["f-work"], ["cli:f-work"])];
  const DISPLAYS = [display("f-team", 80), display("f-work", 50)];

  it("the signed-out App says Not signed in, is never suggested, and ranks right under its Account's signed-in App", () => {
    const ranked = rankTargets([TERMINAL_ROW, target("f-work"), PROFILE_ROW], ACCOUNTS, DISPLAYS, "f-other");
    expect(ranked.map((row) => row.app_id)).toEqual([APP, "cli:f-team", "cli:f-work"]);
    expect(ranked[0]!.suggested).toBe(true);
    expect(ranked[0]!.room).toMatchObject({ kind: "room", left: 80 });
    expect(ranked[1]!.room).toMatchObject({ kind: "blocked", left: null, words: NOT_SIGNED_IN });
    expect(ranked[1]!.suggested).toBe(false);
    expect(ranked[2]!.room).toMatchObject({ left: 50 });
    expect(accountOfTarget(TERMINAL_ROW, ACCOUNTS)?.key).toBe("acct-team");
  });

  it("D-135: a profile signed in to another Account than its folder's shows that Account's room, as its own row", () => {
    const split = [account("acct-team", ["f-team"], ["cli:f-team"]), account("acct-other", [], [APP]), account("acct-work", ["f-work"], ["cli:f-work"])];
    const displays = [display("f-team", 30), display("f-work", 50)];
    // The profile's Account has no reading: its own room, never its folder's 30%.
    const ranked = rankTargets([target("f-team"), PROFILE_ROW], split, displays, "f-other");
    const profile = ranked.find((row) => row.app_id === APP)!;
    expect(profile.room.left).not.toBe(30);
    expect(accountOfTarget(PROFILE_ROW, split)?.key).toBe("acct-other");
  });
});

describe("AJ-E213 R5: the 0.4.1 qualifier is gone", () => {
  it("in no source file the app ships, nor in the target's binding", () => {
    const sources = import.meta.glob<string>("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const hits = Object.entries(sources)
      .filter(([path]) => !/\.test\.tsx?$/.test(path))
      .filter(([, text]) => /Terminal: not signed in|Desktop ✓|DESKTOP_ONLY/.test(text))
      .map(([path]) => path);
    expect(hits).toEqual([]);
    const binding = sources["../types/generated/SwitchTargetInfo.ts"]!;
    expect(binding).not.toMatch(/\bdesktop: boolean/);
  });
});

describe("AJ-E213 R6: Move to account from a profile's row", () => {
  it("the move's offer is asked for that profile, by its id, and Move is offered", async () => {
    const offer = vi.spyOn(move, "switchMoveOffer");
    window.__AIJ_MOVE_OFFER__ = {
      applies: true,
      not_here: null, anyway: false, unverified: [], blocks: [], holders: [], members: [{ title: "Refunds API", archived: false, side: "moves", folder_missing: false }],
      restarts: ["Claude app · work", "Claude app · team-a"], notes: [], notes_conflict: null, kept_outputs: 0, bytes: 1000,
      app: true, prompts: [], prompts_app: null, carried: [], stays: [],
    };
    render(<SwitchFlow sessionId="sess-1" targetProfileId="r-f-team" targetLabel="team-a" targetPlaceId={APP} onClose={vi.fn()} onSwitched={vi.fn()} />);
    await waitFor(() => expect(screen.getByTestId("switch-move")).toBeTruthy());
    expect(offer).toHaveBeenCalledWith("sess-1", "r-f-team", APP);
    expect(screen.getByTestId("switch-move-restart").textContent).toContain("Claude app · team-a");
  });
});
