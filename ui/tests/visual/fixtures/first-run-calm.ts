/**
 * AJ-E3613 (D-117, first run, calm): what the calm pass opens, shared by
 * its before-and-after captures (`calm-captures.spec.ts`) and its
 * attention budget ((xx) in `attention-budget.spec.ts`). A new install
 * walked as a newcomer meets it: the Welcome, the setup wizard's every
 * step (Your apps with a tool not installed, a desktop profile, a tool
 * installed with nothing set up and Where we looked open; copies chosen
 * and one that couldn't come in; Sign in; Mac access, asked and one
 * allowed; Meet Bot with the first check of the Mac's built-in AI (H22);
 * Keep it running; the tour's offer), then Accounts' Add an app, its
 * found step and Add a fresh app. Generic names and paths only.
 */
import { expect, type Page } from "@playwright/test";
import { goTo } from "../fixtures";

type Theme = "dark" | "light";
type Size = { width: number; height: number };
const WIDE: Size = { width: 1280, height: 800 };
const NARROW: Size = { width: 1024, height: 700 };

/** The clock every scene reads (the journey's), so "Used 3 days ago" holds. */
const NOW_MS = 1_728_800_000_000;
const NOW_S = Math.floor(NOW_MS / 1000);
const EMPTY = { accounts: [], profiles: [], sessions: [], projects: [] };
const PROFILES = "/Users/you/Library/Application Support/ClaudeCodeProfiles";

const install = (harness: string, path: string, origin: string, purpose: string, days: number, over: Record<string, unknown> = {}, inference: Record<string, unknown> = {}) => ({
  harness,
  path,
  origin,
  set_by: null,
  login: "logged_in",
  bytes: 30_000_000,
  last_used_secs: NOW_S - days * 86_400,
  managed: false,
  in_use: [],
  notes: [],
  signals: [origin],
  inference: { purpose, purpose_confidence: "likely", login: "signed-in", login_confidence: "found", activity: days < 7 ? "active" : "dormant", activity_confidence: "found", activity_words: days < 7 ? "Active this week" : `Dormant ${days} d`, keychain_bound: false, ...inference },
  ...over,
});

/** Your apps on a typical Mac: Claude Code's standard folder (in use now)
 * and two profiles (one whose sign-in may have expired), a Codex folder
 * while Codex itself isn't installed, OpenCode installed with nothing set
 * up; one place the scan could only partly check. */
const SCAN = {
  installs: [
    install("claude-code", "/Users/you/.claude", "vendor-default", "Main", 0, { in_use: ["terminal"] }),
    install("claude-code", `${PROFILES}/work`, "manager-tool", "Work", 1),
    install("claude-code", `${PROFILES}/old`, "manager-tool", "Old", 40, { login: "logged_out" }, { login: "maybe-expired", login_confidence: "likely" }),
    install("codex", "/Users/you/.codex", "vendor-default", "Main", 3),
  ],
  probes: [
    { label: "Your standard setup (~/.claude)", health: "ok", detail: "1 found", reason: null },
    { label: "Desktop apps", health: "ok", detail: "Claude", reason: null },
    { label: "Other folders named .claude-*", health: "partial", detail: "2 found", reason: "one folder couldn't be read" },
  ],
  seeds: [],
  desktop_apps: ["Claude"],
  not_set_up: ["opencode"],
  cancelled: false,
};

const PROVIDER_INSTALLS = [
  { provider: "claude-code", display_name: "Claude Code", install_url: "https://claude.com/download", status: "installed", version: "2.1.296", binary: "/usr/local/bin/claude", notes: [] },
  { provider: "codex", display_name: "Codex", install_url: "https://developers.openai.com/codex", status: "not_installed", version: null, binary: null, notes: [] },
  { provider: "opencode", display_name: "OpenCode", install_url: "https://opencode.ai", status: "installed", version: "1.19.5", binary: "/usr/local/bin/opencode", notes: [] },
];

/** A Claude app profile open now whose folder isn't known (a row of its own). */
const PAIRINGS = [
  { id: "app:claude-app:design", label: "Claude app · design", added: false, certain: false, tool: "claude-code", path: null, running: true, folder: { tool: "Claude Code", name: null, path: null, by: null, why: "None of its sessions is running." } },
];

const prompt = (id: string, title: string, why: string, says: string, ifDeclined: string, status = "not_asked") => ({
  id,
  title,
  why,
  system_says: says,
  click: "Open System Settings",
  if_declined: ifDeclined,
  offered_again: "You can turn this on later in Settings › Desktop apps.",
  needed: true,
  status,
  primed: false,
  change_later: "System Settings › Privacy & Security",
  background: "waits",
  never_shown: false,
  dialog_follows: true,
  places: [],
  dialog: { style: "alert", title: says, body: "Grant access to this application in Privacy & Security settings, located in System Settings.", buttons: ["Deny", "Open System Settings"], click: "Open System Settings" },
});
const ACCESSIBILITY = prompt("accessibility", "Jump to a session's own window", "Brings the right terminal window to the front when you open a session.", "“AI Juggler” would like to control this computer using accessibility features.", "Opening a session still brings its app forward; you pick the window yourself.");
const SCREEN = prompt("screen-recording", "See a live preview of each session", "Shows a session's window inside AI Juggler, on this Mac only; nothing is recorded or sent.", "“AI Juggler” would like to record this computer's screen and audio.", "Sessions show without a live preview of their window.");
/** Bot's helper, not set up yet: the first check's card is its announcement (PAT-OSP). */
const HELPER = { id: "helper", title: "Start Bot's AI", why: "", system_says: "", click: "", if_declined: "", offered_again: "", needed: true, status: "not_asked", primed: false, change_later: null, background: "", never_shown: false, dialog: null, dialog_follows: false, places: [] };

/** Apple's AI not checked yet on a Mac that has it (H22's first check offered). */
const AI_SEAMS = {
  __AIJ_AI_CATALOG__: {
    listed: true,
    mac: { chip: "Apple M3", memory_bytes: 17_179_869_184, memory_gb: 16, free_disk_bytes: 180_000_000_000, apple_silicon: true, apple_ai: "unchecked", macos: "26.1" },
    recommendation: { model_id: null, why: null, nothing: "apple_ai_unknown", needed_bytes: null },
    models: [],
  },
  __AIJ_AI_MODELS__: { installed: [], total_bytes: 0, download: null, declined: [] },
};

/** The app as a new install opens it, in `theme` at `size`. */
async function openNew(page: Page, theme: Theme, size: Size, seams: Record<string, unknown> = {}, storage: Record<string, string> = {}): Promise<void> {
  await page.clock.setFixedTime(NOW_MS);
  await page.addInitScript(
    ({ theme: t, seams: s, storage: kept }) => {
      const w = window as unknown as Record<string, unknown>;
      for (const [key, value] of Object.entries(s)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      for (const [key, value] of Object.entries(kept)) localStorage.setItem(key, value);
    },
    { theme, seams: { __AIJ_FIXTURE__: EMPTY, __AIJ_SCAN_REPORT__: SCAN, __AIJ_PROVIDER_INSTALLS__: PROVIDER_INSTALLS, __AIJ_PLACES__: { places: [], offers: [], pairings: PAIRINGS }, __AIJ_OS_PROMPTS__: [ACCESSIBILITY, SCREEN, HELPER], ...AI_SEAMS, ...seams }, storage },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expect(page.getByTestId("home-empty-accounts")).toBeVisible({ timeout: 20_000 });
  // The Welcome's found line read, and each clip its still poster.
  await expect(page.getByTestId("welcome-found")).not.toContainText("Looking");
}

/** The setup wizard from the Welcome's Get started, on Your apps. */
async function openWizard(page: Page, theme: Theme, size: Size, seams: Record<string, unknown> = {}): Promise<void> {
  await openNew(page, theme, size, seams);
  await page.getByTestId("welcome-get-started").click();
  await expect(page.getByTestId("first-run-found")).toBeVisible();
}

/** Under Your apps' More options: Make separate copies. */
async function separateCopies(page: Page): Promise<void> {
  const more = page.getByTestId("first-run-more-options").locator("button[aria-expanded]").first();
  if ((await more.getAttribute("aria-expanded")) === "false") await more.click();
  await page.getByRole("radio", { name: "Make separate copies" }).check();
}

/** On to the wizard's step `step` after Your apps (Bring in, then Next). */
async function wizardAt(page: Page, theme: Theme, size: Size, step: "access" | "bot" | "keep" | "tour"): Promise<void> {
  await openWizard(page, theme, size);
  await page.getByTestId("first-run-bring-in").click();
  const wizard = page.getByTestId("setup-wizard");
  await expect(wizard).toHaveAttribute("data-step", "access");
  for (const next of ["bot", "keep", "tour"] as const) {
    if ((await wizard.getAttribute("data-step")) === step) break;
    await page.getByTestId("setup-next").click();
    await expect(wizard).toHaveAttribute("data-step", next);
  }
  await expect(wizard).toHaveAttribute("data-step", step);
}

/** Accounts' Add an app, from the top bar (the sheet that picks the tool). */
async function openAddAnApp(page: Page, theme: Theme, size: Size): Promise<void> {
  await openNew(page, theme, size);
  await goTo(page, "Accounts");
  await page.getByRole("button", { name: "Add an app" }).first().click();
  await expect(page.getByTestId("provider-cards")).toBeVisible();
}

/** A scene: what it shows, where (`area`), and how it is opened. */
interface FirstRunScene {
  name: string;
  sizes: Size[];
  /** The whole page (the window made as tall as its content). */
  full?: boolean;
  area: string;
  open: (page: Page, theme: Theme, size: Size) => Promise<void>;
}

const WIZARD = "[data-testid='setup-wizard']";

export const FIRST_RUN_SCENES: FirstRunScene[] = [
  {
    name: "welcome",
    sizes: [WIDE, NARROW],
    full: true,
    area: "[data-testid='home-empty-accounts']",
    open: async (page, theme, size) => {
      await openNew(page, theme, size);
    },
  },
  {
    name: "wizard-apps",
    sizes: [WIDE, NARROW],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await openWizard(page, theme, size);
      await expect(page.getByTestId("first-run-no-codex")).toBeVisible();
      await page.getByTestId("first-run-not-set-up").locator("button[aria-expanded]").first().click();
      await page.getByTestId("first-run-looked").locator("button[aria-expanded]").first().click();
      await expect(page.getByTestId("first-run-looked-list")).toBeVisible();
    },
  },
  {
    name: "wizard-apps-copies-failed",
    sizes: [WIDE],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await openWizard(page, theme, size, { __AIJ_IMPORT_FAIL_PATHS__: [`${PROFILES}/work`] });
      await separateCopies(page);
      await page.getByTestId("first-run-bring-in").click();
      await expect(page.getByTestId("first-run-outcome")).toContainText("couldn't come in");
    },
  },
  {
    name: "wizard-signin",
    sizes: [WIDE],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await openWizard(page, theme, size);
      await separateCopies(page);
      await page.getByTestId("first-run-bring-in").click();
      await expect(page.getByTestId("first-run-signin")).toBeVisible();
      await expect(page.getByTestId("setup-wizard")).toHaveAttribute("data-step", "signin");
    },
  },
  {
    name: "wizard-access",
    sizes: [WIDE, NARROW],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await wizardAt(page, theme, size, "access");
      await expect(page.getByTestId("setup-permissions")).toBeVisible();
    },
  },
  {
    name: "wizard-access-allowed",
    sizes: [WIDE],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await wizardAt(page, theme, size, "access");
      await page.evaluate(() => {
        const w = window as unknown as { __AIJ_OS_PROMPTS__: Array<{ id: string; status: string }> };
        w.__AIJ_OS_PROMPTS__ = w.__AIJ_OS_PROMPTS__.map((one) => (one.id === "accessibility" ? { ...one, status: "allowed" } : one));
        window.dispatchEvent(new Event("focus"));
      });
      await expect(page.getByTestId("setup-permission-accessibility-allowed")).toBeVisible();
    },
  },
  {
    name: "wizard-bot",
    sizes: [WIDE, NARROW],
    full: true,
    area: WIZARD,
    open: async (page, theme, size) => {
      await wizardAt(page, theme, size, "bot");
      await expect(page.getByTestId("built-in-ai-card")).toBeVisible();
    },
  },
  {
    name: "wizard-keep",
    sizes: [WIDE],
    area: WIZARD,
    open: async (page, theme, size) => {
      await wizardAt(page, theme, size, "keep");
      await expect(page.getByTestId("setup-keep-awake")).toBeVisible();
    },
  },
  {
    name: "wizard-tour",
    sizes: [WIDE],
    area: WIZARD,
    open: async (page, theme, size) => {
      await wizardAt(page, theme, size, "tour");
    },
  },
  {
    name: "add-fresh",
    sizes: [WIDE],
    full: true,
    area: "[data-testid='first-run']",
    open: async (page, theme, size) => {
      await openNew(page, theme, size);
      // The Welcome's Add a fresh app asks which tool first.
      await page.getByTestId("welcome-fresh").click();
      const chooser = page.getByRole("dialog", { name: /Add an app/ });
      await chooser.getByTestId("provider-card").filter({ hasText: "Claude Code" }).getByTestId("provider-choose").click();
      await chooser.getByTestId("provider-continue").click();
      await expect(page.getByTestId("first-run-fresh")).toBeVisible();
    },
  },
  {
    name: "add-an-app",
    sizes: [WIDE],
    area: "[role='dialog'][aria-label='Add an app: which tool?']",
    open: async (page, theme, size) => {
      await openAddAnApp(page, theme, size);
    },
  },
  {
    name: "add-found",
    sizes: [WIDE, NARROW],
    full: true,
    area: "[data-testid='first-run']",
    open: async (page, theme, size) => {
      await openAddAnApp(page, theme, size);
      const chooser = page.getByRole("dialog", { name: /Add an app/ });
      await chooser.getByTestId("provider-card").filter({ hasText: "Claude Code" }).getByTestId("provider-choose").click();
      await chooser.getByTestId("provider-continue").click();
      await expect(page.getByTestId("first-run-found").getByTestId("first-run-status").first()).toBeVisible();
    },
  },
];
