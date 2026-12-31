/**
 * AJ-E803 — the visual regression gate.
 *
 * A deterministic matrix (mocked bridge, frozen clock, no animation)
 * compared pixel by pixel against approved baselines rendered in the
 * pinned Playwright container — the same image locally
 * (`just visual-baselines`) and in CI — so a diff is the code, not the
 * machine. Thresholds: whole screens ≤ 0.1 % differing pixels; text-
 * bearing chrome (the rail's quick filters, a nav button, a status badge)
 * 0 pixels. A failure leaves expected/actual/diff (the triptych) in
 * `test-results/`, which CI uploads and summarises. Comparisons are soft:
 * a screen that differs doesn't hide the ones after it in its test, so
 * one run leaves the actual of every capture that changed.
 *
 * Run: `just visual-gate` (or `visual-baselines` to approve changes,
 * with a per-screen note in the PR — scripts/check_baseline_notes.py).
 */
import { type Page } from "@playwright/test";
import { expect, GATE_NOW, settle, test } from "./axe-gallery";
import { allStatuses, expectRail, goTo, NARROW_RAIL_PX, openRailList, projectLens, railViewAs, settingsPane, terminalDrawn, openRailSession } from "./fixtures";
import { placesConversations } from "../../src/preview/places";
import { attentionLevel, counted } from "../../src/lib/attention";

/** The instant the harness pins the clock to (axe-gallery.ts). */
const T0 = GATE_NOW;
const THEMES = ["dark", "light"] as const;
const DENSITIES = ["comfortable", "compact"] as const;
const VIEWPORTS = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "1024x680", width: 1024, height: 680 },
] as const;

/** allStatuses with its limit-hit sessions parked, the reset reached. */
const PARKED = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) =>
    session.status === "quota_blocked" ? { ...session, parked: "measured", parked_resets_at_ms: T0 - 60_000 } : session,
  ),
};

const SCREEN = { maxDiffPixelRatio: 0.001, animations: "disabled", caret: "hide" } as const;
const CHROME = { maxDiffPixels: 0, animations: "disabled", caret: "hide" } as const;

/** Nothing new on this Mac: Add account opens at a fresh account. */
const EMPTY_SCAN = { installs: [], probes: [], seeds: [], desktop_apps: [], cancelled: false };

/** First run on a Mac that already has Claude Code: two setups found. */
const FIRST_RUN_SCAN = {
  installs: [
    ["/Users/you/.claude", "vendor-default", "Main", "Active this week"],
    ["/Users/you/Library/Application Support/ClaudeCodeProfiles/work", "manager-tool", "Work", "Dormant 12 d"],
  ].map(([path, origin, purpose, words]) => ({
    harness: "claude-code",
    path,
    origin,
    login: "logged_in",
    bytes: 30_000_000,
    last_used_secs: Math.floor(T0 / 1000) - 86_400,
    managed: false,
    notes: [],
    inference: {
      purpose,
      purpose_confidence: "likely",
      login: "signed-in",
      login_confidence: "found",
      activity: words.startsWith("Active") ? "active" : "dormant",
      activity_confidence: "found",
      activity_words: words,
      keychain_bound: false,
    },
    signals: [origin],
  })),
  probes: [
    { label: "Your standard setup (~/.claude)", health: "ok", detail: "1 found", reason: null },
    { label: "Desktop apps", health: "ok", detail: "Claude", reason: null },
  ],
  seeds: [],
  desktop_apps: ["Claude"],
  cancelled: false,
};

async function open(
  page: Page,
  theme: string,
  density: string,
  vp: { width: number; height: number },
  fixture: unknown = allStatuses,
  options: { firstRun?: boolean; seams?: Record<string, unknown> } = {},
) {
  await page.addInitScript(
    ({ fixture, t, d, selftest, firstRun, seams }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(seams)) w[key] = value;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.density", d);
      if (!firstRun) {
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      }
      // The gate's self-test: a seeded 2 px shift of every button must
      // fail the comparison (AJ-E803 quality gate).
      if (selftest) {
        document.addEventListener("DOMContentLoaded", () => {
          const style = document.createElement("style");
          style.textContent = "button { transform: translateX(2px); }";
          document.head.append(style);
        });
      }
    },
    {
      fixture,
      t: theme,
      d: density,
      selftest: process.env.AIJ_VISUAL_SELFTEST === "1",
      firstRun: options.firstRun ?? false,
      seams: options.seams ?? {},
    },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme as "dark" | "light" });
  await page.setViewportSize({ width: vp.width, height: vp.height });
  await page.goto("/");
  if (!options.firstRun) await expect(page.getByTestId("user-menu-button")).toBeVisible();
  // F20 (0.5.1): a new install opens on the Welcome; Get started opens the wizard.
  else await page.getByTestId("welcome-get-started").click();
  await settle(page);
}

for (const theme of THEMES) {
  for (const density of DENSITIES) {
    for (const vp of VIEWPORTS) {
      const cell = `${theme}-${density}-${vp.name}`;

      test(`rail + home — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`home-${cell}.png`, SCREEN);
        // AJ-E2507: Settings moved into your menu; History is a header nav button.
        await expect.soft(page.getByRole("navigation", { name: "Main" }).getByRole("button", { name: "History", exact: true })).toHaveScreenshot(
          `chrome-nav-button-${cell}.png`,
          CHROME,
        );
        // AJ-E2104: the rail's search and View (F14: below 1100 px they're
        // in the list ⌘B opens).
        if (density !== "minimal") {
          await openRailList(page);
          await settle(page);
          await expect.soft(page.getByTestId("rail-toolbar")).toHaveScreenshot(`chrome-rail-toolbar-${cell}.png`, CHROME);
        }
      });

      // AJ-E1021: Home's lower half — parked, pick up where you left off
      // (Mark reviewed, Show all) and the keyboard line — scrolled into view.
      // D-118 R1: in two columns only the columns scroll, so the feed's
      // column is scrolled to its end (the page itself has no scroll and
      // must stay put: CI run 43857640404 moved both columns up a gap);
      // stacked, the page scrolls as one.
      test(`home scrolled — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, PARKED);
        const home = page.getByTestId("home");
        await expect(home.getByTestId("home-parked")).toBeVisible();
        const columns = (await home.getAttribute("data-layout")) === "columns";
        const scroller = columns ? home.getByTestId("home-main") : page.getByTestId("home-scroll");
        const moved = await scroller.evaluate((node) => {
          node.scrollTop = node.scrollHeight;
          return node.scrollTop;
        });
        expect(moved, "Home's lower half is below the fold, so the scroll moves").toBeGreaterThan(0);
        if (columns) {
          await expect.poll(() => page.getByTestId("home-scroll").evaluate((node) => node.scrollTop)).toBe(0);
        }
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`home-scrolled-${cell}.png`, SCREEN);
      });

      test(`inspector — Instance overview — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await expectRail(page); // F14: below 1100 px the rail folds to its icons
        await openRailSession(page, "sess-4");
        // AJ-E1533: a session's page opens on its body: its terminal, its Overview.
        await expect(page.getByTestId("page-tab-terminal")).toHaveAttribute("aria-selected", "true");
        // The terminal loads on first use (#173): a slow runner shot its
        // empty pane (#175).
        await expect(page.getByTestId("terminal-toolbar")).toBeVisible();
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`inspector-instance-${cell}.png`, SCREEN);
      });

      // AJ-E803 (wider coverage): the views and sheets the D-25 rebuild added or changed,
      // so a regression there fails the gate, not only the gallery.
      test(`inspector — tool view — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await expectRail(page);
        await openRailSession(page, "sess-4");
        // The session names its tool once, in its App chip (the 0.4
        // review, 46): the tool's door is on its App's page.
        await page.getByTestId("session-account-menu").click();
        await page.getByTestId("session-account-open").click();
        await page.getByRole("button", { name: "About Claude Code" }).click();
        // AJ-E3104: the tool's own page, with what's installed read.
        await expect(page.getByTestId("provider-overview")).toBeVisible();
        await expect(page.getByTestId("provider-install")).toContainText(/Version \S+/);
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`inspector-tool-${cell}.png`, SCREEN);
      });

      test(`inspector — account view — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await goTo(page, "Accounts");
        // D-62 (AJ-E3205): an Account's name on its card opens its page
        // (the folder's page was retired, AJ-E3206).
        await page.getByTestId("account-card").filter({ has: page.locator('[data-profile="claude-work"]') }).getByTestId("account-page").click();
        await expect(page.getByTestId("account-page")).toHaveAttribute("data-account-id", /.+/);
        await expect(page.getByTestId("account-overview")).toBeVisible();
        // Its limits lead, read (not "Reading its limits…").
        await expect(page.getByTestId("account-rings")).toBeVisible();
        await expect(page.getByTestId("account-rings-loading")).toHaveCount(0);
        await page.waitForLoadState("networkidle");
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`inspector-account-${cell}.png`, SCREEN);
      });

      test(`inspector — project view — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        // AJ-E2104: projects' headers are the Project lens's (the default
        // groups Open now by place).
        await projectLens(page);
        await openRailList(page); // F14: below 1100 px the list is a ⌘B away
        await expect(page.getByTestId("instance-board")).toBeVisible();
        await page.getByTestId("rail").getByRole("button", { name: /^ai-juggler/ }).first().click();
        // D-54 (AJ-E2805): a project's page opens on its Overview, its four
        // figures first (was its sessions, AJ-E1533).
        await expect(page.getByTestId("page-panel-overview")).toBeVisible();
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`inspector-project-${cell}.png`, SCREEN);
      });

      test(`add account — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, allStatuses, { seams: { __AIJ_SCAN_REPORT__: EMPTY_SCAN } });
        await goTo(page, "Accounts");
        await page.getByTestId("add-account").click();
        // AJ-E1601: with more than one tool found, Add account asks which first.
        const chooser = page.getByRole("dialog", { name: "Add an app: which tool?" });
        await chooser.getByTestId("provider-card").filter({ hasText: "Claude Code" }).getByTestId("provider-choose").click();
        // AJ-E3619: a card chooses; the one primary goes on.
        await chooser.getByTestId("provider-continue").click();
        await expect(page.getByTestId("first-run-fresh-name")).toHaveValue(/^Claude Code/);
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`add-account-${cell}.png`, SCREEN);
      });

      test(`limit dialog — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        // The limit row's own button: "Switch account…" (the 0.4
        // review, 69) also names an asking session's second choice.
        await page.getByTestId("home-need-limit").first().getByRole("button", { name: /^Switch account/ }).click();
        const dialog = page.getByTestId("limit-dialog");
        await expect(dialog).toBeVisible();
        await expect(dialog.getByRole("button", { name: /^Continue (on|in) / })).toBeVisible();
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`limit-dialog-${cell}.png`, SCREEN);
      });

      test(`new session — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await page.getByRole("banner").getByRole("button", { name: "New session", exact: true }).click();
        await expect(page.getByTestId("new-session-sheet")).toBeVisible();
        await page.waitForLoadState("networkidle");
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`new-session-${cell}.png`, SCREEN);
      });

      test(`first run — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, { accounts: [], profiles: [], sessions: [], projects: [] }, {
          firstRun: true,
          seams: { __AIJ_SCAN_REPORT__: FIRST_RUN_SCAN },
        });
        await expect(page.getByTestId("first-run-found")).toBeVisible();
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`first-run-${cell}.png`, SCREEN);
      });

      test(`legend — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        // F14: the folded rail has no footer; Home's own ? opens the same legend.
        const wide = vp.width >= NARROW_RAIL_PX && density !== "minimal";
        await (wide ? page.getByTestId("rail") : page.getByTestId("home")).getByRole("button", { name: "Indicator legend" }).click();
        const legend = page.getByTestId("indicator-legend").first();
        await expect(legend).toBeVisible();
        await settle(page);
        await expect.soft(legend).toHaveScreenshot(`chrome-legend-${cell}.png`, SCREEN);
      });

      // AJ-E1503: the one toast (a held Stop), the quit sheet, and the
      // loading placeholders (rail, Home, Accounts).
      test(`toast — held stop — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, allStatuses, { seams: { __AIJ_TOAST_PAUSED__: true } });
        await expectRail(page);
        await page.locator('[data-instance-id="sess-2"]').first().click();
        await terminalDrawn(page);
        await page.getByTestId("inspector-stop").click();
        await expect(page.getByTestId("stop-undo")).toContainText("Undo (5s)");
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`toast-stop-${cell}.png`, SCREEN);
      });

      test(`quit sheet — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await page.evaluate(() =>
          window.dispatchEvent(new CustomEvent("aij:quit-requested", { detail: { live: 3, end_on_quit: 3, keep_running: 0 } })),
        );
        await expect(page.getByTestId("quit-sheet")).toBeVisible();
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`quit-sheet-${cell}.png`, SCREEN);
      });

      test(`loading placeholders — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, allStatuses, { seams: { __AIJ_LOAD_HANG__: true } });
        await expect(page.getByTestId("home-loading")).toBeVisible();
        // 0.5.4: the frame after 3 s, "Still loading Home…" over the shape, every
        // time; settling alone caught either side of the 3 s line by how
        // fast the container ran. (Accounts' read errs at 12 s: well after.)
        const slow = (shape: string) => page.getByTestId("loading-state").filter({ has: page.getByTestId(shape) }).getByTestId("loading-slow");
        await expect(slow("home-loading")).toHaveText("Still loading Home…");
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`loading-home-${cell}.png`, SCREEN);
        await goTo(page, "Accounts");
        await expect(page.getByTestId("placeholder-card")).toBeVisible();
        await expect(slow("profiles-loading")).toHaveText("Still loading your accounts…");
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`loading-accounts-${cell}.png`, SCREEN);
      });

      // AJ-E1524: the welcome Home for a new install (no accounts).
      test(`welcome — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp, { accounts: [], profiles: [], sessions: [], projects: [] });
        await expect(page.getByTestId("welcome-found")).not.toContainText("Looking");
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`welcome-${cell}.png`, SCREEN);
      });

      // AJ-E1505: Settings › Sessions, the Terminal disclosure open.
      test(`settings sessions — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await goTo(page, "Settings");
        await settingsPane(page, "Sessions");
        await page.getByTestId("settings-terminal-toggle").click();
        await expect(page.getByLabel("Scrollback")).toBeVisible();
        // 0.5.2 G5: the open pane is taller than the window, and an
        // element's capture shows only what its scroller shows (the rest
        // came out as an empty band, rows cut mid-line): the window grows
        // to hold the whole pane first (its width, so its layout, kept).
        const pane = page.getByTestId("settings-sessions");
        const tall = await pane.evaluate((card) => card.getBoundingClientRect().height);
        await page.setViewportSize({ width: vp.width, height: Math.max(vp.height, Math.ceil(tall) + 400) });
        await pane.evaluate((card) => card.scrollIntoView({ block: "start" }));
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(pane).toHaveScreenshot(`settings-sessions-${cell}.png`, SCREEN);
      });

      // AJ-E1504: the ? sheet and the folded inspector.
      test(`shortcut sheet — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await page.keyboard.press("Shift+Slash");
        await expect(page.getByTestId("shortcut-sheet")).toBeVisible();
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`shortcut-sheet-${cell}.png`, SCREEN);
      });

      test(`inspector folded — ${cell}`, async ({ page }) => {
        await open(page, theme, density, vp);
        await expectRail(page);
        await page.locator('[data-instance-id="sess-2"]').first().click();
        await terminalDrawn(page);
        await page.keyboard.press("Meta+Shift+I");
        await expect(page.getByTestId("right-inspector")).toHaveAttribute("data-folded", "true");
        // Folding lays the terminal out again: the shot waits for it again.
        await expect(page.getByTestId("terminal-toolbar")).toBeVisible();
        await terminalDrawn(page);
        await page.mouse.move(0, 0);
        await settle(page);
        await expect.soft(page).toHaveScreenshot(`inspector-folded-${cell}.png`, SCREEN);
      });

      // D-25 amendment (AJ-E1021): Triage and Overview folded into Home.
      // AJ-E1528: This Mac, the page.
      // AJ-E2404: Processes took Cleanup's place.
      for (const screen of ["History", "Accounts", "Usage", "Fleet", "Processes", "Settings", "This Mac"] as const) {
        test(`${screen.toLowerCase()} — ${cell}`, async ({ page }) => {
          await open(page, theme, density, vp);
          await goTo(page, screen); // D-25: some screens sit under More
          await page.waitForLoadState("networkidle");
          // Screens past Home load on first use (lib/lazy): the shot raced
          // the screen's code and caught a blank page on most runs.
          await expect(page.getByRole("main")).toHaveText(/\S/);
          // Settings' nav shows before its pane (loaded on use): the shot
          // caught an empty pane on some runs (0.3.4).
          if (screen === "Settings") await expect(page.getByTestId("settings-pane-general")).toBeVisible();
          await page.waitForLoadState("networkidle");
          await page.mouse.move(0, 0);
          await settle(page);
          await expect.soft(page).toHaveScreenshot(`${screen.toLowerCase().replace(" ", "-")}-${cell}.png`, SCREEN);
        });
      }
    }
  }
}

// A session that ended at its limit is no need, so Home has no row for it;
// a notice's Continue elsewhere still opens its limit dialog, which says
// it is paused and that Wait parks it (the open one's wording is above).
const LIMIT_ENDED = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) =>
    session.status === "quota_blocked" && session.attention ? { ...session, attention: { ...session.attention, rule: "quota_exit" } } : session,
  ),
};
test("limit dialog — ended at its limit — dark-comfortable-1280x800", async ({ page }) => {
  await open(page, "dark", "comfortable", VIEWPORTS[0], LIMIT_ENDED);
  const ended = LIMIT_ENDED.sessions.find((session) => session.status === "quota_blocked");
  await page.evaluate((sessionId) => window.dispatchEvent(new CustomEvent("aij:limit", { detail: { sessionId } })), ended?.id);
  const dialog = page.getByTestId("limit-dialog");
  await expect(dialog).toContainText("The session is paused where it stopped");
  await expect(dialog).toContainText("Parks the session");
  await expect(dialog.getByRole("button", { name: /^Continue (on|in) / })).toBeVisible();
  await page.mouse.move(0, 0);
  await settle(page);
  await expect.soft(page).toHaveScreenshot("limit-dialog-ended-dark-comfortable-1280x800.png", SCREEN);
});

// AJ-E1501: the account card's menu and the remove sheet (a copy: keep
// its folder or send it to the Trash), at the main size in each theme.
const MANAGE = {
  ...allStatuses,
  accounts: [
    ...allStatuses.accounts,
    { id: "claude-max", provider: "claude-code", label: "acme-max", plan: "max-5x", login_state: "logged_in", in_place: false, import_source_path: "/Users/you/Library/Application Support/ClaudeCodeProfiles/max" },
  ],
};
for (const theme of THEMES) {
  const cell = `${theme}-comfortable-1280x800`;
  test(`account menu — ${cell}`, async ({ page }) => {
    await open(page, theme, "comfortable", VIEWPORTS[0], MANAGE);
    await goTo(page, "Accounts");
    await page.getByRole("button", { name: "App actions for Claude Code CLI · acme-max", exact: true }).click();
    await expect(page.getByRole("menu", { name: "Actions for acme-max" })).toBeVisible();
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(page).toHaveScreenshot(`account-menu-${cell}.png`, SCREEN);
  });

  test(`remove account — a copy — ${cell}`, async ({ page }) => {
    await open(page, theme, "comfortable", VIEWPORTS[0], MANAGE);
    await goTo(page, "Accounts");
    await page.getByRole("button", { name: "App actions for Claude Code CLI · acme-max", exact: true }).click();
    await page.getByRole("menuitem", { name: "Remove…" }).click();
    await expect(page.getByTestId("remove-account")).toHaveAttribute("data-kind", "copy");
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(page).toHaveScreenshot(`remove-account-copy-${cell}.png`, SCREEN);
  });
}

// AJ-E1502: a named, pinned session stays under its App (D-100: after the open rows), a pinned project's
// group leads the rail; a project's row menu. AJ-E2104: by place (the
// default), the pinned session stays under its place once ended, first
// and marked; in the Project lens, the pinned project still leads.
const PINNED = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) =>
    session.id === "sess-6" ? { ...session, label: "the login fix", pinned: true } : session,
  ),
  projects: allStatuses.projects.map((project) => (project.id === "proj-2" ? { ...project, pinned: true } : project)),
};
for (const theme of THEMES) {
  const cell = `${theme}-comfortable-1280x800`;
  test(`rail with pins — ${cell}`, async ({ page }) => {
    await open(page, theme, "comfortable", VIEWPORTS[0], PINNED);
    const rail = page.getByTestId("rail");
    const pinned = rail.locator('[data-instance-id="sess-6"]');
    await expect(pinned).toContainText("the login fix");
    // A row is two layers (its page's button, and the visible line over
    // it): the mark is on the line, the row's other child.
    await expect(rail.locator("[data-rail-row]").filter({ has: page.locator('[data-instance-id="sess-6"]') }).getByTestId("pin-mark")).toBeVisible();
    await expect(pinned).toHaveAccessibleName(/^Ended, the login fix, pinned, /);
    // Under its App in Open now (D-62: AI Juggler's sessions are their CLI
    // app's), not folded away; D-100: a pin never means open, so the ended
    // row follows its App's open rows, before the next App's header.
    const place = await page.getByTestId("place-board").evaluate((board) => {
      const lines = [...board.querySelectorAll<HTMLElement>('[data-testid="place-header"], [data-rail-item]')];
      const row = lines.findIndex((line) => line.dataset.instanceId === "sess-6");
      const header = lines.map((line) => line.dataset.testid).lastIndexOf("place-header", row);
      const next = lines[row + 1];
      return header >= 0 && row - header > 1 && (next === undefined || next.dataset.testid === "place-header") ? "after its open rows" : null;
    });
    expect(place, "the pinned ended session sits under its App, after the open rows").toBe("after its open rows");
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(rail).toHaveScreenshot(`rail-pins-${cell}.png`, SCREEN);

    await projectLens(page);
    await expect(rail.getByTestId("rail-project").first()).toContainText("storefront");
    await expect(rail.getByTestId("rail-project").first().getByTestId("pin-mark")).toBeVisible();
    await expect(rail.locator('[data-instance-id="sess-6"]')).toContainText("the login fix");
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(rail).toHaveScreenshot(`rail-pins-project-${cell}.png`, SCREEN);
  });

  test(`project menu — ${cell}`, async ({ page }) => {
    await open(page, theme, "comfortable", VIEWPORTS[0], PINNED);
    await projectLens(page); // AJ-E2104: a project's row is the Project lens's
    // The rail's Needs you fills in from the backend's count after the
    // first paint (F2): a menu opened before then stays where its row was
    // (the 0.2.0 re-render drew it in two places on two runs).
    await expect(page.getByTestId("rail-needs-you")).toHaveText(/Needs you\s*5/);
    await page.getByRole("button", { name: "Project actions for ai-juggler" }).click();
    await expect(page.getByRole("menu", { name: "Actions for ai-juggler" })).toBeVisible();
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(page).toHaveScreenshot(`project-menu-${cell}.png`, SCREEN);
  });
}

// D-47: Open now in Your order, the default: a pinned row (one another
// app runs, pinned in AI Juggler's own record) leads its place; one that
// asks stays in its place, amber, and is in Needs you too; a row's handle
// and pin on hover; the order menu open.
const ORDER = {
  ...allStatuses,
  sessions: allStatuses.sessions.filter((session) => session.id === "sess-2" || session.id === "sess-3"),
  conversations: placesConversations(T0),
};
// D-117 (AJ-E3602): Needs you's head counts L2 and L3 only, worked out
// from the fixture by attentionLevel(): sess-3 and outside-3/-9 ask (L2);
// outside-5's "Done, review it" is a note (L1), listed under To review.
// (A session's need as needOfAttention() reads it; an open conversation's
// from its state, as conversationItem() does.)
const SESSION_NEED: Record<string, string> = { waiting_user: "asks", stuck: "stuck", quota_blocked: "limit", failed: "failed" };
const TALK_NEED: Record<string, string> = { asks_you: "asks", done_review: "review" };
const ORDER_NEEDS = [
  ...ORDER.sessions.map((session) => ({ key: `s:${session.id}`, need: SESSION_NEED[session.needs_attention ?? session.status] })),
  ...ORDER.conversations.filter((talk) => talk.live).map((talk) => ({ key: `c:${talk.account_id}/${talk.id}`, need: TALK_NEED[talk.state] })),
].filter((entry) => entry.need !== undefined);
const ORDER_COUNTED = ORDER_NEEDS.filter((entry) => counted(attentionLevel({ need: entry.need }))).length;
const ORDER_NOTES = ORDER_NEEDS.filter((entry) => !counted(attentionLevel({ need: entry.need }))).map((entry) => entry.key);
const ORDER_SEAMS = { __AIJ_APP_SETTINGS__: { rail_order: JSON.stringify({ mode: "yours", pins: ["c:claude-personal/outside-5"] }) } };
for (const theme of THEMES) {
  const cell = `${theme}-comfortable-1280x800`;
  test(`rail order — ${cell}`, async ({ page }) => {
    await open(page, theme, "comfortable", VIEWPORTS[0], ORDER, { seams: ORDER_SEAMS });
    const rail = page.getByTestId("rail");
    await expect(rail.getByTestId("rail-order-button")).toHaveText("Your order");
    const personal = rail.locator('[data-order-group="app|claude-app|Personal"][data-order-row]');
    await expect(personal.first()).toHaveAttribute("data-order-row", "c:claude-personal/outside-5");
    await expect(personal.first().getByTestId("pin-mark")).toBeVisible();
    const asks = rail.locator('[data-order-row="c:claude-work/outside-3"]');
    await expect(asks.getByTestId("state-word")).toHaveText("Asks you");
    expect(ORDER_NOTES, "the fixture's one note (L1), uncounted").toEqual(["c:claude-personal/outside-5"]);
    await expect(rail.getByTestId("rail-needs-you")).toHaveText(new RegExp(`^Needs you\\s*${ORDER_COUNTED}$`));
    await page.mouse.move(0, 0);
    await settle(page);
    await expect.soft(rail).toHaveScreenshot(`rail-order-${cell}.png`, SCREEN);

    const row = rail.locator('[data-order-row="c:claude-work/outside-1"]');
    await row.hover();
    await expect(row.getByTestId("row-tools")).toHaveCSS("opacity", "1");
    await expect(row.getByTestId("order-grip")).toBeVisible();
    await expect(row.getByTestId("row-pin")).toBeVisible();
    await settle(page);
    await expect.soft(rail).toHaveScreenshot(`rail-order-hover-${cell}.png`, SCREEN);

    await rail.getByTestId("rail-order-button").click();
    const menu = page.getByRole("menu", { name: "Order of Open now" });
    await expect(menu.getByRole("menuitemradio")).toHaveCount(3);
    await expect(menu.getByRole("menuitemradio", { checked: true })).toContainText("Your order");
    await settle(page);
    await expect.soft(page).toHaveScreenshot(`rail-order-menu-${cell}.png`, SCREEN);
  });
}

// WCAG 1.4.1: a state shown by colour must also say it in words and in
// its accessible name — a colour-only change fails even when its pixel
// diff is small. The fixture holds a session in every status (the ended
// ones ended today); with ended and quiet ones shown, every session is a
// row, so every state word and every Needs you mark the rail draws is
// checked, in AJ-E2104's words.
const TODAY = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session, n) =>
    ["finished", "stopped", "failed", "handed_over"].includes(session.status) ? { ...session, last_activity_ms: T0 - (n + 1) * 60_000 } : session,
  ),
};
test("status is never colour-only", async ({ page }) => {
  await open(page, "dark", "comfortable", VIEWPORTS[0], TODAY);
  await railViewAs(page, { group: "place", show: { ended: true, quiet: true } });
  const rail = page.getByTestId("rail");
  await expect(rail.getByTestId("place-board")).toBeVisible();
  const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  // Open now and Ended today: a dot in the state's colour, its word beside
  // it in words (E21's vocabulary, or why it needs you: needWord, AJ-E2104
  // Req.3), the row's name leading with that word.
  const vocabulary = /^(Asks you|Probably asks you|Working|Idle|Done, review it|Ended|Limit reached|Stopped with an error|Probably stuck)$/;
  // Every session drawn first: the rail's Needs you fills in from the
  // backend's one count (F2) after the first paint, and a row list read
  // before that changes under the checks below.
  const twice = new Set(["waiting_user", "stuck", "quota_blocked"]);
  for (const session of TODAY.sessions) {
    await expect(rail.locator(`[data-instance-id="${session.id}"]`), `${session.id} (${session.status}) is drawn`).toHaveCount(twice.has(session.status) ? 2 : 1);
  }
  const drawn = new Set<string>();
  // AJ-E1557: an idle or ended row leads with no mark, so every row is
  // read by its state's word, and the marks drawn are counted beside it.
  const lines = await rail.locator("[data-rail-row]").filter({ has: page.getByTestId("state-word") }).all();
  // A row is its button (its name) under the line it draws (the mark and
  // the words), in one [data-rail-row].
  for (const line of lines) {
    const row = line.locator("[data-rail-item]");
    const id = (await row.getAttribute("data-rail-item")) ?? "a row";
    // Read together until they agree (as in the Project lens below).
    await expect(async () => {
      const word = (await line.getByTestId("state-word").innerText()).trim();
      expect(word, `${id}: its state in words`).toMatch(vocabulary);
      await expect(row, `${id}: its name says its state`).toHaveAccessibleName(new RegExp(`^${escape(word)}, `), { timeout: 1_000 });
    }).toPass({ timeout: 10_000 });
    const dot = line.locator("[data-state-dot]");
    // A need's mark is its level's (an ended row that failed draws L3's ✕).
    if (await dot.count()) drawn.add((await dot.first().getAttribute("data-level")) ? `level ${await dot.first().getAttribute("data-level")}` : (await dot.first().getAttribute("data-state-dot"))!);
    else drawn.add(`${await line.getAttribute("data-state")}, no mark`);
  }
  // Needs you: why, in its level's colour and in words, and first in the
  // row's name. D-117: a level's glyph (L3's ✕, a guess's ring) is drawn
  // but decoration: the visible word is read without it, and the name
  // never holds it (tests/visual/a11y-glyph-names.spec.ts sweeps them all).
  const needs = await rail.getByTestId("need-word").all();
  for (const mark of needs) {
    const row = mark.locator("xpath=ancestor::*[@data-rail-row][1]").locator("[data-rail-item]");
    const word = (
      await mark.evaluate((el) => {
        const words = el.cloneNode(true) as HTMLElement;
        for (const hidden of words.querySelectorAll("[aria-hidden='true']")) hidden.remove();
        return words.textContent ?? "";
      })
    ).trim();
    const id = (await row.getAttribute("data-rail-item")) ?? "a row";
    expect.soft(word, `${id}: why it needs you, in words`).not.toBe("");
    expect.soft(word, `${id}: its word, not a glyph`).not.toMatch(/[✕⚠○●◐✓]/u);
    await expect.soft(row, `${id}: its name says why`).toHaveAccessibleName(new RegExp(`^${escape(word)}, `));
    await expect.soft(row, `${id}: never a glyph in its name`).not.toHaveAccessibleName(/[✕⚠○●◐✓]/u);
  }
  // Not vacuous: every session in the fixture is a row (above; D-47: one
  // that needs you and is still open is in Needs you and in its place, so
  // it's drawn twice), and every row is one of those checked (a state's
  // word or a Needs you mark); working is drawn with its dot, and an ended
  // row with none (AJ-E1557: no bullet before a session).
  expect(await rail.locator("[data-rail-item]").count(), "every row shows its state").toBe(lines.length + needs.length);
  expect(needs.length, "Needs you rows").toBeGreaterThan(0);
  expect([...drawn].sort(), "states drawn").toEqual(expect.arrayContaining(["ended, no mark", "working"]));
  expect([...drawn], "no idle or ended mark").not.toEqual(expect.arrayContaining(["ended"]));
  expect([...drawn], "no idle or ended mark").not.toEqual(expect.arrayContaining(["idle"]));

  // The Project lens says it the same way (AJ-E2104 Req.3; D-117: the App
  // lens's state marks, no per-state glyph): every state mark has its word
  // beside it and in its row's name.
  await projectLens(page);
  // Its rows read once they are placed: the board holds its place until
  // Needs you is known (D-103.6), and a row that needs you is in Needs you,
  // not under its project (AJ-E2103) — the same rows the App lens's Needs
  // you held. Read before then, a row left under the loop (CI run
  // 43857640404).
  await expect(rail.getByRole("status", { name: "Loading sessions" })).toHaveCount(0);
  await expect(rail.getByTestId("rail-needs-you").locator("[data-rail-item]"), "Needs you, placed").toHaveCount(needs.length);
  await expect(rail.locator("[data-state-glyph]")).toHaveCount(0);
  const glyphs = await rail.locator("button[data-instance-id] [data-state-dot]").all();
  expect(glyphs.length, "the Project lens's rows").toBeGreaterThan(0);
  for (const glyph of glyphs) {
    const row = glyph.locator("xpath=ancestor::button[1]");
    const id = (await row.getAttribute("data-instance-id")) ?? "a row";
    // Word and name read together until they agree: a state that changes
    // between the two reads (the fixture's Needs you filling in) isn't a
    // row that says two things (the 0.4 preflight's flake).
    await expect(async () => {
      const word = (await row.locator('[data-testid="rail-state-word"], [data-testid="rail-parked"]').innerText()).trim();
      expect(word, `${id}: its state in words`).not.toBe("");
      await expect(row, `${id}: its name says its state`).toHaveAccessibleName(new RegExp(escape(word)), { timeout: 1_000 });
    }).toPass({ timeout: 10_000 });
  }
  await expect(rail, "one vocabulary: no old state words").not.toContainText(/Running|Starting|Waiting for you|Looks stuck|Hit its limit|Handed over/);
});
