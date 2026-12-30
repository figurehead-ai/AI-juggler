import type { FixtureSet } from "../../src/preview/fixtures";
import type { InstanceInfo } from "../../src/types/generated/InstanceInfo";
import { expect } from "@playwright/test";
import { NARROW_RAIL_PX } from "../../src/lib/window";
export { NARROW_RAIL_PX };

/**
 * Deterministic fixture sets for the visual harness (AJ-E802 Req.1):
 * every SessionStatus value, quota honesty tiers where the current
 * read-model carries them, and honest-empty variants.
 */
const baseAccounts = [
  { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in" },
  { id: "claude-personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in" },
  { id: "fake-desk", provider: "fake-desktop", label: "Fake Desk", plan: null, login_state: "logged_in", preview_opt_in: true },
];

const baseProfiles = [
  { id: "p-1", name: "Main", account_id: "claude-work", account_label: "Work Max", provider: "claude-code", model: "opus", default_cwd: null },
  { id: "p-2", name: "Main", account_id: "claude-personal", account_label: "Personal", provider: "claude-code", model: null, default_cwd: null },
  { id: "p-3", name: "App", account_id: "fake-desk", account_label: "Fake Desk", provider: "fake-desktop", model: null, default_cwd: null },
];

// One session per SessionStatus (model.rs:188 + Stopped). Rows carry the
// full AJ-E401 read model: nulls where a real row would have no source
// (never zeros), quota/token/resource data only where measured.
const T0 = 1_728_800_000_000; // pinned clock base (deterministic)
/** AJ-E3603: each session's own title, as the tool names a session from
 * its first prompt, so captures read like a real day ("Fix the flaky
 * login test"), never "Session started 8:30 AM" in every row. A spec that
 * tests the untitled fallback (D-96) clears `title` on the rows it means. */
const SESSION_TITLES = [
  "Set up the billing webhooks",
  "Fix the flaky login test",
  "Draft the migration plan",
  "Refactor the read model",
  "Tidy the blog's images",
  "Add retries to the sync job",
  "Plan the trip notes app",
  "Port the settings parser",
  "Write the onboarding copy",
  "Sketch the pricing page",
  "Summarise the support inbox",
  "Rename the photo exports",
] as const;
const mk = (n: number, status: InstanceInfo["status"], label: string): InstanceInfo => {
  const work = label === "Work Max";
  const active = !["finished", "stopped", "failed", "handed_over"].includes(status);
  const attention: InstanceInfo["needs_attention"] =
    status === "waiting_user"
      ? "waiting_user"
      : status === "stuck"
        ? "stuck"
        : status === "quota_blocked"
          ? "quota_blocked"
          : status === "failed"
            ? "failed"
            : null;
  const quota: InstanceInfo["quota"] =
    status === "running"
      ? { used_percentage: 42.5, resets_at_ms: T0 + 3_600_000, confidence: "computed" }
      : status === "quota_blocked"
        ? { used_percentage: 100, resets_at_ms: T0 + 7_200_000, confidence: "measured" }
        : null;
  return {
    id: `sess-${n}`,
    title: SESSION_TITLES[(n - 1) % SESSION_TITLES.length],
    launch_recipe_id: work ? "p-1" : "p-2",
    provider: "claude-code",
    // AJ-E510: false by default; the recovery captures flip it per row.
    adopted: false,
    account_id: work ? "claude-work" : "claude-personal",
    account_label: label,
    // AJ-E412: sess-8 carries the drift fixture (launched opus, observed
    // running sonnet-5 via an in-session /model change); other Work rows
    // are launch-only (not verified live); Personal rows have neither.
    model: n === 8 ? "sonnet-5" : work ? "opus" : null,
    launch_model: work ? "opus" : null,
    running_model: n === 8 ? "sonnet-5" : null,
    model_source: n === 8 ? "in-session" : work ? "launch" : "unknown",
    status,
    quota,
    tokens:
      status === "running"
        ? { input: 12_345, output: 6_789, cache_read: 100, cache_write: 200, reasoning: 42 }
        : null,
    cpu_pct: status === "running" ? 3.5 : null,
    // A Claude Code session as measured on a real Mac (126–208 MB, AJ-E1535).
    rss_bytes: status === "running" ? 180_000_000 : null,
    child_count: active ? (status === "running" ? 2 : null) : 0,
    subtask_count: null,
    git_branch: work ? "feat/read-model" : null,
    git_dirty_count: null,
    needs_attention: attention,
    attention:
      attention === null
        ? null
        : {
            // At its limit and still open (`limit_hit`): it waits on the
            // user. One that ended there (`quota_exit`) is closed, no need.
            rule: attention === "waiting_user" ? "waiting_prompt" : attention === "stuck" ? "stuck_no_output" : attention === "quota_blocked" ? "limit_hit" : "quota_exit",
            inputs:
              attention === "waiting_user"
                ? ["prompt alive", `no output ${n}m`]
                : attention === "stuck"
                  ? [`no output ${n}m`, "threshold 5m", "cpu 0.3%", `transcript stale ${n}m`]
                  : ["exit code 1", "rate-limit signature in output"],
            since_ms: T0 - n * 3_500_000,
          },
    started_at_ms: T0 - n * 3_600_000,
    last_activity_ms: T0 - n * 3_500_000,
    machine_id: "this-mac",
    kind: "terminal",
    isolation_label: null,
    project_id: work ? "proj-1" : "proj-2",
    // Every session past starting is on a conversation (it can be carried
    // to another account); the running one keeps the real-looking id.
    conversation_id: status === "running" ? "822e4125-e07d-4866-9954-ec9295efb079" : status === "starting" ? null : `conv-${n}`,
  };
};

/** The clock `allStatuses` was written against (its times are T0 less a
 * few minutes or hours): a spec that pins another clock sees them moved
 * to it (`src/preview/fixtures.ts`). */
const FIXTURE_NOW = T0;

export const allStatuses: FixtureSet = {
  now_ms: T0,
  accounts: baseAccounts,
  profiles: baseProfiles,
  sessions: [
    mk(1, "starting", "Work Max"),
    mk(2, "running", "Work Max"),
    mk(3, "waiting_user", "Personal"),
    mk(4, "stuck", "Work Max"),
    mk(5, "quota_blocked", "Personal"),
    mk(6, "finished", "Work Max"),
    mk(7, "stopped", "Personal"),
    mk(8, "failed", "Work Max"),
    mk(9, "handed_over", "Personal"),
    // AJ-E413: desktop-kind rows under the fake-desktop provider —
    // running, exited, crashed. Desktop apps in this fixture have no
    // transcript, quota feed, conversation, or model: those fields are
    // null (D-06), resources only where measured.
    {
      ...mk(10, "running", "Personal"),
      id: "sess-desktop-1",
      launch_recipe_id: "p-3",
      account_id: "fake-desk",
      account_label: "Fake Desk",
      provider: "fake-desktop",
      kind: "desktop",
      isolation_label: "Single-account app — Juggler tracks, cannot isolate",
      model: null,
      launch_model: null,
      running_model: null,
      model_source: "unknown",
      quota: null,
      tokens: null,
      cpu_pct: 2.4,
      rss_bytes: 88_000_000,
      child_count: 1,
      needs_attention: null,
      attention: null,
      git_branch: null,
      project_id: "proj-3",
      conversation_id: null,
    },
    {
      ...mk(11, "finished", "Personal"),
      id: "sess-desktop-2",
      launch_recipe_id: "p-3",
      account_id: "fake-desk",
      account_label: "Fake Desk",
      provider: "fake-desktop",
      kind: "desktop",
      isolation_label: "Single-account app — Juggler tracks, cannot isolate",
      model: null,
      launch_model: null,
      running_model: null,
      model_source: "unknown",
      quota: null,
      tokens: null,
      cpu_pct: null,
      rss_bytes: null,
      child_count: 0,
      needs_attention: null,
      attention: null,
      git_branch: null,
      project_id: "proj-3",
      conversation_id: null,
    },
    {
      ...mk(12, "failed", "Personal"),
      id: "sess-desktop-3",
      launch_recipe_id: "p-3",
      account_id: "fake-desk",
      account_label: "Fake Desk",
      provider: "fake-desktop",
      kind: "desktop",
      isolation_label: "Single-account app — Juggler tracks, cannot isolate",
      model: null,
      launch_model: null,
      running_model: null,
      model_source: "unknown",
      quota: null,
      tokens: null,
      cpu_pct: null,
      rss_bytes: null,
      child_count: 0,
      // Crashed (exit code 7): the failed badge comes from the status;
      // no heuristic rule was recorded — attention stays null.
      attention: null,
      git_branch: null,
      project_id: "proj-3",
      conversation_id: null,
    },
  ],
  projects: [
    { id: "proj-1", root: "/Users/dev/ai-juggler", name: "ai-juggler", last_activity_ms: T0 - 60_000, active_instance: null, accounts_used: ["Work Max"], instance_count: 5, history_sessions: 12, history_last_used_ms: null, repo: null },
    { id: "proj-2", root: "/Users/dev/storefront", name: "storefront", last_activity_ms: T0 - 3_600_000, active_instance: null, accounts_used: ["Personal"], instance_count: 4, history_sessions: 7, history_last_used_ms: null, repo: null },
    { id: "proj-3", root: "/Users/dev/sacrificial", name: "sacrificial", last_activity_ms: T0 - 600_000, active_instance: null, accounts_used: ["Fake Desk"], instance_count: 3, history_sessions: 0, history_last_used_ms: null, repo: null },
  ],
  stats: { accounts: 3, profiles: 3, active_sessions: 3, ledger_degraded: false },
};

export const honestEmpty: FixtureSet = {
  accounts: [],
  profiles: [],
  sessions: [],
  projects: [],
  stats: { accounts: 0, profiles: 0, active_sessions: 0, ledger_degraded: false },
};

export const readyHome: FixtureSet = {
  accounts: [
    { id: "a1", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_out" },
    { id: "a2", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in" },
  ],
  profiles: [],
  sessions: [],
  projects: [],
  stats: { accounts: 2, profiles: 0, active_sessions: 0, ledger_degraded: false },
};

/**
 * AJ-E805: the product's promised scale — 10 Accounts over three
 * Providers, 50 Instances in every status, 20 Projects.
 */
export const atScale: FixtureSet = (() => {
  const providers = ["claude-code", "codex", "zcode"] as const;
  const accounts = Array.from({ length: 10 }, (_, i) => ({
    id: `acct-${i}`,
    provider: providers[i % 3],
    label: `Account ${String(i).padStart(2, "0")}`,
    plan: null,
    login_state: "logged_in",
  }));
  const profiles = accounts.map((account, i) => ({
    id: `p-${i}`,
    name: "Main",
    account_id: account.id,
    account_label: account.label,
    provider: account.provider,
    model: null,
    default_cwd: null,
  }));
  const statuses: InstanceInfo["status"][] = [
    "running", "running", "running", "waiting_user", "stuck", "quota_blocked", "starting", "finished", "stopped", "failed",
  ];
  const sessions = Array.from({ length: 50 }, (_, n) => {
    const account = accounts[n % 10]!;
    const base = mk(n + 1, statuses[n % statuses.length]!, account.label);
    return {
      ...base,
      id: `scale-${n}`,
      launch_recipe_id: `p-${n % 10}`,
      provider: account.provider,
      account_id: account.id,
      account_label: account.label,
      project_id: `proj-${n % 20}`,
      git_branch: `feat/task-${n}`,
    };
  });
  const projects = Array.from({ length: 20 }, (_, i) => ({
    id: `proj-${i}`,
    root: `/Users/dev/project-${String(i).padStart(2, "0")}`,
    name: `project-${String(i).padStart(2, "0")}`,
    last_activity_ms: T0 - i * 600_000,
    active_instance: null,
    accounts_used: [accounts[i % 10]!.label],
    instance_count: sessions.filter((s) => s.project_id === `proj-${i}`).length,
    history_sessions: 10 + i, history_last_used_ms: null, repo: null,
  }));
  return {
    accounts,
    profiles,
    sessions,
    projects,
    stats: { accounts: 10, profiles: 10, active_sessions: sessions.filter((s) => ["running", "starting", "waiting_user", "stuck", "quota_blocked"].includes(s.status)).length, ledger_degraded: false },
  };
})();

/** Switch preflights for the wizard and 1-click doors (AJ-E206/E804). */
export const DOOR_WIZARD = {
  mechanism: "transplant",
  fidelity: "F2",
  fidelity_words: "Same conversation, another account",
  score: 0.78,
  warnings: ["This conversation was compacted. Early detail carries as text, not as live memory — it may ask about early decisions."],
  zombies: [],
  diff_snapshotted: true,
  source_live: true,
  experimental_copy: "Beta: the whole session moves, with its subagents and file history. The source stays resumable.",
  door: "wizard" as const,
  wizard_steps: ["Target", "What's carried", "Confirm"],
  wizard_reasons: ["This isn't the usual account for this project."],
  usual_account: false,
  carry: { carried: ["The whole conversation", "Project rules", "Your uncommitted changes"], regenerated: [], dropped: ["The task list"] },
};
export const DOOR_ONECLICK = {
  ...DOOR_WIZARD,
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  warnings: [],
  door: "one-click" as const,
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: { carried: ["The whole conversation", "Project rules", "Your uncommitted changes", "Connected tools (MCP servers)", "Skills and commands", "Model choice"], regenerated: [], dropped: [] },
};

/**
 * D-25: opens a top-level screen the way a user does — Home, Accounts,
 * History and Settings sit in the header (Fleet too, once a Mac is
 * paired); Triage, Overview, Usage, Fleet and Processes wait under More.
 */
export async function goTo(page: import("@playwright/test").Page, name: string): Promise<void> {
  const main = page.getByRole("navigation", { name: "Main" });
  // The header first: counted before it's drawn, every screen looked
  // absent and fell to your menu (the 0.4.1 gate's timeouts).
  await main.getByRole("button", { name: "Home", exact: true }).waitFor();
  const direct = main.getByRole("button", { name, exact: true });
  // 0.5.1 F57: in a narrow bar the last tabs are behind More (its menu
  // says each by name), and the bar folds as its counts land: a tab seen
  // a moment ago may have gone behind More, so each way is tried in turn.
  const more = main.getByTestId("nav-more");
  for (let attempt = 0; attempt < 3; attempt += 1) {
    if ((await direct.count()) > 0) {
      const clicked = await direct.first().click({ timeout: 3000 }).then(() => true, () => false);
      if (clicked) return;
    }
    if ((await more.count()) > 0) {
      await more.click();
      const line = page.getByTestId("nav-more-menu").getByRole("menuitem").filter({ has: page.locator("[data-label]", { hasText: new RegExp(`^${name}$`) }) });
      if ((await line.count()) > 0) {
        await line.first().click();
        return;
      }
      await page.keyboard.press("Escape");
    }
    if ((await direct.count()) === 0 && (await more.count()) === 0) break;
  }
  // AJ-E2507: Settings and the old More (This Mac, Processes, Privacy)
  // are in your menu, behind the avatar. D-49: Fleet ("My Macs") is in it
  // only with a Figurehead account; otherwise ⌘⇧F opens it, as here.
  if (name === "Fleet") {
    await page.evaluate(() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "fleet" } })));
    return;
  }
  await openUserMenu(page);
  await page.getByRole("menu", { name: "Your menu" }).getByRole("menuitem", { name: new RegExp(`^${name}\\b`) }).click();
}

/** AJ-E2507: opens your menu (the avatar), once. */
export async function openUserMenu(page: import("@playwright/test").Page): Promise<void> {
  const menu = page.getByRole("menu", { name: "Your menu" });
  if (await menu.isVisible()) return;
  await page.getByTestId("user-menu-button").click();
  await menu.waitFor();
}

/** AJ-E2110: opens one of Settings' panes from its sidebar. */
export async function settingsPane(page: import("@playwright/test").Page, name: string): Promise<void> {
  await page.getByRole("navigation", { name: "Settings" }).getByRole("button", { name, exact: true }).click();
}

/**
 * AJ-E2104: the rail's View (Show, Only) sits behind its View button
 * (⇧V); open it (once) before using it. 0.3: Group by is the rail's own
 * switch (`groupBy`).
 */
export async function openFilters(page: import("@playwright/test").Page): Promise<void> {
  const panel = page.getByTestId("rail-view");
  if (await panel.isVisible()) return;
  await page.getByTestId("rail-view-button").click();
  await panel.waitFor();
}

/** 0.3: the rail's grouping switch (App · Project · Account · Pool):
 * one click. */
export async function groupBy(page: import("@playwright/test").Page, name: "App" | "Project" | "Account" | "Pool"): Promise<void> {
  await page.getByRole("radiogroup", { name: "Group sessions by" }).getByRole("radio", { name, exact: true }).click();
}

/** A rail group's Open door (a pool's, a project's): it shows on hover
 * and keyboard focus (0.4). Done when `opened` (the page the door opens)
 * shows. The rail's lines can move under a still pointer: after Group by,
 * a Needs you notice the backend sends after the rail's first paint lands
 * above the headers and moves them ~90 px down. Then either the door hides
 * before the click (the click times out: hover and click again), or it
 * lands between the press and the release: the press is on the door, the
 * release on the line that took its place, so no click reaches the door,
 * yet Playwright's click resolves (it checks only the press's target).
 * That second case is why the page is the proof, not the click: PR #218's
 * a11y (6/6) waited 5 s for a pool page that was never asked for. */
export async function openRailGroup(page: import("@playwright/test").Page, name: string, opened: import("@playwright/test").Locator): Promise<void> {
  const header = page.getByTestId("place-header").filter({ hasText: name });
  const door = header.getByRole("button", { name: new RegExp(`^Open ${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`) });
  await expect(async () => {
    if (await opened.isVisible()) return;
    await header.hover();
    await door.click({ timeout: 2_000 });
    await expect(opened).toBeVisible({ timeout: 2_000 });
  }).toPass({ timeout: 20_000 });
}

/** AJ-E2316: the rail at rest before a capture: no "N new above" pill, and
 * every line's place unchanged across several checks (a late notice drawn,
 * a reorder held while the pointer was in the list applied). The gallery
 * waits on `data-loading-parts` the same way; a capture taken while lines
 * still moved differed by thousands of pixels (CI, bde5fa4d8, 91-pools). */
export async function railStill(page: import("@playwright/test").Page): Promise<void> {
  const rail = page.getByTestId("rail");
  let last = "";
  await expect
    .poll(
      async () => {
        const now = await rail.evaluate((el) =>
          Array.from(el.querySelectorAll<HTMLElement>("[data-line-key]"))
            .map((line) => `${line.dataset.lineKey}:${Math.round(line.getBoundingClientRect().top)}`)
            .join("|"),
        );
        const same = now === last;
        last = now;
        return same;
      },
      { intervals: [200, 250, 250, 300, 400, 500], timeout: 10_000 },
    )
    .toBe(true);
  await expect(page.getByTestId("rail-new-above")).toHaveCount(0);
}

/** A rail group's Open door, shown by hovering it (for a capture of it). */
export async function hoverRailGroup(page: import("@playwright/test").Page, name: string): Promise<void> {
  const header = page.getByTestId("place-header").filter({ hasText: name });
  await expect(async () => {
    await header.hover();
    await expect(header.getByRole("button", { name: new RegExp(`^Open `) })).toBeVisible({ timeout: 1_000 });
  }).toPass({ timeout: 20_000 });
}

/** AJ-E2104: the rail's View as kept, then the page again. */
export async function railViewAs(page: import("@playwright/test").Page, view: Record<string, unknown>): Promise<void> {
  await page.evaluate((value) => localStorage.setItem("aij.rail.view.v1", JSON.stringify(value)), view);
  await page.reload();
  await expect(page.getByTestId("rail")).toBeVisible();
  // The reload draws the rail's History projects before its sessions
  // load (their rows wait behind "Loading sessions"): a spec that took
  // the first project's ⋯ then got History's (marks-gallery, 0.5 triage).
  await expect(page.getByTestId("rail").getByRole("status", { name: "Loading sessions" })).toHaveCount(0);
}

/**
 * AJ-E2104: galleries written for the project board (every session
 * status drawn, by project) keep reading it: the Project lens with ended
 * ones shown, unless the spec keeps its own View. The default, by place,
 * is places-gallery's. Call once at a spec file's top.
 */
export function projectBoardByDefault(spec: { beforeEach: (fn: (args: { page: import("@playwright/test").Page }) => Promise<void>) => void }): void {
  spec.beforeEach(async ({ page }) => {
    await page.addInitScript(() => {
      if (localStorage.getItem("aij.rail.view.v1") === null) {
        localStorage.setItem("aij.rail.view.v1", JSON.stringify({ group: "project", show: { ended: true } }));
      }
    });
  });
}

/** AJ-E2104: the Project lens (projects' groups and their headers). */
export async function projectLens(page: import("@playwright/test").Page): Promise<void> {
  await railViewAs(page, { group: "project" });
}

/** 0.3: choosing in a Picker (the shared control in place of the
 * system select): open it, click the line with that label. */
export async function pick(page: import("@playwright/test").Page, picker: import("@playwright/test").Locator, label: string | RegExp): Promise<void> {
  const exact = typeof label === "string" ? new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`) : label;
  await picker.click();
  await page.getByRole("menuitemradio").filter({ has: page.locator("[data-choice-label]", { hasText: exact }) }).first().click();
}

/** AJ-E2104: Only › Mac in the View ("all" puts it back). */
export async function onlyMac(page: import("@playwright/test").Page, value: string): Promise<void> {
  await openFilters(page);
  // 0.3: Only › Mac is a submenu of values (never a system select).
  await page.getByTestId("rail-view-only-mac").click();
  await page.getByTestId(`rail-view-only-mac-${value}`).click();
}

/** AJ-E2104: a session started outside AI Juggler, by its page (its
 * row's menu: Open its page). Quiet places shown, so its row is drawn. */
export async function openOutsidePage(page: import("@playwright/test").Page): Promise<void> {
  await railViewAs(page, { group: "place", show: { quiet: true } });
  // A row's click opens its page here (its ↗ is the way to its app).
  await page.locator("[data-testid='rail'] [data-conversation-id]").first().click();
}

/**
 * D-25: a session's ranked switch list sits behind "Switch account…"
 * (open by itself only when the session hit its limit). Opens it once.
 */
/**
 * A session page's terminal loads on first use (#173), and xterm draws
 * its text a moment later: a shot with the terminal in the frame waits
 * until the preview terminal has drawn, or it races xterm (an empty pane
 * on some runs, its text on others — PR 194's held-stop cell).
 */
export async function terminalDrawn(page: import("@playwright/test").Page): Promise<void> {
  await expect(page.locator(".xterm-rows")).toContainText("Ask anything");
}

/** The session's switch list, open: as the card's list when it's open
 * already (the limit hit), else Switch account…'s dialog (0.3.2; the side
 * column's button, D-143). */
export async function openSwitch(page: import("@playwright/test").Page): Promise<void> {
  // The card's list counts only while it is on screen: on a narrow page
  // (800 px, 200 % zoom) the side column folds to its edge (AJ-E2114) and
  // its cards are kept but hidden, so Switch account… is the way in. Never
  // wait for the card: a folded column's card may never show.
  const section = page.getByTestId("handover-section");
  if ((await section.isVisible()) && (await section.getAttribute("data-open")) !== null) return;
  await page.getByTestId("switch-account").click();
  await expect(page.getByTestId("continue-dialog")).toBeVisible();
}

/**
 * AJ-E2114: a session page's side column on screen, as a user opens it.
 * Beside the page while there's room; on a narrower page (1024 wide with
 * the rail's list open, 800 px, 200 % zoom) it folds to a slim edge, never
 * stacked under the conversation, and the edge's toggle floats it over
 * the page. No-op while the column shows.
 */
export async function showSessionSide(page: import("@playwright/test").Page): Promise<void> {
  const side = page.getByTestId("session-side");
  const edge = page.getByTestId("side-edge-toggle");
  await expect(side.or(edge)).toBeVisible();
  // The column measures its page after the first frame; let it settle.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  if (await side.isVisible()) return;
  await edge.click();
  await expect(page.getByTestId("side-float")).toBeVisible();
}

/**
 * Opens the session `id` from the rail: its row in the list, or its icon
 * in the folded column (which shows only what's open, so an ended one
 * needs openRailList there first). Never the app's header.
 *
 * A spec names the session it is about. "The first Work Max row" was a
 * different session per lens and per width (sess-8 in a wide Project
 * lens, sess-4 in the App lens and the folded column), and what an ended
 * session's page shows changed in 0.4.4 (D-103.3: its switch card stays
 * folded and looks for room only once opened; D-103.11: its conversation
 * when its output wasn't kept, not a terminal). allStatuses' Work Max
 * sessions: sess-2 is working, sess-4 probably stuck (both live: a
 * terminal, the switch list at once), sess-8 stopped with an error
 * (ended: Relaunch, a worktree's removal; the model-drift fixture).
 */
export async function openRailSession(page: import("@playwright/test").Page, id: string): Promise<void> {
  const button = page.getByTestId("rail").locator(`button[data-instance-id="${id}"]`).first();
  await expect(button).toBeVisible();
  await button.click();
  await expect(button).toHaveAttribute("aria-current", "true");
}

/** The ranked rows of the switch list, wherever it shows: the dialog
 * while it's open (the card then says so), else the card. */
export function switchRows(page: import("@playwright/test").Page): import("@playwright/test").Locator {
  return page.locator("[data-testid='continue-dialog'] button[data-row]:not(:disabled), [data-testid='handover-section'] button[data-row]:not(:disabled)");
}

/**
 * D-25 (AJ-E1020): at NARROW_RAIL_PX (1100 px, deep/11 §3) and wider the rail shows exactly the stored
 * density (Settings › Appearance); narrower, a non-Minimal rail folds to
 * its icon column by itself. Waits for the rail and, where it is the
 * list, for the list.
 */
export async function expectRail(page: import("@playwright/test").Page): Promise<void> {
  const rail = page.getByTestId("rail");
  await expect(rail).toBeVisible();
  const stored = (await page.evaluate(() => localStorage.getItem("aij.density"))) ?? "comfortable";
  const wide = (page.viewportSize()?.width ?? 1280) >= NARROW_RAIL_PX;
  await expect(rail).toHaveAttribute("data-density", wide || stored === "minimal" ? stored : "minimal");
  if (wide && stored !== "minimal") await expect(page.getByTestId("instance-board")).toBeVisible();
}

/**
 * D-25 (AJ-E1020): a narrow window folds the rail to session icons; a
 * project row needs the list, which ⌘B opens for now. No-op when the
 * list already shows.
 */
export async function openRailList(page: import("@playwright/test").Page): Promise<void> {
  const rail = page.getByTestId("rail");
  await expect(rail).toBeVisible();
  if ((await rail.getAttribute("data-density")) === "minimal") {
    // The folded column's own door to the list (the 0.3 re-render), as a
    // user would find it; ⌘B where a test's rail has none.
    const door = page.getByTestId("rail-folded-show-list");
    if (await door.isVisible()) await door.click();
    else await page.keyboard.press("ControlOrMeta+b");
    await expect(page.getByTestId("instance-board")).toBeVisible();
  }
}
