/**
 * D-117 screen passes (E36): how a calm pass opens its screen on its
 * gallery fixture, shared by its before-and-after captures
 * (`calm-captures.spec.ts`) and its attention budget
 * (`attention-budget.spec.ts`). AJ-E3606 (Tasks) and AJ-E3608 (Usage)
 * first; a later screen adds its opener here (AJ-E3611: a session's page;
 * AJ-E3612: a Settings pane).
 */
import { expect, type Page } from "@playwright/test";
import { GATE_NOW } from "../axe-gallery";
import { allStatuses, goTo, type FixtureSet } from "../fixtures";
import { ACCOUNTS_T0, accountsSeams, type AccountsDay } from "./accounts-calm";
import { TASKS_FIXTURE, TASKS_SEED } from "./tasks-calm";
import { PROJECT_GIT, QUOTA_DISPLAY, T0 as USAGE_T0, USAGE_WORLD } from "./usage-world";
import { RUNWAY, SESSION_CALM, SESSION_T0, SWITCH_TARGETS } from "./session-calm";
import { projectsSeams, type ProjectsDay } from "./projects-calm";

export type Theme = "dark" | "light";
export type Size = { width: number; height: number };
export const WIDE: Size = { width: 1280, height: 800 };
export const NARROW: Size = { width: 1024, height: 700 };

/** Usage's monthly caps: one near its amount and one over (L2: the one
 * level colour Usage spends besides the crashed-or-stuck sheet, D-117),
 * one under. */
const BUDGETS = [
  { id: "cap-acme", name: "Acme", monthly_usd: 300, account_id: null, project_ids: ["proj-web", "proj-api"], spent_usd: 243.4, unpriced: false, level: "near", seen: false },
  { id: "cap-side", name: "Side project", monthly_usd: 50, account_id: null, project_ids: ["proj-site"], spent_usd: 61.2, unpriced: true, level: "over", seen: false },
  { id: "cap-work", name: "Work", monthly_usd: 1500, account_id: "claude-work", project_ids: [], spent_usd: 412.75, unpriced: false, level: "under", seen: false },
];

/** The app at `size` in `theme`, its clock at `now`, `seams` on window
 * before it loads. `motion`: let animations run (the budget's rule (v)
 * looks for what loops); captures reduce it. */
async function openCalm(page: Page, theme: Theme, size: Size, now: number, seams: Record<string, unknown>, storage: Record<string, string> = {}, motion = false): Promise<void> {
  await page.clock.setFixedTime(now);
  await page.addInitScript(
    ({ theme: t, seams: s, storage: kept }) => {
      const w = window as unknown as Record<string, unknown>;
      for (const [key, value] of Object.entries(s)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
      for (const [key, value] of Object.entries(kept)) localStorage.setItem(key, value);
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { theme, seams, storage },
  );
  await page.emulateMedia({ reducedMotion: motion ? "no-preference" : "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible({ timeout: 20_000 });
}

/** Tasks on its reference board (`tasks-calm.ts`), Done shown. */
export async function openTasks(page: Page, theme: Theme, size: Size, storage: Record<string, string> = {}, motion = false): Promise<void> {
  await openCalm(page, theme, size, GATE_NOW, { __AIJ_FIXTURE__: TASKS_FIXTURE, __AIJ_TASKS__: TASKS_SEED, __AIJ_AGENT_BRIDGE__: { asked: true, on: true } }, { "aij.tasks.more": JSON.stringify(["done"]), ...storage }, motion);
  await goTo(page, "Tasks");
}

/** Usage on the usage world with three caps, over `range`, its figures in. */
export async function openUsage(page: Page, theme: Theme, size: Size, range = "7 days", motion = false): Promise<void> {
  await openCalm(page, theme, size, USAGE_T0, { __AIJ_FIXTURE__: USAGE_WORLD, __AIJ_QUOTA_DISPLAY__: QUOTA_DISPLAY, __AIJ_PROJECT_GIT__: PROJECT_GIT, __AIJ_BUDGETS__: BUDGETS }, {}, motion);
  await goTo(page, "Usage");
  await page.getByTestId("usage-range").getByRole("radio", { name: range, exact: true }).click();
  await expect(page.getByTestId("usage-dashboard").getByTestId("stat-value").first()).not.toHaveText("—");
  await expect(page.getByTestId("usage-dashboard").getByTestId("chart-empty")).toHaveCount(0);
}

/** AJ-E3611: which session's page — one of AI Juggler's by its id, one
 * another app runs by its title, or one that ended (no longer in the
 * rail) from its project's Sessions by its title. */
export type SessionPick = { instance: string } | { conversation: string } | { ended: string };

/** A session's page on the session pages' world (`session-calm.ts`), on
 * `tab` (its Overview when none): opened from its rail row, as a user
 * would. At 1024 the rail is folded, so the list opens for the click and
 * folds again after it. */
export async function openSession(page: Page, theme: Theme, size: Size, pick: SessionPick, tab?: string, motion = false): Promise<void> {
  await openCalm(page, theme, size, SESSION_T0, { __AIJ_FIXTURE__: SESSION_CALM, __AIJ_QUOTA_DISPLAY__: RUNWAY(SESSION_T0), __AIJ_SWITCH_TARGETS__: SWITCH_TARGETS }, { "aij.density": "comfortable" }, motion);
  const rail = page.getByTestId("rail");
  const folded = (await rail.getAttribute("data-density")) === "minimal";
  if (folded) {
    await page.getByTestId("rail-folded-show-list").click();
    await expect(page.getByTestId("instance-board")).toBeVisible();
  } else {
    // Needs you lands after the first paint and pushes the rows down.
    await expect(page.getByTestId("rail-needs-you")).toContainText(/Needs you\s*\d/);
  }
  const row = "instance" in pick ? rail.locator(`[data-instance-id="${pick.instance}"]`) : "conversation" in pick ? rail.locator("[data-conversation-id]").filter({ hasText: pick.conversation }) : rail.locator('[data-instance-id="sess-2"]');
  await row.first().click({ position: { x: 24, y: 12 } });
  await expect(page.getByTestId("page-header")).toBeVisible();
  if ("ended" in pick) {
    await page.getByTestId("crumb-project").click();
    await page.getByTestId("page-tab-sessions").click();
    await page.getByTestId("page-panel-sessions").getByTestId("page-session-row").filter({ hasText: pick.ended }).first().click();
    await expect(page.getByTestId("session-state-chip")).toBeVisible();
  }
  if (folded && (await page.getByTestId("instance-board").isVisible())) await page.keyboard.press("ControlOrMeta+b");
  if (tab) await page.getByTestId(`page-tab-${tab.toLowerCase()}`).click();
}

/** Accounts on the places desktop's four Accounts (`accounts-calm.ts`)
 * on `day`, in its Accounts or its Apps view. */
export async function openAccounts(page: Page, theme: Theme, size: Size, day: AccountsDay = "busy", view: "accounts" | "apps" = "accounts", motion = false): Promise<void> {
  await openCalm(page, theme, size, ACCOUNTS_T0, accountsSeams(day), { "aij.accounts.view": view }, motion);
  await goTo(page, "Accounts");
  if (view === "accounts") await expect(page.getByTestId("account-card")).toHaveCount(4);
  else await expect(page.getByTestId("accounts-app").first()).toBeVisible();
  // The runway read in (no dial waits on its first reading).
  if (view === "accounts") await expect(page.getByTestId("window-gauge").first()).toBeVisible();
}

/** An Account's page (its Overview), opened from its card's name. */
export async function openAccountPage(page: Page, theme: Theme, size: Size, name: string, day: AccountsDay = "busy", motion = false): Promise<void> {
  await openAccounts(page, theme, size, day, "accounts", motion);
  await page.getByTestId("account-card").filter({ has: page.getByTestId("account-name").getByText(name, { exact: true }) }).getByTestId("account-page").click();
  await expect(page.locator("[data-testid='account-page'][data-account-id]")).toBeVisible();
  await expect(page.getByTestId("account-limits").getByTestId("window-gauge").first()).toBeVisible();
}

/** An App's page (its Overview), opened from the rail's App header (at
 * 1280, where the rail is open; then the window at `size`). */
export async function openAppPage(page: Page, theme: Theme, size: Size, name: string, day: AccountsDay = "busy", motion = false): Promise<void> {
  await openCalm(page, theme, WIDE, ACCOUNTS_T0, accountsSeams(day), {}, motion);
  await page.locator(`[data-testid="place-page"][title="Open ${name}'s page"]`).click();
  await expect(page.getByTestId("page-name")).toHaveText(name);
  if (size.width !== WIDE.width) await page.setViewportSize(size);
}

/** AJ-E3612: Settings' panes, by their sidebar label. Models sits under
 * the AI row (its own label, indented); Your Macs shows once a Mac is
 * paired, as it is here. */
export const SETTINGS_PANES = ["General", "Desktop apps", "The Floor", "Accounts", "Sessions", "Switching", "Models", "Agent access", "Notifications", "Privacy", "Your Macs", "Keyboard", "Advanced"] as const;
export type SettingsPaneLabel = (typeof SETTINGS_PANES)[number];

/** AJ-E3612: the Settings world: the places desktop's four Accounts on a
 * busy day, with what Settings says something about: the Lab profile's
 * keep alive paused after three stops, the Old profile that can't be
 * started from here, the exact window's permission not asked yet (the
 * preview's own), one paired Mac, and two mutes. Generic names only. */
function settingsSeams(): Record<string, unknown> {
  const seams = accountsSeams("busy");
  const known = structuredClone(seams.__AIJ_PLACES__) as { places: { instance: string | null; paused: string | null; cannot_start: string | null }[] };
  for (const place of known.places) {
    if (place.instance === "Lab") place.paused = "it stopped 3 times in 10 minutes";
    if (place.instance === "Old") place.cannot_start = "its folder is gone";
  }
  return {
    ...seams,
    __AIJ_PLACES__: known,
    __AIJ_FLEET_PEERS__: [{ machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA", permission: "control", permission_label: "View + control", ask_each_time: true, paired_via: "code", paired_at_ms: ACCOUNTS_T0 - 86_400_000, last_seen_ms: ACCOUNTS_T0 - 60_000, connection: "link_off", protocol: null, connection_detail: null }],
    __AIJ_NOTICES__: { mutes: [{ scope: "kind", value: "finished", label: "Finished sessions" }, { scope: "project", value: "proj-payments", label: "payments-api" }] },
  };
}

/** A Settings pane on the Settings world, from the top bar's Settings and
 * the pane's sidebar row, as a user would. */
export async function openSettingsPane(page: Page, theme: Theme, size: Size, pane: SettingsPaneLabel, motion = false): Promise<void> {
  await openCalm(page, theme, size, ACCOUNTS_T0, settingsSeams(), {}, motion);
  await goTo(page, "Settings");
  const nav = page.getByRole("navigation", { name: "Settings" });
  await nav.getByRole("button", { name: pane, exact: true }).click();
  await expect(nav.getByRole("button", { name: pane, exact: true })).toHaveAttribute("aria-current", "page");
  await expect(page.locator("[data-testid^='settings-pane-']")).toBeVisible();
}

/** AJ-E3609: History's week: the gallery's every-status fixture (ended,
 * stopped and handed-over sessions yesterday, two that stopped with an
 * error, one a desktop app's crash) and four from earlier days (one you
 * stopped, one finished, one that stopped with an error, one archived). */
const DAY = 86_400_000;
const ENDED = allStatuses.sessions.find((s) => s.id === "sess-6")!;
const earlier = (id: string, title: string, daysAgo: number, over: Record<string, unknown> = {}) => ({ ...ENDED, id, title, conversation_id: `conv-${id}`, started_at_ms: ENDED.started_at_ms - daysAgo * DAY - 3_600_000, last_activity_ms: ENDED.last_activity_ms - daysAgo * DAY, ...over });
export const HISTORY_FIXTURE: FixtureSet = {
  ...allStatuses,
  sessions: [
    ...allStatuses.sessions,
    earlier("h-1", "Tidy the release notes", 2, { status: "stopped", account_id: "claude-personal", account_label: "Personal", project_id: "proj-2", git_branch: null }),
    earlier("h-2", "Speed up the test suite", 2),
    earlier("h-3", "Migrate the billing webhooks", 3, { status: "failed", needs_attention: "failed" }),
    earlier("h-4", "Rename the photo exports, first try", 4, { lifecycle: "archived", account_id: "claude-personal", account_label: "Personal", project_id: "proj-2", git_branch: null }),
  ],
};

/** History on its week (`HISTORY_FIXTURE`), `list` its Ended or Archived list. */
export async function openHistory(page: Page, theme: Theme, size: Size, list: "ended" | "archived" = "ended", motion = false): Promise<void> {
  await openCalm(page, theme, size, GATE_NOW, { __AIJ_FIXTURE__: HISTORY_FIXTURE }, {}, motion);
  await goTo(page, "History");
  if (list === "archived") await page.getByTestId("history-tab-archived").click();
  await expect(page.getByTestId("page-sessions")).toHaveAttribute("data-read", "read");
  if (list === "ended") await expect(page.getByTestId("page-session-row").first()).toBeVisible();
}

/** AJ-E3610: This Mac's state: calm (plenty of room, nothing left behind),
 * warning (getting tight: memory pressure and a growing swap, a session
 * working it hard, two processes left behind holding a port) or critical
 * (under pressure). */
export type MacDay = "calm" | "warning" | "critical";
const MAC_HEAVY: FixtureSet = { ...allStatuses, sessions: allStatuses.sessions.map((s) => (s.id === "sess-2" ? { ...s, cpu_pct: 96, rss_bytes: 3_200_000_000, child_count: 5 } : s)) };
const MAC_DAYS: Record<MacDay, Record<string, unknown>> = {
  calm: { __AIJ_FIXTURE__: allStatuses, __AIJ_MACHINE__: "plenty" },
  warning: { __AIJ_FIXTURE__: MAC_HEAVY, __AIJ_MACHINE__: "tight", __AIJ_LEFTOVERS__: [2, 1] },
  critical: { __AIJ_FIXTURE__: MAC_HEAVY, __AIJ_MACHINE__: "pressure", __AIJ_LEFTOVERS__: [2, 1] },
};

/** This Mac's page on `day`, opened from the top bar's line (or, narrow,
 * the folded rail's dot), on `tab` (its Overview when none). */
export async function openThisMac(page: Page, theme: Theme, size: Size, day: MacDay = "calm", tab?: string, motion = false): Promise<void> {
  await openCalm(page, theme, size, GATE_NOW, MAC_DAYS[day], {}, motion);
  await page.getByTestId("machine-status").or(page.getByTestId("machine-status-dot").getByRole("button")).filter({ visible: true }).first().click();
  await expect(page.getByTestId("this-mac-state")).toBeVisible();
  if (tab) await page.getByTestId(`page-tab-${tab}`).click();
}

/** The Processes page on the preview's made-up Mac (every state in the one
 * vocabulary: working, idle, left behind, didn't stop, waiting for its
 * parent, won't be touched, picked up), on `day`'s machine. */
export async function openProcesses(page: Page, theme: Theme, size: Size, motion = false): Promise<void> {
  await openCalm(page, theme, size, GATE_NOW, MAC_DAYS.warning, {}, motion);
  await goTo(page, "Processes");
  await expect(page.getByTestId("processes-page")).toBeVisible();
  await expect(page.getByTestId("process-stop-8123")).toBeVisible();
}

/** A paired Mac as Fleet lists it. */
const PEER = {
  machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA", permission: "view", permission_label: "View only",
  ask_each_time: false, paired_via: "code", paired_at_ms: GATE_NOW - 86_400_000, last_seen_ms: GATE_NOW - 60_000, connection: "connected", protocol: "v1.0", connection_detail: null,
};
/** AJ-E3610: your Macs: one connected, one whose link degraded (an older
 * version), one offline; or none paired yet. */
export type MacsDay = "paired" | "none";
export async function openMacs(page: Page, theme: Theme, size: Size, day: MacsDay = "paired", motion = false): Promise<void> {
  const peers =
    day === "none"
      ? []
      : [
          PEER,
          { ...PEER, machine_id: "machine-studio", label: "Studio", permission: "control", permission_label: "View + control", paired_via: "account", connection: "degraded", protocol: "v1.1", connection_detail: "Peer v1.1, this Mac v1.0 — telemetry only until both are updated" },
          { ...PEER, machine_id: "machine-imac", label: "Office iMac", connection: "offline", last_seen_ms: GATE_NOW - 3 * 3_600_000 },
        ];
  await openCalm(page, theme, size, GATE_NOW, { __AIJ_FIXTURE__: allStatuses, __AIJ_FLEET_PEERS__: peers, __AIJ_LINK__: { enabled: true, port: 47821, error: null } }, {}, motion);
  await goTo(page, "Fleet");
  await expect(page.getByTestId("fleet-this-mac")).toBeVisible();
}

/** AJ-E3604: Projects on `day`'s twelve projects (`projects-calm.ts`),
 * from the top bar, its rows and their needs read in. */
export async function openProjects(page: Page, theme: Theme, size: Size, day: ProjectsDay = "typical", motion = false): Promise<void> {
  await openCalm(page, theme, size, GATE_NOW, projectsSeams(day), {}, motion);
  await goTo(page, "Projects");
  await expect(page.getByTestId("project-row")).toHaveCount(12);
  await expect(page.getByTestId("project-row-needs").first()).toBeVisible();
  await expect(page.getByTestId("project-row-tokens").first()).not.toHaveText("…");
}

/** A project's page on `day`, opened from its Projects row, on `tab`
 * (its Overview when none). */
export async function openProjectPage(page: Page, theme: Theme, size: Size, name: string, day: ProjectsDay = "busy", tab?: string, motion = false): Promise<void> {
  await openProjects(page, theme, size, day, motion);
  await page.getByTestId("project-row").filter({ hasText: name }).first().click();
  await expect(page.getByTestId("page-name")).toHaveText(name);
  if (tab) await page.getByTestId(`page-tab-${tab}`).click();
  else await expect(page.getByTestId("project-summary")).toBeVisible();
}
