/**
 * Every dialog and sheet the gallery opens, each opened the way its
 * gallery spec opens it: VALIDATION N1's cases (`dialog-fit.spec.ts`,
 * moved here unchanged), shared with the calm pass for sheets, dialogs
 * and toasts (AJ-E3614: its captures and its attention budget, (xix)).
 */
import { expect, type Locator, type Page } from "@playwright/test";
import { open, type Size, type Theme } from "../gallery-04";
import { allStatuses, DOOR_ONECLICK, DOOR_WIZARD, goTo, openRailList, openRailSession, openSwitch, openUserMenu, projectLens, settingsPane, switchRows } from "../fixtures";
import { EXAMPLE_MOVE_OFFER } from "../../../src/preview/switch-move";
import { EXAMPLE_PROJECT_SYNC } from "../../../src/preview/project-sync";
import { STATES } from "../../../src/preview/ai-models";

const T0 = 1_728_800_000_000;

type DialogCase = {
  name: string;
  seams?: Record<string, unknown>;
  storage?: Record<string, string>;
  /** The preview's own data, not allStatuses (the pools sheet's session). */
  previewData?: boolean;
  open: (page: Page) => Promise<void>;
};

/** A live session's switch list, then its first target. */
async function openSwitchFlow(page: Page): Promise<void> {
  await openRailSession(page, "sess-2");
  await openSwitch(page);
  await switchRows(page).first().click();
  await expect(page.getByTestId("switch-flow")).toBeVisible();
}

const GIT_FIXTURE = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) => ({ ...session, git_branch: "juggler/a1b2c3", git_dirty_count: 3, git_ahead: 1, git_worktree: true, cwd: "/Users/dev/ai-juggler" })),
};

export const DIALOG_CASES: DialogCase[] = [
  {
    name: "Move or Copy to account",
    seams: { __AIJ_SWITCH_PREFLIGHT__: DOOR_ONECLICK, __AIJ_MOVE_OFFER__: EXAMPLE_MOVE_OFFER },
    open: async (page) => {
      await openSwitchFlow(page);
      await expect(page.getByTestId("switch-how")).toBeVisible();
      await expect(page.getByTestId("switch-move")).toBeVisible();
    },
  },
  {
    name: "the switch wizard",
    seams: { __AIJ_SWITCH_PREFLIGHT__: DOOR_WIZARD },
    open: async (page) => {
      await openSwitchFlow(page);
      await expect(page.getByTestId("switch-wizard")).toBeVisible();
    },
  },
  {
    name: "the switch wizard, What's carried",
    seams: { __AIJ_SWITCH_PREFLIGHT__: DOOR_WIZARD },
    open: async (page) => {
      await openSwitchFlow(page);
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-step-carried")).toBeVisible();
    },
  },
  {
    name: "the switch wizard, Confirm",
    seams: { __AIJ_SWITCH_PREFLIGHT__: DOOR_WIZARD },
    open: async (page) => {
      await openSwitchFlow(page);
      await page.getByTestId("switch-continue").click();
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-step-confirm")).toBeVisible();
    },
  },
  {
    name: "the switch, done",
    seams: { __AIJ_SWITCH_PREFLIGHT__: DOOR_WIZARD },
    open: async (page) => {
      await openSwitchFlow(page);
      await page.getByTestId("switch-continue").click();
      await page.getByTestId("switch-continue").click();
      await page.getByTestId("switch-confirm").click();
      await expect(page.getByTestId("switch-done")).toBeVisible();
    },
  },
  {
    name: "Continue on another account",
    open: async (page) => {
      await openRailSession(page, "sess-2");
      await openSwitch(page);
    },
  },
  {
    name: "New session",
    open: async (page) => {
      await page.getByRole("banner").getByRole("button", { name: "New session", exact: true }).click();
      await expect(page.getByTestId("new-session-sheet")).toBeVisible();
    },
  },
  {
    name: "Add an app",
    seams: { __AIJ_SCAN_REPORT__: { installs: [], probes: [], seeds: [], desktop_apps: [], cancelled: false } },
    open: async (page) => {
      await goTo(page, "Accounts");
      await page.getByTestId("add-account").click();
      await expect(page.getByTestId("provider-cards")).toBeVisible();
    },
  },
  {
    name: "New project",
    open: async (page) => {
      await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
      await page.keyboard.press("Meta+Shift+N");
      await expect(page.getByRole("dialog", { name: "New project" })).toBeVisible();
    },
  },
  {
    name: "Copy settings into an app",
    open: async (page) => {
      await goTo(page, "Accounts");
      await page.getByRole("button", { name: "App actions for Claude Code CLI · Personal", exact: true }).click();
      await page.getByRole("menuitem", { name: "Copy settings from…" }).click();
      await expect(page.getByRole("dialog", { name: /^Copy settings into/ })).toBeVisible();
    },
  },
  {
    name: "Quit AI Juggler",
    open: async (page) => {
      await page.evaluate(() => window.dispatchEvent(new CustomEvent("aij:quit-requested", { detail: { live: 3, end_on_quit: 2, keep_running: 1 } })));
      await expect(page.getByTestId("quit-sheet")).toBeVisible();
    },
  },
  {
    name: "the limit",
    open: async (page) => {
      await page.getByTestId("home-need-limit").first().getByRole("button", { name: /^Switch account/ }).click();
      await expect(page.getByTestId("limit-dialog")).toBeVisible();
    },
  },
  {
    name: "Report a bug",
    open: async (page) => {
      await openUserMenu(page);
      await page.getByRole("menu", { name: "Your menu" }).getByRole("menuitem", { name: /Report a bug/ }).click();
      await expect(page.getByTestId("report-bug")).toBeVisible();
    },
  },
  {
    name: "Re-create the office",
    seams: { __AIJ_FLOOR_SETTINGS__: { open_at_start: false, on_top: false, apps_per_floor: 8, motion: "system", decay: true, hidden: ["cli:old"] } },
    open: async (page) => {
      await goTo(page, "Settings");
      await settingsPane(page, "The Floor");
      await page.getByTestId("floor-recreate-open").click();
      await expect(page.getByTestId("floor-recreate-sheet")).toBeVisible();
    },
  },
  {
    name: "Prices and details",
    open: async (page) => {
      await goTo(page, "Usage");
      await page.getByTestId("usage-prices-open").click();
      await expect(page.getByTestId("usage-prices")).toBeVisible();
    },
  },
  {
    name: "the restore plan",
    seams: {
      __AIJ_BACKUP_FILE__: "/Users/dev/b.ajbackup",
      __AIJ_RESTORE_PLAN__: {
        path: "",
        other_machine: true,
        token: "t",
        notes: ["Sign in to each Account again afterwards."],
        manifest: { format: "ai-juggler-backup", format_version: 1, schema_version: 27, app_version: "0.0.1", created_at_ms: T0, origin: { fingerprint: "x", label: "Studio Mac" }, counts: { instances: 3 }, files: [], withheld: [], excluded: [] },
      },
    },
    open: async (page) => {
      await goTo(page, "Settings");
      await settingsPane(page, "Advanced");
      await page.getByTestId("backup-restore").click();
      await expect(page.getByTestId("restore-plan")).toBeVisible();
    },
  },
  {
    name: "the recovery code",
    seams: {
      __AIJ_FIGUREHEAD__: {
        state: "linked",
        email: "you@example.com",
        plan: "Free",
        device_name: "Studio Mac",
        features: [
          { key: "cloudBackup", access: "included", tier: "free", on: true },
          { key: "fleetDiscovery", access: "included", tier: "free", on: true },
          { key: "usageSync", access: "included", tier: "free", on: false },
        ],
        link: null,
        refreshed_at_ms: T0 - 3_600_000,
        offline: false,
        notice: null,
        consent_version: 1,
        consent_current: 1,
      },
      __AIJ_VAULT_STATUS__: { has_key: false, code_saved: false },
      __AIJ_VAULT_CODE__: "MZXW-6YTB-OI3D-EZLM-NFXG-K4TU-OJSW-Y5DF-MFZG-K3TF-ON2G-K3DF-NZTW-Q2AB",
    },
    open: async (page) => {
      await goTo(page, "Settings");
      await settingsPane(page, "Advanced");
      await expect(page.getByTestId("recovery-sheet")).toBeVisible();
    },
  },
  {
    name: "the wrong account",
    seams: {
      __AIJ_IDENTITY_CHECK__: {
        "p-1": {
          state: "mismatch",
          provider: "claude-code",
          account_id: "claude-work",
          account_label: "Work Max",
          model: "opus",
          expected: "o…@work.example · Acme",
          detected: "o…@home.example",
          reason: null,
          alternatives: [{ recipe_id: "p-2", recipe_name: "Main", account_label: "Personal" }],
        },
      },
    },
    open: async (page) => {
      await openEnded(page);
      await page.getByTestId("header-relaunch").click();
      await expect(page.getByTestId("identity-mismatch")).toBeVisible();
    },
  },
  {
    name: "a folder of its own",
    seams: {
      __AIJ_ISOLATION_OFFER__: {
        project_name: "ai-juggler",
        in_use: [{ id: "sess-1", label: "Work Max", git_branch: "main", cwd: "/Users/dev/ai-juggler", account_label: "Personal", kind: "terminal", provider: "claude-code", started_at_ms: T0 - 3_600_000 }],
        available: true,
        unavailable_reason: null,
        proposed_path: "/Users/dev/ai-juggler.juggler/a1b2c3",
        proposed_branch: "juggler/a1b2c3",
        base_branch: "main",
      },
    },
    open: async (page) => {
      await openEnded(page);
      await page.getByTestId("header-relaunch").click();
      await expect(page.getByTestId("isolation-offer")).toBeVisible();
    },
  },
  {
    name: "remove a worktree",
    seams: {
      __AIJ_FIXTURE__: GIT_FIXTURE,
      __AIJ_GIT_STATUS__: Object.fromEntries(
        allStatuses.sessions.map((session) => [session.id, { branch: "juggler/a1b2c3", changed: 2, untracked: 1, ahead: 1, behind: 0, worktree: true, created_by_juggler: true, path: "/Users/dev/ai-juggler.juggler/a1b2c3" }]),
      ),
      __AIJ_WORKTREE_REMOVAL__: { path: "/Users/dev/ai-juggler.juggler/a1b2c3", folder: "a1b2c3", branch: "juggler/a1b2c3", changed: 2, untracked: 1, needs_confirmation: true, in_use: false, summary: "Discards 2 changed and 1 untracked files." },
    },
    open: async (page) => {
      await openEnded(page);
      // The worktree's row is in the session's side column. On a page too
      // narrow for it (1024 wide) the column is a slim edge since
      // AJ-E2114 (fe42cee97): its toggle floats the column, as a user
      // opens it.
      const edge = page.getByTestId("side-edge-toggle");
      if (await edge.isVisible()) await edge.click();
      await page.getByTestId("worktree-remove").click();
      await expect(page.getByTestId("worktree-remove-dialog")).toBeVisible();
    },
  },
  {
    name: "clean up what a session left",
    open: async (page) => {
      await goTo(page, "Processes");
      await page.getByTestId("session-clean-s:ours:s-pay").click();
      await expect(page.getByTestId("group-cleanup")).toBeVisible();
    },
  },
  {
    name: "keep a project apart",
    seams: { __AIJ_EDITORS__: { installed: ["Visual Studio Code", "Zed"], chosen: null } },
    open: async (page) => {
      await projectLens(page);
      await openRailList(page);
      await page.getByTestId("rail").getByRole("button", { name: /^ai-juggler/ }).first().click();
      await page.getByRole("tablist", { name: "Project tabs" }).getByRole("tab", { name: "Overview" }).click();
      await page.getByTestId("project-agents-keep-apart").click();
      await expect(page.getByTestId("keep-apart")).toBeVisible();
    },
  },
  {
    name: "Rules and MCP servers",
    seams: { __AIJ_PROJECT_SYNC__: EXAMPLE_PROJECT_SYNC },
    open: async (page) => {
      await projectLens(page);
      await openRailList(page);
      await page.getByTestId("rail").getByTestId("rail-project").first().click();
      await page.getByTestId("project-rules").click();
      await expect(page.getByTestId("project-sync")).toBeVisible();
    },
  },
  {
    name: "Move to pool",
    previewData: true,
    seams: {
      __AIJ_POOLS__: {
        pools: [{ id: "pool-checkout", name: "Checkout redesign", rules: [] }, { id: "pool-docs", name: "Docs" }],
        members: [{ session_id: "sess-live-1", pool_id: "pool-checkout", role: "lead" }],
      },
      __AIJ_AGENT_BRIDGE__: { asked: true, on: true },
    },
    open: async (page) => {
      await openRailList(page);
      await page.getByTestId("rail").locator('[data-instance-id="sess-live-1"]').first().click({ button: "right" });
      await page.getByRole("menuitem", { name: "Move to pool…" }).click();
      await expect(page.getByTestId("pool-move-sheet")).toBeVisible();
    },
  },
  {
    name: "usage statistics, asked again",
    seams: {
      __AIJ_USAGE_STATS__: {
        info: { included: true, chosen: "share", effective: "share", can_upload: false, reason: null, decided_at_ms: T0 - 90 * 86_400_000, consent_version: 1, current_consent_version: 2 },
        week: "2026-W42",
        rows: [],
        reports: [],
        next_upload_ms: null,
        last_error: null,
        docs_url: "https://github.com/figurehead-ai/AI-juggler/blob/main/docs/usage-stats.md",
        sync: { offered: false, on: false, email: null, notice: null },
      },
    },
    open: async (page) => {
      await expect(page.getByTestId("usage-stats-reconsent")).toBeVisible();
    },
  },
  {
    name: "Add a machine",
    seams: { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: { enabled: true, port: 47821, error: null } },
    open: async (page) => {
      await goTo(page, "Fleet");
      await page.getByTestId("fleet-add").click();
      await expect(page.getByTestId("pairing-wizard")).toBeVisible();
    },
  },
  {
    name: "a model's download",
    seams: { __AIJ_AI_CATALOG__: STATES.approval.catalog, __AIJ_AI_MODELS__: STATES.approval.models, __AIJ_AI_JOBS__: STATES.approval.jobs, __AIJ_AI_START__: STATES.approval.start },
    storage: { "aij.settings.pane": "ai-models" },
    open: async (page) => {
      await goTo(page, "Settings");
      await expect(page.getByTestId("models-skeleton")).toHaveCount(0);
      await page.locator("[data-model='granite-4-1-3b-q4km']").getByTestId("model-download").click();
      await expect(page.getByTestId("models-approval")).toBeVisible();
    },
  },
];


/** sess-8, stopped with an error: Relaunch, a worktree's removal. Below
 * 1100 px the rail is its icon column, which shows only what is open,
 * so its list first. */
async function openEnded(page: Page): Promise<void> {
  await openRailList(page);
  await openRailSession(page, "sess-8");
}

/** The top dialog: the last modal one open. */
export function topDialog(page: Page): Locator {
  return page.locator("[role='dialog'][aria-modal='true']:visible, [role='alertdialog']:visible, dialog[open]:visible").last();
}

/** The app in `theme` at `size` on allStatuses (or the preview's own
 * data), with the case's seams, and its dialog opened. */
export async function openDialogCase(page: Page, theme: Theme, size: Size, sheet: DialogCase): Promise<void> {
  const seams = sheet.previewData ? { ...sheet.seams } : { __AIJ_FIXTURE__: allStatuses, ...sheet.seams };
  await open(page, theme, size, seams, sheet.storage);
  await sheet.open(page);
}
