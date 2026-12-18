/**
 * AJ-E802 — visual states harness.
 *
 * Captures the seed-set screens (WorkflowRail with all 9 session
 * statuses, session/inspector panel, onboarding detect) across the
 * required viewport × theme matrix against the mocked bridge with
 * deterministic fixtures. States that do not exist yet are recorded as
 * NOT CAPTURED with the owning task — never silently omitted.
 *
 * Run: pnpm --dir ui visual:capture   (writes docs/qa/evidence/_gallery/)
 */
import { test, expect, gate, settle } from "./axe-gallery";
import { mkdirSync, writeFileSync, appendFileSync, rmSync } from "node:fs";
import { resolve } from "node:path";

// Playwright runs with cwd = config dir (ui/).
const GALLERY_ROOT = resolve(process.cwd(), "../docs/qa/evidence/_gallery");
import { EXAMPLE_GITHUB_OFFER } from "../../src/preview/mcp-secret-offer";
import { EXAMPLE_SETUP_NOTES, EXAMPLE_SETUP_NOTES_HANDOVER } from "../../src/preview/switch-setup";
import { EXAMPLE_MOVE_OFFER } from "../../src/preview/switch-move";
import { previewMac } from "../../src/preview/processes-fixture";
import { allStatuses, honestEmpty, openRailGroup, readyHome, goTo, groupBy, openFilters, openSwitch, expectRail, openRailList, settingsPane, onlyMac, projectBoardByDefault, terminalDrawn, NARROW_RAIL_PX, switchRows, openRailSession, showSessionSide } from "./fixtures";
import { away, digestFeed } from "./fixtures/home-feed";
import { gateTime } from "./gate-time";

// AJ-E2104: these galleries read the project board, every status drawn.
projectBoardByDefault(test);

const GALLERY = GALLERY_ROOT;
const NOT_CAPTURETED = resolve(GALLERY, "not-captured.md");

const VIEWPORTS = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 }, // Tauri minimum
  { name: "390x844", width: 390, height: 844 }, // collapsed-rail check
] as const;

const THEMES = ["dark", "light"] as const;

const T0 = 1_728_800_000_000;

/**
 * Frames a capture on `target`: scrolls its scrolling ancestor so the
 * target's top (or, with `edge: "end"`, its bottom) sits `gap` px inside
 * the visible area, clear of the top bar — instead of scrollIntoView,
 * which leaves a heading just above the target cut at the edge.
 */
async function frameOn(target: import("@playwright/test").Locator, { gap = 16, edge = "start" }: { gap?: number; edge?: "start" | "end" } = {}): Promise<void> {
  await target.evaluate(
    (element, { gap: g, edge: e }) => {
      let scroller = element.parentElement;
      while (scroller && !(/(auto|scroll)/.test(getComputedStyle(scroller).overflowY) && scroller.scrollHeight > scroller.clientHeight)) scroller = scroller.parentElement;
      const view = scroller ?? document.scrollingElement!;
      const frame = scroller ? scroller.getBoundingClientRect() : { top: 0, bottom: window.innerHeight };
      const box = element.getBoundingClientRect();
      view.scrollTop += e === "start" ? box.top - frame.top - g : box.bottom - frame.bottom + g;
    },
    { gap, edge },
  );
  await target.page().evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
}

function noteNotCaptured(screen: string, state: string, reason: string) {
  appendFileSync(
    NOT_CAPTURETED,
    `| ${screen} | ${state} | NOT CAPTURED: ${reason} |\n`,
  );
}

// Once per worker, before its first test: a beforeEach that runs once,
// not a beforeAll. Playwright keeps a file's tests that share a beforeAll
// in as few groups as there are workers, so CI's a11y shards, split by
// test, got 348, 174, 171 and 15 tests (ADR-0024); without one, each test
// is its own group and the shards come out even.
let galleryReady = false;
test.beforeEach(() => {
  if (galleryReady) return;
  mkdirSync(GALLERY, { recursive: true });
  for (const screen of ["01-rail", "01-rail-density", "01-rail-sort", "05-session-panel", "06-inspector", "07-inspector-content", "08-inspector-aggregate", "09-quality", "11-renewal", "12-model", "13-desktop", "14-focus", "15-preview", "17-ledger", "18-ports", "20-kill", "21-tiers", "22-recovery", "23-alerts", "24-fleet", "25-costs", "26-quota", "27-ranking", "28-switch", "29-door", "30-switchback", "31-redaction", "32-graph", "33-beta", "37-flows", "38-flows-cde", "39-import", "40-login", "41-policy", "42-fleet", "43-pairing", "44-settings", "45-remote", "46-fleet-board", "47-remote-focus", "48-remote-cleanup", "49-fleet-sync", "50-cross-switch", "51-identity", "52-worktree", "53-parked", "54-summary", "55-triage", "56-history", "57-backup", "58-updates", "59-vault", "60-cloud-backup", "61-account-macs", "71-add-account", "72-tool-view", "75-feedback", "76-keys"]) {
    mkdirSync(resolve(GALLERY, screen), { recursive: true });
  }
  writeFileSync(NOT_CAPTURETED, "# Not captured (explicit omissions)\n\n| Screen | State | Reason |\n|---|---|---|\n");
  // Loading/error states do not exist yet — recorded, not hidden.
  // AJ-E1503: the rail's loading placeholders are captured in 75-feedback.
  noteNotCaptured("05-session-panel", "loading (skeleton)", "pending AJ-E405+ (state emission not yet implemented)");
  for (const screen of ["01-rail", "05-session-panel"]) {
    noteNotCaptured(screen, "error (banner + retained data)", "pending AJ-E405+ (error states not yet implemented)");
  }
  galleryReady = true;
});

// 0.5.1 batch B3 (F51's rule): the rail and the session page are captured
// at the window's sizes only; 390×844 is below its minimum (1024×680,
// tauri.conf.json), a layout no one can get. 1024 keeps the folded rail.
const WINDOW_VIEWPORTS = VIEWPORTS.filter((vp) => vp.width >= 1024);

for (const theme of THEMES) {
  for (const vp of WINDOW_VIEWPORTS) {
    test(`rail — all statuses — ${vp.name} — ${theme}`, gate("01-rail"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", theme);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          localStorage.setItem("aij.ready.skipped", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          // Pin the clock for deterministic "ago" labels.
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      if (vp.width < NARROW_RAIL_PX) {
        // D-25 (AJ-E1020): narrow windows fold the rail to its icon column.
        await expect(page.getByTestId("rail")).toHaveAttribute("data-density", "minimal");
        await expect(page.getByTestId("rail").getByRole("button", { name: /Work Max/ }).first()).toBeVisible();
      } else {
        await expectRail(page); // D-25: the list, or its icon column when narrow
        await expect(page.locator('[data-instance-id="sess-9"]').first()).toContainText("Ended"); // handed over: AJ-E2104's word
      }
      await page.screenshot({
        path: resolve(GALLERY, `01-rail/all-statuses-${vp.name}-${theme}.png`),
        fullPage: false,
      });
    });

    test(`session panel — populated — ${vp.name} — ${theme}`, gate("05-session-panel"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", theme);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // D-25 (AJ-E1020): below NARROW_RAIL_PX the rail is its icon column.
      await expect(page.getByTestId("rail")).toHaveAttribute("data-density", vp.width < NARROW_RAIL_PX ? "minimal" : "comfortable");
      // sess-4 (Work Max, probably stuck, still live) at every size: the
      // icon column lists only what's open. The rail's order used to open
      // sess-8 when wide, which has ended: since 0.4.4 its switch card
      // stays folded and quiet (D-103.3), not this populated panel.
      await openRailSession(page, "sess-4");
      await expect(page.getByTestId("handover-section")).toBeVisible();
      await expect(page.getByTestId("handover-teaser")).toBeVisible(); // a live one's card, not the quiet line
      await page.screenshot({
        path: resolve(GALLERY, `05-session-panel/populated-${vp.name}-${theme}.png`),
      });
    });

    test(`rail — honest empty — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", theme);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: honestEmpty, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // AJ-E406: the empty work area is the fleet-at-a-glance summary
      // (RightInspector, Req.4) — never a blank panel.
      // D-25: with no accounts, Home is one plain next step: the Welcome's
      // Get started, which opens the setup wizard (AJ-E1524, AJ-E1545;
      // 0.5.1 F20), its scan line landed.
      await expect(page.getByTestId("home-empty-accounts")).toBeVisible();
      await expect(page.getByRole("button", { name: "Get started" })).toBeVisible();
      await expect(page.getByTestId("welcome-found")).toContainText(/We found|No AI coding tools found/);
      // AJ-E1527 → AJ-E1545: the optional permissions are the wizard's Mac
      // access step now, never a card on the Welcome.
      await expect(page.getByTestId("smoother")).toHaveCount(0);
      await page.screenshot({
        path: resolve(GALLERY, `01-rail/honest-empty-${vp.name}-${theme}.png`),
      });
    });

    test(`ready home — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", theme);
          localStorage.removeItem("aij.onboarding.dismissed");
        },
        { fixture: readyHome, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // D-25: an account that needs its sign-in is a "Needs you" item on Home.
      await expect(page.getByTestId("home-need-signin").first()).toContainText("needs its sign-in");
      await page.screenshot({
        path: resolve(GALLERY, `01-rail/ready-home-${vp.name}-${theme}.png`),
      });
    });

  }
}

// AJ-E403 density captures: 3 densities × (1440x900, 1024x768), the
// Minimal hover tooltip, and one stale row (freshness forced old via the
// __AIJ_SAMPLED_AT__ fixture hook).
const DENSITY_VIEWPORTS = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1024x768", width: 1024, height: 768 },
] as const;
const DENSITIES = ["comfortable", "compact", "minimal"] as const;

for (const density of DENSITIES) {
  for (const vp of DENSITY_VIEWPORTS) {
    test(`rail density ${density} — ${vp.name}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, mode }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", "dark");
          localStorage.setItem("aij.density", mode);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, mode: density },
      );
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      if (density !== "minimal") await expectRail(page); // D-25: the list, or its icon column when narrow
      if (density !== "minimal") await openRailList(page); // F14: below 1100 px the list is a ⌘B away
      if (density === "minimal") {
        await expect(page.getByTitle(/Work Max/).first()).toBeVisible();
      } else {
        await expect(page.locator('[data-instance-id="sess-9"]').first()).toContainText("Ended"); // handed over: AJ-E2104's word
      }
      await page.screenshot({
        path: resolve(GALLERY, `01-rail-density/${density}-${vp.name}.png`),
      });
    });
  }
}

test("rail minimal — hover tooltip open", gate("01-rail-density"), async ({ page }) => {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.density", "minimal");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  // 0.5.1 F61: the icons' names are drawn tips (hover and keyboard focus).
  await page.getByTestId("rail-folded-show-list").hover();
  await expect(page.getByTestId("rail-folded-show-list-tip")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "01-rail-density/minimal-tooltip-1440x900.png") });
});

test("rail — stale row renders stale - Nm", async ({ page }) => {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      // The running instance's samples are 3 minutes old — past 2× the
      // 5 s resource and 30 s quota intervals → `stale - 3m`.
      (window as never as { __AIJ_SAMPLED_AT__: unknown }).__AIJ_SAMPLED_AT__ = {
        "sess-2": t0 - 3 * 60_000,
      };
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await expect(page.getByText("stale - 3m").first()).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "01-rail-density/stale-row-1440x900.png") });
});

// AJ-E404 captures: the sorted/filtered rail states (1440x900).
test("rail — needs-me sort default", gate("01-rail-sort"), async ({ page }) => {
  await seedRail(page, {});
  await expect(page.locator('[data-instance-id="sess-9"]').first()).toContainText("Ended"); // handed over: AJ-E2104's word
  await page.screenshot({ path: resolve(GALLERY, "01-rail-sort/needs-me-1440x900.png") });
});

// AJ-E2104: the View's Group by and Show (the quota sort left with the
// old Filters; Home's Your apps rows read the room left).
test("rail — the View open", async ({ page }) => {
  await seedRail(page, {});
  await openFilters(page);
  await expect(page.getByTestId("rail-view")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "01-rail-sort/view-1440x900.png") });
});

test("rail — group by project with rollups", async ({ page }) => {
  // From the default grouping (by app), so the capture shows the switch
  // to Project: the projects' groups with their rollups, Project checked.
  await page.addInitScript(() => localStorage.setItem("aij.rail.view.v1", JSON.stringify({ group: "place", show: { ended: true } })));
  await seedRail(page, {});
  await expect(page.getByTestId("rail-project")).toHaveCount(0);
  await groupBy(page, "Project");
  await expect(page.getByRole("radiogroup", { name: "Group sessions by" }).getByRole("radio", { name: "Project", exact: true })).toBeChecked();
  await expect(page.getByTestId("rail").getByTestId("rail-project").first()).toBeVisible();
  await expect(page.getByText(/running/).first()).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "01-rail-sort/group-by-project-1440x900.png") });
});

test("rail — empty search state", async ({ page }) => {
  await seedRail(page, {});
  await page.locator('input[type="search"]').fill("does-not-exist");
  // 70d4202c6 (rc33 persona D3): it says nothing matched and offers History's search.
  const none = page.getByTestId("rail-no-match");
  await expect(none).toContainText("No open or recent session matches “does-not-exist”");
  await expect(none.getByTestId("rail-no-match-history")).toContainText("Search all history for “does-not-exist”");
  await page.screenshot({ path: resolve(GALLERY, "01-rail-sort/empty-search-1440x900.png") });
});

test("rail — snoozed badge (snoozed 12m)", async ({ page }) => {
  const t0 = T0;
  await seedRail(page, {
    snooze: { "sess-3": { until: t0 + 12 * 60_000, muted: false } },
  });
  await expect(page.getByText("snoozed 12m").first()).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "01-rail-sort/snoozed-1440x900.png") });
});

/** Shared rail seeding for the sort/filter captures. */
async function seedRail(
  page: import("@playwright/test").Page,
  options: { snooze?: Record<string, { until: number | null; muted: boolean }> },
) {
  await page.addInitScript(
    ({ fixture, t0, snooze }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      if (snooze) localStorage.setItem("aij.snooze", JSON.stringify(snooze));
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0, snooze: options.snooze },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await expectRail(page); // D-25: the list, or its icon column when narrow
}

// AJ-E406 inspector captures: the RightInspector shell across selection
// types (empty summary, Instance/Overview, Account/Usage honest empty,
// Project/Processes header) at 1440x900 + 1280x800.
const INSPECTOR_VIEWPORTS = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1280x800", width: 1280, height: 800 },
] as const;

async function seedInspectorPage(page: import("@playwright/test").Page, vp: { width: number; height: number }) {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
}

for (const vp of INSPECTOR_VIEWPORTS) {
  test(`inspector — fleet-at-a-glance (empty) — ${vp.name}`, gate("06-inspector"), async ({ page }) => {
    await seedInspectorPage(page, vp);
    await expect(page.getByTestId("home")).toBeVisible(); // D-25: Home replaces "fleet at a glance"
    await page.screenshot({ path: resolve(GALLERY, `06-inspector/empty-${vp.name}.png`) });
  });

  // AJ-E1533: a session's page opens on its body: its terminal, its Overview.
  test(`inspector — Session / Terminal — ${vp.name}`, async ({ page }) => {
    await seedInspectorPage(page, vp);
    await expectRail(page); // D-25: the list, or its icon column when narrow
    // sess-2, the working one: its terminal. The rail's order used to open
    // sess-8, which has ended, and since 0.4.4 an ended session whose
    // output wasn't kept shows its conversation instead (D-103.11).
    await openRailSession(page, "sess-2");
    const tabs = page.getByRole("tablist", { name: "Session tabs" }).getByRole("tab");
    await expect(tabs).toHaveText(["Overview", "Pools", "Usage", "Processes"]);
    await expect(tabs.first()).toHaveAttribute("aria-selected", "true");
    await terminalDrawn(page);
    await page.screenshot({ path: resolve(GALLERY, `06-inspector/session-terminal-${vp.name}.png`) });
  });

  // D-62 (AJ-E3205): an Account's page, opened from its name on its card
  // (the folder's page was retired, AJ-E3206). Its tabs: Overview, its
  // Apps, its Sessions (on any of its folders), Projects, Usage, Settings.
  test(`inspector — Account / Sessions — ${vp.name}`, async ({ page }) => {
    await seedInspectorPage(page, vp);
    await openWorkAccount(page);
    const tabs = page.getByRole("tablist", { name: "Account tabs" }).getByRole("tab");
    await expect(tabs).toHaveText([/^Overview/, /^Apps/, /^Sessions/, /^Projects/, /^Pools/, /^Usage/, /^Settings/]);
    await tabs.filter({ hasText: /^Sessions/ }).click();
    await expect(tabs.filter({ hasText: /^Sessions/ })).toHaveAttribute("aria-selected", "true");
    await expect(page.getByTestId("page-panel-sessions").getByTestId("page-session-row").first()).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `06-inspector/account-sessions-${vp.name}.png`) });
  });

  // AJ-E1533: a project's page opens on its body, its sessions (no
  // Processes tab: the project rollup went with it).
  test(`inspector — Project / Sessions — ${vp.name}`, async ({ page }) => {
    await seedInspectorPage(page, vp);
    await openRailList(page); // D-25: a project row needs the list
    await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
    const tabs = page.getByRole("tablist", { name: "Project tabs" }).getByRole("tab");
    // D-54: a project's page opens on its Overview; Sessions is one click.
    await expect(tabs.first()).toHaveText("Overview");
    await expect(tabs.filter({ hasText: "Processes" })).toHaveCount(0);
    await tabs.filter({ hasText: /^Sessions/ }).click();
    await expect(tabs.filter({ hasText: /^Sessions/ })).toHaveAttribute("aria-selected", "true");
    await expect(page.getByTestId("page-panel-sessions").getByTestId("page-session-row").first()).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `06-inspector/project-sessions-${vp.name}.png`) });
  });
}

// AJ-E407 inspector-content captures (Instance + Session tabs).
test("inspector — Instance Overview fields (populated)", gate("07-inspector-content"), async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailSession(page, "sess-8"); // stopped with an error: its fields and its model drift line
  await expect(page.getByTestId("instance-overview-fields")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "07-inspector-content/instance-overview-populated.png") });
});

test("inspector — Instance Usage honest chart empties", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailSession(page, "sess-8"); // ended, nothing measured: the honest empties
  await page.getByRole("tab", { name: "Usage" }).click();
  await expect(page.locator('section:not([hidden])').getByTestId("instance-usage").first()).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "07-inspector-content/instance-usage.png") });
});

// AJ-E1533: a session's actions live in its header and its ⋯ menu. An
// ended session offers Relaunch in its header; in the menu, an action
// that can't run now is disabled with its reason (AJ-E1025, D-178);
// unbuilt actions aren't shown.
test("inspector — Session header actions, disabled-with-reason", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
  await expect(page.getByTestId("header-relaunch")).toBeVisible();
  await expect(page.getByTestId("inspector-stop")).toHaveCount(0);
  await page.getByTestId("header-menu").click();
  // D-178 (D-127 as amended): menus keep their items; Stop on an ended
  // session is greyed, with its reason.
  await expect(page.getByRole("menu").getByTestId("action-stop")).toBeDisabled();
  await expect(page.getByRole("menu").getByTestId("action-export-pack")).toHaveCount(0);
  await page.keyboard.press("Escape");
  // A session still starting has no conversation yet: resuming it is
  // disabled, with its reason beside it.
  await page.locator('[data-instance-id="sess-1"]').first().click();
  await page.getByTestId("header-menu").click();
  const menu = page.getByRole("menu");
  await expect(menu.getByTestId("action-copy-resume")).toBeDisabled();
  await expect(menu.getByText("It has no conversation to resume yet")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "07-inspector-content/session-header-actions.png") });
});

test("inspector — Session Overview ended stamp", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  // An ended session (sess-7 stopped): its state chip says when (design
  // review #46: "Ended" once, there, not a stamp on the overview too).
  // The rail's row (Home's recent rows carry the session's id too, AJ-E3103).
  await page.getByTestId("rail").locator('[data-instance-id="sess-7"]').click();
  await expect(page.getByTestId("session-state-chip")).toContainText("Ended");
  await page.screenshot({ path: resolve(GALLERY, "07-inspector-content/session-overview.png") });
});

// AJ-E408 aggregate-content captures.
test("inspector — Account Overview rings + forecast", gate("08-inspector-aggregate"), async ({ page }) => {
  // AJ-E610: the rings are engine-driven now — seed the display seam
  // (badge-adjacent % + reset, the honest typed states).
  await page.addInitScript(
    ({ t0 }) => {
      (window as never as { __AIJ_QUOTA_DISPLAY__: unknown }).__AIJ_QUOTA_DISPLAY__ = [
        {
          account: "claude-work",
          five_hour: { state: "tracking", percentage: 68, badge: "measured", resets_at_ms: t0 + 2 * 3_600_000, burned_tokens: 340_000 },
          weekly: { state: "tracking", percentage: 31, badge: "measured", resets_at_ms: t0 + 3 * 86_400_000, burned_tokens: 340_000 },
          renewal: { state: "set", label: "Renews 2026-10-23", entered_by_user: true },
          forecast: { state: "exhausts", tte_min: 96, range_min: 70, range_max: 130, badge: "measured" },
        },
      ];
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { t0: T0 },
  );
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await goTo(page, "Accounts");
  await page.getByTestId("profile-open").first().click();
  await expect(page.getByTestId("account-rings")).toBeVisible();
  // 0.1.5: the profile page's Limits are gauges of what's left (68% used).
  await expect(page.getByTestId("window-gauge").first()).toBeVisible();
  await expect(page.getByTestId("account-rings")).toContainText("32%");
  await page.screenshot({ path: resolve(GALLERY, "08-inspector-aggregate/account-overview-1440x900.png") });
});

test("inspector — Account logged-out collapse", async ({ page }) => {
  // Override: the Personal account is signed out in this capture.
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = {
        ...fixture,
        accounts: fixture.accounts.map((a: { id: string }) =>
          a.id === "claude-personal" ? { ...a, login_state: "logged_out" } : a,
        ),
      };
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await goTo(page, "Accounts");
  // AJ-E2109: a profile not signed in sits last, under Not signed in.
  // D-62 (AJ-E3204): its Open is its App's page (a folder is its CLI App),
  // which collapses to the sign-in card: no limits to read while it's out.
  await page.locator("[data-profile=\"claude-personal\"]").getByTestId("profile-open").click();
  await expect(page.getByTestId("app-page")).toHaveAttribute("data-app-id", "cli:claude-personal");
  await expect(page.getByTestId("app-signed-out")).toBeVisible();
  await expect(page.getByTestId("app-signed-out")).toContainText("Personal is signed out");
  await expect(page.getByTestId("account-limits")).toHaveCount(0);
  await page.screenshot({ path: resolve(GALLERY, "08-inspector-aggregate/account-logged-out-1280x800.png") });
});

test("inspector — Project Overview", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await openRailList(page); // D-25: a project row needs the list
  await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
  // AJ-E1533: the project's Overview tab (accounts, checkouts, the graph).
  await page.getByRole("tablist", { name: "Project tabs" }).getByRole("tab", { name: "Overview" }).click();
  await expect(page.getByTestId("project-summary")).toBeVisible();
  await expect(page.getByTestId("project-accounts")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "08-inspector-aggregate/project-overview-1440x900.png") });
});

// AJ-E409 quality-tab captures.
test("inspector — Quality tab populated", gate("09-quality"), async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailSession(page, "sess-8"); // the fixture's quality signals (sess-2 has them too)
  // AJ-E1533: the quality signals sit on Usage, under the token breakdown.
  await page.getByRole("tab", { name: "Usage" }).click();
  await expect(page.getByTestId("quality-tokens")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "09-quality/populated-1440x900.png") });
});

test("inspector — Quality tab View as table", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailSession(page, "sess-8"); // as "Quality tab populated"
  await page.getByRole("tab", { name: "Usage" }).click(); // AJ-E1533: quality lives on Usage
  await page.getByRole("button", { name: "View as table" }).click();
  await expect(page.getByTestId("quality-tokens").getByRole("table")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "09-quality/as-table-1440x900.png") });
});

// AJ-E410's Processes-tab captures moved to processes-gallery.spec.ts
// (AJ-E2407: a session's Processes tab is the Processes view, filtered).

// AJ-E411 renewal captures: every threshold state on the Account
// Overview, `Expiry: unknown`, the editor + helper text, and the row
// chip on the Accounts screen. Dates are pinned relative to T0 so the
// tiers are deterministic.
function renewalDate(daysFromT0: number): string {
  // The fixture's own day (`toISOString`): UTC's, as the pages' zone is.
  return new Date(T0 + daysFromT0 * 86_400_000).toISOString().slice(0, 10);
}

async function seedRenewalPage(
  page: import("@playwright/test").Page,
  vp: { width: number; height: number },
  days: number | null,
  { accountsList = false }: { accountsList?: boolean } = {},
) {
  await page.addInitScript(
    ({ fixture, t0, days: d, list }) => {
      const accounts = (fixture.accounts ?? []).map((entry: { id: string }, index: number) => ({
        ...entry,
        renewal_date: index === 0 ? (d === null ? null : new Date(t0 + d * 86_400_000).toISOString().slice(0, 10)) : null,
      }));
      // AJ-E2109: the Accounts list is subscriptions (the backend's,
      // carrying each one's renewal date); the preview's own grouping
      // leaves the date out, so the list's capture gives them.
      type Row = { id: string; label: string; provider: string; plan: string | null; login_state: string; renewal_date: string | null };
      const subscriptions = list
        ? (accounts as Row[])
            .filter((a) => a.login_state === "logged_in")
            .map((a) => ({
              key: `k-${a.id}`, tool: a.provider, state: "signed_in", email: `${a.label.toLowerCase()[0]}…@example.com`, organisation: null, reason: null,
              plan: a.plan, renewal_date: a.renewal_date, fee_usd: null, differs: [],
              profiles: [{ id: a.id, label: a.label, folder: `~/.claude-${a.id}`, plan: a.plan, renewal_date: a.renewal_date, fee_usd: null }],
            }))
        : undefined;
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = { ...fixture, accounts, ...(subscriptions ? { subscriptions } : {}) };
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0, days, list: accountsList },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
}

/** D-62 (AJ-E3205): Work Max's Account (the subscription its folder is
 * signed in to), opened from its name on its card on the Accounts screen.
 * Its plan, renewal and fee live here now, set once for all its Apps
 * (AJ-E3202); the folder's own page, where they were, is retired. */
async function openWorkAccount(page: import("@playwright/test").Page) {
  await goTo(page, "Accounts");
  await page.getByTestId("account-card").filter({ has: page.locator('[data-profile="claude-work"]') }).getByTestId("account-page").click();
  await expect(page.getByTestId("account-page")).toHaveAttribute("data-account-id", /.+/);
  await expect(page.getByTestId("account-overview")).toBeVisible();
}

/** D-62 (AJ-E3204): Work Max's folder as its CLI App, on its Settings tab,
 * where the folder's own settings (tidy-up, the window preview) went. */
async function openWorkAppSettings(page: import("@playwright/test").Page) {
  await goTo(page, "Accounts");
  await page.locator('[data-profile="claude-work"]').getByTestId("profile-open").click();
  await expect(page.getByTestId("app-page")).toHaveAttribute("data-app-id", "cli:claude-work");
  await page.getByRole("tablist", { name: "App tabs" }).getByRole("tab", { name: /^Settings/ }).click();
  await expect(page.getByTestId("app-settings")).toBeVisible();
}

// AJ-E411 (0.4.4): the renewal captures read the same on any Mac. Its
// date field writes a day in the browser's own order (en-US here, as in
// CI's container: "10/19/2024"), and the days to it count in one zone
// (the fixture's day is UTC's; west of UTC-6 it read a day early).
test.describe(() => {
  test.use({ locale: "en-US", timezoneId: "UTC" });

  // The renewal each tier puts on the Account's header (lib/renewal.ts): a
  // date further off in its words, 7 days or fewer as its quiet chip
  // (AJ-E411; H35: a note's calendar glyph, never ⚠/⛔); `null`: no date,
  // so no renewal at all — never a guess, D-12.
  for (const [name, days, words, chip] of [
    ["date-only", 20, /Renews (?!in |tomorrow)\S/, null],
    ["countdown", 10, "Renews in 10 days", null],
    ["warning", 6, "Renews in 6 days", "warning"],
    ["danger", 0, "Renewal date passed", "danger"],
    ["unknown", null, null, null],
  ] as const) {
    test(`renewal — Account Overview ${name} state`, async ({ page }) => {
      await seedRenewalPage(page, { width: 1440, height: 900 }, days);
      await openWorkAccount(page);
      // D-62 (AJ-E3205 req. 1): the Account's header says its renewal, on
      // every tab; its Overview leads with its limits.
      const facts = page.getByTestId("page-facts");
      const tier = page.getByTestId("page-header").getByTestId("renewal-chip");
      if (words === null) await expect(page.getByTestId("page-header")).not.toContainText(/Renew/);
      else if (chip === null) {
        await expect(facts).toContainText(words);
        await expect(tier).toHaveCount(0);
      } else {
        await expect(tier).toHaveAttribute("data-tier", chip);
        await expect(tier).toContainText(words);
        await expect(facts).not.toContainText(/Renew/);
      }
      await expect(page.getByTestId("page-header")).toBeInViewport();
      await page.screenshot({ path: resolve(GALLERY, `11-renewal/account-${name}-1440x900.png`) });
    });
  }

  /** The Account's Settings tab: its renewal date, entered by you. */
  async function openRenewalEditor(page: import("@playwright/test").Page) {
    await openWorkAccount(page);
    await page.getByRole("tablist", { name: "Account tabs" }).getByRole("tab", { name: /^Settings/ }).click();
    await expect(page.getByTestId("account-renewal-row")).toBeVisible();
    await expect(page.getByTestId("account-renewal-input")).toHaveAttribute("data-value", renewalDate(6));
    await expect(page.getByTestId("page-header").getByTestId("renewal-chip")).toContainText("Renews in 6 days");
  }

  test("renewal — editor with helper text (1440x900 + 1280x800)", gate("11-renewal"), async ({ page }) => {
    await seedRenewalPage(page, { width: 1440, height: 900 }, 6);
    await openRenewalEditor(page);
    // Said once, for the whole account (AJ-E3202 req. 4).
    await expect(page.getByText("Entered by you, once for the whole account and every app on it: AI Juggler doesn't read your billing.")).toBeVisible();
    await frameOn(page.getByTestId("account-settings-tab"));
    await expect(page.getByTestId("account-renewal-row")).toBeInViewport();
    await page.screenshot({ path: resolve(GALLERY, "11-renewal/editor-1440x900.png") });
  });

  test("renewal — editor at 1280x800", async ({ page }) => {
    await seedRenewalPage(page, { width: 1280, height: 800 }, 6);
    await openRenewalEditor(page);
    await frameOn(page.getByTestId("account-settings-tab"));
    await expect(page.getByTestId("account-renewal-row")).toBeInViewport();
    await page.screenshot({ path: resolve(GALLERY, "11-renewal/editor-1280x800.png") });
  });

  test("renewal — Accounts row chip at <= 7 days (and none for unknown)", async ({ page }) => {
    await seedRenewalPage(page, { width: 1440, height: 900 }, 6, { accountsList: true });
    await goTo(page, "Accounts");
    // The card's chip (not the polite announcer, which says it too).
    const chip = page.getByTestId("account-card").getByText("Renews in 6 days").first();
    await expect(chip).toBeVisible();
    await frameOn(chip, { gap: 160 }); // its card around it
    await expect(chip).toBeInViewport();
    await page.screenshot({ path: resolve(GALLERY, "11-renewal/accounts-row-chip-1440x900.png") });
  });
});

// AJ-E412 running-model captures: I-03 plain vs drift (sess-8 carries
// the drift fixture: launched opus, observed sonnet-5), the Overview
// dual-model line, and the not-reported inspector state.
test("model — I-03 drift marker on the rail row", gate("12-model"), async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  const marker = page.getByTestId("model-drift").first();
  await expect(marker).toBeVisible();
  await expect(marker).toHaveAttribute("aria-label", "Model changed: launched with opus, now running sonnet-5");
  // 0.5.1 F77: its name is the drawn tip, on hover as on keyboard focus.
  await marker.hover();
  await expect(page.getByTestId("model-drift-tip")).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "12-model/rail-drift-1440x900.png") });
});

test("model — I-03 plain (launch == running rows show no marker)", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  // The plain rows carry launch-only models; the marker count is exactly
  // the drift rows (one), asserted before the screenshot.
  expect(await page.getByTestId("model-drift").count()).toBe(1);
  await page.screenshot({ path: resolve(GALLERY, "12-model/rail-plain-1440x900.png") });
});

test("model — Instance Overview dual-model line", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailSession(page, "sess-8"); // the drift fixture: launched opus, running sonnet-5
  await expect(page.getByTestId("instance-model-line")).toBeVisible();
  await expect(page.getByTestId("instance-model-line")).toContainText(
    "Launched with opus - now running sonnet-5",
  );
  await page.screenshot({ path: resolve(GALLERY, "12-model/overview-drift-1440x900.png") });
});

test("model — not reported by Provider inspector state", async ({ page }) => {
  await seedInspectorPage(page, { width: 1440, height: 900 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await page.getByRole("button", { name: /Personal/ }).first().click();
  await expect(page.getByTestId("instance-model-line")).toContainText(
    "Model: not reported by Claude Code",
  );
  await page.screenshot({ path: resolve(GALLERY, "12-model/not-reported-1440x900.png") });
});

// AJ-E413 desktop captures: the panel surface (no terminal card), the
// rail `app` chip, and the state matrix (running, exited, crashed,
// single-account warning) at the two required viewports.
test("desktop — Instance panel (running app, isolation label, no terminal)", gate("13-desktop"), async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
  await expect(page.getByTestId("desktop-surface")).toBeVisible();
  await expect(page.getByTestId("desktop-surface")).toContainText("Working");
  await expect(page.getByTestId("desktop-focus")).toBeVisible();
  // 0.5.1 F70: the one-account note in plain words.
  await expect(page.getByTestId("desktop-isolation")).toContainText("One account at a time");
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/panel-running-1280x800.png") });
});

test("desktop — panel at 1024x680 light", async ({ page }) => {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", "light");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.setViewportSize({ width: 1024, height: 680 });
  await page.goto("/");
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
  await expect(page.getByTestId("desktop-surface")).toBeVisible();
  // 0.5.1 F70: the one-account note in plain words.
  await expect(page.getByTestId("desktop-isolation")).toContainText("One account at a time");
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/panel-running-1024x680-light.png") });
});

test("desktop — exited app state", async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /Ended/ }) // AJ-E2104 Req.3
    .click();
  await expect(page.getByTestId("desktop-surface")).toBeVisible();
  await expect(page.getByTestId("desktop-surface")).toContainText("The app exited");
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/panel-exited-1280x800.png") });
});

test("desktop — crashed app state", async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /Stopped with an error/ }) // AJ-E2104 Req.3
    .click();
  await expect(page.getByTestId("desktop-surface")).toBeVisible();
  await expect(page.getByTestId("desktop-surface")).toContainText("The app crashed");
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/panel-crashed-1280x800.png") });
});

test("desktop — single-account warning state", async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
  const warning = page.getByTestId("desktop-isolation");
  await expect(warning).toBeVisible();
  await expect(warning).toContainText("One account at a time: AI Juggler can't open a second copy of this app"); // 0.5.1 F70
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/panel-single-account-warning-1280x800.png") });
});

test("desktop — rail app chip", async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  // F55: a row too narrow for it folds the chip away; one row shows it.
  await expect(page.getByTestId("rail-app-chip").filter({ visible: true }).first()).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "13-desktop/rail-app-chip-1280x800.png") });
});

// AJ-E414 focus captures: the outcome text after a focus attempt, the
// permission explainer (degraded tier), and the "Go to instance…"
// palette at both themes. The harness seam `__AIJ_FOCUS_OUTCOME__`
// pins the mocked tier result each capture renders.
async function seedFocusPage(
  page: import("@playwright/test").Page,
  outcome: { outcome: string; permission_missing: boolean; window_title: string | null },
) {
  await page.addInitScript(
    ({ fixture, t0, pinned }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      (window as never as { __AIJ_FOCUS_OUTCOME__: unknown }).__AIJ_FOCUS_OUTCOME__ = pinned;
      localStorage.setItem("aij.theme", "dark");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    {
      fixture: allStatuses,
      t0: T0,
      pinned: outcome,
    },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
}

test("focus — panel outcome after focus (Focused window, dark)", gate("14-focus"), async ({ page }) => {
  await seedFocusPage(page, {
    outcome: "Focused window",
    permission_missing: false,
    window_title: "aij-e414-a.txt",
  });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
  await page.getByTestId("desktop-focus").click();
  await expect(page.getByTestId("desktop-focus-outcome")).toContainText("Focused window");
  await expect(page.getByTestId("desktop-focus-outcome")).toContainText("aij-e414-a.txt");
  await expect(page.getByTestId("desktop-a11y-explainer")).toHaveCount(0);
  // 0.5.1 B2 critique: the outcome sat below the fold, so this capture and
  // permission-explainer showed the same panel; frame each on its state.
  await frameOn(page.getByTestId("desktop-focus-outcome"), { edge: "end", gap: 120 });
  await page.mouse.move(0, 0);
  await page.screenshot({ path: resolve(GALLERY, "14-focus/panel-outcome-1280x800.png") });
});

test("focus — permission explainer on the degraded tier", async ({ page }) => {
  await seedFocusPage(page, {
    outcome: "App opened — window not found",
    permission_missing: true,
    window_title: null,
  });
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
  await page.getByTestId("desktop-focus").click();
  const explainer = page.getByTestId("desktop-a11y-explainer");
  await expect(explainer).toBeVisible();
  await expect(explainer).toContainText(
    "AI Juggler opened the app, but bringing this session's own window forward needs Accessibility permission",
  );
  await frameOn(explainer, { edge: "end", gap: 120 });
  await page.mouse.move(0, 0);
  await page.screenshot({ path: resolve(GALLERY, "14-focus/permission-explainer-1280x800.png") });
});

test("focus — Go to instance… palette (dark 1280x800)", async ({ page }) => {
  await seedInspectorPage(page, { width: 1280, height: 800 });
  // The ⌘K handler mounts with the shell — wait for it (AJ-E806).
  await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByTestId("goto-palette");
  await expect(palette).toBeVisible();
  // Live instances only, desktop first; the footer names the binding.
  await expect(palette.locator('[data-testid="goto-row-sess-desktop-1"]')).toBeVisible();
  await expect(palette.locator('[data-testid="goto-row-sess-2"]')).toBeVisible();
  await expect(palette.locator('[data-testid="goto-row-sess-desktop-3"]')).toHaveCount(0);
  await expect(palette.locator('[data-testid="goto-row-sess-6"]')).toHaveCount(0);
  // AJ-E2110: no key by default; the footer offers to choose one.
  await expect(palette).toContainText("Choose a key to open this from any app");
  await page.screenshot({ path: resolve(GALLERY, "14-focus/palette-1280x800.png") });
});

test("focus — Go to instance… palette (light 1024x680)", async ({ page }) => {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", "light");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });
  await page.setViewportSize({ width: 1024, height: 680 });
  await page.goto("/");
  await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByTestId("goto-palette");
  await expect(palette).toBeVisible();
  await expect(palette.locator('[data-testid="goto-row-sess-desktop-1"]')).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "14-focus/palette-1024x680-light.png") });
});

// AJ-E415 preview captures: the live mirror (indicator + frame age +
// click-to-focus affordance), the paused (minimised) state, and the
// permission-denied state — both themes. The harness seam
// `__AIJ_PREVIEW_PHASE__` pins the phase each capture renders.
async function seedPreviewPage(
  page: import("@playwright/test").Page,
  vp: { width: number; height: number },
  theme: "dark" | "light",
  phase: { phase: string; text: string } | null,
) {
  await page.addInitScript(
    ({ fixture, t0, themeName, seededPhase }) => {
      (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
      if (seededPhase !== null) {
        (window as never as { __AIJ_PREVIEW_PHASE__: unknown }).__AIJ_PREVIEW_PHASE__ = {
          session_id: "sess-desktop-1",
          ...seededPhase,
        };
      }
      localStorage.setItem("aij.theme", themeName);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0, themeName: theme, seededPhase: phase },
  );
  await page.emulateMedia({
    reducedMotion: "reduce",
    colorScheme: theme === "light" ? "light" : "dark",
  });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
}

async function openRunningDesktopPanel(page: import("@playwright/test").Page) {
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /working/i }) // AJ-E2104 Req.3: the rail says Working
    .click();
}

test("preview — live mirror with indicator, frame age, click-to-focus (dark)", gate("15-preview"), async ({ page }) => {
  await seedPreviewPage(page, { width: 1280, height: 800 }, "dark", null);
  await openRunningDesktopPanel(page);
  const preview = page.getByTestId("desktop-preview");
  await expect(preview).toBeVisible();
  await expect(preview.locator('[data-testid="preview-live-indicator"]')).toContainText("Live preview");
  await expect(preview.locator('[data-testid="preview-frame-age"]')).toContainText("frame age");
  const frame = preview.locator('[data-testid="preview-frame"]');
  await expect(frame).toBeVisible();
  await expect(preview).toContainText("click to focus the real window");
  await page.screenshot({ path: resolve(GALLERY, "15-preview/panel-live-1280x800.png") });
});

test("preview — live mirror at 1024x680 light", async ({ page }) => {
  await seedPreviewPage(page, { width: 1024, height: 680 }, "light", null);
  await openRunningDesktopPanel(page);
  const preview = page.getByTestId("desktop-preview");
  await expect(preview.locator('[data-testid="preview-frame"]')).toBeVisible();
  await expect(preview.locator('[data-testid="preview-live-indicator"]')).toContainText("Live preview");
  await page.screenshot({ path: resolve(GALLERY, "15-preview/panel-live-1024x680-light.png") });
});

test("preview — paused (window minimised) keeps the labelled last frame", async ({ page }) => {
  await seedPreviewPage(page, { width: 1280, height: 800 }, "dark", {
    phase: "paused",
    text: "Preview paused — window not visible",
  });
  await openRunningDesktopPanel(page);
  const preview = page.getByTestId("desktop-preview");
  await expect(preview.locator('[data-testid="preview-paused"]')).toHaveText(
    "Preview paused — window not visible",
  );
  await expect(preview.locator('[data-testid="preview-frame"]')).toBeVisible();
  await page.screenshot({ path: resolve(GALLERY, "15-preview/panel-paused-1280x800.png") });
});

test("preview — permission denied renders guidance, no frame", async ({ page }) => {
  await seedPreviewPage(page, { width: 1280, height: 800 }, "dark", {
    phase: "denied",
    text: "Screen Recording permission needed — grant it in System Settings, then re-enable preview",
  });
  await openRunningDesktopPanel(page);
  const preview = page.getByTestId("desktop-preview");
  await expect(preview.locator('[data-testid="preview-denied"]')).toContainText(
    "Screen Recording permission needed",
  );
  await expect(preview.locator('[data-testid="preview-frame"]')).toHaveCount(0);
  await page.screenshot({ path: resolve(GALLERY, "15-preview/panel-denied-1280x800.png") });
});

test("preview — exited instance renders no preview (status only)", async ({ page }) => {
  await seedPreviewPage(page, { width: 1280, height: 800 }, "dark", null);
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await openRailList(page); // F14: below 1100 px the list is a ⌘B away
  await page
    .getByRole("button", { name: /Fake Desk/ })
    .filter({ has: page.getByTestId("rail-app-chip") })
    .filter({ hasText: /Ended/ }) // AJ-E2104 Req.3
    .click();
  await expect(page.getByTestId("desktop-surface")).toContainText("The app exited");
  await expect(page.getByTestId("desktop-preview")).toHaveCount(0);
  await page.screenshot({ path: resolve(GALLERY, "15-preview/panel-exited-1280x800.png") });
});

// AJ-E501: the ledger-degraded banner — copy exact, both themes, on Home
// (it moved there from Overview, AJ-E1021).
for (const theme of ["dark", "light"] as const) {
  test(`ledger — degraded banner (${theme} 1440x900)`, gate("17-ledger"), async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, themeName }) => {
        const seeded = { ...fixture };
        seeded.stats = {
          accounts: 3,
          profiles: 3,
          active_sessions: 3,
          ledger_degraded: true,
        };
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = seeded;
        localStorage.setItem("aij.theme", themeName);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, themeName: theme },
    );
    await page.emulateMedia({
      reducedMotion: "reduce",
      colorScheme: theme === "light" ? "light" : "dark",
    });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    const banner = page.getByTestId("ledger-degraded-banner");
    await expect(banner).toBeVisible();
    await expect(banner).toContainText("AI Juggler can't record what it starts right now");
    await expect(banner).toContainText("So Clean up can't stop anything until AI Juggler restarts.");
    await page.screenshot({
      path: resolve(GALLERY, `17-ledger/degraded-banner-1440x900-${theme}.png`),
    });
  });
}

// Determinism self-test (Req.4): the same fixture rendered twice, each in
// a fresh context (nothing the first load stored carries over), at one
// pinned clock (Date.now and new Date()), settled → byte-identical PNGs.
// It shot as soon as the rail showed, racing what loads after the first
// paint, and failed about 1 run in 3.
test("determinism — two captures are byte-identical", async ({ browser }, testInfo) => {
  const { baseURL } = testInfo.project.use;
  const capture = async (suffix: string): Promise<Buffer> => {
    const context = await browser.newContext({ baseURL, viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", colorScheme: "dark" });
    try {
      const page = await context.newPage();
      await page.clock.setFixedTime(T0);
      await page.addInitScript((fixture) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", "dark");
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      }, allStatuses);
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await settle(page); // what loads after the first paint has landed
      await page.mouse.move(0, 0);
      // A stable frame: unchanged for 1.5 s. The browser's overlay
      // scrollbar shows after load, holds about a second, then fades; a
      // shot before it had gone differed in a few edge pixels (0.3.4).
      const shot = () => page.screenshot({ animations: "disabled", caret: "hide" });
      let last = await shot();
      for (let same = 0, tries = 0; same < 6 && tries < 40; tries += 1) {
        await page.waitForTimeout(250);
        const next = await shot();
        same = next.equals(last) ? same + 1 : 0;
        last = next;
      }
      writeFileSync(resolve(GALLERY, `01-rail/determinism-${suffix}.png`), last);
      return last;
    } finally {
      await context.close();
    }
  };
  const a = await capture("a");
  const b = await capture("b");
  // Byte comparison; on a difference both captures stay for a look.
  expect(a.equals(b), `captures differ (${a.length} vs ${b.length} bytes); see 01-rail/determinism-a/b.png`).toBe(true);
  rmSync(resolve(GALLERY, "01-rail/determinism-b.png"), { force: true }); // keep one artifact
});


// AJ-E505 port-map captures: the inventory with all four
// classifications (unmanaged muted, icon+text — never colour alone)
// and the pre-launch collision sheet (copy-exact), both themes, two
// sizes.
const PORTS_FIXTURE = {
  rows: [
    {
      port: 3000, pid: 4400, class: "managed-running", session: "s-2", provider: "claude-code",
      account: "Team Max", project: "api", listener_age_ms: 65_000, name: "node", hint: "common dev server port", killable: true,
    },
    {
      port: 5173, pid: 8123, class: "managed-orphan", session: "s-1", provider: "claude-code",
      account: "Work Max", project: "web", listener_age_ms: 9_000_000, name: "python3", hint: "vite dev server port", killable: true,
    },
    {
      port: 8080, pid: 5500, class: "re-adopted", session: "s-3", provider: "claude-code",
      account: null, project: null, listener_age_ms: 250_000, name: "python3", hint: "common dev server port", killable: true,
    },
    {
      port: 8000, pid: 6600, class: "not-managed", session: null, provider: null,
      account: null, project: null, listener_age_ms: null, name: null, hint: "common dev server port", killable: false,
    },
  ],
  note: null,
  hogs: [],
};

for (const theme of THEMES) {
  for (const vp of [
    { name: "1440x900", width: 1440, height: 900 },
    { name: "1024x700", width: 1024, height: 700 },
  ]) {
    test(`ports — inventory, four classifications — ${vp.name} — ${theme}`, gate("18-ports"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, ports, theme }) => {
          (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
          (window as never as { __AIJ_PORTS__: unknown }).__AIJ_PORTS__ = ports;
          localStorage.setItem("aij.theme", theme);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, ports: PORTS_FIXTURE, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      // AJ-E2404: the machine-wide port map is the Processes page's Ports
      // view, not each session's Processes tab.
      await goTo(page, "Processes");
      await page.getByRole("tab", { name: "Ports", exact: true }).click();
      await expect(page.getByTestId("port-inventory")).toBeVisible();
      await expect(page.getByTestId("port-row-5173")).toContainText("Left running");
      // D-176: no "started by AI Juggler" in the UI; a port no session holds.
      await expect(page.getByTestId("port-row-8000")).toContainText("Not in a session");
      await page.screenshot({ path: resolve(GALLERY, `18-ports/inventory-${vp.name}-${theme}.png`) });
    });
  }
}

for (const theme of THEMES) {
  test(`ports — pre-launch collision sheet — 1440x900 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, warning, theme }) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
        (window as never as { __AIJ_PORT_WARNING__: unknown }).__AIJ_PORT_WARNING__ = warning;
        localStorage.setItem("aij.theme", theme);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        warning: {
          port: 5173,
          pid: 8123,
          instance: "claude-code (s-1a2b3c4d)",
          age_ms: 9_000_000,
          message: ":5173 is already held by an orphan from claude-code (s-1a2b3c4d) (2h).",
        },
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    // Trigger a launch through an ended session's Relaunch (its page
    // header, AJ-E1533) — the pre-check returns the fixture warning and
    // the sheet renders instead of spawning (launch is never blocked;
    // the sheet offers Launch anyway).
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
    await page.getByTestId("header-relaunch").click();
    await expect(page.getByTestId("port-warning-sheet")).toBeVisible();
    await expect(page.getByTestId("port-warning-copy")).toContainText(
      ":5173 is already held by an orphan",
    );
    await page.screenshot({ path: resolve(GALLERY, `18-ports/warning-sheet-1440x900-${theme}.png`) });
  });
}


// AJ-E506/E509's Cleanup Centre captures (its states and its history)
// moved to processes-gallery.spec.ts: the Cleanup Centre is the Processes
// page's Needs attention and Cleanup history views (AJ-E2404).


// ---------------------------------------------------------------------------
// AJ-E507 — the verify-before-kill sheet: the three steps and every
// state. All states ride the SAME needs-attention fixture (verified
// orphan row holding :5173); the sheet is opened the real way — the
// Processes page row's Stop… (AJ-E2404) — never mounted out of context.
// ---------------------------------------------------------------------------

const KILL_VERIFY_OK = {
  pid: 8123,
  session: "s-1",
  verified: true,
  refusal: null,
  exe_path: "/usr/local/bin/node",
  cmdline: "node /srv/web/node_modules/.bin/vite dev",
  cwd: "/srv/web",
  ports: [5173],
  pgid: 8100,
  escaped_group: false,
  members: [
    {
      pid: 8100,
      pgid: 8100,
      exe: "sh",
      cmdline: "sh -c vite dev",
      // As the backend sends them now: plain words (role_words), never a code.
      role_guess: "terminal shell",
      unsaved_state_warning: "Includes a terminal shell that may hold unsaved state.",
      from_ledger: true,
    },
    {
      pid: 8123,
      pgid: 8100,
      exe: "node",
      cmdline: "node vite dev",
      role_guess: "dev server",
      unsaved_state_warning: null,
      from_ledger: true,
    },
  ],
  tree_pids: [8100, 8123],
  platform: "TERM → grace → KILL",
  grace_secs: 5,
  provider: "claude-code",
  account_id: "Work Max",
  project_id: "web",
};

const KILL_VERIFY_FAILED = {
  ...KILL_VERIFY_OK,
  verified: false,
  refusal: "This PID now belongs to a different program — Juggler will not touch it.",
  members: [],
};

const KILL_EXECUTE_REPORT = {
  refusal: null,
  members: [
    { pid: 8100, outcome: "already gone" },
    { pid: 8123, outcome: "needed KILL" },
  ],
  cancelled: false,
  all_succeeded: true,
  still_holding: [{ port: 5173, pid: 9100, exe: "node" }],
  reoffer_pid: 9100,
};

const KILL_EXECUTE_FREED = {
  refusal: null,
  members: [
    { pid: 8123, outcome: "exited on TERM" },
  ],
  cancelled: false,
  all_succeeded: true,
  still_holding: [],
  reoffer_pid: null,
};

const killSeams = (state: string) => ({
  verify:
    state === "verification-failed"
      ? KILL_VERIFY_FAILED
      : state === "windows-wording"
        ? { ...KILL_VERIFY_OK, platform: "TerminateProcess only", grace_secs: 0 }
        : KILL_VERIFY_OK,
  pending: state === "grace-countdown",
  execute: state === "outcome-report" ? KILL_EXECUTE_REPORT : KILL_EXECUTE_FREED,
});

for (const state of [
  "verify-pid",
  "verify-pgid",
  "verify-tree",
  "verification-failed",
  "grace-countdown",
  "outcome-report",
  "outcome-freed",
  "windows-wording",
] as const) {
  for (const theme of THEMES) {
    for (const vp of [
      { name: "1440x900", width: 1440, height: 900 },
      { name: "1024x700", width: 1024, height: 700 },
    ]) {
      test(`kill-sheet — ${state} — ${vp.name} — ${theme}`, gate("20-kill"), async ({ page }) => {
        const seams = killSeams(state);
        await page.addInitScript(
          ({ fixture, t0, theme, seams }) => {
            (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
            const w = window as never as Record<string, unknown>;
            w.__AIJ_KILL_VERIFY__ = () => seams.verify;
            // The countdown state leaves execute UNSET so the pending
            // seam applies (a ladder that never resolves); every
            // other state resolves with the report fixture.
            if (!seams.pending) {
              w.__AIJ_KILL_EXECUTE__ = () => seams.execute;
            }
            w.__AIJ_KILL_EXECUTE_PENDING__ = seams.pending;
            // During the countdown the members are still alive (the
            // per-process ticks show "running" → "exited" honestly).
            w.__AIJ_KILL_LIVENESS__ = (pids: number[]) => pids.map(() => true);
            localStorage.setItem("aij.theme", theme);
            localStorage.setItem("aij.onboarding.dismissed", "1");
            sessionStorage.setItem("aij.ready.skipped", "1");
            Date.now = () => t0;
          },
          { fixture: allStatuses, t0: T0, theme, seams },
        );
        await page.emulateMedia({ reducedMotion: "reduce" });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        await goTo(page, "Processes");
        await expect(page.getByTestId("processes-page")).toBeVisible();
        // The REAL entry: the left-behind row's Stop….
        await page.getByTestId("process-stop-8123").click();
        await expect(page.getByTestId("kill-sheet-8123")).toBeVisible();

        if (state === "verification-failed") {
          await expect(page.getByTestId("kill-refused-8123")).toContainText(
            "This PID now belongs to a different program",
          );
          // No kill button in the failed-state DOM (Req.2 gate).
          const confirm = await page.getByTestId("kill-confirm-8123").count();
          if (confirm !== 0) throw new Error("kill button present in failed-state DOM");
        } else if (state === "verify-pgid" || state === "verify-tree") {
          await expect(page.getByTestId("kill-ready-8123")).toBeVisible();
          await page
            .getByTestId(`kill-scope-${state === "verify-pgid" ? "pgid" : "tree"}-8123`)
            .check();
          await expect(page.getByTestId("kill-member-8123")).toBeVisible();
        } else if (state === "grace-countdown") {
          await expect(page.getByTestId("kill-ready-8123")).toBeVisible();
          await page.getByTestId("kill-confirm-8123").click();
          // The spec's "grace countdown at 3 s" moment.
          await expect(page.getByTestId("kill-countdown-8123")).toContainText("3 s", {
            timeout: 8_000,
          });
          await expect(page.getByTestId("kill-tick-8123")).toContainText("running");
        } else if (state === "outcome-report") {
          await expect(page.getByTestId("kill-ready-8123")).toBeVisible();
          await page.getByTestId("kill-confirm-8123").click();
          await expect(page.getByTestId("kill-report-8123")).toBeVisible();
          await expect(page.getByTestId("kill-still-holding-8123")).toContainText(":5173");
        } else if (state === "outcome-freed") {
          // R3 (the 0.5.0 re-walk): a plain success has nothing more to
          // say than "stopped", so the sheet closes and a toast says it.
          await expect(page.getByTestId("kill-ready-8123")).toBeVisible();
          await page.getByTestId("kill-confirm-8123").click();
          await expect(page.getByTestId("kill-sheet-8123")).toHaveCount(0);
          const stopped = page.getByTestId("toast").filter({ hasText: "Stopped vite (PID 8123)." });
          await expect(stopped).toBeVisible();
          await expect(stopped).toContainText(":5173 is free.");
        } else if (state === "windows-wording") {
          await expect(page.getByTestId("kill-platform-8123")).toContainText(
            "At once: this system has no waiting time",
          );
        } else {
          await expect(page.getByTestId("kill-ready-8123")).toBeVisible();
          await expect(page.getByTestId("kill-confirm-8123")).toContainText(
            "Stop vite and free :5173",
          );
        }
        await page.screenshot({
          path: resolve(GALLERY, `20-kill/${state}-${vp.name}-${theme}.png`),
        });
      });
    }
  }
}


// ---------------------------------------------------------------------------
// AJ-E508 — the tier surfaces: the per-Account toggles (off/on) in the
// Account launch-settings area, the Cleanup Centre's paused banner,
// the suspended-after-crash banner, and the Tier-2 notification with
// its Undo window (at appearance and at 5 s remaining).
// ---------------------------------------------------------------------------

async function seedTiersPage(
  page: import("@playwright/test").Page,
  vp: { width: number; height: number },
  theme: string,
  seams: Record<string, unknown>,
) {
  await page.addInitScript(
    ({ fixture, t0, theme: t, seams: s }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(s)) {
        w[key] = value;
      }
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0, theme, seams },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
}

for (const theme of THEMES) {
  for (const vp of [{ name: "1440x900", width: 1440, height: 900 }]) {
    test(`tiers — account toggles off — ${vp.name} — ${theme}`, gate("21-tiers"), async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_TIERS__: { tier1_opt_in: false, tier2_opt_in: false },
      });
      await openWorkAppSettings(page);
      // AJ-E3619 (rank 7): Tidying up is its own section of switch rows.
      await expect(page.getByTestId("account-cleanup-toggle")).toBeVisible();
      await expect(page.getByTestId("account-cleanup-toggle")).toContainText(
        "Automatically tidy left-behind dev servers",
      );
      await expect(page.getByTestId("account-tier2-toggle")).toContainText(
        "Tidy after a session crashes",
      );
      // D-62 (AJ-E3204): the toggles live in its App's Settings, in the
      // folder's settings section.
      await frameOn(page.getByTestId("account-settings"));
      await expect(page.getByTestId("account-cleanup-toggle")).toBeInViewport();
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/toggles-off-${vp.name}-${theme}.png`),
      });
    });

    test(`tiers — account toggles on — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_TIERS__: { tier1_opt_in: true, tier2_opt_in: true },
      });
      await openWorkAppSettings(page);
      await expect(page.getByTestId("account-cleanup-toggle-switch")).toBeChecked();
      await expect(page.getByTestId("account-tier2-toggle-switch")).toBeChecked();
      await frameOn(page.getByTestId("account-settings"));
      await expect(page.getByTestId("account-cleanup-toggle")).toBeInViewport();
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/toggles-on-${vp.name}-${theme}.png`),
      });
    });

    test(`tiers — centre paused banner — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_STATUS__: {
          paused: true,
          suspended: false,
          suspended_until_ms: null,
          tier2_pending: [],
        },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("cleanup-paused-banner")).toContainText(
        "Automatic cleanup is paused.",
      );
      await expect(page.getByTestId("cleanup-pause-toggle")).toContainText("Resume");
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/paused-${vp.name}-${theme}.png`),
      });
    });

    test(`tiers — suspended after crash — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_STATUS__: {
          paused: false,
          suspended: true,
          suspended_until_ms: T0 + 24 * 3_600_000,
          tier2_pending: [],
        },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("cleanup-suspended-banner")).toContainText(
        "waits for you to re-confirm it (up to 24 h)",
      );
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/suspended-${vp.name}-${theme}.png`),
      });
    });

    test(`tiers — tier-2 notification at appearance — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_STATUS__: {
          paused: false,
          suspended: false,
          suspended_until_ms: null,
          tier2_pending: [
            {
              pid: 8123,
              session: "s-1",
              cmdline_trunc: "node vite dev",
              deadline_ms: T0 + 30_000,
            },
          ],
        },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("cleanup-tier2-notice-8123")).toContainText(
        "was left running after its session ended",
      );
      await expect(page.getByTestId("cleanup-tier2-notice-8123")).toContainText("in 30 s");
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/tier2-appearance-${vp.name}-${theme}.png`),
      });
    });

    test(`tiers — tier-2 notification at 5 s remaining — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedTiersPage(page, vp, theme, {
        __AIJ_CLEANUP_STATUS__: {
          paused: false,
          suspended: false,
          suspended_until_ms: null,
          tier2_pending: [
            {
              pid: 8123,
              session: "s-1",
              cmdline_trunc: "node vite dev",
              deadline_ms: T0 + 5_000,
            },
          ],
        },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("cleanup-tier2-notice-8123")).toContainText("in 5 s");
      await expect(page.getByTestId("cleanup-tier2-undo-8123")).toContainText("Undo");
      await page.screenshot({
        path: resolve(GALLERY, `21-tiers/tier2-5s-${vp.name}-${theme}.png`),
      });
    });
  }
}


// ---------------------------------------------------------------------------
// AJ-E510 — crash-recovery captures: the ONE-time restart summary (the
// exact 2/1/1 drill text rides the __AIJ_RECOVERY__ seam), the
// re-adopted Instance panel (the ↻ chip + the honest detached-terminal
// notice on the Processes tab), and the Cleanup Centre's Re-adopted
// filter with the distinct left-behind label.
// ---------------------------------------------------------------------------

const RECOVERY_SUMMARY = {
  summary:
    "2 sessions picked up again, 1 helper left behind, 1 process could not be checked and was left alone.",
  adopted: 2,
  left_behind: 1,
  unverifiable: 1,
};


async function seedRecoveryPage(
  page: import("@playwright/test").Page,
  theme: string,
  seams: Record<string, unknown>,
) {
  await page.addInitScript(
    ({ fixture, t0, theme: t, seams: s }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(s)) {
        w[key] = value;
      }
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t0: T0, theme, seams },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
}

/** The preview's made-up Mac with its working Claude Code session as
 * sess-2 (the fixture's running Work Max terminal), its claude process
 * picked up after the restart: what the session's Processes tab lists. */
function adoptedMac() {
  const real = Date.now;
  Date.now = () => T0;
  try {
    const mac = previewMac();
    for (const app of mac.apps)
      for (const session of app.sessions)
        if (session.session_id === "s-web") {
          Object.assign(session, { session_id: "sess-2", key: "s:ours:sess-2", title: "Fix the flaky login test", project_id: "proj-1" });
          session.processes = session.processes.map((node, index) => (index === 0 ? { ...node, state: "picked_up" } : node));
        }
    return mac;
  } finally {
    Date.now = real;
  }
}

for (const theme of THEMES) {
  test(`recovery — one-time summary dialog — 1440x900 — ${theme}`, gate("22-recovery"), async ({ page }) => {
    await seedRecoveryPage(page, theme, { __AIJ_RECOVERY__: RECOVERY_SUMMARY });
    const dialog = page.getByTestId("recovery-summary");
    await expect(dialog).toBeVisible();
    // The exact drill text (one source of truth with the Rust test).
    await expect(page.getByTestId("recovery-summary-text")).toHaveText(RECOVERY_SUMMARY.summary);
    await expect(dialog).toContainText("stays paused for 24 hours");
    await page.screenshot({
      path: resolve(GALLERY, `22-recovery/summary-dialog-1440x900-${theme}.png`),
    });
  });

  test(`recovery — adopted panel: chip + detached notice — 1440x900 — ${theme}`, async ({ page }) => {
    // sess-2 (the running Work Max terminal) survived the crash and was
    // re-adopted at restart.
    await page.addInitScript(
      ({ fixture, t0, theme: t, processes }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = {
          ...fixture,
          sessions: fixture.sessions.map((session: { id: string }) =>
            session.id === "sess-2" ? { ...session, adopted: true } : session,
          ),
        };
        w.__AIJ_PROCESSES__ = processes;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme, processes: adoptedMac() },
    );
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    // sess-2 by its id: the rail's order (newest first, 0.4.4 P1) isn't
    // what this capture is about.
    const adoptedRow = page.locator('button[data-instance-id="sess-2"]').first();
    await expect(adoptedRow).toContainText(/working/i); // AJ-E2104 Req.3: the rail says Working
    await adoptedRow.click();
    await expect(page.getByTestId("instance-adopted-chip")).toContainText("↻ picked up after restart");
    await page.getByRole("tab", { name: "Processes" }).click();
    const notice = page.getByTestId("instance-detached-notice");
    await expect(notice).toBeVisible();
    await expect(notice).toContainText("Running — picked up after restart");
    await expect(notice).toContainText("terminal is detached");
    // The picked-up process is listed below the notice (its rows read a
    // moment after the tab opens).
    await expect(page.locator('[data-testid^="process-row-p:61001:"]').getByTestId("process-state")).toHaveText("Picked up after restart");
    await page.screenshot({
      path: resolve(GALLERY, `22-recovery/adopted-panel-1440x900-${theme}.png`),
    });
  });

  test(`recovery — Processes filtered to picked up + left behind while closed — 1440x900 — ${theme}`, async ({ page }) => {
    await seedRecoveryPage(page, theme, {});
    await goTo(page, "Processes");
    await expect(page.getByTestId("processes-page")).toBeVisible();
    // AJ-E2404: the Cleanup Centre's Re-adopted filter is the page's state
    // filter, in the one vocabulary (over Everything running).
    await page.getByTestId("process-view-running").click();
    await page.getByTestId("process-filters").click();
    await page.getByTestId("filter-state-picked_up").check();
    await page.getByTestId("filter-state-left_behind_closed").check();
    await page.keyboard.press("Escape");
    await expect(page.locator('[data-testid^="process-row-p:5512:"]').getByTestId("process-state")).toHaveText("Picked up after restart");
    await expect(page.locator('[data-testid^="process-row-p:8155:"]').getByTestId("process-state")).toHaveText("Left behind while closed");
    await page.screenshot({
      path: resolve(GALLERY, `22-recovery/cleanup-readopted-1440x900-${theme}.png`),
    });
  });
}


// ---------------------------------------------------------------------------
// AJ-E512 — the passive alert surfaces: the hog alert (exact copy +
// staged sheet pre-fill) and the idle-orphan nudge, plus the recorded
// keyboard-only pass (open Centre → review hog → stage sheet → Esc).
// ---------------------------------------------------------------------------

const HOG_ALERT = {
  kind: "hog",
  text: "node (vite) under Claude Code · Work Max holds 3.1 GiB — review it in Processes.",
  pid: 8123,
  session: "s-1",
};
const IDLE_ALERT = {
  kind: "idle",
  text: "python3 has been idle for 2h — review it in Processes.",
  pid: 8155,
  session: "s-1",
};

for (const theme of THEMES) {
  for (const vp of [
    { name: "1440x900", width: 1440, height: 900 },
    { name: "1024x700", width: 1024, height: 700 },
  ]) {
    test(`alerts — hog alert + staged sheet — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedRecoveryPage(page, theme, {
        __AIJ_CLEANUP_ALERTS__: { alerts: [HOG_ALERT] },
        __AIJ_KILL_VERIFY__: () => ({
          pid: 8123,
          session: "s-1",
          verified: true,
          refusal: null,
          exe_path: "/usr/local/bin/node",
          cmdline: "node vite dev",
          cwd: "/srv/web",
          ports: [5173],
          pgid: 8100,
          escaped_group: false,
          members: [
            {
              pid: 8123, pgid: 8100, exe: "node", cmdline: "node vite dev",
              role_guess: "dev server", unsaved_state_warning: null, from_ledger: true,
            },
          ],
          tree_pids: [8100, 8123],
          platform: "TERM → grace → KILL",
          grace_secs: 5,
          provider: "claude-code",
          account_id: "Work Max",
          project_id: "web",
        }),
        __AIJ_KILL_EXECUTE__: () => ({
          refusal: null,
          members: [{ pid: 8123, outcome: "exited on TERM" }],
          cancelled: false,
          all_succeeded: true,
          still_holding: [],
          reoffer_pid: null,
        }),
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("cleanup-alerts")).toBeVisible();
      await expect(page.getByTestId("hog-alert-8123")).toContainText(
        "node (vite) under Claude Code · Work Max holds 3.1 GiB — review it in Processes.",
      );
      // A status message, not a dialog.
      await expect(
        page.getByRole("status", { name: "Alerts about processes" }),
      ).toHaveAttribute("aria-live", "polite");
      // "Show it" finds the row; its Stop… opens the verified sheet.
      await page.getByTestId("alert-find-8123").click();
      await expect(page.getByTestId("process-search")).toHaveValue("pid:8123");
      await page.getByTestId("process-stop-8123").click();
      await expect(page.getByTestId("kill-sheet-8123")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `23-alerts/hog-staged-${vp.name}-${theme}.png`) });
    });

    test(`alerts — idle nudge (passive, no action) — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedRecoveryPage(page, theme, {
        __AIJ_CLEANUP_ALERTS__: { alerts: [IDLE_ALERT] },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("idle-nudge-8155")).toBeVisible();
      await expect(page.getByTestId("idle-nudge-8155")).toContainText(
        "has been idle for 2h",
      );
      // Passive: it only finds the row ("Show it"); nothing stops from here.
      await expect(page.getByTestId("idle-nudge-8155").locator("button")).toHaveText(["Show it"]);
      await page.screenshot({ path: resolve(GALLERY, `23-alerts/idle-nudge-${vp.name}-${theme}.png`) });
    });

    test(`alerts — mixed gate-day state — ${vp.name} — ${theme}`, async ({ page }) => {
      await seedRecoveryPage(page, theme, {
        __AIJ_CLEANUP_ALERTS__: { alerts: [HOG_ALERT, IDLE_ALERT] },
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("hog-alert-8123")).toBeVisible();
      await expect(page.getByTestId("idle-nudge-8155")).toBeVisible();
      await expect(page.locator('[data-testid^="process-row-p:8155:"]')).toContainText("Left behind while closed");
      await page.screenshot({ path: resolve(GALLERY, `23-alerts/mixed-${vp.name}-${theme}.png`) });
    });
  }
}

// The recorded keyboard-only pass (AJ-E512 visual testing, AJ-E2404):
// open Processes → Tab to the hog alert's "Show it" → Enter finds the row
// and focus moves to it → Enter opens the verified sheet → Esc closes it →
// focus RETURNS to the row (2.4.3). No pointer input anywhere in the pass.
test("alerts — keyboard-only pass: find the hog, open its sheet, Esc returns focus", gate("23-alerts"), async ({ page }) => {
  await seedRecoveryPage(page, "dark", {
    __AIJ_CLEANUP_ALERTS__: { alerts: [HOG_ALERT] },
    __AIJ_KILL_VERIFY__: () => ({
      pid: 8123, session: "s-1", verified: true, refusal: null,
      exe_path: "/usr/local/bin/node", cmdline: "node vite dev", cwd: "/srv/web",
      ports: [5173], pgid: 8100, escaped_group: false,
      members: [
        { pid: 8123, pgid: 8100, exe: "node", cmdline: "node vite dev",
          role_guess: "dev server", unsaved_state_warning: null, from_ledger: true },
      ],
      tree_pids: [8100, 8123], platform: "TERM → grace → KILL", grace_secs: 5,
      provider: "claude-code", account_id: "Work Max", project_id: "web",
    }),
  });
  await goTo(page, "Processes");
  await expect(page.getByTestId("hog-alert-8123")).toBeVisible();
  const tabTo = async (match: (testId: string) => boolean) => {
    for (let i = 0; i < 40; i += 1) {
      const focused = await page.evaluate(() => document.activeElement?.getAttribute("data-testid") ?? "");
      if (match(focused)) return;
      await page.keyboard.press("Tab");
    }
  };
  // Keyboard-only traversal: Tab until "Show it" owns focus.
  await tabTo((id) => id === "alert-find-8123");
  await expect(page.getByTestId("alert-find-8123")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("process-search")).toHaveValue("pid:8123");
  await expect(page.locator('[data-testid^="process-row-p:"]')).toHaveCount(1);
  // Focus is on the found row; its Enter is Stop….
  const row = page.locator('[data-testid^="process-row-p:8123:"]');
  await expect(row).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("kill-sheet-8123")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("kill-sheet-8123")).toHaveCount(0);
  await expect(row).toBeFocused();
  await page.screenshot({ path: resolve(GALLERY, "23-alerts/keyboard-pass-1440x900-dark.png") });
});


// ---------------------------------------------------------------------------
// AJ-E511 — the fleet machine dimension: the quiet Machine column
// (This Mac locally, the machine id on foreign rows), the labelled
// machine filter (default This machine), and the display-only
// foreign-row state (no kill control in the DOM).
// ---------------------------------------------------------------------------

/** A paired Mac's view of its leftovers (AJ-E707's seam). */
const STUDIO_REMOTE = {
  machine_id: "machine-studio", label: "Mac Studio", connection: "connected", freshness: "live",
  last_heard_ms: T0, permission: "view", resources: null, instances: [], alerts: [],
  processes: [
    { instance_id: "s-local", provider: "claude-code", account_label: "Work Max", pid: 9101, role: "helper", state: "orphaned",
      state_label: "Still running after its session closed", verified: true, name: "node", age_ms: 4_000_000,
      rss_bytes: 220 * 1024 * 1024, cpu_percent: 0.4, ports: "5174", measured_at_ms: T0 },
  ],
};

const STUDIO_PEER = {
  machine_id: "machine-studio", label: "Mac Studio", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
  permission: "view", permission_label: "View only", ask_each_time: false, paired_via: "code",
  paired_at_ms: T0, last_seen_ms: T0, connection: "connected", protocol: "v1.0", connection_detail: null,
};

for (const theme of THEMES) {
  for (const vp of [
    { name: "1440x900", width: 1440, height: 900 },
    { name: "1024x700", width: 1024, height: 700 },
  ]) {
    test(`fleet — a paired Mac's leftovers, display-only — ${vp.name} — ${theme}`, gate("24-fleet"), async ({ page }) => {
      // AJ-E2404: this Mac's processes are the page's table; a paired
      // Mac's leftovers follow it, display-only without Control.
      await seedRecoveryPage(page, theme, {
        __AIJ_FLEET_PEERS__: [STUDIO_PEER],
        __AIJ_LINK__: { enabled: true, port: 47821, error: null },
        __AIJ_FLEET_REMOTE__: [STUDIO_REMOTE],
      });
      await goTo(page, "Processes");
      await expect(page.getByTestId("process-stop-8123")).toBeVisible();
      const remote = page.getByTestId("remote-cleanup-machine").filter({ hasText: "Mac Studio" });
      await remote.scrollIntoViewIfNeeded();
      await expect(remote.getByTestId("remote-cleanup-row")).toContainText("node");
      await expect(remote.getByTestId("remote-cleanup-readonly")).toBeVisible();
      await expect(remote.getByTestId("remote-cleanup-clean")).toBeDisabled();
      await page.screenshot({ path: resolve(GALLERY, `24-fleet/machine-filter-${vp.name}-${theme}.png`) });
    });
  }
}

/**
 * AJ-E609 — the Usage cost matrix states: priced / unpriced-model /
 * stale-pricing across the viewport × theme matrix. The component
 * reads the __AIJ_COST_ROLLUPS__ seam (no backend), so the states are
 * deterministic fixtures, exactly as the gallery law requires.
 */
const costStates: Record<string, Record<string, unknown>> = {
  // 0.1.8: rows carry the names the backend gives them (title, project);
  // a session that used two models one day is one row.
  priced: {
    rows: [
      {
        key: "01a0f458-0056-7d00-9a1b-000000000001", title: "Refactor the billing module", project: "api", model: "claude-opus-4", day: "2026-10-15",
        tokens: { input: 1_204_318, output: 88_412, cache_read: 902_114, cache_write: 12_004, reasoning: 0 },
        usd: { usd: 24.31, label: "Estimate" }, confidence: "Measured",
      },
      {
        key: "01a0f458-0056-7d00-9a1b-000000000001", title: "Refactor the billing module", project: "api", model: "claude-sonnet-4", day: "2026-10-15",
        tokens: { input: 402_118, output: 30_221, cache_read: 200_331, cache_write: 0, reasoning: 0 },
        usd: { usd: 3.92, label: "Estimate" }, confidence: "Measured",
      },
      {
        key: "01a0f458-0056-7d00-9a1b-000000000002", title: "Fix the flaky login test", project: "web", model: "gpt-6.1-sol", day: "2026-10-14",
        tokens: { input: 301_200, output: 12_400, cache_read: 0, cache_write: 0, reasoning: 0 },
        usd: { usd: 0.73, label: "Estimate" }, confidence: "Measured",
      },
    ],
    subscription: { api_equivalent_usd: 28.96, flat_fee_usd: 200, value_ratio: 0.14 },
    pricing_stale: false, total_usd: 28.96, unpriced_models: [], scope: "ALL",
  },
  "unpriced-model": {
    rows: [
      {
        key: "01a0f458-0056-7d00-9a1b-000000000003", title: "Review the release notes", project: "docs", model: "gpt-6.1-sol", day: "2026-10-15",
        tokens: { input: 82_004, output: 4_204, cache_read: 0, cache_write: 0, reasoning: 0 },
        usd: { usd: 0.21, label: "Estimate" }, confidence: "Measured",
      },
      {
        key: "01a0f458-0056-7d00-9a1b-000000000003", title: "Review the release notes", project: "docs", model: "codex-auto-review", day: "2026-10-15",
        tokens: { input: 12_004, output: 204, cache_read: 0, cache_write: 0, reasoning: 0 },
        usd: { label: "Estimate" }, confidence: "Measured",
      },
      {
        key: "sess-z", model: "GLM-6-X", day: "2026-10-14",
        tokens: { input: 12_004, output: 1_204, cache_read: 0, cache_write: 0, reasoning: 0 },
        usd: { label: "Estimate" }, credits: 1.25, confidence: "Computed",
      },
    ],
    subscription: { api_equivalent_usd: 0.21 }, pricing_stale: false, total_usd: 0.21,
    unpriced_models: ["GLM-6-X", "codex-auto-review"], scope: "ALL",
  },
  "stale-pricing": {
    rows: [
      {
        key: "sess-alpha", model: "claude-opus-4", day: "2026-09-01",
        tokens: { input: 999_999, output: 50_000, cache_read: 0, cache_write: 0, reasoning: 0 },
        usd: { usd: 15.0, label: "Estimate" }, confidence: "Measured",
      },
    ],
    subscription: {}, pricing_stale: true, total_usd: 15.0,
    pricing_last_synced_ms: T0 - 40 * 24 * 3_600_000, scope: "ALL",
  },
};

// 0.5.1 F88 (F51's rule): the cost matrix at the window's sizes only; at
// 390 its three summary cards stacked over the first screen, a layout below
// the window's minimum (1024×680) that no one can get. No baseline was at 390.
for (const theme of THEMES) {
  for (const vp of WINDOW_VIEWPORTS) {
    for (const [state, fixture] of Object.entries(costStates)) {
      test(`cost matrix — ${state} — ${vp.name} — ${theme}`, gate("25-costs"), async ({ page }) => {
        await page.addInitScript(
          ({ rollups, t0, theme: themeName }) => {
            (window as never as { __AIJ_COST_ROLLUPS__: unknown }).__AIJ_COST_ROLLUPS__ = rollups;
            (window as never as { __AIJ_COST_CSV__: unknown }).__AIJ_COST_CSV__ =
              "/tmp/ai-juggler-costs.csv";
            // Prices and details shows once an account is in.
            (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = {
              accounts: [{ id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in" }],
              recipes: [], sessions: [], projects: [],
            };
            localStorage.setItem("aij.theme", themeName);
            localStorage.setItem("aij.onboarding.dismissed", "1");
            sessionStorage.setItem("aij.ready.skipped", "1");
            Date.now = () => t0;
          },
          { rollups: fixture, t0: T0, theme },
        );
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        // The matrix is Usage's Prices and details (0.1.5: its rows paged).
        await goTo(page, "Usage");
        await page.getByTestId("usage-prices-open").click();
        // The sentence names the price list's date when it has one
        // (AJ-E2902): its start and its end are the same in every state.
        const list = page.getByTestId("cost-price-list");
        await expect(list).toContainText("Every cost here is an estimate");
        await expect(list).toContainText("What the API would charge, not your bill.");
        await page.screenshot({
          path: resolve(GALLERY, `25-costs/${state}-${vp.name}-${theme}.png`),
        });
      });
    }
  }
}

/**
 * AJ-E610 — the two-clock surfaces: the Inspector Usage tab (measured
 * fresh / stale / no-data / blocked), the account card's renewal
 * states, and the NewSession row chip — across the required
 * 1440×900 + 1280×800 × light+dark matrix. Fixtures drive the
 * __AIJ_QUOTA_DISPLAY__ seam; states are copy-conformance-checked
 * before capture (badge adjacent, typed empties, never 0%).
 */
const quotaWindow = (over: Record<string, unknown> = {}): Record<string, unknown> => ({
  state: "tracking",
  percentage: 82,
  badge: "measured",
  stale_note_ms: undefined,
  resets_at_ms: T0 + 3 * 3_600_000,
  burned_tokens: 1_234_567,
  ...over,
});

const quotaDisplays: Record<string, Record<string, unknown>[]> = {
  measured: [{ account: "claude-work", five_hour: quotaWindow(), weekly: quotaWindow({ percentage: 41 }), renewal: { state: "set", label: "Renews 2026-10-23", entered_by_user: true }, forecast: { state: "exhausts", tte_min: 55, range_min: 40, range_max: 70, badge: "measured" } }],
  // 0.3.2: a stale reading is its state plus when it was read (the window
  // then says how old: "as of 22 min ago").
  stale: [{ account: "claude-work", five_hour: quotaWindow({ state: "stale", measured_at_ms: T0 - 22 * 60 * 1000 }), weekly: quotaWindow({ percentage: 41, state: "stale", measured_at_ms: T0 - 22 * 60 * 1000 }), renewal: { state: "approaching", label: "Renews in 6 days — check your plan", entered_by_user: true }, forecast: { state: "wont-exhaust", badge: "measured" } }],
  "no-data": [{ account: "claude-work", five_hour: { state: "unknown", burned_tokens: 0 }, weekly: { state: "learning", burned_tokens: 0 }, renewal: { state: "none", label: "Renewal: unknown — add date", entered_by_user: false }, forecast: { state: "learning", badge: "estimated" } }],
  blocked: [{ account: "claude-work", five_hour: quotaWindow({ state: "exhausted", percentage: 100 }), weekly: quotaWindow({ percentage: 41 }), renewal: { state: "overdue", label: "Renewal date passed", entered_by_user: true }, forecast: { state: "exhausts", tte_min: 0, badge: "measured" } }],
};

const RAIL_QUOTA_VP = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1280x800", width: 1280, height: 800 },
] as const;

for (const theme of THEMES) {
  for (const vp of RAIL_QUOTA_VP) {
    for (const [state, displays] of Object.entries(quotaDisplays)) {
      test(`two-clocks — ${state} — ${vp.name} — ${theme}`, gate("26-quota"), async ({ page }) => {
        await page.addInitScript(
          ({ fixture, t0, theme: themeName, display }) => {
            (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
            (window as never as { __AIJ_QUOTA_DISPLAY__: unknown }).__AIJ_QUOTA_DISPLAY__ = display;
            localStorage.setItem("aij.theme", themeName);
            localStorage.setItem("aij.onboarding.dismissed", "1");
            sessionStorage.setItem("aij.ready.skipped", "1");
            Date.now = () => t0;
          },
          { fixture: allStatuses, t0: T0, theme, display: displays },
        );
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        await expectRail(page); // D-25: the list, or its icon column when narrow
        await openRailSession(page, "sess-8"); // any Work Max session shows its account's window
        await page.getByRole("tab", { name: "Usage" }).click();
        // 0.1.5: a session's Usage tab shows its account's window as every
        // session page does (the old two-clock card left with the strips;
        // the renewal clock lives on the profile's page).
        const window_ = page.getByTestId("session-usage-runway");
        await expect(window_).toBeVisible();
        // Copy conformance before capture: what's left, in words, never 0%.
        if (state === "measured") {
          await expect(window_).toContainText("18% left");
        }
        if (state === "no-data") {
          await expect(window_).not.toContainText("0% left");
        }
        if (state === "stale") {
          // 0.5.9: a reading older than 15 minutes is old, so the figure
          // carries its age (D-181), "18% left 22 min ago".
          await expect(window_).toContainText("18% left 22 min ago");
        }
        await page.screenshot({
          path: resolve(GALLERY, `26-quota/usage-${state}-${vp.name}-${theme}.png`),
        });
      });
    }
  }
}

/**
 * AJ-E611 — the ranking + notification surfaces (New session's ranked
 * list went with AJ-E3207: its App picker is gallery 99-new-session) and
 * the notification region (actionable 90% line, the hourly digest's
 * renewal item visually distinct, reset-queue queued/ready rows with
 * an explicit Resume click) across the required 1440×900 + 1280×800 ×
 * light+dark matrix. Copy conformance is asserted before every
 * capture (≥2 factors without hover, badge adjacent, no silent
 * drops).
 */
/** AJ-E2501: what the alert pass told the notification model — an
 * account almost out of room (a need), and the digest's renewal line
 * (what happened) — in the model's own words. */
const noticeFacts = { window: null, resets_at_ms: null, sessions: null, version: null, channel: null, attempt: null, tries: null, account: null };
const noticeTarget = { session_id: null, conversation_id: null, account_id: null, project_id: null, page: null, task_id: null, pool_id: null };
const notificationEvents = {
  app: [
    { id: 41, kind: "quota", needs: true, title: "Claude Max 20x is almost out of room", detail: "8% of its 5-hour window left", project_id: null, project: null, target: { ...noticeTarget, account_id: "claude-work" }, facts: { ...noticeFacts, window: "5-hour", resets_at_ms: T0 + 95 * 60_000, sessions: 1, account: "Claude Max 20x" }, action: "hand-over", meter: 8, created_ms: T0 - 60_000, unread: true, snoozed_until_ms: null, muted: false, dismissed: false },
  ],
  earlier: [
    { id: 40, kind: "renewal", needs: false, title: "p…@example.com: Renews in 6 days — check your plan", detail: "", project_id: null, project: null, target: { ...noticeTarget, account_id: "claude-personal" }, facts: noticeFacts, action: "open", meter: null, created_ms: T0 - 3_600_000, unread: true, snoozed_until_ms: null, muted: false, dismissed: false },
  ],
};

const queueRows: Record<string, unknown>[] = [
  { id: "rq-1", session: "sess-1", account: "claude-work", resume_at_ms: T0 + 45 * 60_000, state: "queued" },
  // 0.3.2: a reminder set for the reset — the stuck Work Max session's
  // window is back; it shows as a banner only once it's due.
  { id: "rq-2", session: "sess-4", account: "claude-work", resume_at_ms: T0 - 60_000, state: "ready" },
];

for (const theme of THEMES) {
  for (const vp of RAIL_QUOTA_VP) {
    test(`notification — actionable + digest — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName, events }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_NOTICES__ = events;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, theme, events: notificationEvents },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // AJ-E2501: on Home the account almost out of room is a Needs you
      // item (its banner is for the other screens); the renewal line is
      // under Earlier in the notification centre, never a window alert.
      // D-118 R2: past 3 pinned needs it waits behind "+n more need you",
      // one click away; the heading says it among its parts.
      await expect(page.getByTestId("home-heading-parts")).toContainText("Claude Max 20x is almost out of room");
      await page.getByTestId("home-needs-more").click();
      const quotaNeed = page.getByTestId("home-need-quota");
      await expect(quotaNeed).toContainText("Claude Max 20x is almost out of room");
      await expect(quotaNeed).toContainText("8% of its 5-hour window left");
      await expect(quotaNeed.getByRole("button", { name: "Switch account… — Claude Max 20x is almost out of room" })).toBeVisible(); // its hand-over
      // D-118: the renewal line is also one of the feed's items (what happened).
      await expect(page.getByTestId("feed")).toContainText("p…@example.com: Renews in 6 days — check your plan");
      await page.getByTestId("notification-bell").click();
      await expect(page.getByTestId("notices-earlier")).toContainText("p…@example.com: Renews in 6 days — check your plan");
      await page.screenshot({
        path: resolve(GALLERY, `27-ranking/notification-${vp.name}-${theme}.png`),
      });
    });

    test(`queue — queued + ready with explicit Resume — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName, rows }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_RESET_QUEUE__ = rows;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, theme, rows: queueRows },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // 0.3.2 ("Remind me at <time>"): a reminder still waiting shows
      // nothing; D-87: the due one is on its own session's page, never in
      // the band over a screen, and nothing restarts by itself.
      await expect(page.getByTestId("reminder-ready")).toHaveCount(0);
      await page.locator('[data-instance-id="sess-4"]').first().click();
      const due = page.getByTestId("session-notice-reminder");
      await expect(due).toHaveCount(1);
      await expect(due).toContainText("This session's account has room again: it can carry on");
      await expect(due).toContainText("Nothing restarted by itself.");
      // Its close is keyboard-focusable: capture it focused.
      await due.getByRole("button", { name: "Close the reminder" }).focus();
      await page.screenshot({
        path: resolve(GALLERY, `27-ranking/queue-${vp.name}-${theme}.png`),
      });
    });
  }
}
/**
 * AJ-E205 — the switch execution surface: the two-choice freeze
 * dialog (default finish-turn; stop-now with the truncation note),
 * preflight warnings rendered before anything moves, the honest
 * labelled stage panel while executing (no fake determinism), and
 * the §7.1 source-safe failure banner — across 1280×800 + 800×600 ×
 * light+dark. Copy conformance asserted before each capture.
 */
const SWITCH_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "800x600", width: 800, height: 600 },
] as const;

// 0.5.1 batch B3 (F51's rule): how work travelled is captured at the
// window's sizes; 800×600 is below its minimum (1024×680).
const GRAPH_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;

const preflightSeams: Record<string, unknown> = {
  "live-default": undefined, // the bridge default: live source, no warnings
};
void preflightSeams;

/** AJ-E206: the door's wizard fixture — an unproven pair opens the
 * wizard; the stop choice and a real risk (little room on the target)
 * render on the Confirm step (D-03 amendment: no compaction, no "usual
 * account" warnings). */
const SWITCH_WIZARD_FIXTURE = {
  mechanism: "transplant",
  fidelity: "F2",
  fidelity_words: "Same conversation, another account",
  score: 0.78,
  warnings: [
    "Personal has about 8% left, about 45 min at its recent pace; another account may have more room. Switching never happens on its own — your call.",
  ],
  zombies: ["pid 1234 (node vite)"],
  diff_snapshotted: true,
  source_live: true,
  experimental_copy:
    "Beta: the whole session moves, with its subagents and file history. The source stays resumable.",
  door: "wizard" as const,
  wizard_steps: ["Target", "What's carried", "Confirm"],
  wizard_reasons: ["This move hasn't been proven on a real setup yet.", "Doesn't carry: Subagents' work."],
  usual_account: false,
  carry: {
    carried: ["The whole conversation", "Project rules", "Your uncommitted changes"],
    regenerated: [],
    dropped: ["Subagents' work"],
  },
  carry_items: [
    { label: "The whole conversation", hint: "Every message from the start, copied as the tool keeps it; the new account picks it up where it stopped.", how: "moves" },
    { label: "Project rules", hint: "The rule files in the project folder (such as CLAUDE.md or AGENTS.md); they stay there and are read again.", how: "moves" },
    { label: "Your uncommitted changes", hint: "Changes you haven't committed stay in the folder; the new session works in the same folder.", how: "moves" },
    { label: "Subagents' work", hint: "It doesn't go along: the new session starts without it.", how: "stays" },
  ],
  move_line: "The whole conversation is carried over — all 42 messages, its subagents and file history.",
};

for (const theme of THEMES) {
  for (const vp of SWITCH_VP) {
    const openDialog = async (page: import("@playwright/test").Page) => {
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
      await terminalDrawn(page);
      await openSwitch(page);
      await switchRows(page)
        .first()
        .click();
      await expect(page.getByTestId("switch-flow")).toBeVisible();
    };
    // The wizard's Confirm step (Target → What's carried → seen en
    // route — no execution from an unseen preview).
    const reachConfirm = async (page: import("@playwright/test").Page) => {
      await openDialog(page);
      await expect(page.getByTestId("switch-wizard")).toBeVisible();
      await page.getByTestId("switch-continue").click();
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-step-confirm")).toBeVisible();
    };

    test(`switch — freeze on the wizard Confirm step (finish-turn default) — ${vp.name} — ${theme}`, gate("28-switch"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: SWITCH_WIZARD_FIXTURE }, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await reachConfirm(page);
      await expect(page.getByText("Let it finish its reply, then switch")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `28-switch/dialog-finish-${vp.name}-${theme}.png`),
      });
    });

    // D-142 (DESIGN-SYSTEM §8): Move or Copy, rebuilt: "Continue on
    // <App>" with from → to in the fixed header, the choice first, what
    // happens as four fact rows, the restart as a needs-you Alert, the
    // family behind a disclosure; then scrolled to its end, the footer
    // and its one primary still in place.
    test(`switch — Move or Copy (D-142) — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName, offer }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          w.__AIJ_MOVE_OFFER__ = offer;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: { ...SWITCH_WIZARD_FIXTURE, door: "one-click", wizard_steps: [], wizard_reasons: [] } }, t0: T0, theme, offer: EXAMPLE_MOVE_OFFER },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openDialog(page);
      await expect(page.getByTestId("switch-move-title")).toHaveText("Continue on Claude app · Personal");
      await expect(page.getByTestId("switch-move-confirm")).toHaveText("Move to Personal");
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/move-${vp.name}-${theme}.png`) });
      await page.getByTestId("switch-move-family").getByRole("button").first().click();
      await page.getByTestId("switch-body").evaluate((body) => (body.scrollTop = body.scrollHeight));
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/move-end-${vp.name}-${theme}.png`) });
    });

    // 0.5.1 F72: Move waiting on what the user can clear names it (a
    // session open in a terminal) and offers its door, as a stop does.
    test(`switch — Move waits on a session open in a terminal (F72) — ${vp.name} — ${theme}`, async ({ page }) => {
      const offer = {
        ...EXAMPLE_MOVE_OFFER,
        blocks: [{ kind: "user_can_clear", words: "“Fix the login test” in Terminal is open outside the app; Move becomes available once you end it" }],
        holders: [{ name: "“Fix the login test” in Terminal", place_id: null, account_id: "acct-work", conversation: "term-1" }],
      };
      await page.addInitScript(
        ({ fixture, t0, theme: themeName, offer: o }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          w.__AIJ_MOVE_OFFER__ = o;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: { ...SWITCH_WIZARD_FIXTURE, door: "one-click", wizard_steps: [], wizard_reasons: [] } }, t0: T0, theme, offer },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openDialog(page);
      await expect(page.getByTestId("switch-how-holders")).toContainText("Go to “Fix the login test” in Terminal");
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/move-waits-${vp.name}-${theme}.png`) });
    });

    // D-178 (amends D-127; supersedes the AJ-E2022 V1 capture, where Move
    // was hidden and Copy shown with no word): "How" always shows Move and
    // Copy. Move that can't run stays in its place, disabled, saying why
    // in plain words; Copy is picked. Each reason the sheet can give.
    for (const shot of [
      {
        name: "move-setup",
        what: "this setup can't move (the folders on two disks)",
        offer: { ...EXAMPLE_MOVE_OFFER, members: [], bytes: 0, restarts: [], blocks: [{ kind: "setup", words: "the two accounts' folders are on different disks, and a move never copies gigabytes in its place: Copy carries it" }] },
        says: "on different disks",
        door: {},
      },
      {
        name: "move-other-app",
        what: "another app (Codex gets a copy)",
        offer: { ...EXAMPLE_MOVE_OFFER, applies: false, members: [], bytes: 0, restarts: [], not_here: "Moving works only between accounts of the same app. Codex gets a copy." },
        says: "Codex gets a copy.",
        door: { target_tool: "codex" },
      },
      {
        name: "move-check-failed",
        what: "the check failed",
        offer: null,
        says: "Couldn't check whether this can move.",
        door: {},
      },
    ]) {
      test(`switch — Move disabled with its reason: ${shot.what} (D-178) — ${vp.name} — ${theme}`, async ({ page }) => {
        await page.addInitScript(
          ({ fixture, t0, theme: themeName, offer: o }) => {
            const w = window as unknown as Record<string, unknown>;
            w.__AIJ_FIXTURE__ = fixture;
            w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
            if (o) w.__AIJ_MOVE_OFFER__ = o;
            else w.__AIJ_MOVE_OFFER_ERROR__ = "the database is busy";
            localStorage.setItem("aij.theme", themeName);
            localStorage.setItem("aij.onboarding.dismissed", "1");
            sessionStorage.setItem("aij.ready.skipped", "1");
            Date.now = () => t0;
          },
          { fixture: { ...allStatuses, doorFixture: { ...SWITCH_WIZARD_FIXTURE, door: "one-click", wizard_steps: [], wizard_reasons: [], ...shot.door } }, t0: T0, theme, offer: shot.offer },
        );
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        await openDialog(page);
        await expect(page.getByTestId("switch-how")).toContainText(shot.says);
        await expect(page.getByRole("radio", { name: /^Move/ })).toBeDisabled();
        await expect(page.getByRole("radio", { name: /^Copy/ })).toBeChecked();
        await expect(page.getByTestId("switch-source")).toContainText("Makes a copy of");
        await page.mouse.move(0, 0);
        await page.screenshot({ path: resolve(GALLERY, `28-switch/${shot.name}-${vp.name}-${theme}.png`) });
      });
    }

    // D-179 / 1h: a format AI Juggler doesn't know yet is all that's in the
    // way: Move disabled with why, "Move anyway…", and its alert (what
    // isn't checked, the backup and Undo, the risk).
    test(`switch — Move anyway over a format it doesn't know (D-179) — ${vp.name} — ${theme}`, async ({ page }) => {
      const offer = {
        ...EXAMPLE_MOVE_OFFER,
        anyway: true,
        unverified: ["a folder beside the records AI Juggler doesn't know (sessions.db)"],
        blocks: [{ kind: "drift", words: "the Claude app now keeps its conversations in a way AI Juggler doesn't know yet, so moving waits for an AI Juggler update" }],
      };
      await page.addInitScript(
        ({ fixture, t0, theme: themeName, offer: o }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          w.__AIJ_MOVE_OFFER__ = o;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: { ...SWITCH_WIZARD_FIXTURE, door: "one-click", wizard_steps: [], wizard_reasons: [] } }, t0: T0, theme, offer },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openDialog(page);
      await expect(page.getByRole("radio", { name: /^Move/ })).toBeDisabled();
      await expect(page.getByTestId("switch-how-anyway")).toBeVisible();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/move-drift-${vp.name}-${theme}.png`) });
      await page.getByTestId("switch-how-anyway").click();
      await expect(page.getByTestId("move-anyway-sheet")).toBeVisible();
      await expect(page.getByTestId("move-anyway-unverified")).toContainText("sessions.db");
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/move-anyway-${vp.name}-${theme}.png`) });
    });

    test(`switch — freeze stop-now + warnings on Confirm — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: SWITCH_WIZARD_FIXTURE }, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await reachConfirm(page);
      await page.getByText("Stop it now and switch").click();
      await expect(page.getByTestId("switch-warnings")).toContainText("8% left");
      await page.screenshot({
        path: resolve(GALLERY, `28-switch/dialog-stop-${vp.name}-${theme}.png`),
      });
    });

    test(`switch — executing (labelled stages) — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          w.__AIJ_SWITCH_EXECUTE_HANG__ = true;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: SWITCH_WIZARD_FIXTURE }, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await reachConfirm(page);
      await page.getByTestId("switch-confirm").click();
      await expect(page.getByTestId("switch-executing")).toContainText("Copying the conversation");
      await page.screenshot({
        path: resolve(GALLERY, `28-switch/executing-${vp.name}-${theme}.png`),
      });
    });

    test(`switch — failure banner (source safe) — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = fixture.doorFixture;
          w.__AIJ_SWITCH_EXECUTE_FAIL__ =
            "The new session on Personal didn't start, so nothing moved. Try again, or resume it on Work where you left it.";
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, doorFixture: SWITCH_WIZARD_FIXTURE }, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await reachConfirm(page);
      await page.getByTestId("switch-confirm").click();
      await expect(page.getByTestId("switch-failed")).toContainText("where you left it");
      await expect(page.getByTestId("switch-failed-words")).toHaveText("The new session on Personal didn't start, so nothing moved. Try again, or resume it on Work where you left it.");
      await expect(page.getByTestId("switch-retry")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `28-switch/failed-${vp.name}-${theme}.png`),
      });
    });
  }
}

/**
 * AJ-E206 gallery 29 — the door itself (pass2/02 §8): the 1-click
 * popover for a proven pair (carry one-liner + cost + the §5.2
 * freeze choice), the 10-second undo toast after a 1-click switch,
 * and the wizard at 3-step and 5-step renders — only non-trivial
 * steps ever shown, and the Drop list is visible whenever the
 * state is lossy (the P0 visual rule: a lossy state cannot be
 * captured without its Drop list on screen).
 */
const SWITCH_ONECLICK_FIXTURE = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1.0,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: true,
  experimental_copy:
    "Beta: the whole session moves, with its subagents and file history. The source stays resumable.",
  door: "one-click" as const,
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: {
    carried: [
      "The whole conversation",
      "Project rules",
      "Your uncommitted changes",
      "Connected tools (MCP servers)",
      "Skills and commands",
      "Model choice",
    ],
    regenerated: [],
    dropped: [],
  },
};

const SWITCH_WIZARD_5STEP_FIXTURE = {
  ...SWITCH_WIZARD_FIXTURE,
  wizard_steps: ["Target", "What's carried", "Conflicts", "Rules & diff", "Confirm"],
  wizard_reasons: ["This move hasn't been proven on a real setup yet.", "Doesn't carry: Subagents' work."],
};

for (const theme of THEMES) {
  for (const vp of SWITCH_VP) {
    const openDoor = async (
      page: import("@playwright/test").Page,
      preflight: unknown,
    ) => {
      await page.addInitScript(
        ({ fixture, door, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = door;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, door: preflight, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
      await terminalDrawn(page);
      await openSwitch(page);
      await switchRows(page)
        .first()
        .click();
      await expect(page.getByTestId("switch-flow")).toBeVisible();
    };

    test(`door — 1-click popover (proven pair) — ${vp.name} — ${theme}`, gate("29-door"), async ({ page }) => {
      await openDoor(page, SWITCH_ONECLICK_FIXTURE);
      await expect(page.getByTestId("switch-oneclick")).toBeVisible();
      await expect(page.getByTestId("switch-oneclick")).toContainText("Ready to switch to");
      await expect(page.getByTestId("switch-summary")).toContainText("The whole conversation");
      await page.screenshot({
        path: resolve(GALLERY, `29-door/oneclick-popover-${vp.name}-${theme}.png`),
      });
    });

    test(`door — undo toast (10 s window) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openDoor(page, SWITCH_ONECLICK_FIXTURE);
      await page.getByTestId("switch-confirm").click();
      await expect(page.getByTestId("switch-undo-toast")).toBeVisible();
      await expect(page.getByTestId("switch-undo")).toContainText("Undo (10s)");
      await page.screenshot({
        path: resolve(GALLERY, `29-door/undo-toast-${vp.name}-${theme}.png`),
      });
    });

    test(`door — wizard Target step (why the wizard opened) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openDoor(page, SWITCH_WIZARD_FIXTURE);
      await expect(page.getByTestId("switch-wizard")).toBeVisible();
      await expect(page.getByTestId("switch-steps")).toContainText("Step 1 of 3: Target");
      // Never "moves" (deep/11 §4.9); the original is said once, on its
      // own fact row (the D-142 rich wizard): a running one stops first
      // (originalFate, the rc5 walk).
      await expect(page.getByTestId("switch-move-line")).toHaveText(
        "The whole conversation is carried over — all 42 messages, its subagents and file history.",
      );
      await expect(page.getByTestId("switch-target-original")).toHaveText(
        "The original stops first, then stays as it was. You can switch back to it any time.",
      );
      await expect(page.getByTestId("switch-wizard-reasons")).toContainText("hasn't been proven");
      await page.screenshot({
        path: resolve(GALLERY, `29-door/wizard-target-${vp.name}-${theme}.png`),
      });
    });

    test(`door — wizard 3-step at What's carried (Drop list visible) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openDoor(page, SWITCH_WIZARD_FIXTURE);
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-steps")).toContainText("Step 2 of 3: What's carried");
      await expect(page.getByTestId("switch-carry-dropped")).toContainText("Subagents' work");
      await page.screenshot({
        path: resolve(GALLERY, `29-door/wizard-3step-carried-${vp.name}-${theme}.png`),
      });
    });

    test(`door — wizard 5-step render (conflicts + rules steps) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openDoor(page, SWITCH_WIZARD_5STEP_FIXTURE);
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-steps")).toContainText("Step 2 of 5: What's carried");
      await expect(page.getByTestId("switch-carry-dropped")).toContainText("Subagents' work");
      await page.screenshot({
        path: resolve(GALLERY, `29-door/wizard-5step-carried-${vp.name}-${theme}.png`),
      });
    });
  }
}

/**
 * AJ-E207 gallery 30 — switch-back (pass2/02 §6.1-6.2): the
 * reset-trigger suggestion card (verbatim copy, suggest-only), the
 * review (delta turn preview + per-file conflict radio trio +
 * freeze-or-fork), the both-live warning, the S-F7 dead-original
 * state, and the S-F8 forked failure — across 1280×800 + 800×600 ×
 * light+dark. Copy conformance asserted before each capture; the
 * copy never says "we switched you".
 */
const BACK_CARD = {
  session_id: "sess-1",
  original_account: "Work Max",
  away_account: "Personal",
  copy: "Claude Max 20x has reset. Resume the original conversation there? Work from Personal arrives as one 'while you were away' update.",
};
/** One card per Work Max session — whichever row the table sorts
 * first, its card shows (the filter is by session id). */
const BACK_CARDS = ["sess-1", "sess-2", "sess-4", "sess-6", "sess-8"].map(
  (session_id) => ({ ...BACK_CARD, session_id }),
);

for (const theme of THEMES) {
  for (const vp of SWITCH_VP) {
    const openInspector = async (
      page: import("@playwright/test").Page,
      seams: Record<string, unknown>,
    ) => {
      await page.addInitScript(
        ({ fixture, cards, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_BACK_SUGGESTIONS__ = cards;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
          void w;
        },
        { fixture: allStatuses, cards: BACK_CARDS, t0: T0, theme },
      );
      // Extra seams the caller may carry (plan/execute fixtures).
      for (const [key, value] of Object.entries(seams)) {
        await page.addInitScript(
          ({ key: k, value: v }) => {
            (window as unknown as Record<string, unknown>)[k] = v;
          },
          { key, value },
        );
      }
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      // The session the first card is for (the folded rail lists by place).
      await page.getByTestId("rail").locator('[data-instance-id="sess-1"]').first().click();
      // The card is the switch card's, in the side column: at 800 px the
      // column folds to its edge (AJ-E2114), floated as a user opens it.
      await showSessionSide(page);
    };

    test(`switch-back — suggestion card (verbatim, suggest-only) — ${vp.name} — ${theme}`, gate("30-switchback"), async ({ page }) => {
      await openInspector(page, {});
      await expect(page.getByTestId("switch-back-card")).toBeVisible();
      await expect(page.getByTestId("switch-back-card-copy")).toContainText(
        "Claude Max 20x has reset. Resume the original conversation there?",
      );
      await page.screenshot({
        path: resolve(GALLERY, `30-switchback/card-${vp.name}-${theme}.png`),
      });
    });

    test(`switch-back — review (delta + conflict + freeze-or-fork) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openInspector(page, {});
      await page.getByTestId("switch-back-card").click();
      await expect(page.getByTestId("switch-back-review")).toBeVisible();
      await expect(page.getByTestId("switch-back-delta")).toContainText("While you were away");
      await expect(page.getByTestId("switch-back-conflicts")).toContainText("todos.json");
      await expect(page.getByTestId("switch-back-freeze-or-fork")).toBeVisible();
      const confirm = page.getByTestId("switch-back-confirm");
      await expect(confirm).toBeDisabled();
      await page.screenshot({
        path: resolve(GALLERY, `30-switchback/review-${vp.name}-${theme}.png`),
      });
    });

    test(`switch-back — both-live warning (keep away running) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openInspector(page, {});
      await page.getByTestId("switch-back-card").click();
      await expect(page.getByTestId("switch-back-review")).toBeVisible();
      await page.getByText("Keep it running").click();
      await expect(page.getByTestId("switch-back-both-live")).toContainText(
        "Both accounts are now live on this work item",
      );
      await page.screenshot({
        path: resolve(GALLERY, `30-switchback/both-live-${vp.name}-${theme}.png`),
      });
    });

    test(`switch-back — S-F7 dead original (fresh-f0 offer) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openInspector(page, {
        __AIJ_SWITCH_BACK_PLAN__: {
          suggestion: BACK_CARD.copy,
          original_account: "Work Max",
          away_account: "Personal",
          original_native_id: "",
          original_alive: false,
          sf7_fallback: "fresh-f0",
          sf7_copy:
            "The original conversation on Work Max is gone, so it can't be resumed",
          away_live: false,
          both_live_copy: "",
          divergence: "Both sides moved since the switch. 2 new turns and 0 file conflicts need your choice — nothing is merged silently.",
          delta_preview:
            "While you were away on Personal — 2 new turns (4 shared before the switch).\n\n- [user] fix the login bug\n- [assistant] Fixed it; the suite passes.\n\nThe project's files are as they were left on Personal. Pick up from here.",
          away_only_turns: 2,
          original_only_turns: 0,
          base_turns: 4,
          conflicts: [],
          returns: [{ epoch_id: "epoch-a", account: "Work Max", start: true }],
          return_to: "epoch-a",
        },
      });
      await page.getByTestId("switch-back-card").click();
      await expect(page.getByTestId("switch-back-sf7")).toContainText("is gone");
      await expect(page.getByTestId("switch-back-sf7")).toContainText("fresh session");
      await page.screenshot({
        path: resolve(GALLERY, `30-switchback/sf7-${vp.name}-${theme}.png`),
      });
    });

    test(`switch-back — S-F8 forked (refused merge) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openInspector(page, {
        __AIJ_SWITCH_BACK_EXECUTE_FAIL__:
          "Files changed on both Work and Personal, and they need your choice. The work stays split, and both can still be resumed.",
      });
      await page.getByTestId("switch-back-card").click();
      await expect(page.getByTestId("switch-back-review")).toBeVisible();
      await page.getByText("Keep original").click();
      await page.getByTestId("switch-back-confirm").click();
      await expect(page.getByTestId("switch-back-failed")).toContainText(
        "both can still be resumed",
      );
      await page.screenshot({
        path: resolve(GALLERY, `30-switchback/sf8-forked-${vp.name}-${theme}.png`),
      });
    });
  }
}

/**
 * AJ-E208 gallery 31 — keys and passwords in the switch (D-14; the
 * maintainer's walk of 0.1.8): a same-tool switch asks nothing; a replay
 * to another tool says what it found (masked) and who reads it, with
 * nothing preselected; none found never blocks. Then the Confirm step to
 * read (gallery 28): nothing missing, what can be set up, and what the
 * account turns on itself — across 1280×800 + 800×600 × light+dark.
 */
for (const theme of THEMES) {
  for (const vp of SWITCH_VP) {
    const openRedactionDoor = async (
      page: import("@playwright/test").Page,
      doorFixture: Record<string, unknown>,
    ) => {
      await page.addInitScript(
        ({ fixture, door, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = door;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, door: doorFixture, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
      await terminalDrawn(page);
      await openSwitch(page);
      await switchRows(page)
        .first()
        .click();
      await expect(page.getByTestId("switch-flow")).toBeVisible();
    };

    // The maintainer's walk of 0.1.8 (2026-10-27): step 2's keys question
    // only when the words go to another tool; plain words, nothing
    // preselected; nothing found never blocks.
    const REPLAY_DOOR = {
      ...SWITCH_WIZARD_FIXTURE,
      mechanism: "replay",
      fidelity: "F1",
      fidelity_words: "Full story, fresh start",
      warnings: [],
      wizard_reasons: [],
      redaction: { global: null, override: null, effective: null, source: "unset", line: "" },
      carry_items: [
        { label: "The whole conversation", hint: "The other tool reads the conversation, newest first as much as fits, to pick up the work.", how: "moves" },
        { label: "Project rules", hint: "The rule files in the project folder (such as CLAUDE.md or AGENTS.md); they stay there and are read again.", how: "moves" },
        { label: "Your uncommitted changes", hint: "Changes you haven't committed stay in the folder; a summary of them goes along for the other tool to read.", how: "moves" },
        { label: "The task list", hint: "What the session planned to do next, from its latest version.", how: "recreated" },
        { label: "Subagents' work", hint: "It doesn't go along: the new session starts without it.", how: "stays" },
      ],
      move_line: "Codex starts fresh and reads the conversation — all 42 messages, newest first as much as fits — to pick up the work.",
      secrets: { asks: true, reader: "Codex (OpenAI)" },
      source_tool: "codex",
      target_tool: "codex",
    };

    test(`keys — same tool: copied as it is, nothing asked — ${vp.name} — ${theme}`, gate("31-redaction"), async ({ page }) => {
      await openRedactionDoor(page, SWITCH_WIZARD_FIXTURE);
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-keys-same-tool")).toContainText("copied as it is, on this computer");
      await expect(page.getByTestId("switch-keys")).toHaveCount(0);
      await expect(page.getByTestId("switch-continue")).toBeEnabled();
      await page.screenshot({
        path: resolve(GALLERY, `31-redaction/same-tool-${vp.name}-${theme}.png`),
      });
    });

    test(`keys — another tool, keys found — ${vp.name} — ${theme}`, async ({ page }) => {
      await openRedactionDoor(page, {
        ...REPLAY_DOOR,
        redaction_items: [
          { kind: "sk-key", preview: "s•••5678", segment: 0 },
          { kind: "bearer", preview: "c•••aaaa", segment: 1 },
        ],
      });
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-keys-found")).toContainText("an API key (s•••5678) and a sign-in token (c•••aaaa)");
      // Nothing is chosen for the user, and nothing moves on until they do.
      await expect(page.getByTestId("switch-keys-hide")).not.toBeChecked();
      await expect(page.getByTestId("switch-keys-leave")).not.toBeChecked();
      await expect(page.getByTestId("switch-continue")).toBeDisabled();
      await page.screenshot({
        path: resolve(GALLERY, `31-redaction/another-tool-found-${vp.name}-${theme}.png`),
      });
    });

    test(`keys — another tool, none found — ${vp.name} — ${theme}`, async ({ page }) => {
      await openRedactionDoor(page, { ...REPLAY_DOOR, redaction_items: [] });
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-keys-none")).toContainText("We found no keys or passwords");
      await expect(page.getByTestId("switch-continue")).toBeEnabled();
      await page.screenshot({
        path: resolve(GALLERY, `31-redaction/another-tool-none-${vp.name}-${theme}.png`),
      });
    });

    // Step 3 (Confirm), to read: nothing missing; what can be set up;
    // what the account turns on itself, with its steps.
    const confirmWith = async (page: import("@playwright/test").Page, setup: unknown, name: string) => {
      await page.addInitScript((value) => {
        (window as unknown as Record<string, unknown>).__AIJ_SWITCH_SETUP__ = value;
      }, setup);
      await openRedactionDoor(page, SWITCH_WIZARD_FIXTURE);
      await page.getByTestId("switch-continue").click();
      await page.getByTestId("switch-continue").click();
      await expect(page.getByTestId("switch-step-confirm")).toContainText("Ready to switch to");
      await page.screenshot({ path: resolve(GALLERY, `28-switch/confirm-${name}-${vp.name}-${theme}.png`) });
    };

    test(`confirm — nothing missing — ${vp.name} — ${theme}`, async ({ page }) => {
      await confirmWith(page, { from: "Work Max", to: "Personal", offers: [], already_there: 6 }, "nothing-missing");
      // 0.3.5: nothing needing you says nothing; Details says the target has it all.
      await expect(page.getByTestId("switch-summary-needs")).toHaveCount(0);
    });

    test(`confirm — can be set up — ${vp.name} — ${theme}`, async ({ page }) => {
      await confirmWith(
        page,
        {
          from: "Work Max",
          to: "Personal",
          already_there: 3,
          offers: [
            { id: "skill-release-notes", kind: "skill", name: "release-notes", scope: "user", verdict: "copy", note: null, suggested: true, about: null, used: true, origin: "own", provided_by: null, get_it: null, can_copy: false },
            EXAMPLE_GITHUB_OFFER,
          ],
        },
        "set-up",
      );
      // A server that needs its token: what to do, never a bare status.
      const secret = page.getByTestId("switch-setup-secret-steps");
      await secret.scrollIntoViewIfNeeded();
      await expect(secret).toContainText("without the value");
      // 0.3.5: the steps and the command wait behind Show me how.
      await secret.getByTestId("switch-setup-show-how").click();
      await expect(page.getByTestId("switch-setup-command")).toContainText("<your GITHUB_TOKEN>");
      await page.screenshot({ path: resolve(GALLERY, `28-switch/confirm-token-steps-${vp.name}-${theme}.png`) });
    });

    test(`confirm — the account turns it on (steps) — ${vp.name} — ${theme}`, async ({ page }) => {
      await confirmWith(
        page,
        {
          from: "Work Max",
          to: "Personal",
          already_there: 3,
          offers: [
            {
              id: "skill-deep-research",
              kind: "skill",
              name: "deep-research",
              scope: "user",
              verdict: "turn-on",
              note: null,
              suggested: false,
              about: null,
              used: true,
              origin: "provided",
              provided_by: "Anthropic",
              can_copy: false,
              // The adapter's steps (claude_get_it::skill), as it words them.
              get_it: {
                steps: [
                  "Sign in to claude.ai as Personal.",
                  "In Settings > Capabilities, turn on Code execution and file creation (it may be called Create and edit files).",
                  "In Customize > Skills, find deep-research under From Anthropic & Partners and turn it on.",
                  "Start a session on Personal so it syncs.",
                ],
                command: null,
                open_url: "https://claude.ai/customize/skills",
                needs: ["Needs a paid plan (Pro, Max, Team or Enterprise).", "Needs web search turned on."],
                then: "It arrives when that session starts, or within about 10 minutes in one that's already running. Then choose Check again.",
              },
            },
          ],
        },
        "account-steps",
      );
    });
  }
}

/**
 * AJ-E209 gallery 32 — the ranked + badged switch entry and the
 * Switch Graph: ranked destinations with explanations + the Why
 * expander, the badge set (unvalidated hatched vs validated solid),
 * the graph's linear A→B→A travel, fork/merge shapes, the failed
 * edge with its §9 reason, the collapsed "+n switches" pill, and the
 * node menu (Resume / Switch from here / Export pack) — across
 * 1280×800 + 800×600 × light+dark. Suggest-only everywhere: every
 * action shot is pre-click, never mid-execution.
 */
const GRAPH_LINEAR = [
  {
    title: "Login refactor",
    epochs: [
      { id: "ep-a", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-1" },
      { id: "ep-b", provider: "codex", account_label: "Personal", kind: "terminal", resumable: true, session_id: "sess-2" },
      { id: "ep-a2", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-3" },
    ],
    edges: [
      { from: "ep-a", to: "ep-b", label: "Full story, fresh start", switch_back: false },
      { from: "ep-b", to: "ep-a2", label: "Switched back · Full story, fresh start", switch_back: true },
    ],
    collapsed: 2,
    hop_note: "3 switches so far ≈41k tokens",
  },
];

const GRAPH_FORK_MERGE = [
  {
    title: "Payments fix",
    epochs: [
      { id: "ep-s", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-s" },
      { id: "ep-l", provider: "codex", account_label: "Personal", kind: "terminal", resumable: false, session_id: null },
      { id: "ep-r", provider: "zcode", account_label: "Lab", kind: "terminal", resumable: true, session_id: "sess-r" },
      { id: "ep-m", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-m" },
    ],
    edges: [
      { from: "ep-s", to: "ep-l", label: "Full story, fresh start", switch_back: false },
      // 0.5.9: another tool never continues the same conversation (the
      // fidelity's Cap 4b): Claude Code to ZCode starts fresh from the story.
      { from: "ep-s", to: "ep-r", label: "Full story, fresh start", switch_back: false },
      { from: "ep-l", to: "ep-m", label: "Switched back · Full story, fresh start", switch_back: true },
      { from: "ep-r", to: "ep-m", label: "Handover notes", switch_back: false },
    ],
    collapsed: 0,
    hop_note: null,
  },
];

const GRAPH_FAILED = [
  {
    title: "Migration script",
    epochs: [
      { id: "ep-src", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-src" },
      // 0.5.9: the same tool on another account, so the conversation carries
      // as it is (Codex would start fresh from the story).
      { id: "ep-dst", provider: "claude-code", account_label: "Personal", kind: "terminal", resumable: true, session_id: "sess-dst" },
    ],
    edges: [
      {
        from: "ep-src",
        to: null,
        label: "failed · target launch failed",
        failed_reason: "the session on the other account closed while it started",
        switch_back: false,
      },
      { from: "ep-src", to: "ep-dst", label: "Same conversation, another account", switch_back: false },
    ],
    collapsed: 0,
    hop_note: null,
  },
];

// Each target's words match its tool (the 0.2.0 re-render): Work Max is
// another profile of the same Claude Code account, Codex another tool
// (a handover), Lab a tool that takes handover notes only.
const BADGE_SET_TARGETS = [
  {
    recipe_id: "r-validated",
    provider: "claude-code",
    account_id: "a-1",
    account_label: "Work Max",
    badge: "Continues exactly",
    validated: true,
    cross_provider: false,
    drops: [],
    score: 0.71,
    top_factors: ["80% headroom", "used most here"],
    factors: [["80% headroom", 0.36], ["used most here", 0.2]],
    confidence: "Measured",
    tte_min: 262,
    suggested: true,
  },
  {
    recipe_id: "r-beta",
    provider: "codex",
    account_id: "a-2",
    account_label: "Codex",
    badge: "Full story, fresh start · Beta",
    validated: false,
    cross_provider: true,
    drops: ["Subagents' work"],
    score: 0.44,
    top_factors: ["35% headroom", "quiet"],
    factors: [["35% headroom", 0.16], ["quiet", 0.1]],
    confidence: "Computed",
    tte_min: 95,
    suggested: false,
  },
  {
    recipe_id: "r-filtered",
    provider: "gemini-cli",
    account_id: "a-3",
    account_label: "Lab",
    badge: "Handover notes · Beta",
    validated: false,
    cross_provider: true,
    drops: ["rewind history"],
    filtered_reason: "logged out",
    top_factors: [],
    factors: [],
    confidence: "Estimate",
    suggested: false,
  },
];

/** The badge set's room, as its ranking reads it (a measured target says
 * how much is left, never "Not measured yet" beside "Measured"). */
const BADGE_SET_ROOM = [
  ["a-1", 80],
  ["a-2", 35],
].map(([account, left]) => ({
  account,
  weekly: { state: "ok", percentage: 100 - (left as number), resets_at_ms: T0 + 26 * 3_600_000, badge: "measured" },
  five_hour: null,
  forecast: { state: "learning", badge: "learning" },
  renewal: { state: "none", label: "", entered_by_user: false },
}));

/** AJ-E1533: a project's switch graph sits on its page's Overview tab. */
const openProjectOverview = (page: import("@playwright/test").Page) =>
  page.getByRole("tablist", { name: "Project tabs" }).getByRole("tab", { name: "Overview" }).click();

const openGraphProject = async (
  page: import("@playwright/test").Page,
  graph: unknown[],
  theme: string,
) => {
  await page.addInitScript(
    ({ fixture, workGraph, t0, theme: themeName }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_SWITCH_GRAPH__ = workGraph;
      localStorage.setItem("aij.theme", themeName);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, workGraph: graph, t0: T0, theme },
  );
};

for (const theme of THEMES) {
  for (const vp of GRAPH_VP) {
    test(`graph — ranked targets with explanations — ${vp.name} — ${theme}`, gate("32-graph"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, targets, room, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_TARGETS__ = targets;
          w.__AIJ_QUOTA_DISPLAY__ = room;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, targets: BADGE_SET_TARGETS, room: BADGE_SET_ROOM, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
      await terminalDrawn(page);
      await openSwitch(page);
      await expect(page.getByTestId("switch-target-rows")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/targets-${vp.name}-${theme}.png`),
      });
      // The Why expander: every input incl. switch cost.
      await page.getByRole("button", { name: "Why this order?" }).click();
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/targets-why-${vp.name}-${theme}.png`),
      });
    });

    test(`graph — linear A→B→A + hop note — ${vp.name} — ${theme}`, async ({ page }) => {
      await openGraphProject(page, GRAPH_LINEAR, theme);
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openRailList(page); // D-25: a project row needs the list
      await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
      await openProjectOverview(page); // AJ-E1533: the graph is on Overview
      await expect(page.getByTestId("switch-graph")).toBeVisible();
      await expect(page.getByTestId("switch-graph-hop-note")).toContainText("3 switches");
      await expect(page.getByTestId("switch-graph-collapse")).toContainText("2 earlier switches");
      // The chain sits below the overview's stats: framed on it.
      await frameOn(page.getByTestId("switch-graph"));
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/linear-${vp.name}-${theme}.png`),
      });
    });

    test(`graph — fork + merge shapes — ${vp.name} — ${theme}`, async ({ page }) => {
      await openGraphProject(page, GRAPH_FORK_MERGE, theme);
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openRailList(page); // D-25: a project row needs the list
      await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
      await openProjectOverview(page); // AJ-E1533: the graph is on Overview
      await expect(page.getByTestId("switch-graph")).toBeVisible();
      await expect(page.getByTestId("node-fork-chip").first()).toBeVisible();
      await expect(page.getByTestId("node-merge-chip").first()).toBeVisible();
      // 0.5.1 F78: one step under another (no sideways row): framed from
      // the step that branches, its pill in the shot, the steps after it
      // below.
      const forks = page.getByTestId("switch-graph-node").filter({ has: page.getByTestId("node-fork-chip") }).first();
      await frameOn(forks, { edge: "start", gap: 120 });
      await expect(forks).toBeInViewport();
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/fork-merge-${vp.name}-${theme}.png`),
      });
    });

    test(`graph — failed edge reason + recovery — ${vp.name} — ${theme}`, async ({ page }) => {
      await openGraphProject(page, GRAPH_FAILED, theme);
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openRailList(page); // D-25: a project row needs the list
      await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
      await openProjectOverview(page); // AJ-E1533: the graph is on Overview
      await expect(page.getByTestId("switch-graph-failed-edge")).toBeVisible();
      await page.getByTestId("switch-graph-failed-edge").click();
      await expect(page.getByTestId("switch-graph-failed-detail")).toContainText("closed while it started");
      await frameOn(page.getByTestId("switch-graph-failed-detail"), { edge: "end", gap: 80 });
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/failed-${vp.name}-${theme}.png`),
      });
    });

    test(`graph — node menu (Resume / Export pack) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openGraphProject(page, GRAPH_LINEAR, theme);
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await openRailList(page); // D-25: a project row needs the list
      await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
      await openProjectOverview(page); // AJ-E1533: the graph is on Overview
      await expect(page.getByTestId("switch-graph")).toBeVisible();
      await page.getByTestId("switch-graph-node").nth(1).click();
      await expect(page.getByTestId("switch-graph-node-menu")).toBeVisible();
      await expect(page.getByTestId("epoch-resume-button")).toBeEnabled();
      await page.getByTestId("epoch-export-button").click();
      await expect(page.getByTestId("pack-export-toast")).toBeVisible();
      await frameOn(page.getByTestId("switch-graph-node-menu"), { gap: 160 });
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/node-menu-${vp.name}-${theme}.png`),
      });
    });

    test(`graph — badge set (validated vs beta) — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, targets, room, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_TARGETS__ = targets;
          w.__AIJ_QUOTA_DISPLAY__ = room;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, targets: BADGE_SET_TARGETS, room: BADGE_SET_ROOM, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      // sess-4, live: its switch list loads with its page. The rail's order
      // used to open sess-8 when wide, which has ended, and since 0.4.4 an
      // ended session looks for room only once its card is opened (D-103.3).
      await openRailSession(page, "sess-4");
      const solid = page.locator("[data-testid='fidelity-badge'][data-validated='true']");
      const hatched = page.locator("[data-testid='fidelity-badge'][data-validated='false']");
      await expect(solid).toContainText("Continues exactly");
      await expect(hatched.first()).toContainText("· Beta");
      await page.screenshot({
        path: resolve(GALLERY, `32-graph/badges-${vp.name}-${theme}.png`),
      });
    });
  }
}

/**
 * AJ-E210 gallery 33 — which switches are proven (Accounts, disclosure
 * only): the researched table (every switch in beta), a failed hand
 * check's one-level-less note, a proven switch graduating its badge,
 * and one beta badge in situ on the
 * wizard — across 1280×800 + 800×600 × light+dark. The table is the
 * same one the switch badges derive from (one source, no drift).
 */
const MATRIX_FAILED: import("../../src/lib/ipc/validation").ValidationCellData[] = [
  {
    from: "claude-code", to: "claude-code", mechanism: "transplant",
    researched_ceiling: "F1", advertised: "F0", badge: "Handover notes · Beta",
    validated: false, mechanism_green: true, ci_green: true,
    dogfood: {
      at: "2026-10-16", project_shape: "monorepo", verdict: "fail",
      source_sha256: "aa", target_sha256: "bb", note: "S-F4: rules ring lost",
    },
    status: "In beta",
    notes: [],
  },
];

const MATRIX_MIXED: import("../../src/lib/ipc/validation").ValidationCellData[] = [
  {
    from: "claude-code", to: "claude-code", mechanism: "transplant",
    researched_ceiling: "F1", advertised: "F1", badge: "Full story, fresh start",
    validated: true, mechanism_green: true, ci_green: true,
    dogfood: {
      at: "2026-10-17", project_shape: "tiny", verdict: "pass",
      source_sha256: "aa", target_sha256: "bb",
      note: "target answered the pre-switch question",
    },
    status: "Ready",
    notes: [],
  },
  {
    from: "claude-code", to: "codex", mechanism: "replay",
    researched_ceiling: "F1", advertised: "F1", badge: "Full story, fresh start · Beta",
    validated: false, mechanism_green: true, ci_green: false, dogfood: null,
    status: "In beta",
    notes: ["Replays the story into a new Codex session"],
  },
];

for (const theme of THEMES) {
  for (const vp of SWITCH_VP) {
    const openProfiles = async (
      page: import("@playwright/test").Page,
      matrix?: unknown[],
    ) => {
      await page.addInitScript(
        ({ fixture, matrix: table, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          if (table !== undefined) w.__AIJ_VALIDATION_MATRIX__ = table;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, matrix, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      // D-25: the matrix sits behind its disclosure on Accounts.
      await page.getByTestId("accounts-beta-matrix-toggle").click();
      await expect(page.getByTestId("beta-matrix")).toBeVisible();
      // AJ-E808: the matrix in view, not the Accounts above it (the
      // disclosure sits at the screen's foot).
      await page.getByTestId("beta-matrix").scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
    };

    test(`beta — matrix, all pairs open debt — ${vp.name} — ${theme}`, gate("33-beta"), async ({ page }) => {
      await openProfiles(page);
      // E16 brings tools more (OpenCode, AJ-E1602; ZCode, AJ-E1605), so
      // the fixture's matrix has ten switches.
      await expect(page.getByTestId("beta-matrix-summary")).toContainText(
        "All 10 switches are in beta",
      );
      await expect(page.getByTestId("beta-matrix-row").first()).toContainText("Beta");
      // Ten rows are taller than the screen: the matrix's top (its summary
      // line) in view, not its middle, so no sentence is cut.
      await page.getByTestId("beta-matrix").evaluate((matrix) => matrix.scrollIntoView({ block: "start" }));
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      await page.screenshot({
        path: resolve(GALLERY, `33-beta/matrix-default-${vp.name}-${theme}.png`),
      });
    });

    test(`beta — failed cell lowers the ceiling — ${vp.name} — ${theme}`, async ({ page }) => {
      await openProfiles(page, MATRIX_FAILED);
      await expect(page.getByTestId("beta-matrix-row").first()).toContainText(
        "one level less until a known problem is fixed",
      );
      await page.screenshot({
        path: resolve(GALLERY, `33-beta/matrix-failed-${vp.name}-${theme}.png`),
      });
    });

    test(`beta — validated pair graduates — ${vp.name} — ${theme}`, async ({ page }) => {
      await openProfiles(page, MATRIX_MIXED);
      await expect(page.getByTestId("beta-matrix-summary")).toContainText(
        "1 of 2 switches ready", // D-127: "proven" is never said on screen; D-168: nor "tested"
      );
      await expect(page.getByTestId("beta-matrix-row").first()).toContainText("Ready ✓");
      await page.screenshot({
        path: resolve(GALLERY, `33-beta/matrix-validated-${vp.name}-${theme}.png`),
      });
    });

    test(`beta — unvalidated badge in situ on the wizard — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, door, t0, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SWITCH_PREFLIGHT__ = door;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, door: SWITCH_WIZARD_FIXTURE, t0: T0, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
      await terminalDrawn(page);
      await openSwitch(page);
      await switchRows(page)
        .first()
        .click();
      await expect(page.getByTestId("switch-wizard")).toBeVisible();
      // AJ-E808: the register's words for an unvalidated pair, verbatim.
      await expect(page.getByTestId("switch-wizard")).toContainText("· Beta");
      await page.screenshot({
        path: resolve(GALLERY, `33-beta/badge-in-situ-${vp.name}-${theme}.png`),
      });
    });
  }
}

/**
 * AJ-E305 gallery 37 — flow (b)'s two steps (tiles → preselected
 * account) and the no-Account inline detour (Add account over the sheet,
 * AJ-E1022) — at 1280×800, 1024×768, 390×844 × light+dark. Flow (a) is
 * first run's journey (journey-first-run.spec.ts, gallery 66).
 */
const FLOW_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x768", width: 1024, height: 768 },
  { name: "390x844", width: 390, height: 844 },
] as const;

for (const theme of THEMES) {
  for (const vp of FLOW_VP) {
    test(`flow b — both steps — ${vp.name} — ${theme}`, gate("37-flows"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: allStatuses, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      // The ⌘⇧N handler mounts with the shell — wait for it (AJ-E806:
      // pressing during the first frames after load is a test race).
      await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
      await page.keyboard.press("Meta+Shift+N");
      await expect(page.getByRole("heading", { name: "New project" })).toBeVisible();
      // Step 1: the tiles.
      await page.screenshot({
        path: resolve(GALLERY, `37-flows/b1-tiles-${vp.name}-${theme}.png`),
        fullPage: true,
      });
      await page.getByRole("radio", { name: "ai-juggler" }).check();
      await page.getByTestId("new-project-continue").click();
      // Step 2 (0.5.1 F68): New session on that folder, its App chosen
      // with its why, as New session always says it.
      await expect(page.getByTestId("new-session-sheet")).toBeVisible();
      await expect(page.getByTestId("new-session-sentence")).toContainText("ai-juggler");
      await page.screenshot({
        path: resolve(GALLERY, `37-flows/b2-account-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow b — no-Account inline detour — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme: themeName }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_RECIPES__ = [];
          localStorage.setItem("aij.theme", themeName);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        {
          fixture: {
            ...allStatuses,
            accounts: [],
            profiles: [],
            sessions: [],
          },
          theme,
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      // The ⌘⇧N handler mounts with the shell — wait for it (AJ-E806:
      // pressing during the first frames after load is a test race).
      await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
      await page.keyboard.press("Meta+Shift+N");
      await expect(page.getByRole("heading", { name: "New project" })).toBeVisible();
      // AJ-E3619 rank 24 (D-127): with no App, Continue isn't offered; the
      // detour shows from the start.
      await expect(page.getByTestId("new-project-continue")).toHaveCount(0);
      await expect(page.getByTestId("no-account-detour")).toBeVisible();
      // AJ-E3201: what's set up is an app (a folder is its CLI App).
      await page.getByTestId("no-account-detour").getByRole("button", { name: "Add an app" }).click();
      // AJ-E1022: Add account opens over the sheet, at what's on this Mac.
      await expect(page.getByTestId("first-run")).toHaveAttribute("data-mode", "add");
      await expect(page.getByTestId("first-run-found")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `37-flows/b-detour-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });
  }
}

/**
 * AJ-E306 gallery 38 — flows (c)/(d)/(e): the Provider cards
 * (installed / not-installed / unverified / desktop), and the launch
 * sheet's verdict states (OK / Tight / No, logged-out row, unknown
 * headroom) — 1280×800 + 390×844 × light+dark.
 */
const CDE_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "390x844", width: 390, height: 844 },
] as const;

const E306_INSTALLS = [
  {
    provider: "claude-code",
    display_name: "Claude Code",
    install_url: "https://claude.com/download",
    status: "installed",
    version: "2.1.296",
    binary: "/usr/local/bin/claude",
    notes: [],
    verified_against: ["2.0.x", "2.1.x"],
    kind: "terminal",
    single_instance_note: null,
  },
  {
    provider: "fake-desktop",
    display_name: "Fake Desktop",
    install_url: "https://example.com/fake",
    status: "installed",
    version: "0.4.1",
    binary: null,
    notes: [],
    verified_against: [],
    kind: "desktop",
    single_instance_note: "Single-account app — Juggler tracks, cannot isolate",
  },
  {
    provider: "codex",
    display_name: "Codex",
    install_url: "https://developers.openai.com/codex",
    status: "unverified",
    version: "0.11.0",
    binary: "/opt/homebrew/bin/codex",
    notes: [],
    verified_against: [],
    kind: "terminal",
    single_instance_note: null,
  },
  {
    provider: "gemini",
    display_name: "Gemini CLI",
    install_url: "https://gemini.google.com/cli",
    status: "not_installed",
    version: null,
    binary: null,
    notes: [],
    verified_against: [],
    kind: "terminal",
    single_instance_note: null,
  },
];

for (const theme of THEMES) {
  for (const vp of CDE_VP) {
    test(`flow c — provider cards, 4 states — ${vp.name} — ${theme}`, gate("38-flows-cde"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, installs, theme: t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_PROVIDER_INSTALLS__ = installs;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: honestEmpty, installs: E306_INSTALLS, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      // AJ-E1023: several tools installed → Add account asks which first.
      await page.getByTestId("add-account").click();
      const cards = page.getByTestId("provider-cards");
      await expect(cards).toBeVisible();
      // 0.0.11 walk, Q4: plain words; versions live in the tool's view.
      await expect(cards).toContainText("Installed");
      await expect(cards).not.toContainText("Verified against");
      await expect(cards).not.toContainText("Terminal");
      await expect(cards).toContainText("one session at a time");
      // AJ-E3619: a tool not installed is never a choice; More tools lists it with its install page.
      await expect(cards.getByTestId("add-more-toggle")).toContainText("not on this Mac");
      await page.screenshot({
        path: resolve(GALLERY, `38-flows-cde/c-provider-cards-${vp.name}-${theme}.png`),
        fullPage: true,
      });
      await cards.getByTestId("add-more-toggle").click();
      await expect(cards).toContainText("Install Gemini CLI");
    });

    // The 0.0.11 report: Codex found, its version check failed (opened
    // from Finder, its `node` wasn't on the app's PATH) — still a choice.
    test(`flow c — provider cards, a found tool whose version check failed — ${vp.name} — ${theme}`, async ({ page }) => {
      const installs = E306_INSTALLS.map((row) =>
        row.provider === "codex" ? { ...row, status: "probe_failed", version: null } : row,
      );
      await page.addInitScript(
        ({ fixture, installs: rows, theme: t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_PROVIDER_INSTALLS__ = rows;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: honestEmpty, installs, theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      await page.getByTestId("add-account").click();
      const cards = page.getByTestId("provider-cards");
      const codex = cards.getByTestId("provider-card").filter({ hasText: "Codex" });
      await expect(codex.getByTestId("provider-state")).toHaveText("Found; couldn't check its version");
      await expect(codex.getByTestId("provider-choose")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `38-flows-cde/c-provider-cards-unchecked-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow e — launch sheet: verdicts + logged-out + unknown — ${vp.name} — ${theme}`, async ({
      page,
    }) => {
      // Personal is signed OUT here — the logged-out row state.
      const withLoggedOut = {
        ...allStatuses,
        accounts: allStatuses.accounts.map((account) =>
          account.label === "Personal"
            ? { ...account, login_state: "logged_out" }
            : account,
        ),
      };
      await page.addInitScript(
        ({ fixture, ranking, theme: t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_RANKING__ = ranking;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        {
          fixture: withLoggedOut,
          theme,
          ranking: [
            {
              account: "claude-work",
              account_label: "Work Max",
              score: 0.9,
              top_factors: [],
              factors: [],
              headroom_unknown: false,
              confidence: "Measured",
              suggested: true,
              admission: "ok",
            },
            {
              account: "claude-personal",
              account_label: "Personal",
              score: 0.5,
              top_factors: [],
              factors: [],
              headroom_unknown: true,
              confidence: "Estimate",
              suggested: false,
            },
          ],
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await page.getByRole("banner").getByRole("button", { name: "New session", exact: true }).click();
      await expect(page.getByTestId("new-session-sheet")).toBeVisible();
      // AJ-E3207: the usual is chosen and said; an Ok verdict is silent
      // (only what changes the decision speaks).
      const pre = page.getByTestId("launch-preselected");
      await expect(page.getByTestId("new-session-sentence")).toContainText("Start in ");
      await expect(pre).not.toContainText("Enough room left");
      await page.screenshot({
        path: resolve(GALLERY, `38-flows-cde/e-launch-ok-${vp.name}-${theme}.png`),
        fullPage: true,
      });
      // Change app: the one signed out is listed last and says so; unknown
      // room says nothing (QA P26b: one claim per row).
      await page.getByTestId("change-app").click();
      await expect(page.getByTestId("change-app-claude-personal")).toContainText("Not signed in");
      await expect(page.getByRole("menu")).not.toContainText("Room left unknown");
      await page.screenshot({
        path: resolve(GALLERY, `38-flows-cde/e-launch-expanded-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow e — Tight and No verdicts — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, ranking, theme: t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_RANKING__ = ranking;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        {
          fixture: allStatuses,
          theme,
          ranking: [
            {
              account: "claude-work",
              account_label: "Work Max",
              score: 0.9,
              top_factors: [],
              factors: [],
              headroom_unknown: false,
              confidence: "Measured",
              suggested: true,
              admission: "tight",
            },
          ],
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await page.getByRole("banner").getByRole("button", { name: "New session", exact: true }).click();
      await expect(page.getByTestId("launch-preselected")).toContainText(
        "Tight — this session may use most of the room left",
      );
      // Tight NEVER blocks: Launch stays enabled.
      await expect(page.getByTestId("launch-now")).toBeEnabled();
      await page.screenshot({
        path: resolve(GALLERY, `38-flows-cde/e-launch-tight-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });
  }
}

/**
 * AJ-E306's successor gallery 39 — AJ-E307 flow (f), first run's folder
 * step since AJ-E1022: the check (normal / oversize / non-config), the
 * duplicate block, the moved-folder state and the sign-in after —
 * 1280×800 + 390×844 × light+dark.
 */
const NORMAL_INSPECT = {
  total_bytes: 46_000_000,
  file_count: 128,
  folders: [
    { name: "projects/", bytes: 40_000_000 },
    { name: "settings.json", bytes: 60 },
  ],
  truncated: false,
  ceiling_bytes: 2_147_483_648,
  is_config: true,
  already_managed: false,
  login: "logged_in",
  keychain_bound: true,
  kept_back: [],
};

// AJ-E1022: the folder import is first run's own step now (the old
// account wizard is gone): the picker, then the check, then the copy.
const openConfirmSource = async (
  page: import("@playwright/test").Page,
  theme: string,
  vp: { width: number; height: number },
  inspect: unknown,
  extra: Record<string, unknown> = {},
) => {
  await page.addInitScript(
    ({ fixture, inspect: probe, theme: t, extra: more }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_SCAN_REPORT__ = { installs: [], probes: [], seeds: [], desktop_apps: [], cancelled: false };
      w.__AIJ_SOURCE_INSPECT__ = probe;
      w.__AIJ_PICK_DIRECTORY__ = "/Users/you/.claude-manual";
      for (const [key, value] of Object.entries(more)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { fixture: honestEmpty, inspect, theme, extra },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
  // F20 (0.5.1): the Welcome first; Get started opens the wizard.
  await page.getByTestId("welcome-get-started").click();
  await expect(page.getByTestId("first-run-found")).toBeVisible();
  // AJ-E1545: the wizard's Your apps says "Add from another folder…".
  // AJ-E3619 rank 5: it is in the wizard's "Other ways to add" menu.
  await page.getByRole("button", { name: /Other ways to add/ }).click();
  await page.getByRole("menuitem", { name: "Add from another folder…" }).click();
  await expect(page.getByTestId("first-run-folder-check")).toBeVisible();
};

// 0.5.1 F51: the folder check at the window's sizes only (390×844 is
// below its minimum, 1024×680: a layout no one gets).
const IMPORT_VP = CDE_VP.filter((vp) => vp.width >= 1024);
for (const theme of THEMES) {
  for (const vp of IMPORT_VP) {
    test(`flow f — confirm-source normal — ${vp.name} — ${theme}`, gate("39-import"), async ({ page }) => {
      await openConfirmSource(page, theme, vp, NORMAL_INSPECT);
      const panel = page.getByTestId("first-run-folder-check");
      await expect(panel).toContainText("128 files");
      await expect(page.getByTestId("first-run-folder-keychain")).toContainText("macOS Keychain");
      await expect(page.getByTestId("source-breakdown")).toContainText("projects/");
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-normal-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow f — oversize offers the degraded pair — ${vp.name} — ${theme}`, async ({ page }) => {
      await openConfirmSource(page, theme, vp, {
        ...NORMAL_INSPECT,
        total_bytes: 3_300_000_000,
        folders: [{ name: "projects/", bytes: 3_299_000_000 }],
      });
      await expect(page.getByTestId("first-run-folder-large")).toBeVisible();
      await expect(page.getByTestId("first-run-folder-bring-in")).toHaveText("Bring in settings only");
      await expect(page.getByRole("button", { name: "Set up a new app instead" })).toBeVisible();
      await expect(page.getByTestId("first-run-folder")).not.toContainText("ceiling");
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-oversize-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow f — non-config rejection — ${vp.name} — ${theme}`, async ({ page }) => {
      await openConfirmSource(page, theme, vp, {
        ...NORMAL_INSPECT,
        is_config: false,
        folders: [{ name: "random.txt", bytes: 10 }],
      });
      const reject = page.getByTestId("source-not-config");
      await expect(reject).toBeVisible();
      await expect(reject).toContainText("doesn't look like a Claude Code app's folder");
      await expect(page.getByTestId("first-run-folder-bring-in")).toHaveCount(0);
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-non-config-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow f — duplicate block — ${vp.name} — ${theme}`, async ({ page }) => {
      await openConfirmSource(page, theme, vp, NORMAL_INSPECT, { __AIJ_IMPORT_DUPLICATE_LABEL__: "Work" });
      await page.getByTestId("first-run-folder-bring-in").click();
      await expect(page.getByTestId("first-run-folder-duplicate")).toContainText("Already imported");
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-duplicate-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow f — moved since the pick — ${vp.name} — ${theme}`, async ({ page }) => {
      await openConfirmSource(page, theme, vp, NORMAL_INSPECT, {
        __AIJ_IMPORT_ERROR__: { code: "io", retryable: false, user_message: "/Users/you/.claude-manual does not exist" },
      });
      await page.getByTestId("first-run-folder-bring-in").click();
      await expect(page.getByTestId("first-run-folder-moved")).toContainText("That folder moved or is gone.");
      await expect(page.getByTestId("first-run-folder-again")).toBeVisible();
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-moved-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });

    test(`flow f — brought in, then its sign-in — ${vp.name} — ${theme}`, async ({ page }) => {
      await openConfirmSource(page, theme, vp, NORMAL_INSPECT);
      await page.getByTestId("first-run-folder-bring-in").click();
      await expect(page.getByTestId("first-run-signin-row")).toContainText("claude-manual");
      await page.screenshot({
        path: resolve(GALLERY, `39-import/f-signin-${vp.name}-${theme}.png`),
        fullPage: true,
      });
    });
  }
}

/**
 * AJ-E308 gallery 40 — the shared login card's states (Waiting /
 * Partial / Expired / SSO / ApiKey / SignedIn) via the Ready Home
 * door, plus the Summary's isolation checklist (pass + a forced
 * fail that blocks Launch) — 1280×800 + 390×844 × light+dark.
 */
for (const theme of THEMES) {
  for (const vp of CDE_VP) {
    for (const state of ["logged_out", "partial", "expired", "sso_pending", "api_key", "signed_in"] as const) {
      test(`login card — ${state} — ${vp.name} — ${theme}`, gate("40-login"), async ({ page }) => {
        await page.addInitScript(
          ({ fixture, state: loginState, theme: t }) => {
            const w = window as unknown as Record<string, unknown>;
            w.__AIJ_FIXTURE__ = fixture;
            w.__AIJ_LOGIN_STATE__ = loginState;
            localStorage.setItem("aij.theme", t);
          },
          { fixture: readyHome, state, theme },
        );
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        // D-25: Accounts › Sign in opens the shared queue card (Home's
        // Sign in goes straight to the login terminal instead).
        await goTo(page, "Accounts");
        const signIn = page.getByRole("button", { name: /^Sign in$/ }).first();
        await expect(signIn).toBeVisible();
        await signIn.click();
        const card = page.getByTestId("login-queue-card");
        await expect(card).toBeVisible();
        await expect(card).toHaveAttribute("data-state", state);
        await page.screenshot({
          path: resolve(GALLERY, `40-login/card-${state}-${vp.name}-${theme}.png`),
          fullPage: true,
        });
      });
    }
  }
}

// AJ-E1022 — 71-add-account: Add account with nothing new on this Mac
// opens at a fresh account (its name filled in), then its sign-in —
// 1280×800 + 1024×680 × light+dark. J39 (F51's rule): at the window's
// sizes only; 390×844 is below its minimum (1024×680), a layout no one gets.
const ADD_ACCOUNT_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;
for (const theme of THEMES) {
  for (const vp of ADD_ACCOUNT_VP) {
    test(`71 add account — fresh, then its sign-in — ${vp.name} — ${theme}`, gate("71-add-account"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SCAN_REPORT__ = { installs: [], probes: [], seeds: [], desktop_apps: [], cancelled: false };
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: allStatuses, t: theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      await page.getByTestId("add-account").click();
      // AJ-E1601: a service the found tool runs through puts the chooser
      // (its More) first; the tool itself opens the fresh account.
      const chooser = page.getByRole("dialog", { name: "Add an app: which tool?" });
      await chooser.getByTestId("provider-card").filter({ hasText: "Claude Code" }).getByTestId("provider-choose").click();
      // AJ-E3619: a card chooses; the one primary goes on.
      await chooser.getByTestId("provider-continue").click();
      await expect(page.getByTestId("first-run-fresh")).toBeVisible();
      await expect(page.getByTestId("first-run-fresh-name")).toHaveValue(/^Claude Code/);
      await page.screenshot({ path: resolve(GALLERY, `71-add-account/fresh-${vp.name}-${theme}.png`), fullPage: true });
      await page.getByTestId("first-run-fresh-create").click();
      await expect(page.getByTestId("first-run-signin-row")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `71-add-account/fresh-signin-${vp.name}-${theme}.png`), fullPage: true });
    });
  }
}

// AJ-E1025 — 72-tool-view: the tool's own page (AJ-E3104), opened from
// the tool chip on a session's App page ("About Claude Code"). It reads what
// is installed in plain words and shows no task or decision code on any tab
// (D-25) — 1280×800 + 1024×680 (the Tauri minimum) × light+dark.
const TOOL_VIEW_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;
for (const theme of THEMES) {
  for (const vp of TOOL_VIEW_VP) {
    test(`72 tool view — from a session's tool chip — ${vp.name} — ${theme}`, gate("72-tool-view"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0 }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t: theme, t0: T0 },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page);
      // sess-4: live, so the icon column at 1024 lists it too (the rail's
      // order used to open sess-8 at 1280, sess-4 at 1024).
      await openRailSession(page, "sess-4");
      // A session's header names its tool once, in its App chip (the 0.4
      // review, 46): the tool's door is on its App's page.
      await page.getByTestId("session-account-menu").click();
      await page.getByTestId("session-account-open").click();
      const chip = page.getByRole("button", { name: "About Claude Code" });
      await expect(chip).toBeVisible();
      await chip.click();
      // AJ-E3104: the tool's own page, its Apps, sessions, projects and
      // pools counted beside their tabs; its Settings one click on.
      const overview = page.getByTestId("provider-overview");
      await expect(overview).toBeVisible();
      await expect(chip).toHaveCount(0); // the page doesn't link to itself
      await expect(page.getByTestId("provider-install")).toContainText(/Version \S+/);
      await expect(page.getByRole("tab", { name: /^Sessions/ })).toBeVisible();
      await page.mouse.move(0, 0); // the chip's click would leave a hover on the nav line under it
      await page.screenshot({ path: resolve(GALLERY, `72-tool-view/overview-${vp.name}-${theme}.png`), fullPage: true });
      const text = (await page.getByTestId("right-inspector").innerText()) ?? "";
      expect(text, "tool view").not.toMatch(/\bAJ-E\d+|\bE\d+\+|\(E\d+\)|\bD-\d{2}\b|lands with/);
      // Its install and updates, in Settings › Accounts' Tools on this Mac.
      await page.getByTestId("header-tool-settings").click();
      await expect(page.getByTestId("settings-tool").filter({ hasText: "Claude Code" })).toContainText(/Version \S+/);
    });
  }
}

// AJ-E309 — 41-policy: Accounts → Pack secrets (the first-run question
// went with the old account wizard; D-14: the first switch asks).
const shot41 = (page: import("@playwright/test").Page, name: string) =>
  page.screenshot({ path: resolve(GALLERY, `41-policy/${name}.png`), fullPage: true });

// Accounts is a main-shell screen: captured at the desktop sizes the
// Tauri window allows (its minimum is 1024×680), not phone width.
const ACCOUNTS_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;

for (const theme of THEMES) {
  for (const vp of ACCOUNTS_VP) {
    test(`41 policy — Accounts → Pack secrets + env overrides — ${vp.name} — ${theme}`, gate("41-policy"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_RECIPE_ENV__ = { "p-1": { CLAUDE_CODE_MAX_OUTPUT_TOKENS: "8000" } };
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: allStatuses, t: theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      // AJ-E2109: a profile's launch settings open from its menu.
      await page.getByTestId("account-menu").first().click();
      await page.getByRole("menuitem", { name: "Edit launch settings" }).click();
      await page.getByTestId("recipe-env-toggle").first().click();
      // AJ-E3619 (rank 8): the variables are behind their own fold.
      await page.getByTestId("recipe-env-fold-toggle").first().click();
      await expect(page.getByTestId("env-overlay-editor")).toBeVisible();
      await shot41(page, `accounts-pack-secrets-${vp.name}-${theme}`);
      // D-25: the choice itself is in Settings, one link from Accounts.
      await page.getByTestId("accounts-pack-settings").click();
      await expect(page.getByTestId("pack-secrets")).toBeVisible();
      await expect(page.getByTestId("pack-secrets-unset")).toBeVisible();
      await shot41(page, `settings-pack-secrets-${vp.name}-${theme}`);
    });
  }
}

// D-60 (0.3.1): deleting launch settings asks first and says their
// sessions stay in History; AJ-E2907 R3: while a session started with
// them runs, the bin is off and says why. Evidence, not a gate baseline.
for (const theme of THEMES) {
  for (const vp of ACCOUNTS_VP) {
    test(`41 policy — Accounts → Delete launch settings asks first — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        // Personal's rows name Quick fixes (p-2) in the shared fixture;
        // here they ran with launch settings since gone, so Quick fixes
        // has no live session and its delete can ask.
        { fixture: { ...allStatuses, sessions: allStatuses.sessions.map((row) => (row.launch_recipe_id === "p-2" ? { ...row, launch_recipe_id: "p-gone" } : row)) }, t: theme },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await goTo(page, "Accounts");
      await page.getByTestId("account-menu").first().click();
      await page.getByRole("menuitem", { name: "Edit launch settings" }).click();
      // AJ-E3619 rank 8 (b72ec01f7): a set's Delete is at the foot of its
      // own form, under its row's Edit.
      const settings = page.getByTestId("profile-launch-settings").first();
      const edit = (name: string) => settings.locator(":scope > div").filter({ hasText: name }).getByTestId("recipe-env-toggle").click();
      // AJ-E2907 R3: Deep work has three live sessions, so its Delete is
      // off before the click, saying why (BTN-5: beside it too); nothing
      // can be removed.
      await edit("Deep work");
      const deep = page.getByRole("button", { name: "Delete these settings (Deep work)…" });
      await expect(deep).toBeDisabled();
      await expect(deep).toHaveAttribute("title", "3 live sessions use these launch settings — stop them first.");
      await shot41(page, `accounts-delete-launch-settings-refused-${vp.name}-${theme}`);
      // Quick fixes has none open: its delete asks first, and says its
      // sessions stay in History.
      await edit("Quick fixes");
      await page.getByRole("button", { name: "Delete these settings (Quick fixes)…" }).click();
      await expect(page.getByTestId("delete-launch-settings")).toContainText("stay in History");
      await shot41(page, `accounts-delete-launch-settings-${vp.name}-${theme}`);
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E702 — 42-fleet: this Mac's identity (fingerprint sheet), the
// paired list, the Unpair confirmation, and the fail-closed "Trust
// broken" banner — 1280×800 and 1024×680 (the window minimum), both
// themes.
// ---------------------------------------------------------------------

const FLEET_PEER = {
  machine_id: "machine-mini",
  label: "Mac mini",
  fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
  permission: "view",
  permission_label: "View only",
  ask_each_time: false,
  paired_via: "code",
  paired_at_ms: T0,
  last_seen_ms: T0 + 60_000,
  connection: "connected",
  protocol: "v1.0",
  connection_detail: null,
};

const openFleet = async (
  page: import("@playwright/test").Page,
  theme: string,
  vp: { width: number; height: number },
  seams: Record<string, unknown>,
) => {
  await page.addInitScript(
    ({ fixture, t, extra, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      Object.assign(w, extra);
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t: theme, extra: seams, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
  await goTo(page, "Fleet");
  await expect(page.getByTestId("fleet-this-mac")).toBeVisible();
};

for (const theme of THEMES) {
  for (const vp of ACCOUNTS_VP) {
    test(`42 fleet — this Mac, no peers — ${vp.name} — ${theme}`, gate("42-fleet"), async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [] });
      await expect(page.getByTestId("fleet-fingerprint")).toHaveAttribute("aria-label", "Machine fingerprint");
      await expect(page.getByTestId("fleet-peers-empty")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/this-mac-${vp.name}-${theme}.png`), fullPage: true });
    });

    test(`42 fleet — paired list — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, {
        __AIJ_FLEET_PEERS__: [FLEET_PEER, { ...FLEET_PEER, machine_id: "m2", label: "Office iMac", permission: "control", permission_label: "View + control", paired_via: "account", last_seen_ms: null }],
      });
      await expect(page.getByTestId("fleet-peer")).toHaveCount(2);
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/paired-${vp.name}-${theme}.png`), fullPage: true });
    });

    test(`42 fleet — pairing may not have finished — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, {
        __AIJ_LINK__: { enabled: true, port: 47821, error: null },
        __AIJ_FLEET_PEERS__: [FLEET_PEER, { ...FLEET_PEER, machine_id: "m2", label: "Office iMac", connection: "offline", protocol: null, pairing_unfinished: true }],
      });
      await expect(page.getByTestId("fleet-pairing-unfinished")).toHaveText("Pairing may not have finished on Office iMac. Pair again to be sure.");
      await expect(page.getByTestId("fleet-pair-again")).toBeEnabled();
      // The list sits below the identity card: the row, in view.
      await page.getByTestId("fleet-pair-again").scrollIntoViewIfNeeded();
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/unfinished-${vp.name}-${theme}.png`), fullPage: true });
    });

    test(`42 fleet — unpair confirmation — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [FLEET_PEER] });
      await page.getByTestId("fleet-unpair").click();
      await expect(page.getByTestId("fleet-confirm")).toContainText("Unpair Mac mini?");
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/unpair-confirm-${vp.name}-${theme}.png`), fullPage: true });
    });

    test(`42 fleet — degraded and offline banners — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, {
        __AIJ_FLEET_PEERS__: [
          { ...FLEET_PEER, connection: "degraded", protocol: "v1.1", connection_detail: "Peer v1.1, this Mac v1.0 — telemetry only until both are updated" },
          { ...FLEET_PEER, machine_id: "m3", label: "Office iMac", connection: "offline" },
        ],
      });
      await expect(page.getByTestId("fleet-connection-banner")).toHaveCount(2);
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/connection-banners-${vp.name}-${theme}.png`), fullPage: true });
    });

    test(`42 fleet — trust broken — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, {
        __AIJ_FLEET_PEERS__: [],
        __AIJ_FLEET_SELF__: { trust: "broken", trust_reason: "an older copy of the registry was restored (rollback)" },
      });
      await expect(page.getByTestId("fleet-trust-broken")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `42-fleet/trust-broken-${vp.name}-${theme}.png`), fullPage: true });
    });
  }
}


// ---------------------------------------------------------------------
// AJ-E704 — 43-pairing: the pairing wizard's three steps (Find → Verify
// → Permissions), Done, and the distinct failure states (no machines
// found, code mismatch, peer cancelled, window closed, paused, turned
// off) — 1280×800 and 1024×680 (the window minimum), both themes.
// ---------------------------------------------------------------------

const LINK_ON = { enabled: true, port: 47821, error: null };
const UNNAMED = [{ instance_id: "a1b2c3d4", label: "Unnamed machine (a1b2c3d4)", version: "1.0" }];
const simulate = (page: import("@playwright/test").Page, event: string) =>
  page.evaluate((e) => (window as unknown as { __AIJ_PAIR_SIMULATE__: (x: string) => void }).__AIJ_PAIR_SIMULATE__(e), event);
const shot43 = (page: import("@playwright/test").Page, name: string, vp: { name: string }, theme: string) =>
  page.screenshot({ path: resolve(GALLERY, `43-pairing/${name}-${vp.name}-${theme}.png`) });

for (const theme of THEMES) {
  for (const vp of ACCOUNTS_VP) {
    test(`43 pairing — Link on, host steps — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON });
      await page.screenshot({ path: resolve(GALLERY, `43-pairing/link-on-${vp.name}-${theme}.png`), fullPage: true });
      await page.getByTestId("fleet-add").click();
      await expect(page.getByTestId("pairing-code")).toHaveText("482 913");
      await shot43(page, "1-host-find", vp, theme);
      await simulate(page, "joiner");
      await expect(page.getByTestId("pairing-verify")).toBeVisible();
      await shot43(page, "2-verify", vp, theme);
      await page.getByTestId("pairing-fingerprints-match").click();
      await expect(page.getByTestId("pairing-permissions")).toBeVisible();
      await shot43(page, "3-permissions", vp, theme);
      await page.getByTestId("pairing-pair").click();
      await expect(page.getByTestId("pairing-done")).toBeVisible();
      await shot43(page, "4-done", vp, theme);
    });

    test(`43 pairing — join find + failures — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON, __AIJ_DISCOVERED__: UNNAMED });
      await page.getByTestId("fleet-join").click();
      await expect(page.getByTestId("pairing-machine")).toBeVisible();
      await page.getByRole("textbox", { name: "Digit 1 of 6" }).focus();
      await page.keyboard.type("482913");
      await shot43(page, "1-join-find", vp, theme);
      await page.getByRole("textbox", { name: "Digit 1 of 6" }).focus();
      await page.keyboard.type("000000");
      await page.getByTestId("pairing-connect").click();
      await expect(page.getByTestId("pairing-failure")).toHaveAttribute("data-reason", "mismatch");
      await shot43(page, "fail-mismatch", vp, theme);
    });

    test(`43 pairing — no machines found + by address — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON, __AIJ_DISCOVERED__: [] });
      await page.getByTestId("fleet-join").click();
      await expect(page.getByTestId("pairing-none-found")).toBeVisible();
      await shot43(page, "fail-none-found", vp, theme);
      await page.getByTestId("pairing-toggle-address").click();
      await page.getByTestId("pairing-address").fill("100.64.0.2");
      await shot43(page, "1-join-address", vp, theme);
    });

    test(`43 pairing — window closed, cancelled, wrong-code notice — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON });
      await page.getByTestId("fleet-add").click();
      await expect(page.getByTestId("pairing-code")).toBeVisible();
      await simulate(page, "mismatch");
      await expect(page.getByTestId("pairing-notice")).toHaveAttribute("data-reason", "mismatch");
      await expect(page.getByTestId("pairing-code")).toHaveText("731 058");
      await shot43(page, "host-new-code", vp, theme);
      await simulate(page, "expire");
      await expect(page.getByTestId("pairing-failure")).toHaveAttribute("data-reason", "expired");
      await shot43(page, "fail-expired", vp, theme);
    });

    test(`43 pairing — peer cancelled (joiner) — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFleet(page, theme, vp, {
        __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON, __AIJ_DISCOVERED__: UNNAMED, __AIJ_PAIR_JOIN_FAIL__: "cancelled",
      });
      await page.getByTestId("fleet-join").click();
      await page.getByRole("textbox", { name: "Digit 1 of 6" }).focus();
      await page.keyboard.type("482913");
      await page.getByTestId("pairing-connect").click();
      await expect(page.getByTestId("pairing-failure")).toHaveAttribute("data-reason", "cancelled");
      await shot43(page, "fail-cancelled", vp, theme);
    });

    test(`43 pairing — paused and turned off — ${vp.name} — ${theme}`, gate("43-pairing"), async ({ page }) => {
      await openFleet(page, theme, vp, { __AIJ_FLEET_PEERS__: [], __AIJ_LINK__: LINK_ON, __AIJ_PAIR_LOCK__: "locked_out" });
      await page.getByTestId("fleet-add").click();
      await expect(page.getByTestId("pairing-failure")).toHaveAttribute("data-reason", "locked_out");
      await shot43(page, "fail-locked", vp, theme);
      await page.evaluate(() => {
        (window as unknown as { __AIJ_PAIR_LOCK__: string }).__AIJ_PAIR_LOCK__ = "disabled";
      });
      await page.getByTestId("pairing-retry").click();
      await expect(page.getByTestId("pairing-failure")).toHaveAttribute("data-reason", "disabled");
      await expect(page.getByTestId("pairing-retry")).toHaveText("Turn pairing back on");
      await shot43(page, "fail-disabled", vp, theme);
    });
  }
}
// ---------------------------------------------------------------------
// AJ-E1203 — 44-settings: Settings → Appearance + Account & Cloud in
// every state (signed out, pairing code, linking, consent, connected,
// paid-locked, unlinked notice, offline) — 1280×800 and 1024×680 ×
// light/dark.
// ---------------------------------------------------------------------

const FH_LINKED = {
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
};

const openSettings = async (
  page: import("@playwright/test").Page,
  theme: string,
  vp: { width: number; height: number },
  seams: Record<string, unknown>,
  pane = "Advanced",
) => {
  await page.addInitScript(
    ({ fixture, t, extra, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      Object.assign(w, extra);
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t: theme, extra: seams, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
  await goTo(page, "Settings");
  await settingsPane(page, pane);
  await expect(page.getByTestId(pane === "Advanced" ? "account-cloud" : `settings-pane-${PANE_IDS[pane]}`)).toBeVisible();
};

/** AJ-E2110: each pane's label and id. */
const PANE_IDS: Record<string, string> = {
  General: "general",
  "Desktop apps": "desktop-apps",
  Accounts: "accounts",
  Sessions: "sessions",
  Switching: "switching",
  // AJ-E1702: 0.2's Agent access pane, always in the sidebar.
  "Agent access": "agent-access",
  Notifications: "notifications",
  Privacy: "privacy",
  "Your Macs": "macs",
  Advanced: "advanced",
};

/** 0.5.2 G4: the cloud card sits below Cleanup on Advanced, and a full
 * page doesn't scroll the pane: its section is brought to the top first,
 * so each capture shows its state (signed out, consent, paid-locked
 * offline and the rest), not Cleanup. `last`: a part low in the card that
 * the state is about, brought to the pane's foot (the paid row under the
 * offline line at 680 high). */
const shot44 = async (page: import("@playwright/test").Page, name: string, vp: { name: string }, theme: string, last?: string) => {
  await page.getByTestId("account-cloud").evaluate((card) => (card.closest("section") ?? card).scrollIntoView({ block: "start" }));
  if (last) await page.getByTestId(last).evaluate((part) => part.scrollIntoView({ block: "end" }));
  await page.screenshot({ path: resolve(GALLERY, `44-settings/${name}-${vp.name}-${theme}.png`), fullPage: true });
};

for (const theme of THEMES) {
  for (const vp of ACCOUNTS_VP) {
    test(`44 settings — signed out, code, linking — ${vp.name} — ${theme}`, gate("44-settings"), async ({ page }) => {
      await openSettings(page, theme, vp, {});
      await expect(page.getByTestId("cloud-signed-out")).toBeVisible();
      await shot44(page, "signed-out", vp, theme);
      await page.getByTestId("cloud-use-code").click();
      await shot44(page, "pairing-code", vp, theme);
      await page.getByTestId("cloud-connect").click();
      await expect(page.getByTestId("cloud-user-code")).toHaveText("QVM3-GABM");
      await shot44(page, "linking", vp, theme);
    });

    test(`44 settings — consent, connected, paid-locked — ${vp.name} — ${theme}`, async ({ page }) => {
      await openSettings(page, theme, vp, {
        __AIJ_FIGUREHEAD__: { ...FH_LINKED, consent_version: 0, features: FH_LINKED.features.map((f) => ({ ...f, on: false })) },
      });
      await expect(page.getByTestId("cloud-consent")).toBeVisible();
      await shot44(page, "consent", vp, theme);
      await page.getByTestId("cloud-turn-on").click();
      await expect(page.getByTestId("cloud-connected")).toBeVisible();
      await shot44(page, "connected", vp, theme);
    });

    test(`44 settings — paid-locked, offline, unlinked — ${vp.name} — ${theme}`, async ({ page }) => {
      await openSettings(page, theme, vp, {
        __AIJ_FIGUREHEAD__: {
          ...FH_LINKED,
          offline: true,
          // 0.5.8 (#37): Transcript vault is unshipped and never shown, so
          // a shown feature carries the paid lock.
          features: FH_LINKED.features.map((f) => (f.key === "usageSync" ? { ...f, access: "upgrade", tier: "paid" } : f)),
        },
      });
      await expect(page.getByTestId("cloud-upgrade")).toBeVisible();
      await expect(page.getByTestId("cloud-offline")).toBeVisible();
      await shot44(page, "paid-locked-offline", vp, theme, "cloud-upgrade");
      await page.getByTestId("cloud-unlink").click();
      await expect(page.getByTestId("cloud-unlink-confirm")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `44-settings/unlink-confirm-${vp.name}-${theme}.png`) });
      await page.getByTestId("cloud-unlink-yes").click();
      await expect(page.getByTestId("cloud-signed-out")).toBeVisible();
      await page.evaluate(() => {
        const w = window as unknown as { __AIJ_FIGUREHEAD__: Record<string, unknown> };
        w.__AIJ_FIGUREHEAD__ = { ...w.__AIJ_FIGUREHEAD__, notice: "This Mac was unlinked from Figurehead." };
      });
      await goTo(page, "Fleet");
      await goTo(page, "Settings");
      await expect(page.getByTestId("cloud-notice")).toBeVisible();
      await shot44(page, "unlinked", vp, theme);
    });
  }
}
// ---------------------------------------------------------------------
// AJ-E705 — 45-remote: a paired machine in the SAME six-tab inspector —
// Instance Overview / Processes (live, stale, offline, view-only), the
// machine overview — at 1440×900 and 1024×768, light/dark.
// ---------------------------------------------------------------------

const REMOTE_VP = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1024x768", width: 1024, height: 768 },
] as const;

const remoteMachine = (over: Record<string, unknown> = {}) => ({
  machine_id: "machine-mini",
  label: "Mac mini",
  connection: "connected",
  freshness: "live",
  last_heard_ms: T0 - 1_000,
  permission: "control",
  resources: { cpu_percent: 23.4, memory_used_bytes: 12 * 1024 ** 3, memory_total_bytes: 32 * 1024 ** 3, measured_at_ms: T0 - 1_000 },
  instances: [
    {
      id: "inst-1", provider: "claude-code", account_label: "Work Max", status: "running",
      model: "claude-opus-4", model_source: "transcript", project_name: "web-shop",
      started_at_ms: T0 - 3_600_000, last_activity_ms: T0 - 60_000,
      cpu_percent: 4.2, rss_bytes: 420 * 1024 ** 2, process_count: 3, measured_at_ms: T0 - 1_000,
    },
    {
      id: "inst-2", provider: "codex", account_label: "Personal", status: "waiting_user",
      model: null, model_source: "unknown", project_name: "api",
      started_at_ms: T0 - 7_200_000, last_activity_ms: null,
      cpu_percent: null, rss_bytes: null, process_count: null, measured_at_ms: T0 - 1_000,
    },
  ],
  ...over,
});

const remotePeer = {
  ...FLEET_PEER,
  machine_id: "machine-mini",
};

const openRemote = async (
  page: import("@playwright/test").Page,
  theme: string,
  vp: { width: number; height: number },
  machine: Record<string, unknown>,
) => {
  await openFleet(page, theme, vp, {
    __AIJ_FLEET_PEERS__: [remotePeer],
    __AIJ_LINK__: { enabled: true, port: 47821, error: null },
    __AIJ_FLEET_REMOTE__: [machine],
  });
};

for (const theme of THEMES) {
  for (const vp of REMOTE_VP) {
    test(`45 remote — live instance, all tabs — ${vp.name} — ${theme}`, gate("45-remote"), async ({ page }) => {
      await openRemote(page, theme, vp, remoteMachine());
      await page.getByTestId("fleet-remote-instance").first().click();
      await expect(page.getByTestId("remote-freshness")).toHaveAttribute("data-freshness", "live");
      await page.screenshot({ path: resolve(GALLERY, `45-remote/instance-overview-live-${vp.name}-${theme}.png`) });
      await page.getByRole("tab", { name: "Processes" }).click();
      await expect(page.getByTestId("remote-processes")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `45-remote/instance-processes-${vp.name}-${theme}.png`) });
      // AJ-E1533: a remote session's tabs are its own (no Usage tab).
      await expect(page.getByRole("tablist", { name: "Session tabs" }).getByRole("tab")).toHaveText(["Overview", "Quality", "Processes", "Actions"]);
      await page.getByRole("tab", { name: "Quality" }).click();
      await expect(page.getByTestId("remote-quality")).toBeVisible();
      await page.getByRole("tab", { name: "Overview" }).click();
    });

    test(`45 remote — stale, offline, view-only — ${vp.name} — ${theme}`, async ({ page }) => {
      await openRemote(page, theme, vp, remoteMachine({ freshness: "stale", last_heard_ms: T0 - 40_000 }));
      await page.getByTestId("fleet-remote-instance").first().click();
      await expect(page.getByTestId("remote-freshness")).toHaveAttribute("data-freshness", "stale");
      await page.screenshot({ path: resolve(GALLERY, `45-remote/instance-overview-stale-${vp.name}-${theme}.png`) });
      await page.evaluate(() => {
        const w = window as unknown as { __AIJ_FLEET_REMOTE__: Array<Record<string, unknown>> };
        w.__AIJ_FLEET_REMOTE__ = w.__AIJ_FLEET_REMOTE__.map((m) => ({ ...m, connection: "offline", freshness: "offline", permission: "view" }));
      });
      await expect(page.getByTestId("remote-freshness")).toHaveAttribute("data-freshness", "offline");
      await page.screenshot({ path: resolve(GALLERY, `45-remote/instance-overview-offline-${vp.name}-${theme}.png`) });
      await page.getByRole("tab", { name: "Actions" }).click();
      await expect(page.getByTestId("remote-stop")).toBeDisabled();
      await page.screenshot({ path: resolve(GALLERY, `45-remote/instance-actions-view-only-${vp.name}-${theme}.png`) });
    });

    test(`45 remote — machine overview — ${vp.name} — ${theme}`, async ({ page }) => {
      await openRemote(page, theme, vp, remoteMachine());
      await page.getByTestId("fleet-inspect").click();
      await expect(page.getByTestId("remote-machine-overview")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `45-remote/machine-overview-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E709 — 46-fleet-board: the board in All machines and a single-
// machine filter, a Fleet alert, the Access sheet and the "Ask each
// time" prompt — 1440×900 and 1024×768, light/dark.
// ---------------------------------------------------------------------

for (const theme of THEMES) {
  for (const vp of REMOTE_VP) {
    test(`46 fleet board — all machines, one machine, alert — ${vp.name} — ${theme}`, gate("46-fleet-board"), async ({ page }) => {
      await openRemote(page, theme, vp, {
        ...remoteMachine(),
        alerts: [{ kind: "exhausted", account: "Work Max", text: "Claude Max 20x has used up its 5-hour window; it resets in 1 h 30 min", at_ms: T0 - 30_000 }],
      });
      // Back to the home view (the board + the alert region).
      await page.reload();
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await openRailList(page); // F14: below 1100 px the list is a ⌘B away
      // AJ-E2104: other Macs fold after this Mac, each to its header.
      await expect(page.getByTestId("rail-other-mac")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `46-fleet-board/all-machines-${vp.name}-${theme}.png`) });
      await onlyMac(page, "machine-mini");
      await expect(page.getByTestId("board-machine-local")).toHaveCount(0);
      await page.screenshot({ path: resolve(GALLERY, `46-fleet-board/one-machine-${vp.name}-${theme}.png`) });
      await onlyMac(page, "all");
      await expect(page.getByTestId("remote-alert-exhausted")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `46-fleet-board/alert-${vp.name}-${theme}.png`) });
    });

    test(`46 fleet board — access sheet and ask-each-time prompt — ${vp.name} — ${theme}`, async ({ page }) => {
      await openRemote(page, theme, vp, remoteMachine());
      await page.getByTestId("fleet-access").click();
      await expect(page.getByTestId("fleet-access-sheet")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `46-fleet-board/access-sheet-${vp.name}-${theme}.png`) });
      await page.keyboard.press("Escape");
      await page.evaluate((t0) => {
        (window as unknown as Record<string, unknown>).__AIJ_FLEET_PROMPTS__ = [
          { id: 1, peer_label: "Mac mini", action: "stop “Fix the flaky login test” in Claude Code CLI · Work Max", expires_at_ms: t0 + 18_000 },
        ];
      }, T0);
      await expect(page.getByTestId("fleet-prompt")).toBeVisible({ timeout: 8000 });
      await page.screenshot({ path: resolve(GALLERY, `46-fleet-board/ask-each-time-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E711 — 47-remote-focus: the four honest focus outcomes in the
// remote inspector, the palette with mixed local/remote Instances, and
// the View-only refusal — 1280×800, light/dark.
// ---------------------------------------------------------------------

const desktopMachine = (over: Record<string, unknown> = {}) =>
  remoteMachine({
    instances: [
      {
        id: "inst-desk", provider: "claude-code", account_label: "Desk", status: "running",
        model: null, model_source: "unknown", project_name: "web-shop", started_at_ms: T0 - 600_000,
        last_activity_ms: T0 - 10_000, cpu_percent: null, rss_bytes: null, process_count: null,
        kind: "desktop", measured_at_ms: T0 - 1_000,
      },
    ],
    alerts: [],
    ...over,
  });

for (const theme of THEMES) {
  test(`47 remote focus — the four outcomes — ${theme}`, gate("47-remote-focus"), async ({ page }) => {
    await openRemote(page, theme, { width: 1280, height: 800 }, desktopMachine());
    await page.getByTestId("fleet-remote-instance").first().click();
    await page.getByRole("tab", { name: "Actions" }).click();
    const outcomes: Array<[string, { accepted: boolean; reason_code: string | null; message: string }]> = [
      ["focused", { accepted: true, reason_code: null, message: "Focused window" }],
      ["window-not-found", { accepted: true, reason_code: null, message: "App opened — window not found" }],
      ["not-running", { accepted: true, reason_code: null, message: "App not running — Relaunch?" }],
      ["permission-needed", { accepted: true, reason_code: null, message: "Permission needed on Mac mini" }],
    ];
    for (const [name, outcome] of outcomes) {
      await page.evaluate((o) => {
        (window as unknown as Record<string, unknown>).__AIJ_REMOTE_FOCUS__ = o;
      }, outcome);
      await page.getByTestId("remote-focus").click();
      await expect(page.getByTestId("remote-outcome")).toContainText(outcome.message);
      await page.screenshot({ path: resolve(GALLERY, `47-remote-focus/outcome-${name}-1280x800-${theme}.png`) });
    }
  });

  test(`47 remote focus — palette mixed + view-only — ${theme}`, async ({ page }) => {
    await openRemote(page, theme, { width: 1280, height: 800 }, desktopMachine());
    await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
    await page.keyboard.press("Meta+k");
    await expect(page.getByTestId("goto-remote-machine").first()).toContainText("on Mac mini");
    await page.screenshot({ path: resolve(GALLERY, `47-remote-focus/palette-mixed-1280x800-${theme}.png`) });
    await page.keyboard.press("Escape");
    await page.evaluate(() => {
      const w = window as unknown as { __AIJ_FLEET_REMOTE__: Array<Record<string, unknown>> };
      w.__AIJ_FLEET_REMOTE__ = w.__AIJ_FLEET_REMOTE__.map((m) => ({ ...m, permission: "view" }));
    });
    await page.getByTestId("fleet-remote-instance").first().click();
    await page.getByRole("tab", { name: "Actions" }).click();
    await expect(page.getByTestId("remote-focus")).toBeDisabled();
    await page.screenshot({ path: resolve(GALLERY, `47-remote-focus/view-only-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E707 — 48-remote-cleanup: the Cleanup Centre grouped by machine →
// Instance with verified / not-owned rows, the confirmation and the
// outcome — 1440×900 and 1024×768, light/dark.
// ---------------------------------------------------------------------

const cleanupMachine = (over: Record<string, unknown> = {}) =>
  remoteMachine({
    alerts: [],
    processes: [
      { instance_id: "inst-1", provider: "claude-code", account_label: "Work Max", pid: 4242, role: "helper", state: "orphaned",
        state_label: "Still running after its session closed", verified: true, name: "node", age_ms: 3_600_000,
        rss_bytes: 210 * 1024 ** 2, cpu_percent: 1.2, ports: "3000", measured_at_ms: T0 - 1_000 },
      { instance_id: "inst-1", provider: "claude-code", account_label: "Work Max", pid: 4250, role: "helper", state: "unverifiable",
        state_label: "Unverifiable — will not be touched", verified: false, name: "python3", age_ms: 7_200_000,
        rss_bytes: null, cpu_percent: null, ports: "", measured_at_ms: T0 - 1_000 },
    ],
    ...over,
  });

for (const theme of THEMES) {
  for (const vp of REMOTE_VP) {
    test(`48 remote cleanup — grouped, confirm, outcome — ${vp.name} — ${theme}`, gate("48-remote-cleanup"), async ({ page }) => {
      await openRemote(page, theme, vp, cleanupMachine());
      await goTo(page, "Processes");
      // AJ-E2404: paired Macs follow this Mac's table on the Processes page.
      await page.getByTestId("remote-cleanup").scrollIntoViewIfNeeded();
      await expect(page.getByTestId("remote-cleanup")).toBeVisible();
      await expect(page.getByTestId("remote-cleanup-clean")).toHaveCount(1);
      await page.screenshot({ path: resolve(GALLERY, `48-remote-cleanup/grouped-${vp.name}-${theme}.png`) });
      await page.getByTestId("remote-cleanup-clean").click();
      await expect(page.getByTestId("remote-cleanup-confirm")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `48-remote-cleanup/confirm-${vp.name}-${theme}.png`) });
      await page.evaluate(() => {
        (window as unknown as Record<string, unknown>).__AIJ_REMOTE_CLEAN__ = {
          accepted: false, reason_code: "refused", message: "Refused — identity changed: pid 4242 is no longer the recorded process",
        };
      });
      await page.getByTestId("remote-cleanup-yes").click();
      await expect(page.getByTestId("remote-cleanup-outcome")).toContainText("Refused");
      await page.screenshot({ path: resolve(GALLERY, `48-remote-cleanup/identity-changed-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E708 — 49-fleet-sync: the sync chip (Synced / N changes queued),
// an away machine's last-known rows on Fleet and on the board, and the
// clock-skew note — 1280×800, light/dark.
// ---------------------------------------------------------------------

const SYNC_VP = { width: 1280, height: 800 };
const awayMachine = () =>
  remoteMachine({
    connection: "offline",
    freshness: "offline",
    last_heard_ms: T0 - 3_600_000,
    synced_at_ms: T0 - 3_600_000,
    resources: null,
    alerts: [],
    processes: [],
    clock_skew_ms: 0,
    instances: (remoteMachine().instances as Array<Record<string, unknown>>).map((row) => ({
      ...row,
      cpu_percent: null,
      rss_bytes: null,
      process_count: null,
      measured_at_ms: T0 - 3_600_000,
    })),
  });

for (const theme of THEMES) {
  test(`49 fleet sync — synced, queued, last known, skew — ${theme}`, gate("49-fleet-sync"), async ({ page }) => {
    await openFleet(page, theme, SYNC_VP, {
      __AIJ_FLEET_PEERS__: [{ ...remotePeer, queued_changes: 0 }],
      __AIJ_LINK__: { enabled: true, port: 47821, error: null },
      __AIJ_FLEET_REMOTE__: [remoteMachine({ clock_skew_ms: 0, synced_at_ms: T0 - 1_000, alerts: [], processes: [] })],
    });
    await expect(page.getByTestId("fleet-sync")).toHaveAttribute("data-state", "synced");
    await page.getByTestId("fleet-remote-instances").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `49-fleet-sync/synced-1280x800-${theme}.png`) });

    await page.evaluate((t0) => {
      const w = window as unknown as Record<string, Array<Record<string, unknown>>>;
      w.__AIJ_FLEET_PEERS__ = w.__AIJ_FLEET_PEERS__.map((peer) => ({
        ...peer, connection: "offline", protocol: null, last_seen_ms: t0 - 3_600_000, queued_changes: 12,
      }));
    }, T0);
    await page.evaluate((machine) => {
      (window as unknown as Record<string, unknown>).__AIJ_FLEET_REMOTE__ = [machine];
    }, awayMachine());
    await expect(page.getByTestId("fleet-sync")).toHaveText("⇡ 12 changes queued");
    await expect(page.getByTestId("fleet-last-known")).toBeVisible();
    await expect(page.getByTestId("fleet-remote-instance").first()).toContainText("was working");
    await page.getByTestId("fleet-remote-instances").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `49-fleet-sync/offline-queued-1280x800-${theme}.png`) });

    await page.evaluate((machine) => {
      (window as unknown as Record<string, unknown>).__AIJ_FLEET_REMOTE__ = [{ ...machine, clock_skew_ms: 12 * 60_000 }];
    }, awayMachine());
    await expect(page.getByTestId("fleet-clock-skew")).toContainText("12 min ahead");
    await page.getByTestId("fleet-remote-instances").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `49-fleet-sync/clock-skew-1280x800-${theme}.png`) });
  });

  test(`49 fleet sync — offline board — ${theme}`, async ({ page }) => {
    await openFleet(page, theme, SYNC_VP, {
      __AIJ_FLEET_PEERS__: [{ ...remotePeer, connection: "offline", protocol: null, queued_changes: 12 }],
      __AIJ_LINK__: { enabled: true, port: 47821, error: null },
      __AIJ_FLEET_REMOTE__: [awayMachine()],
    });
    await page.reload();
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await onlyMac(page, "machine-mini");
    await expect(page.getByTestId("board-machine")).toContainText("offline · last known");
    await expect(page.getByTestId("board-remote-row").first()).toContainText("was working"); // AJ-E2104 Req.3
    await page.screenshot({ path: resolve(GALLERY, `49-fleet-sync/offline-board-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E706 — 50-cross-switch: paired machines in the switch targets
// (T2 ready / T2 blocked → T3 / needs a project mapping), the wizard's
// target and path-mapping steps, the push progress, the switch-back
// preview and the divergence-on-return conflict sheet (AJ-E708) —
// 1280×800, light/dark.
// ---------------------------------------------------------------------

const crossTarget = (over: Record<string, unknown> = {}) => ({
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
  carried: ["The whole conversation", "Project rules", "Your uncommitted changes"],
  regenerated: [],
  dropped: ["The task list"],
  same_path_project: "proj-1",
  projects: [{ project_id: "proj-1", name: "ai-juggler", same_path: true, same_name: true }],
  replay_available: true,
  version_here: "2.1.0",
  version_there: "2.1.0",
  ...over,
});

const CROSS_TARGETS = [
  crossTarget(),
  crossTarget({
    recipe_id: "rec-personal",
    account_label: "Personal",
    readiness: "t2_blocked",
    mechanism: "replay",
    blockers: ["Claude Code 2.1.0 here, 2.0.9 on Studio Mac — moving the same conversation needs the same version."],
    version_there: "2.0.9",
    fidelity: "F1",
    badge: "Full story, fresh start · Beta",
  }),
  crossTarget({
    machine_id: "machine-mini",
    machine_label: "Mac mini",
    recipe_id: "rec-mini",
    account_label: "Team",
    readiness: "needs_mapping",
    same_path_project: null,
    blockers: ["ai-juggler isn't at the same path on Mac mini — pick its copy there (you confirm the mapping) or use “Full story, fresh start”."],
    projects: [
      { project_id: "proj-m1", name: "ai-juggler", same_path: false, same_name: true },
      { project_id: "proj-m2", name: "storefront", same_path: false, same_name: false },
    ],
  }),
];

const CROSS_VP = { width: 1280, height: 800 };

const openCross = async (
  page: import("@playwright/test").Page,
  theme: string,
  seams: Record<string, unknown>,
) => {
  await page.addInitScript(
    ({ fixture, t, extra, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      Object.assign(w, extra);
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t: theme, extra: seams, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize(CROSS_VP);
  await page.goto("/");
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await page.getByTestId("rail").locator('[data-instance-id="sess-2"]').first().click(); // the running one (AJ-E2104: starting says Working too)
  await terminalDrawn(page);
  await expect(page.getByTestId("handover-section")).toBeVisible();
  await openSwitch(page);
};

for (const theme of THEMES) {
  test(`50 cross switch — targets, wizard, mapping, progress — ${theme}`, gate("50-cross-switch"), async ({ page }) => {
    await openCross(page, theme, { __AIJ_FLEET_SWITCH_TARGETS__: CROSS_TARGETS });
    await expect(page.getByTestId("remote-switch-target")).toHaveCount(3);
    await page.getByTestId("remote-switch-targets").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/targets-1280x800-${theme}.png`) });

    await page.getByTestId("remote-switch-target").nth(0).click();
    await expect(page.getByTestId("cross-switch-preconditions")).toContainText("2.1.0 here, 2.1.0 on Studio Mac");
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/wizard-t2-ready-1280x800-${theme}.png`) });
    await page.keyboard.press("Escape");

    await openSwitch(page); // 0.3.2: the list is Switch account…'s dialog
    await page.getByTestId("remote-switch-target").nth(1).click();
    await expect(page.getByTestId("cross-switch-t3")).toBeChecked();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/wizard-t2-blocked-1280x800-${theme}.png`) });
    await page.keyboard.press("Escape");

    await openSwitch(page);
    await page.getByTestId("remote-switch-target").nth(2).click();
    await page.getByTestId("cross-switch-next").click();
    await page.getByTestId("cross-switch-project-option").first().check();
    await page.getByTestId("cross-switch-confirm-mapping").check();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/path-mapping-1280x800-${theme}.png`) });
    await page.getByTestId("cross-switch-next").click();
    await expect(page.getByTestId("switch-carry-stays")).toContainText("The task list");
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/carried-1280x800-${theme}.png`) });
    await page.getByTestId("cross-switch-next").click();
    // J36 (DLG-11): the button names the target the title names.
    await expect(page.getByTestId("cross-switch-go")).toHaveText((await page.getByTestId("cross-switch-title").textContent())!);
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/confirm-1280x800-${theme}.png`) });
    // The push, held: Esc says it's still sending, and only Stop sending stops it.
    await page.evaluate(() => {
      (window as unknown as Record<string, unknown>).__AIJ_FLEET_SWITCH_HANG__ = true;
    });
    await page.getByTestId("cross-switch-go").click();
    await expect(page.getByTestId("cross-switch-pushing")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("cross-switch-holding")).toContainText("Still sending");
    await expect(page.getByTestId("switch-close")).toHaveCount(0);
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/progress-1280x800-${theme}.png`) });
  });

  test(`50 cross switch — switch-back preview and the conflict sheet — ${theme}`, async ({ page }) => {
    await openCross(page, theme, {
      __AIJ_FLEET_SWITCH_BACK_PLAN__: {
        original_machine_id: "machine-laptop",
        original_machine_label: "Laptop",
        original_account_label: "Work Max",
        away_account_label: "Desktop Max",
        new_turns: 4,
        delta_preview:
          "While you were away on Desktop Max — 4 new turns (12 shared before the switch).\n\n- [user] add the payment form\n- [assistant] payment form added with validation\n- [user] wire it to checkout\n- [assistant] checkout now posts the payment\n\nThe project's files are as they were left on Desktop Max. Pick up from here.",
        blockers: [],
      },
      __AIJ_FLEET_SWITCH_BACK_OUTCOMES__: [
        {
          accepted: false,
          reason_code: "diverged",
          message: "The original moved on here since the work left (2 new turns) — choose what to keep.",
          instance_id: null,
          edge_id: "edge-back",
          divergence: { turns_since: 2, last_activity_ms: T0 - 1_800_000, summary: "2 new turns" },
        },
      ],
    });
    await expect(page.getByTestId("cross-back-card")).toBeVisible();
    await page.getByTestId("cross-back-card").click();
    await expect(page.getByTestId("cross-back-delta")).toContainText("While you were away");
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/switch-back-preview-1280x800-${theme}.png`) });
    await page.getByTestId("cross-back-go").click();
    await expect(page.getByTestId("conflict-choices")).toBeVisible();
    await expect(page.getByTestId("conflict-later")).toBeFocused();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/conflict-sheet-1280x800-${theme}.png`) });
    await page.getByTestId("conflict-keep_both").check();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/conflict-keep-both-1280x800-${theme}.png`) });
    await page.getByTestId("conflict-apply").click();
    await expect(page.getByTestId("cross-back-done")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `50-cross-switch/resolved-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1001 — 51-identity: the identity marker on Instance rows and the
// inspector chip, and the wrong-account pause (expected vs detected,
// switch / check again / cancel) — 1280×800 and 1024×680, light/dark.
// ---------------------------------------------------------------------

const IDENTITY_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;

const identityFixture = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session, index) => ({
    ...session,
    identity_state: ["verified", "first_seen", "unverified", "signed_out"][index % 4],
    identity_label: session.account_label === "Personal" ? "o…@home.example" : "o…@work.example · Acme",
  })),
};

for (const theme of THEMES) {
  for (const vp of IDENTITY_VP) {
    test(`51 identity — rail marker, inspector chip, wrong-account pause — ${vp.name} — ${theme}`, gate("51-identity"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0 }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_IDENTITY_CHECK__ = {
            "p-1": {
              state: "mismatch", provider: "claude-code", account_id: "claude-work", account_label: "Work Max",
              model: "opus", expected: "o…@work.example · Acme", detected: "o…@home.example",
              reason: null, alternatives: [{ recipe_id: "p-2", recipe_name: "Main", account_label: "Personal" }],
            },
          };
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: identityFixture, t: theme, t0: T0 },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await openRailList(page); // F14: below 1100 px the list is a ⌘B away
      await expect(page.getByTestId("rail-identity").first()).toBeVisible();
      await openRailSession(page, "sess-8"); // a Work Max session's identity line
      // AJ-E2114: at 1024 with the rail's list open the side column folds
      // to its edge; the identity line is in it, floated as a user would.
      await showSessionSide(page);
      await expect(page.getByTestId("instance-identity")).toBeVisible();
      // D-100 (0.4.4): beside P3's longer ended time, the App's name stays whole (it was "· W").
      await expect(page.getByTestId("session-app-short")).toHaveText("Work Max");
      expect(await page.getByTestId("session-app-short").evaluate((name) => name.scrollWidth <= name.clientWidth)).toBe(true);
      await page.screenshot({ path: resolve(GALLERY, `51-identity/rail-and-chip-${vp.name}-${theme}.png`) });
      // AJ-E1533: relaunch an ended Work Max session from its page header.
      await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
      await page.getByTestId("header-relaunch").click();
      await expect(page.getByTestId("identity-mismatch")).toBeVisible();
      await expect(page.getByTestId("identity-detected")).toHaveText("o…@home.example");
      await page.screenshot({ path: resolve(GALLERY, `51-identity/wrong-account-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1002 — 52-worktree: branch / uncommitted / ahead chips on the rail
// and the inspector's git line, the worktree offer for a second launch,
// and the dirty-removal dialog — 1280×800 both themes; the removal
// dialog also at 1024×680.
// ---------------------------------------------------------------------

const worktreeFixture = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session, index) => ({
    ...session,
    git_branch: index % 2 === 0 ? `juggler/${(index * 4111).toString(16).slice(0, 6)}` : "main",
    git_dirty_count: index % 3 === 0 ? 3 : 0,
    git_ahead: index % 2 === 0 ? 2 : 0,
    git_behind: 0,
    git_worktree: index % 2 === 0 ? true : undefined,
    cwd: "/Users/dev/ai-juggler",
  })),
};

const gitStatusFor = Object.fromEntries(
  allStatuses.sessions.map((session) => [
    session.id,
    {
      branch: "juggler/a1b2c3", changed: 2, untracked: 1, ahead: 2, behind: 0, worktree: true,
      created_by_juggler: true, path: "/Users/dev/ai-juggler.juggler/a1b2c3",
    },
  ]),
);

for (const theme of THEMES) {
  for (const vp of [
    { name: "1280x800", width: 1280, height: 800 },
    { name: "1024x680", width: 1024, height: 680 },
  ] as const) {
    test(`52 worktree — chips, offer, dirty removal — ${vp.name} — ${theme}`, gate("52-worktree"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0, git }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_GIT_STATUS__ = git;
          w.__AIJ_ISOLATION_OFFER__ = {
            project_name: "ai-juggler",
            in_use: [{
              id: "sess-1", label: "Work Max", git_branch: "main", cwd: "/Users/dev/ai-juggler",
              account_label: "Personal", kind: "terminal", provider: "claude-code", started_at_ms: t0 - 3_600_000,
            }],
            available: true, unavailable_reason: null,
            proposed_path: "/Users/dev/ai-juggler.juggler/a1b2c3", proposed_branch: "juggler/a1b2c3", base_branch: "main",
          };
          w.__AIJ_WORKTREE_REMOVAL__ = {
            path: "/Users/dev/ai-juggler.juggler/a1b2c3", folder: "a1b2c3", branch: "juggler/a1b2c3",
            changed: 2, untracked: 1, needs_confirmation: true, in_use: false,
            summary: "Discards 2 changed and 1 untracked files — they are not committed anywhere. The branch juggler/a1b2c3 stays with its commits.",
          };
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: worktreeFixture, t: theme, t0: T0, git: gitStatusFor },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expectRail(page); // D-25: the list, or its icon column when narrow
      await openRailList(page); // F14: below 1100 px the list is a ⌘B away
      await expect(page.getByTestId("git-badge").first()).toBeVisible();
      // sess-8: ended, so its worktree can be removed (a live one's can't).
      await openRailSession(page, "sess-8");
      // AJ-E2114: the git line is in the side column, floated from its
      // edge where the page is too narrow for it (1024 with the list open).
      await showSessionSide(page);
      await expect(page.getByTestId("instance-git")).toContainText("3 uncommitted files");
      if (vp.name === "1280x800") {
        await page.screenshot({ path: resolve(GALLERY, `52-worktree/chips-1280x800-${theme}.png`) });
      }
      await page.getByTestId("worktree-remove").click();
      await expect(page.getByTestId("worktree-remove-summary")).toContainText("Discards 2 changed");
      await page.screenshot({ path: resolve(GALLERY, `52-worktree/dirty-removal-${vp.name}-${theme}.png`) });
      await page.keyboard.press("Escape");
      if (vp.name === "1280x800") {
        // AJ-E1533: relaunch an ended session from its page header.
        await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
        await page.getByTestId("header-relaunch").click();
        await expect(page.getByTestId("isolation-offer")).toBeVisible();
        await page.screenshot({ path: resolve(GALLERY, `52-worktree/offer-1280x800-${theme}.png`) });
      }
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1003 — 53-parked: a parked row with its countdown as text, the
// inspector's park card, and the one reset offer (Resume / Remind me in
// 30 min) — 1280×800, light/dark.
// ---------------------------------------------------------------------

// Parked as Claude Code is at its limit: still open where it stopped
// (rule `limit_hit`; parking never stops a process), so its terminal is
// live and takes keys and Stop is offered (0.4.1 baseline pass: the
// fixture's process had ended, `quota_exit`, beside a Stop).
const parkedFixture = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) =>
    session.status === "quota_blocked"
      ? {
          ...session,
          parked: "measured",
          parked_resets_at_ms: T0 + 2 * 3_600_000 + 13 * 60_000,
          attention: { rule: "limit_hit", inputs: ["5-hour limit"], since_ms: session.attention?.since_ms ?? T0 - 4 * 3_600_000 },
        }
      : session,
  ),
};

for (const theme of THEMES) {
  test(`53 parked — row, card and the reset offer — ${theme}`, gate("53-parked"), async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t, t0 }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        // D-87: the offer is on the parked session's own page.
        const parked = (fixture as { sessions: Array<{ id: string; status: string }> }).sessions.find((s) => s.status === "quota_blocked");
        w.__AIJ_PARKED_OFFERS__ = [
          {
            session_id: parked?.id ?? "sess-other", account_label: "p…@example.com",
            text: "p…@example.com has reset. Resume the work you parked — the same conversation, on the same Account.", last: false,
          },
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: parkedFixture, t: theme, t0: T0 },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expect(page.getByTestId("rail-parked").first()).toContainText("Parked 2h 13m");
    await expect(page.getByTestId("parked-offer")).toHaveCount(0);
    await page.screenshot({ path: resolve(GALLERY, `53-parked/rail-and-offer-1280x800-${theme}.png`) });
    await page.getByTestId("rail-parked").first().click();
    await expect(page.getByTestId("session-notice-parked")).toBeVisible();
    await expect(page.getByTestId("park-state")).toContainText("Parked until the quota resets");
    await terminalDrawn(page); // the session's terminal is in the frame
    // Open at its limit: a live terminal that takes keys (never held as Ended).
    await expect(page.locator("[data-terminal-host] textarea")).toBeEnabled();
    await expect(page.locator("[data-terminal-host] textarea")).toBeFocused();
    await page.screenshot({ path: resolve(GALLERY, `53-parked/inspector-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1004 / D-118 — 54-summary: the away digest on Home (it replaced the
// morning summary card): the "While you were away" divider and digest in
// the feed, a digest item opening its session — 1440×900 and 1024×680,
// light/dark.
// ---------------------------------------------------------------------

for (const theme of THEMES) {
  for (const vp of [
    { name: "1440x900", width: 1440, height: 900 },
    { name: "1024x680", width: 1024, height: 680 },
  ] as const) {
    test(`54 summary — the away digest and an item into its session — ${vp.name} — ${theme}`, gate("54-summary"), async ({ page }) => {
      // The digest's items open real fixture sessions (ended, so a page, not a terminal).
      const ids = ["sess-6", "sess-8", "sess-7", "sess-6"];
      const feed = digestFeed(T0).map((item, n) => ({ ...item, target: { ...item.target, session_id: ids[n] ?? null } }));
      await page.addInitScript(
        ({ fixture, t, t0, since, items }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_SUMMARY__ = since;
          w.__AIJ_FEED__ = items;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t: theme, t0: T0, since: away(T0, 9), items: feed },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expect(page.getByTestId("feed-away")).toBeVisible();
      await expect(page.getByTestId("feed-digest-words")).toBeVisible();
      await expect(page.getByTestId("feed-digest")).not.toContainText(/NaN|Invalid Date/);
      // R5: the night is the digest's only, never a stream card as well
      // (CI run 43857640404 showed its three twice).
      const shownIds = (testId: string) =>
        page.getByTestId(testId).evaluateAll((nodes) => nodes.flatMap((node) => (node.getAttribute("data-feed-ids") ?? "").split(" ").filter(Boolean)));
      const stream = await shownIds("feed-card");
      expect((await shownIds("feed-digest-item")).filter((id) => stream.includes(id))).toEqual([]);
      await page.getByTestId("feed-away").scrollIntoViewIfNeeded();
      if (vp.name === "1440x900") {
        // The digest is in view at once: the feed column isn't scrolled, so
        // the pinned zone shows with its label and no scrolled-edge rule.
        await expect(page.getByTestId("home-main")).not.toHaveAttribute("data-scrolled");
        await expect(page.getByTestId("home-needs-now-fold")).toBeInViewport();
      }
      await page.screenshot({ path: resolve(GALLERY, `54-summary/home-${vp.name}-${theme}.png`) });
      await page.getByTestId("feed-digest-item").first().click();
      await expect(page.getByTestId("page-header")).toBeVisible(); // AJ-E1533: the item's page
      await page.screenshot({ path: resolve(GALLERY, `54-summary/opened-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1005 / AJ-E1021 / D-118 — 55-triage: the morning triage, on Home
// (D-25 amendment): the pinned zone (needs you now), parked, the feed's
// Finished filter (it replaced "Pick up where you left off") and empty, at 1440×900 and 1024×680, light/dark, comfortable and compact.
// ---------------------------------------------------------------------

for (const theme of THEMES) {
  for (const vp of [
    { name: "1440x900", width: 1440, height: 900 },
    { name: "1024x680", width: 1024, height: 680 },
  ] as const) {
    for (const density of ["comfortable", "compact"] as const) {
      test(`55 triage — populated — ${vp.name} — ${density} — ${theme}`, gate("55-triage"), async ({ page }) => {
        await page.addInitScript(
          ({ fixture, t, t0, d }) => {
            const w = window as unknown as Record<string, unknown>;
            w.__AIJ_FIXTURE__ = fixture;
            localStorage.setItem("aij.theme", t);
            localStorage.setItem("aij.density", d);
            localStorage.setItem("aij.onboarding.dismissed", "1");
            sessionStorage.setItem("aij.ready.skipped", "1");
            Date.now = () => t0;
          },
          { fixture: parkedFixture, t: theme, t0: T0, d: density },
        );
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.goto("/");
        await expect(page.getByTestId("home-parked")).toContainText("2h 13m");
        await expect(page.getByTestId("home-needs").getByRole("button").first()).toBeVisible();
        await page.screenshot({ path: resolve(GALLERY, `55-triage/home-populated-${vp.name}-${density}-${theme}.png`) });
        // D-118: finished, not reviewed, is the feed's Finished filter.
        await page.getByTestId("feed-state-finished").click();
        await expect(page.getByTestId("feed-card").first()).toBeVisible();
        await page.screenshot({ path: resolve(GALLERY, `55-triage/home-finished-${vp.name}-${density}-${theme}.png`) });
      });
    }
    test(`55 triage — empty — ${vp.name} — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0 }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: { ...allStatuses, sessions: [] }, t: theme, t0: T0 },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expect(page.getByTestId("feed-empty")).toBeVisible(); // D-118: replaces the first-session card
      await page.screenshot({ path: resolve(GALLERY, `55-triage/home-empty-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1007 — 56-history: search results with a transcript snippet, the
// Archived list, the read-only replay, the delete dialog's exact
// consequence copy, and Settings › Storage & retention with its dry run —
// 1280×800 and 1024×680, light/dark.
// ---------------------------------------------------------------------

const historyFixture = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) =>
    session.id === "sess-7" ? { ...session, lifecycle: "archived", lifecycle_at_ms: T0 - 3_600_000 } : session,
  ),
};

const historySeeds = {
  hits: [{ session_id: "sess-6", snippet: "…we traced the flaky Stripe webhook retry to clock skew on the queue worker…" }],
  replay: {
    session_id: "sess-6",
    transcript_path: "/Users/dev/.claude/projects/storefront/sess-6.jsonl",
    transcript: "",
    truncated: false,
    bytes: 48_213,
    sha256: "9f2c1e7a4b3d8e6f0a1b2c3d4e5f60718293a4b5c6d7e8f9",
    entries: [
      { role: "user", text: "The Stripe webhook retries twice on every event. Find out why." },
      { role: "assistant", text: "The queue worker's clock is 40 s behind, so the signature looks expired and the first delivery is rejected. Fixing the NTP config on the worker." },
      { role: "user", text: "Ship it and add a test." },
      { role: "assistant", text: "Done: worker clock synced, and a test that rejects a signature older than 5 minutes." },
    ],
    history: [
      { kind: "status", what: "starting", at_ms: T0 - 6 * 3_600_000 },
      { kind: "status", what: "running", at_ms: T0 - 6 * 3_600_000 + 4_000 },
      { kind: "status", what: "finished", at_ms: T0 - 5 * 3_600_000 },
      { kind: "lifecycle", what: "reviewed", at_ms: T0 - 4 * 3_600_000 },
    ],
    lineage: [{ direction: "in", other_account: "Personal", other_provider: "claude-code", state: "confirmed", fidelity: "F1" }],
    processes: [
      { pid: 48211, role: "root", state: "exited", exit_kind: "clean", first_seen_ms: T0 - 6 * 3_600_000, last_seen_ms: T0 - 5 * 3_600_000 },
      { pid: 48230, role: "helper", state: "exited", exit_kind: "reaped", first_seen_ms: T0 - 6 * 3_600_000, last_seen_ms: T0 - 5 * 3_600_000 },
    ],
  },
  storage: [
    { account_id: "claude-work", label: "Work Max", retention_days: 90, instances: 42, history_events: 318, index_lines: 18_240, transcript_bytes: 212 * 1024 * 1024 },
    { account_id: "claude-personal", label: "Personal", retention_days: null, instances: 17, history_events: 96, index_lines: 5_120, transcript_bytes: 64 * 1024 * 1024 },
  ],
  dryRun: {
    account_id: "claude-work", retention_days: 90, token: "dry",
    deletes: [
      { session_id: "sess-2026-06-02-a1", project: "storefront", last_active_ms: T0 - 130 * 86_400_000, kept_because: null },
      { session_id: "sess-2026-06-19-c4", project: "ai-juggler", last_active_ms: T0 - 112 * 86_400_000, kept_because: null },
    ],
    kept: [{ session_id: "sess-2026-05-30-b7", project: "storefront", last_active_ms: T0 - 140 * 86_400_000, kept_because: "It is part of a switch history — deleting it would break that lineage. Archive it instead." }],
    keeps: ["The Provider's own transcript files", "The process and cleanup audit", "Usage in your usage totals"],
  },
};

for (const theme of THEMES) {
  for (const vp of [
    { name: "1280x800", width: 1280, height: 800 },
    { name: "1024x680", width: 1024, height: 680 },
  ] as const) {
    test(`56 history — search, archived, replay, delete, retention — ${vp.name} — ${theme}`, gate("56-history"), async ({ page }) => {
      // Six captures, each scanned by axe, take about 21 s of the default 30 s:
      // a loaded Mac ran out (0.5.10's full preflight). A minute, as the
      // other many-state captures have.
      test.setTimeout(gateTime(60_000));
      await page.addInitScript(
        ({ fixture, t, t0, seeds }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_TRANSCRIPT_HITS__ = seeds.hits;
          w.__AIJ_REPLAY__ = seeds.replay;
          w.__AIJ_ACCOUNT_STORAGE__ = seeds.storage;
          w.__AIJ_RETENTION_PREVIEW__ = seeds.dryRun;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: historyFixture, t: theme, t0: T0, seeds: historySeeds },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await page.locator("header").getByRole("button", { name: "History", exact: true }).click();
      await page.getByTestId("history-search").fill("stripe");
      await expect(page.getByTestId("history-snippet")).toContainText("Stripe webhook");
      await page.screenshot({ path: resolve(GALLERY, `56-history/search-${vp.name}-${theme}.png`) });
      await page.getByTestId("history-search").fill("");
      await page.getByTestId("history-tab-archived").click();
      await expect(page.getByTestId("page-session-item")).toHaveCount(1);
      await page.screenshot({ path: resolve(GALLERY, `56-history/archived-${vp.name}-${theme}.png`) });
      // AJ-E1536: Replay and Delete are in the row's menu.
      await page.getByTestId("page-session-item").first().click({ button: "right" });
      await page.getByTestId("action-replay").click();
      // 0.5.1 F79: the conversation in the session page's own turns, its facts in words.
      await expect(page.getByTestId("replay-process-list")).toContainText("The session's own process");
      await expect(page.getByTestId("replay-turns")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `56-history/replay-${vp.name}-${theme}.png`) });
      await page.getByTestId("replay-close").click();
      await page.getByTestId("history-tab-ended").click();
      await page.getByTestId("page-session-item").first().click({ button: "right" });
      await page.getByTestId("action-delete").click();
      await expect(page.getByTestId("delete-keeps")).toContainText("transcript file");
      await page.screenshot({ path: resolve(GALLERY, `56-history/delete-${vp.name}-${theme}.png`) });
      await page.keyboard.press("Escape");
      await goTo(page, "Settings");
      await settingsPane(page, "Advanced");
      await page.getByTestId("settings-storage").scrollIntoViewIfNeeded();
      await page.screenshot({ path: resolve(GALLERY, `56-history/retention-${vp.name}-${theme}.png`) });
      await page.getByTestId("storage-review").first().click();
      await expect(page.getByTestId("dry-run-deletes")).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `56-history/dry-run-${vp.name}-${theme}.png`) });
    });
  }
}

// 0.5.5 J26 (D-171): History's Ended list ends with "Not linked to an
// account" (limits hit that no record ties to one account): none (the
// section hidden) and a few. 1280×800, both themes.
const UNLINKED_HITS = [
  { at_ms: T0 - 2 * 3_600_000, window: "five_hour", resets_at_ms: null },
  { at_ms: T0 - 26 * 3_600_000, window: "weekly", resets_at_ms: null },
  { at_ms: T0 - 9 * 86_400_000, window: "five_hour", resets_at_ms: null },
];

for (const theme of THEMES) {
  for (const { state, hits } of [{ state: "none", hits: [] }, { state: "few", hits: UNLINKED_HITS }]) {
    test(`56 history — not linked to an account, ${state} — 1280x800 — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0, rows }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_UNLINKED_HITS__ = rows;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: historyFixture, t: theme, t0: T0, rows: hits },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
      await page.locator("header").getByRole("button", { name: "History", exact: true }).click();
      await expect(page.getByTestId("page-session-item").first()).toBeVisible();
      const section = page.getByTestId("unlinked-hits");
      if (hits.length === 0) {
        await expect(section).toHaveCount(0);
        await page.getByTestId("page-session-item").last().scrollIntoViewIfNeeded();
      } else {
        await expect(section.getByTestId("unlinked-hit")).toHaveCount(hits.length);
        await expect(section.getByTestId("unlinked-hit").nth(1)).toContainText("a weekly limit was hit · account unknown");
        await section.scrollIntoViewIfNeeded();
      }
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `56-history/unlinked-${state}-1280x800-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1009 — 57-backup: Settings › Backup & restore — export in
// progress, export done (what was written and withheld), the verified
// restore plan with the other-Mac identity warning, and a refused
// (damaged) backup naming the file and reason — 1280×800, light/dark.
// ---------------------------------------------------------------------

const backupManifest = {
  format: "ai-juggler-backup", format_version: 1, schema_version: 27, app_version: "0.0.1",
  created_at_ms: T0 - 2 * 86_400_000,
  origin: { fingerprint: "studio", label: "Studio Mac" },
  counts: { accounts: 3, launch_settings: 4, projects: 6, instances: 128, history_events: 912, switch_edges: 14, epochs: 22 },
  files: [], excluded: [],
  withheld: ["Environment values of the Launch settings “Main” (Work Max): ANTHROPIC_API_KEY"],
};

for (const theme of THEMES) {
  for (const state of ["progress", "done", "plan", "refused"] as const) {
    test(`57 backup — ${state} — ${theme}`, gate("57-backup"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0, kind, manifest }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_BACKUP_DEST__ = "/Users/dev/Backups/AI Juggler backup 2026-10-18.ajbackup";
          w.__AIJ_BACKUP_FILE__ = "/Users/dev/Backups/AI Juggler backup 2026-10-16.ajbackup";
          if (kind === "progress") {
            w.__AIJ_BACKUP_PROGRESS__ = [[0, 1000], [420, 1000]];
            w.__AIJ_BACKUP_HOLD__ = true;
          }
          w.__AIJ_BACKUP_EXPORT__ = { path: "", bytes: 18_400_000, manifest };
          w.__AIJ_RESTORE_PLAN__ = {
            path: "", manifest, other_machine: true, token: "t",
            notes: [
              "This backup comes from Studio Mac. It carries that Mac's data, never its identity: this Mac keeps its own and must pair again with your other Macs.",
              "Restoring replaces AI Juggler's data on this Mac. What is here now is kept beside it, so it can be put back by hand.",
              "Sign in to each Account again afterwards — sign-ins are never in a backup.",
              "Re-enter what was withheld: Environment values of the Launch settings “Main” (Work Max): ANTHROPIC_API_KEY.",
            ],
          };
          if (kind === "refused") {
            w.__AIJ_RESTORE_PLAN_ERROR__ =
              "invalid restore: /Users/dev/Backups/AI Juggler backup 2026-10-16.ajbackup can't be restored: db/juggler.sqlite does not match its checksum — the file is damaged";
          }
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t: theme, t0: T0, kind: state, manifest: backupManifest },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
      await goTo(page, "Settings");
      await settingsPane(page, "Advanced");
      await page.getByTestId("settings-backup").scrollIntoViewIfNeeded();
      if (state === "progress" || state === "done") {
        await page.getByTestId("backup-export").click();
        await expect(page.getByTestId(state === "progress" ? "backup-status" : "backup-done")).toContainText(
          state === "progress" ? "42%" : "Backed up",
        );
      } else {
        await page.getByTestId("backup-restore").click();
        await expect(page.getByTestId(state === "plan" ? "restore-other-machine" : "backup-failed")).toBeVisible();
      }
      await page.screenshot({ path: resolve(GALLERY, `57-backup/${state}-1280x800-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1010 — 58-updates: Settings › About & updates — update available
// (version + changes before installing, the Beta label), downloading,
// failed (plain words, Details, Try again; the version untouched), a
// failed check, installed with the restart held back (and why), ready to
// restart, up to date, and a development build — and on Home, the
// update mark's popover (available, a security fix, restart ready; 0.5.4,
// D-161), each with
// its Beta label. 1280×800, light/dark. The card is scrolled into view.
// ---------------------------------------------------------------------

const updateBase = {
  current_version: "0.1.0", channel: "beta", edition: "main", app_name: "AI Juggler", channels: ["stable", "beta"],
  configured: true, check_on_launch: true,
  available: null, progress: null, error: null, error_kind: null, error_detail: null, restart_wait: null,
  backup_path: null, checked_at_ms: T0 - 60_000,
};
const updateAvailable = {
  version: "0.2.0",
  date_ms: T0 - 86_400_000,
  notes: "Morning triage, History and backups.\n\n## New\n- **Triage**: one sorted view of what needs you, across every project.\n- **History**: search any past session, replay it read-only, archive it.\n- **Backup & restore**: one file to move AI Juggler to a new Mac.\n\n## Fixed\n- The home view no longer hides its top under the header on small windows.",
};
const updateBackup = "/Users/dev/Library/Application Support/AI Juggler/backups/before-update-0.1.0-to-0.2.0.ajbackup";
const updateStates: Record<string, Record<string, unknown>> = {
  available: { ...updateBase, state: "available", available: updateAvailable },
  downloading: { ...updateBase, state: "downloading", available: updateAvailable, progress: 64, backup_path: updateBackup },
  failed: {
    ...updateBase, state: "failed", available: updateAvailable, backup_path: updateBackup,
    error: "The download didn't pass the signature check — it was damaged on the way or isn't from AI Juggler — so it wasn't installed. AI Juggler 0.1.0 is untouched.",
    error_kind: "signature", error_detail: "the signature verification failed: Invalid signature",
  },
  "check-failed": {
    ...updateBase, state: "failed",
    error: "Couldn't reach the update server. Check your internet connection, then try again.",
    error_kind: "network", error_detail: "error sending request for url (https://github.com/figurehead-ai/AI-juggler/releases/download/beta-channel/latest.json)",
  },
  "restart-waiting": {
    ...updateBase, state: "installed", available: updateAvailable, progress: 100, backup_path: updateBackup,
    restart_wait: "A switch is in progress. Restart to update is offered once it finishes.",
  },
  "restart-ready": { ...updateBase, state: "installed", available: updateAvailable, progress: 100, backup_path: updateBackup },
  "up-to-date": { ...updateBase, state: "up_to_date" },
  // Go back to an earlier version: the copy kept before the upgrade, the
  // choice asked once, inline.
  "going-back-confirm": { ...updateBase, state: "up_to_date" },
  development: { ...updateBase, configured: false, state: "idle" },
  // D-23: the editions installed next to AI Juggler.
  "nightly-edition": {
    ...updateBase, edition: "nightly", app_name: "AI Juggler Nightly", channel: "nightly", channels: ["nightly"],
    state: "available", available: updateAvailable,
  },
  "dev-edition": {
    ...updateBase, edition: "dev", app_name: "AI Juggler Dev", channel: "nightly", channels: [], configured: false,
    state: "idle",
  },
};
const editionAppInfo: Record<string, Record<string, string>> = {
  "nightly-edition": { version: "0.1.0", name: "AI Juggler Nightly", edition: "nightly" },
  "dev-edition": { version: "0.1.0", name: "AI Juggler Dev", edition: "dev" },
};
const updateNothingLive = {
  ...allStatuses,
  sessions: allStatuses.sessions.filter((session) =>
    ["finished", "stopped", "failed", "handed_over"].includes(String(session.status)),
  ),
};
/** The prompts on Home: the launch check found a version; one installed
 * and it is safe to restart. */
const updateHomeStates: Record<string, Record<string, unknown>> = {
  "home-available": updateStates.available,
  "home-security": { ...updateStates.available, available: { ...updateAvailable, severity: "security" } },
  "home-restart-ready": updateStates["restart-ready"],
};

for (const theme of THEMES) {
  for (const [name, status] of Object.entries({ ...updateStates, ...updateHomeStates })) {
    test(`58 updates — ${name} — ${theme}`, gate("58-updates"), async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t, t0, seeded, info, goingBack }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_UPDATE_STATUS__ = seeded;
          if (info) w.__AIJ_APP_INFO__ = info;
          if (goingBack) w.__AIJ_GOING_BACK__ = goingBack;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        {
          // Restart is only offered with no session live, as the backend
          // decides: those captures have only ended sessions.
          fixture: name.endsWith("restart-ready") ? updateNothingLive : allStatuses,
          t: theme, t0: T0, seeded: status, info: editionAppInfo[name] ?? null,
          goingBack: name.startsWith("going-back") ? [{ schema: 27, version: "0.0.7", kept_at_ms: T0 - 3 * 86_400_000 }] : null,
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
      if (name.startsWith("home-")) {
        // 0.5.4 (D-161): the mark beside the version, its popover open.
        await page.getByTestId("update-mark").hover();
        const prompt = page.getByTestId("update-popover");
        await expect(prompt).toBeVisible();
        await expect(prompt.getByText("Beta", { exact: true })).toBeVisible();
      } else {
        await goTo(page, "Settings");
        await expect(page.getByTestId("channel-label")).toBeVisible();
        // Framed on About & updates: its heading in view under the bar.
        await frameOn(page.locator("#settings-about"));
        if (name === "going-back-confirm") {
          await page.getByText("Go back to an earlier version", { exact: true }).click();
          await page.getByTestId("going-back-27").click();
          const confirm = page.getByTestId("going-back-confirm");
          await expect(confirm).toBeVisible();
          // The whole confirm, its Go back and quit / Cancel in the shot.
          await frameOn(confirm, { edge: "end" });
          await expect(confirm.getByRole("button", { name: /Go back and quit/ })).toBeInViewport();
          await expect(confirm.getByRole("button", { name: "Cancel" })).toBeInViewport();
        }
      }
      await page.screenshot({ path: resolve(GALLERY, `58-updates/${name}-1280x800-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1204 — 59-vault: the recovery-code sheet the first time Cloud
// backup is on (code as selectable text, Copy and Save, the warning,
// confirm required), and the waiting row after "Later" — 1280×800,
// light/dark.
// ---------------------------------------------------------------------

for (const theme of THEMES) {
  test(`59 vault — recovery code sheet and waiting row — ${theme}`, gate("59-vault"), async ({ page }) => {
    await openSettings(page, theme, { width: 1280, height: 800 }, {
      __AIJ_FIGUREHEAD__: FH_LINKED,
      __AIJ_VAULT_STATUS__: { has_key: false, code_saved: false },
      __AIJ_VAULT_CODE__: "MZXW-6YTB-OI3D-EZLM-NFXG-K4TU-OJSW-Y5DF-MFZG-K3TF-ON2G-K3DF-NZTW-Q2AB",
    });
    await expect(page.getByTestId("recovery-sheet")).toBeVisible();
    await expect(page.getByTestId("recovery-code")).toContainText("MZXW-6YTB");
    await page.screenshot({ path: resolve(GALLERY, `59-vault/recovery-code-1280x800-${theme}.png`) });
    await page.getByTestId("recovery-confirm").check();
    await page.screenshot({ path: resolve(GALLERY, `59-vault/confirmed-1280x800-${theme}.png`) });
    await page.getByRole("button", { name: /Later/ }).click();
    await page.getByTestId("vault-pending").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `59-vault/waiting-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1205 — 60-cloud-backup: the Cloud backup panel (last backup,
// schedule), an upload in progress, the backup list on a new Mac with
// the recovery-code field, and the restore preview — the same dialog as
// a local restore — 1280×800, light/dark.
// ---------------------------------------------------------------------

const cloudList = [
  { id: "bak_3", label: "AI Juggler · Studio Mac", size_bytes: 418_000, created_at: "2026-10-18T09:00:00Z", this_mac: false },
  { id: "bak_2", label: "AI Juggler · Studio Mac", size_bytes: 402_000, created_at: "2026-10-11T09:00:00Z", this_mac: false },
  { id: "bak_1", label: "AI Juggler · MacBook Air", size_bytes: 388_000, created_at: "2026-10-04T09:00:00Z", this_mac: false },
];
const cloudPlan = {
  path: "/data/from-cloud.ajbackup", token: "t", other_machine: true,
  notes: [
    "This backup comes from Studio Mac. It carries that Mac's data, never its identity: this Mac keeps its own and must pair again with your other Macs.",
    "Restoring replaces AI Juggler's data on this Mac. What is here now is kept beside it, so it can be put back by hand.",
    "Sign in to each Account again afterwards — sign-ins are never in a backup.",
  ],
  manifest: {
    format: "ai-juggler-backup", format_version: 1, schema_version: 27, app_version: "0.1.0",
    created_at_ms: T0 - 86_400_000, origin: { fingerprint: "studio", label: "Studio Mac" },
    counts: { accounts: 3, launch_settings: 4, projects: 6, instances: 128, history_events: 912, switch_edges: 14, epochs: 22 },
    files: [], withheld: [], excluded: [],
  },
};

for (const theme of THEMES) {
  test(`60 cloud backup — panel, uploading, list, restore preview — ${theme}`, gate("60-cloud-backup"), async ({ page }) => {
    await openSettings(page, theme, { width: 1280, height: 800 }, {
      __AIJ_FIGUREHEAD__: FH_LINKED,
      __AIJ_CLOUD_BACKUP__: {
        enabled: true, code_saved: true, schedule: "weekly", uploading: false, limit_bytes: 25 * 1024 * 1024,
        last: { at_ms: T0 - 2 * 3_600_000, ok: true, size_bytes: 418_000, error: null },
      },
      __AIJ_CLOUD_BACKUPS__: cloudList,
      __AIJ_CLOUD_RESTORE_PLAN__: cloudPlan,
      __AIJ_CLOUD_BACKUP_HOLD__: true,
    });
    const panel = page.getByTestId("cloud-backup-panel");
    await panel.scrollIntoViewIfNeeded();
    await expect(page.getByTestId("cloud-backup-last")).toContainText("Last backup");
    await page.screenshot({ path: resolve(GALLERY, `60-cloud-backup/panel-1280x800-${theme}.png`) });
    await page.getByTestId("cloud-backup-now").click();
    await expect(page.getByTestId("cloud-backup-last")).toContainText("Backing up");
    await page.screenshot({ path: resolve(GALLERY, `60-cloud-backup/uploading-1280x800-${theme}.png`) });
  });

  test(`60 cloud backup — restore on a new Mac — ${theme}`, async ({ page }) => {
    await openSettings(page, theme, { width: 1280, height: 800 }, {
      __AIJ_FIGUREHEAD__: FH_LINKED,
      __AIJ_VAULT_STATUS__: { has_key: false, code_saved: true },
      __AIJ_CLOUD_BACKUP__: { enabled: true, code_saved: true, schedule: "weekly", uploading: false, limit_bytes: 25 * 1024 * 1024, last: null },
      __AIJ_CLOUD_BACKUPS__: cloudList,
      __AIJ_CLOUD_RESTORE_PLAN__: cloudPlan,
    });
    await page.getByTestId("cloud-backup-panel").scrollIntoViewIfNeeded();
    await page.getByTestId("cloud-backup-restore").click();
    await page.getByTestId("cloud-backup-code").fill("MZXW-6YTB-OI3D-EZLM-NFXG-K4TU-OJSW-Y5DF-MFZG-K3TF-ON2G-K3DF-NZTW-Q2AB");
    await page.getByTestId("cloud-backup-list").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(GALLERY, `60-cloud-backup/list-1280x800-${theme}.png`) });
    await page.getByTestId("cloud-backup-pick").first().click();
    await expect(page.getByTestId("restore-plan")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `60-cloud-backup/restore-preview-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1206 — 61-account-macs: Fleet with your Macs found through your
// Figurehead account (states in words), the fingerprint comparison
// before pairing, and an account-paired peer labelled as such — 1280×800,
// light/dark.
// ---------------------------------------------------------------------

const ACCOUNT_MACS = {
  this_fingerprint: "3F2A 9C01 B7E4 55D0 12AF 8C3E 0D91 66B2",
  read_at_ms: T0,
  macs: [
    { device_id: "dev_mini", name: "Mac mini", platform: "macos", fingerprint: "A71C 0E9B 44D2 F3A8 6B15 9C7E 2D40 E118", state: "not_paired", last_seen_at: null },
    { device_id: "dev_air", name: "MacBook Air", platform: "macos", fingerprint: "5D3E 81AF C2B9 07E6 4F18 A9C3 6E2D 0B57", state: "waiting", last_seen_at: null },
    { device_id: "dev_old", name: "Old laptop", platform: "macos", fingerprint: null, state: "no_key", last_seen_at: null },
  ],
};
const FH_DISCOVERY = { ...FH_LINKED, features: FH_LINKED.features.map((f) => (f.key === "fleetDiscovery" ? { ...f, on: true } : f)) };

for (const theme of THEMES) {
  test(`61 account macs — list, compare, account-paired peer — ${theme}`, gate("61-account-macs"), async ({ page }) => {
    await openFleet(page, theme, { name: "1280x800", width: 1280, height: 800 }, {
      __AIJ_FIGUREHEAD__: FH_DISCOVERY,
      __AIJ_ACCOUNT_MACS__: ACCOUNT_MACS,
      __AIJ_FLEET_PEERS__: [{ ...FLEET_PEER, machine_id: "studio-real", label: "Studio", permission: "view", permission_label: "View only", paired_via: "account" }],
    });
    await expect(page.getByTestId("account-mac")).toHaveCount(3);
    await page.screenshot({ path: resolve(GALLERY, `61-account-macs/list-1280x800-${theme}.png`), fullPage: true });
    await page.getByTestId("account-mac-compare").click();
    await expect(page.getByTestId("compare-other")).toHaveText("A71C 0E9B 44D2 F3A8 6B15 9C7E 2D40 E118");
    await page.getByTestId("compare-match").check();
    await page.screenshot({ path: resolve(GALLERY, `61-account-macs/compare-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1105 — 62-privacy: Settings › Privacy in every state of spec §8
// (off, local, share, overridden, not included, an upload error, and a
// report open in the read-only viewer); 63-consent: the consent-version
// re-ask — 1280×800 and 1024×680, light/dark.
// ---------------------------------------------------------------------

const STATS_VP = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
];

const statsInfo = (patch: Record<string, unknown> = {}) => ({
  included: true,
  chosen: "off",
  effective: "off",
  can_upload: false,
  reason: null,
  decided_at_ms: null,
  consent_version: 0,
  current_consent_version: 1,
  ...patch,
});

const STATS_ROWS = [
  { category: "environment", metric: "accounts.configured", dims: "provider: claude-code", value: "2" },
  { category: "environment", metric: "projects.count", dims: "", value: "4-5" },
  { category: "environment", metric: "ui.theme", dims: "", value: "system" },
  { category: "features", metric: "app.launch", dims: "", value: "6" },
  { category: "features", metric: "instance.started", dims: "kind: terminal · origin: new · provider: claude-code", value: "14" },
  { category: "features", metric: "switch.completed", dims: "from: claude-code · kind: account · mechanism: transplant · outcome: success · to: claude-code · trigger: suggestion", value: "3" },
  { category: "features", metric: "ui.screen_opened", dims: "screen: cleanup", value: "2" },
  { category: "reliability", metric: "perf.cold_start_ms", dims: "bucket: 750-1500", value: "6" },
];

const statsOverview = (info: Record<string, unknown>, patch: Record<string, unknown> = {}) => ({
  info: statsInfo(info),
  week: "2026-W42",
  rows: [],
  reports: [],
  next_upload_ms: null,
  last_error: null,
  docs_url: "https://github.com/figurehead-ai/AI-juggler/blob/main/docs/usage-stats.md",
  sync: { offered: false, on: false, email: null, notice: null },
  ...patch,
});

const LOCAL = statsOverview(
  { chosen: "local", effective: "local", decided_at_ms: T0 - 30 * 86_400_000, consent_version: 1 },
  {
    rows: STATS_ROWS,
    reports: [
      { week: "2026-W41", status: "skipped", reason: "Counted while stats stayed on this Mac — never sent", upload_at_ms: null, next_try_ms: null, attempts: 0, bytes: 1_204, synced: false },
      { week: "2026-W40", status: "skipped", reason: "Counted while stats stayed on this Mac — never sent", upload_at_ms: null, next_try_ms: null, attempts: 0, bytes: 988, synced: false },
    ],
  },
);

const SHARE = statsOverview(
  { chosen: "share", effective: "share", can_upload: true, decided_at_ms: T0 - 30 * 86_400_000, consent_version: 1 },
  {
    rows: STATS_ROWS,
    next_upload_ms: T0 + 2 * 86_400_000,
    reports: [
      { week: "2026-W41", status: "pending", reason: null, upload_at_ms: T0 + 2 * 86_400_000, next_try_ms: null, attempts: 0, bytes: 1_204, synced: false },
      { week: "2026-W40", status: "sent", reason: null, upload_at_ms: null, next_try_ms: null, attempts: 0, bytes: 988, synced: false },
      { week: "2026-W39", status: "skipped", reason: "Sharing didn't cover the whole week — never sent", upload_at_ms: null, next_try_ms: null, attempts: 0, bytes: 1_051, synced: false },
    ],
  },
);

const UPLOAD_ERROR = {
  ...SHARE,
  last_error: "Couldn't reach Figurehead.",
  next_upload_ms: T0 + 3 * 3_600_000,
  reports: [
    { week: "2026-W41", status: "pending", reason: null, upload_at_ms: T0 - 3_600_000, next_try_ms: T0 + 3 * 3_600_000, attempts: 2, bytes: 1_204, synced: false },
    ...SHARE.reports.slice(1),
  ],
};

const REPORT_JSON = JSON.stringify({
  schema: 1,
  report_id: "0b6f2d4e-6a3c-4f0e-9d7b-3c1e5a9f8b21",
  week: "2026-W41",
  sample_rate: 1,
  app: { version: "0.3.1", channel: "beta" },
  os: { name: "macos", major: 15, arch: "arm64" },
  install_age: "1-4w",
  days_active: 5,
  consent_version: 1,
  entries: [
    { m: "app.launch", d: {}, v: 6 },
    { m: "instance.started", d: { kind: "terminal", origin: "new", provider: "claude-code" }, v: 14 },
    { m: "switch.duration_s", d: { kind: "account" }, h: [1, 2, 0, 0] },
    { m: "projects.count", d: {}, g: "4-5" },
  ],
});

const PRIVACY_STATES: { name: string; seams: Record<string, unknown> }[] = [
  { name: "off", seams: { __AIJ_USAGE_STATS__: statsOverview({}) } },
  { name: "local", seams: { __AIJ_USAGE_STATS__: LOCAL } },
  { name: "share", seams: { __AIJ_USAGE_STATS__: SHARE } },
  {
    name: "overridden",
    seams: {
      __AIJ_USAGE_STATS__: statsOverview({
        chosen: "share",
        effective: "off",
        reason: "Off because DO_NOT_TRACK is set",
        decided_at_ms: T0 - 30 * 86_400_000,
        consent_version: 1,
      }),
    },
  },
  {
    name: "not-included",
    seams: { __AIJ_USAGE_STATS__: statsOverview({ included: false, reason: "Not included in this build" }) },
  },
  { name: "upload-error", seams: { __AIJ_USAGE_STATS__: UPLOAD_ERROR } },
  {
    name: "synced",
    seams: {
      __AIJ_USAGE_STATS__: {
        ...SHARE,
        sync: { offered: true, on: true, email: "you@example.com", notice: null },
        reports: SHARE.reports.map((row, index) => (index === 1 ? { ...row, synced: true } : row)),
      },
    },
  },
];

for (const theme of THEMES) {
  for (const vp of STATS_VP) {
    for (const state of PRIVACY_STATES) {
      test(`62 privacy — ${state.name} — ${vp.name} — ${theme}`, gate("62-privacy"), async ({ page }) => {
        await openSettings(page, theme, vp, state.seams, "Privacy");
        await expect(page.getByTestId("privacy-state")).toBeVisible();
        await page.getByTestId("settings-privacy").evaluate((card) => card.scrollIntoView({ block: "start" }));
        await page.mouse.move(0, 0);
        await page.screenshot({ path: resolve(GALLERY, `62-privacy/${state.name}-${vp.name}-${theme}.png`) });
      });
    }

    test(`62 privacy — a report in the read-only viewer — ${vp.name} — ${theme}`, async ({ page }) => {
      await openSettings(page, theme, vp, {
        __AIJ_USAGE_STATS__: SHARE,
        __AIJ_USAGE_STATS_REPORTS__: { "pending/2026-W41": REPORT_JSON },
      }, "Privacy");
      await page.getByTestId("privacy-report-view").first().click();
      await expect(page.getByTestId("privacy-report-json")).toContainText('"week": "2026-W41"');
      await page.getByTestId("privacy-report-json").evaluate((viewer) => viewer.scrollIntoView({ block: "end" }));
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `62-privacy/report-json-${vp.name}-${theme}.png`) });
    });

    test(`63 consent — asked again after a consent change — ${vp.name} — ${theme}`, gate("63-consent"), async ({ page }) => {
      // The dialog opens over the home screen at launch.
      await page.addInitScript(
        ({ fixture, t, stats, t0 }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_USAGE_STATS__ = stats;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        {
          fixture: allStatuses,
          t: theme,
          t0: T0,
          stats: statsOverview({
            chosen: "share",
            effective: "share",
            decided_at_ms: T0 - 90 * 86_400_000,
            consent_version: 1,
            current_consent_version: 2,
          }),
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expect(page.getByTestId("usage-stats-reconsent")).toBeVisible();
      await expect(page.locator("[data-testid='usage-stats-reconsent'] input:checked")).toHaveAttribute("value", "share");
      await page.screenshot({ path: resolve(GALLERY, `63-consent/reask-${vp.name}-${theme}.png`) });
    });
  }
}

// ---------------------------------------------------------------------
// AJ-E1107 — 64-crash: the crash-report setting in Settings › Privacy
// and the next-launch question with the full report — 1280×800,
// light/dark.
// ---------------------------------------------------------------------

const CRASH_REPORT = {
  id: "a1b2c3d4e5f60718",
  at_ms: T0 - 3_600_000,
  signature: "9f2c1a0b7e3d4c5f",
  message: "called `Option::unwrap()` on a `None` value",
  location: "crates/juggler-app/src/commands.rs:4211",
  frames: [
    "0: std::panicking::begin_panic_handler",
    "1: core::option::unwrap_failed",
    "2: juggler_app::commands::switch_execute_core",
    "at ~/Dev/AIJuggler/crates/juggler-app/src/commands.rs:4211:41",
    "3: juggler_app::commands::switch_execute",
  ],
  app_version: "0.3.1",
  channel: "beta",
  os: "macos",
};

for (const theme of THEMES) {
  test(`64 crash — the setting (ask, nothing sendable yet) — ${theme}`, gate("64-crash"), async ({ page }) => {
    await openSettings(page, theme, { width: 1280, height: 800 }, {
      __AIJ_USAGE_STATS__: SHARE,
      __AIJ_CRASH__: { setting: "ask", effective: "ask", reason: null, asking: [], queued: 1, can_send: false },
    }, "Privacy");
    // Framed on the Crash reports row (the page would open mid-card).
    await frameOn(page.getByTestId("privacy-crash-reports"), { gap: 24 });
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `64-crash/setting-1280x800-${theme}.png`) });
  });

  test(`64 crash — the next-launch question — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t, crash, t0 }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_CRASH__ = crash;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t: theme,
        t0: T0,
        crash: { setting: "ask", effective: "ask", reason: null, asking: [CRASH_REPORT], queued: 0, can_send: false },
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByTestId("crash-prompt")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `64-crash/ask-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// Wireframe 26 — 65-settings-sections: the section list beside the
// policies, each new section jumped to (Handovers and keys,
// Cleanup, Accounts & renewal dates, Notifications, Fleet permissions)
// — 1280×800, plus the list at the 1024×680 minimum — light/dark.
// ---------------------------------------------------------------------

const SETTINGS_PEER = {
  machine_id: "machine-mini",
  label: "Mac mini",
  fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
  permission: "control",
  permission_label: "View + control",
  ask_each_time: true,
  paired_via: "code",
  paired_at_ms: T0 - 86_400_000,
  last_seen_ms: T0 - 60_000,
  connection: "link_off",
  protocol: null,
  connection_detail: null,
};
// AJ-E2110: every pane, in both themes (the 65 gallery: one shot per pane).
const SETTINGS_SECTIONS: Array<[string, string]> = Object.entries(PANE_IDS).map(([label, id]) => [id, label]);

for (const theme of THEMES) {
  for (const [name, title] of SETTINGS_SECTIONS) {
    test(`65 settings sections — ${name} — ${theme}`, gate("65-settings-sections"), async ({ page }) => {
      await openSettings(page, theme, { width: 1280, height: 800 }, { __AIJ_FLEET_PEERS__: [SETTINGS_PEER] }, title);
      await expect(page.getByRole("navigation", { name: "Settings" }).getByRole("button", { name: title, exact: true })).toHaveAttribute("aria-current", "page");
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `65-settings-sections/${name}-1280x800-${theme}.png`) });
    });
  }

  test(`65 settings sections — the list at the minimum window — ${theme}`, async ({ page }) => {
    await openSettings(page, theme, { width: 1024, height: 680 }, {});
    await expect(page.getByTestId("settings-nav")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `65-settings-sections/list-1024x680-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1503 — 75-feedback: the one toast (a held Stop with Undo, undone,
// Mark reviewed), the quit sheet, and the loading placeholders for the
// rail, Home and Accounts — 1280×800, light/dark. Toasts are paused for
// the photo (__AIJ_TOAST_PAUSED__); the lists are held loading with
// __AIJ_LOAD_HANG__.
// ---------------------------------------------------------------------

async function openFeedback(
  page: import("@playwright/test").Page,
  theme: string,
  seams: Record<string, unknown> = {},
) {
  await page.addInitScript(
    ({ fixture, t, t0, seams }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_TOAST_PAUSED__ = true;
      for (const [key, value] of Object.entries(seams)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, t: theme, t0: T0, seams },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
}

for (const theme of THEMES) {
  test(`75 feedback — a held stop, with Undo — ${theme}`, gate("75-feedback"), async ({ page }) => {
    await openFeedback(page, theme);
    await page.locator('[data-instance-id="sess-2"]').first().click();
    await terminalDrawn(page);
    await page.getByTestId("inspector-stop").click();
    await expect(page.getByTestId("stop-undo-toast")).toContainText("Undo keeps it running.");
    await expect(page.getByTestId("stop-undo")).toContainText("Undo (5s)");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/stop-held-1280x800-${theme}.png`) });
    await page.getByTestId("stop-undo").click();
    await expect(page.getByTestId("toast-undone")).toContainText("keeps running.");
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/stop-undone-1280x800-${theme}.png`) });
  });

  test(`75 feedback — mark reviewed, with Undo — ${theme}`, async ({ page }) => {
    await openFeedback(page, theme);
    await page.getByTestId("home").getByRole("button", { name: /^Mark reviewed/ }).first().click();
    await expect(page.getByTestId("toast")).toContainText("reviewed.");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/reviewed-1280x800-${theme}.png`) });
    // AJ-E1503: Undo puts it back on the list.
    await page.getByTestId("toast").getByTestId("toast-undo").click();
    await expect(page.getByTestId("toast-undone")).toContainText("is back on the list.");
  });

  test(`75 feedback — the quit sheet — ${theme}`, async ({ page }) => {
    await openFeedback(page, theme);
    await expect(page.getByTestId("home")).toBeVisible();
    await page.evaluate(() =>
      window.dispatchEvent(new CustomEvent("aij:quit-requested", { detail: { live: 3, end_on_quit: 2, keep_running: 1 } })),
    );
    await expect(page.getByTestId("quit-sheet")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/quit-sheet-1280x800-${theme}.png`) });
  });

  test(`75 feedback — loading placeholders — ${theme}`, async ({ page }) => {
    await openFeedback(page, theme, { __AIJ_LOAD_HANG__: true });
    await expect(page.getByTestId("placeholder-rail")).toBeVisible();
    await expect(page.getByTestId("home-loading")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/loading-home-1280x800-${theme}.png`) });
    await goTo(page, "Accounts");
    await expect(page.getByTestId("placeholder-card")).toBeVisible();
    await page.screenshot({ path: resolve(GALLERY, `75-feedback/loading-accounts-1280x800-${theme}.png`) });
  });
}

// ---------------------------------------------------------------------
// AJ-E1504 — 76-keys: the ? sheet (every registered shortcut, by area)
// and the inspector folded to its header line (⌘⇧I) — 1280×800 and the
// 1024×680 minimum, light/dark.
// ---------------------------------------------------------------------

for (const theme of THEMES) {
  for (const vp of [{ name: "1280x800", width: 1280, height: 800 }, { name: "1024x680", width: 1024, height: 680 }]) {
    test(`76 keys — the ? sheet — ${vp.name} — ${theme}`, gate("76-keys"), async ({ page }) => {
      await openFeedback(page, theme);
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await expect(page.getByTestId("home")).toBeVisible();
      await page.keyboard.press("Shift+Slash");
      await expect(page.getByRole("dialog", { name: "Keyboard shortcuts" })).toBeVisible();
      await page.screenshot({ path: resolve(GALLERY, `76-keys/sheet-${vp.name}-${theme}.png`) });
    });

    test(`76 keys — the inspector folded — ${vp.name} — ${theme}`, async ({ page }) => {
      await openFeedback(page, theme);
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.locator('[data-instance-id="sess-2"]').first().click();
      await terminalDrawn(page);
      await expect(page.getByRole("tablist")).toBeVisible();
      await page.keyboard.press("Meta+Shift+I");
      await expect(page.getByTestId("right-inspector")).toHaveAttribute("data-folded", "true");
      await expect(page.getByRole("tablist")).toBeHidden();
      // F89: folded means the side column has stepped aside (the terminal gets the room).
      await expect(page.getByTestId("session-side")).toHaveCount(0);
      await expect(page.getByTestId("session-lead")).toBeVisible();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `76-keys/folded-${vp.name}-${theme}.png`) });
    });
  }
}

// AJ-E1505: Settings › Sessions with the Terminal disclosure open and a
// changed value (its Reset shown) — 1280×800, light/dark.
for (const theme of THEMES) {
  test(`65 settings sections — sessions, terminal open — ${theme}`, async ({ page }) => {
    await openSettings(page, theme, { width: 1280, height: 800 }, {
      __AIJ_SESSION_PREFS__: { stuck_after_minutes: 10, terminal_font_size: 12.5, terminal_scrollback_lines: 5000 },
    }, "Sessions");
    await page.getByTestId("settings-terminal-toggle").click();
    await expect(page.getByLabel("Scrollback")).toBeVisible();
    await expect(page.getByTestId("pref-stuck_after_minutes-reset")).toHaveText("Reset to 5");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `65-settings-sections/sessions-terminal-1280x800-${theme}.png`) });
  });
}

/**
 * The 0.2.0 re-render's last states (no gate state: the maintainer
 * approves baselines, so CI shows them as new):
 * - D-51, the switch check's notes row: the copy offer, the copy offer
 *   with a note the other account has with other words, and, for a tool
 *   that keeps no notes (Codex), "include them in the handover" with a
 *   note left out for what looks like a key;
 * - F1, the switch's targets with an account out of room: "Out of room
 *   until …", listed last, and its Confirm's "Switch anyway";
 * - AJ-E1904, a task's history with the switch as a line, and its
 *   sessions with the one the switch carried it to.
 * 1280×900, both themes.
 */
const RERENDER_VP = { width: 1280, height: 900 } as const;

/** A one-click switch: the notes row sits in its only step. */
const NOTES_ONE_CLICK = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: false,
  source_keeps_running: false,
  experimental_copy: "The source stays resumable.",
  door: "one-click" as const,
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: { carried: ["chat transcript"], regenerated: [], dropped: [] },
};

async function openSwitchWith(page: import("@playwright/test").Page, theme: (typeof THEMES)[number], seams: Record<string, unknown>) {
  await page.addInitScript(
    ({ fixture, theme: t, seams: s, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(s)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: structuredClone(allStatuses), theme, seams, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(RERENDER_VP);
  await page.goto("/");
  await expectRail(page);
  // sess-8 (ended; on a conversation, which sess-1, still starting, isn't):
  // Switch account… opens its list in the dialog.
  await openRailSession(page, "sess-8");
  await openSwitch(page);
}

/** Picks the switch target named `name` in the open switch list. */
async function pickTarget(page: import("@playwright/test").Page, name: RegExp | null) {
  const rows = switchRows(page);
  await (name ? rows.filter({ hasText: name }).first() : rows.first()).click();
  await expect(page.getByTestId("switch-flow")).toBeVisible();
}

const NOTES_COPY = {
  ...EXAMPLE_SETUP_NOTES,
  offers: EXAMPLE_SETUP_NOTES.offers.map((offer) => (offer.kind === "memory" ? { ...offer, note: null } : offer)),
};

for (const theme of THEMES) {
  for (const [state, setup, question] of [
    ["notes-copy", NOTES_COPY, "Work Max's notes for this project (3) aren't on Personal: copy them?"],
    ["notes-conflict", EXAMPLE_SETUP_NOTES, "Work Max's notes for this project (3) aren't on Personal: copy them?"],
    ["notes-handover", EXAMPLE_SETUP_NOTES_HANDOVER, "Work Max's notes for this project (2): include them in the handover?"],
  ] as const) {
    test(`28 switch — ${state} — ${theme}`, async ({ page }) => {
      // The handover's case: a switch to Codex, the conversation replayed.
      const codex = state === "notes-handover";
      const preflight = codex
        ? {
            ...NOTES_ONE_CLICK,
            mechanism: "replay",
            fidelity: "F1",
            fidelity_words: "Full story, fresh start",
            source_tool: "codex",
            target_tool: "codex",
            move_line: "Codex starts fresh and reads the conversation — all 42 messages, newest first as much as fits — to pick up the work.",
          }
        : NOTES_ONE_CLICK;
      await openSwitchWith(page, theme, { __AIJ_SWITCH_PREFLIGHT__: preflight, __AIJ_SWITCH_SETUP__: setup });
      await pickTarget(page, codex ? /Codex/ : /Personal/);
      await expect(page.getByTestId("switch-step-confirm")).toContainText(codex ? "Ready to switch to Codex" : "Ready to switch to Personal");
      const row = page.locator("[data-kind='memory']");
      await expect(row.getByTestId("switch-notes-question")).toHaveText(question);
      await expect(row.getByRole("checkbox")).not.toBeChecked();
      if (state === "notes-conflict") await expect(row.getByTestId("switch-notes-kept")).toContainText("with other words: it stays as it is");
      if (state === "notes-handover") await expect(row.getByTestId("switch-notes-left-out")).toHaveText("deploy.md looks like it holds a key or password, so it's left out.");
      await row.scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(GALLERY, `28-switch/${state}-1280x900-${theme}.png`) });
    });
  }

  // F1: Personal out of room, Codex and Lab with room.
  const RESET = T0 + 26 * 3_600_000;
  const week = (account: string, left: number) => ({
    account,
    weekly: { state: left === 0 ? "exhausted" : "ok", percentage: 100 - left, resets_at_ms: RESET, badge: "measured" },
    five_hour: null,
    forecast: { state: "learning", badge: "learning" },
    renewal: { state: "none", label: "", entered_by_user: false },
  });
  // Each target's words match its tool: Codex is a handover (the 0.2
  // re-render caught it labelled "Same conversation, another account").
  const SAME_TOOL = { provider: "claude-code", badge: "Same conversation, another account · Beta", cross_provider: false, drops: [] as string[] };
  const CODEX = { provider: "codex", badge: "Full story, fresh start · Beta", cross_provider: true, drops: ["Subagents' work", "The task list"] };
  const ROOM_TARGETS = [
    { account_id: "acct-personal", account_label: "Personal", recipe_id: "recipe-personal", left: 0, ...SAME_TOOL },
    { account_id: "acct-codex", account_label: "Codex", recipe_id: "recipe-codex", left: 62, ...CODEX },
    { account_id: "acct-lab", account_label: "Lab", recipe_id: "recipe-lab", left: 88, ...SAME_TOOL },
  ];
  const roomSeams = {
    __AIJ_SWITCH_TARGETS__: ROOM_TARGETS.map(({ left: _left, ...target }) => ({
      ...target,
      validated: false,
      score: null,
      filtered_reason: null,
      top_factors: [],
      factors: [],
      confidence: "Measured",
      tte_min: null,
      suggested: false,
    })),
    __AIJ_QUOTA_DISPLAY__: ROOM_TARGETS.map((target) => week(target.account_id, target.left)),
    __AIJ_SWITCH_PREFLIGHT__: { ...NOTES_ONE_CLICK, target_account: "acct-personal" },
    __AIJ_SWITCH_SETUP__: { from: "Work Max", to: "Personal", already_there: 4, offers: [] },
  };

  test(`28 switch — targets with one out of room — ${theme}`, async ({ page }) => {
    await openSwitchWith(page, theme, roomSeams);
    // 0.3.2: the list shows in Switch account…'s dialog.
    const section = page.getByTestId("continue-dialog");
    const rows = section.locator("button[data-row]");
    await expect(rows.last()).toContainText("Personal");
    await expect(section.getByTestId("target-room").last()).toContainText(/Out of room until .+You can still pick it/);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `28-switch/targets-out-of-room-1280x900-${theme}.png`) });
  });

  test(`28 switch — Switch anyway to an account out of room — ${theme}`, async ({ page }) => {
    await openSwitchWith(page, theme, roomSeams);
    await pickTarget(page, /Personal/);
    await expect(page.getByTestId("switch-summary-room")).toHaveText("Personal is out of room: see above before you switch.");
    await expect(page.getByTestId("switch-confirm")).toHaveText("Switch to Personal anyway");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `28-switch/switch-anyway-1280x900-${theme}.png`) });
  });
}

// AJ-E1904: a task's history with the switch as a line.
const SWITCHED_POOL = "pool-checkout";
const SWITCHED_TASKS = {
  tasks: [
    {
      id: "aj-1a2b",
      pool_id: SWITCHED_POOL,
      kind: "task",
      parent_id: null,
      title: "Cart endpoints return an empty list, not 404",
      status: "in_progress",
      stored_status: null,
      priority: "normal",
      holder: "Planner",
      holder_session_id: "sess-live-1",
      blocked_by: [],
      items: 0,
      items_done: 0,
      written_by: "Planner",
      by_agent: true,
      updated_at_ms: T0 - 4 * 60_000,
      issue_label: null,
    },
  ],
  details: {
    "aj-1a2b": {
      pool_name: "Checkout redesign",
      body: "An empty cart is a normal state for the mobile client: GET /cart returns { items: [] }, never a 404.",
      acceptance: "- GET /cart on an empty cart is 200 with no items\n- the mobile client's contract test passes",
      sessions: [
        { session_id: "sess-done-1", name: "A session that ended", how: "claimed", live: false, at_ms: T0 - 50 * 60_000 },
        { session_id: "sess-live-1", name: "Planner", how: "switched", live: true, at_ms: T0 - 12 * 60_000 },
      ],
      history: [
        { id: 4, at_ms: T0 - 4 * 60_000, who: "Planner", by_agent: true, what: "noted: the empty list ships; the contract test is green" },
        { id: 3, at_ms: T0 - 12 * 60_000, who: "Planner", by_agent: true, what: "continued on Personal (from Work Max)" },
        { id: 2, at_ms: T0 - 50 * 60_000, who: "Planner", by_agent: true, what: "took it" },
        { id: 1, at_ms: T0 - 60 * 60_000, who: "Planner", by_agent: true, what: "added it" },
      ],
    },
  },
  needs: [],
  sessions: { "sess-live-1": ["aj-1a2b"], "sess-done-1": ["aj-1a2b"] },
};

for (const theme of THEMES) {
  test(`95 tasks — a task's history with a switch — ${theme}`, async ({ page }) => {
    await page.clock.setFixedTime(T0);
    await page.addInitScript(
      ({ theme: t, pool, seed }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_POOLS__ = {
          pools: [{ id: pool, name: "Checkout redesign" }],
          members: [{ session_id: "sess-live-1", pool_id: pool, role: "lead" }],
        };
        w.__AIJ_TASKS__ = seed;
        w.__AIJ_AGENT_BRIDGE__ = { asked: true, on: true };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { theme, pool: SWITCHED_POOL, seed: SWITCHED_TASKS },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize(RERENDER_VP);
    await page.goto("/");
    await expect(page.getByTestId("rail")).toBeVisible();
    await groupBy(page, "Pool");
    await openRailGroup(page, "Checkout redesign", page.getByTestId("pool-page"));
    await expect(page.getByTestId("pool-page")).toBeVisible();
    await page.getByTestId("pool-panel-tasks").click();
    await expect(page.getByTestId("task-view")).toBeVisible();
    await expect(page.getByTestId("task-sessions")).toContainText("Planner continued it after a switch");
    const history = page.getByTestId("task-history");
    await expect(history).toContainText("Planner continued on Personal (from Work Max)");
    await history.scrollIntoViewIfNeeded();
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(GALLERY, `95-tasks/history-switch-1280x900-${theme}.png`) });
  });
}

