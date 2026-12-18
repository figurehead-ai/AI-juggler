/**
 * D-117 screen passes (E36): the before-and-after captures for the review
 * page, one repeatable run per stage. AJ-E3606 (Tasks) and AJ-E3608
 * (Usage) set the template; a later screen task (the session pages,
 * AJ-E3611; History, This Mac, Settings, First run, the Floor…) adds its
 * scenes to SCENES.
 *
 * Off unless asked, so a gallery or gate run never rewrites evidence:
 *
 *   AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3606 AIJ_PW_PORT=4391 \
 *     pnpm --dir ui exec playwright test calm-captures
 *
 * (run once on the tree before the calm pass, `before`, and once after,
 * `after`). Each scene is captured in both themes at its sizes, as a JPEG
 * (gallery fixtures only, never a real setup), into
 * `docs/qa/evidence/<task>/captures/<scene>-<width>-<theme>-<stage>.jpg`.
 * Never a baseline and never the gallery: the coordinator retakes those
 * in the Docker gate. Open each one by eye before writing its note.
 */
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { settle } from "./axe-gallery";
// AJ-E3614 (sheets, dialogs and toasts).
import { SHEET_SCENES } from "./fixtures/sheets-calm";
// AJ-E3613 (first run).
import { FIRST_RUN_SCENES } from "./fixtures/first-run-calm";
// AJ-E3605 (Pools).
import { POOL_SCENES } from "./fixtures/pools-calm";
// AJ-E3609 and AJ-E3610 (History; This Mac, Processes and your Macs).
import { openHistory, openMacs, openProcesses, openThisMac } from "./fixtures/calm-screens";
// AJ-E3604 (Projects and a project's page).
import { openProjectPage, openProjects } from "./fixtures/calm-screens";
import { NARROW, openAccountPage, openAccounts, openAppPage, openSession, openSettingsPane, openTasks, openUsage, SETTINGS_PANES, WIDE, type Size, type Theme } from "./fixtures/calm-screens";
import { gateTime } from "./gate-time";

const STAGE = process.env.AIJ_CALM_CAPTURE;
const ONLY = process.env.AIJ_CALM_TASK;

interface Scene {
  task: string;
  name: string;
  sizes: Size[];
  /** The whole page (the window made as tall as its content). */
  full?: boolean;
  open: (page: Page, theme: Theme, size: Size) => Promise<void>;
}

const SCENES: Scene[] = [
  // AJ-E3606 — Tasks.
  {
    task: "AJ-E3606",
    name: "tasks-board",
    sizes: [WIDE, NARROW],
    open: async (page, theme, size) => {
      await openTasks(page, theme, size);
      await expect(page.getByTestId("tasks-column-ready").getByTestId("task-card")).toHaveCount(3);
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-open-review",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openTasks(page, theme, size);
      await page.getByTestId("tasks-column-in_review").getByTestId("task-card-open").filter({ hasText: "Checkout copy pass" }).click();
      await expect(page.getByTestId("tasks-open").getByTestId("task-view")).toBeVisible();
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-open-blocked",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openTasks(page, theme, size);
      await page.getByTestId("tasks-column-blocked").getByTestId("task-card-open").first().click();
      await expect(page.getByTestId("tasks-open").getByTestId("task-view")).toBeVisible();
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-plan",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openTasks(page, theme, size, { "aij.tasks.view": "plan" });
      await expect(page.getByTestId("tasks-plan")).toBeVisible();
      // Every fold open but one (a chevron each way), the pointer on a fold.
      const folds = page.getByTestId("tree-fold");
      await expect(folds.first()).toBeVisible();
      for (const name of ["Unfold Totals", "Unfold Copy"]) {
        const fold = page.getByRole("button", { name, exact: true });
        if ((await fold.count()) > 0) await fold.first().click();
      }
      // The top of the plan in view (a hover lower down scrolls it away).
      await page.getByRole("button", { name: "Fold Checkout v2", exact: true }).first().hover();
    },
  },
  // AJ-E3608 — Usage.
  {
    task: "AJ-E3608",
    name: "usage-busy",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openUsage(page, theme, size);
    },
  },
  {
    task: "AJ-E3608",
    name: "usage-quiet",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      // A quiet stretch: the last 24 hours of a Friday afternoon.
      await openUsage(page, theme, size, "24 h");
    },
  },
  {
    task: "AJ-E3608",
    name: "usage-wasted",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openUsage(page, theme, size);
      const open = page.getByTestId("usage-wasted-open");
      if ((await open.count()) === 0) return;
      await open.click();
      await expect(page.getByTestId("usage-wasted-row").first()).toBeVisible();
    },
  },
  {
    task: "AJ-E3608",
    name: "usage-review",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openUsage(page, theme, size);
      await page.getByTestId("usage-review-open").click();
      await expect(page.getByTestId("review-cost")).toBeVisible();
    },
  },
  // AJ-E3611 — a session's pages: working, asking (one of AI Juggler's and
  // one another app runs), ended, stopped with an error; its Usage,
  // Processes and the Subagents tab unfolded.
  {
    task: "AJ-E3611",
    name: "session-working",
    sizes: [WIDE, NARROW],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { instance: "sess-2" });
      await expect(page.getByTestId("own-session-overview")).toBeVisible();
      await expect(page.locator(".xterm-rows")).toContainText("Ask anything");
    },
  },
  {
    task: "AJ-E3611",
    name: "session-asking",
    sizes: [WIDE, NARROW],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { conversation: "Fix the flaky checkout test" });
      await expect(page.getByTestId("last-messages-question")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-own-asking",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { instance: "sess-3" });
      await expect(page.getByTestId("session-state-chip")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-crashed",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { instance: "sess-8" });
      await expect(page.getByTestId("session-state-chip")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-ended",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { ended: "Add retries to the sync job" });
      await expect(page.getByTestId("session-state-chip")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-usage",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { conversation: "Fix the flaky checkout test" }, "Usage");
      await expect(page.getByTestId("session-usage-turns")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-processes",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { instance: "sess-2" }, "Processes");
      await expect(page.getByRole("tabpanel")).toBeVisible();
    },
  },
  {
    task: "AJ-E3611",
    name: "session-subagents",
    sizes: [WIDE, NARROW],
    open: async (page, theme, size) => {
      await openSession(page, theme, size, { instance: "sess-2" }, "Subagents");
      await page.getByRole("radio", { name: "All" }).click();
      await expect(page.getByTestId("subagent-group").first()).toBeVisible();
    },
  },
  // AJ-E3607 — Accounts, an Account's page, an App's page.
  {
    task: "AJ-E3607",
    name: "accounts-busy",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openAccounts(page, theme, size, "busy");
    },
  },
  {
    task: "AJ-E3607",
    name: "accounts-quiet",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openAccounts(page, theme, size, "quiet");
    },
  },
  {
    task: "AJ-E3607",
    name: "accounts-apps",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openAccounts(page, theme, size, "busy", "apps");
    },
  },
  {
    task: "AJ-E3607",
    name: "account-out",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openAccountPage(page, theme, size, "Claude Pro", "busy");
    },
  },
  {
    task: "AJ-E3607",
    name: "account-low",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openAccountPage(page, theme, size, "Codex Pro", "busy");
    },
  },
  {
    task: "AJ-E3607",
    name: "account-healthy",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openAccountPage(page, theme, size, "Claude Max 20x", "busy");
    },
  },
  {
    task: "AJ-E3607",
    name: "app-desktop",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openAppPage(page, theme, size, "Claude app · Work Max");
    },
  },
  {
    task: "AJ-E3607",
    name: "app-cli",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openAppPage(page, theme, size, "Claude Code CLI · Work Max");
      await expect(page.getByTestId("account-limits")).toBeVisible();
    },
  },
  {
    // The runway meter is shared: Usage's runway cards (AJ-E3608 left
    // them to this task; its before is AJ-E3608's usage-busy after).
    task: "AJ-E3607",
    name: "usage-runway",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openUsage(page, theme, size);
      await page.getByTestId("usage-runway").scrollIntoViewIfNeeded();
      await page.getByTestId("usage-runway").evaluate((section) => section.scrollIntoView({ block: "start" }));
    },
  },
  // AJ-E3612 — Settings: every pane as the whole page at 1280, and at 1024
  // (the narrowest window); and a search that dims the panes it misses.
  ...SETTINGS_PANES.map(
    (pane): Scene => ({
      task: "AJ-E3612",
      name: `settings-${pane.toLowerCase().replace(/ /g, "-")}`,
      sizes: [WIDE, NARROW],
      full: true,
      open: async (page, theme, size) => {
        await openSettingsPane(page, theme, size, pane);
      },
    }),
  ),
  {
    task: "AJ-E3612",
    name: "settings-search",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openSettingsPane(page, theme, size, "General");
      await page.getByRole("combobox", { name: "Search settings" }).fill("keep alive");
      await expect(page.getByTestId("settings-search-results")).toBeVisible();
    },
  },
  // AJ-E3614 — every sheet and dialog N1 opens, the palette, the banners
  // and the toasts.
  ...SHEET_SCENES.map((scene): Scene => ({ task: "AJ-E3614", name: scene.name, sizes: scene.sizes, open: scene.open })),
  // AJ-E3609 — History: the Ended list over two days (a crash among the
  // ended), a search that matched a transcript's words, the Archived list.
  {
    task: "AJ-E3609",
    name: "history-ended",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openHistory(page, theme, size);
    },
  },
  {
    task: "AJ-E3609",
    name: "history-search",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openHistory(page, theme, size);
      await page.getByTestId("history-search").fill("retries");
      await expect(page.getByTestId("history-scope")).toBeVisible();
      await expect(page.getByTestId("page-sessions")).toHaveAttribute("data-read", "read");
    },
  },
  {
    task: "AJ-E3609",
    name: "history-archived",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openHistory(page, theme, size, "archived");
    },
  },
  // AJ-E3610 — This Mac calm, warning and critical; its Processes; the
  // Processes page; your Macs.
  {
    task: "AJ-E3610",
    name: "this-mac-calm",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openThisMac(page, theme, size, "calm");
    },
  },
  {
    task: "AJ-E3610",
    name: "this-mac-warning",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openThisMac(page, theme, size, "warning");
    },
  },
  {
    task: "AJ-E3610",
    name: "this-mac-critical",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openThisMac(page, theme, size, "critical");
    },
  },
  {
    task: "AJ-E3610",
    name: "this-mac-processes",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openThisMac(page, theme, size, "warning", "processes");
      await expect(page.getByTestId("process-views")).toBeVisible();
    },
  },
  {
    task: "AJ-E3610",
    name: "processes",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openProcesses(page, theme, size);
    },
  },
  {
    task: "AJ-E3610",
    name: "processes-attention",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openProcesses(page, theme, size);
      await page.getByTestId("process-view-attention").click();
      await expect(page.getByTestId("process-view-attention")).toHaveAttribute("aria-selected", "true");
    },
  },
  {
    task: "AJ-E3610",
    name: "macs",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openMacs(page, theme, size, "paired");
    },
  },
  {
    task: "AJ-E3610",
    name: "macs-none",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openMacs(page, theme, size, "none");
    },
  },
  // AJ-E3604 — Projects (twelve projects: a typical day with one stuck
  // session, a busy one) and a project's page (its Overview, busy and
  // typical; its Sessions; its Apps).
  {
    task: "AJ-E3604",
    name: "projects-typical",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openProjects(page, theme, size, "typical");
    },
  },
  {
    task: "AJ-E3604",
    name: "projects-busy",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openProjects(page, theme, size, "busy");
    },
  },
  {
    task: "AJ-E3604",
    name: "project-busy",
    sizes: [WIDE, NARROW],
    full: true,
    open: async (page, theme, size) => {
      await openProjectPage(page, theme, size, "ai-juggler", "busy");
      await expect(page.getByTestId("project-checkout")).toBeVisible();
    },
  },
  {
    task: "AJ-E3604",
    name: "project-typical",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await openProjectPage(page, theme, size, "billing-api", "typical");
    },
  },
  {
    task: "AJ-E3604",
    name: "project-sessions",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openProjectPage(page, theme, size, "ai-juggler", "busy", "sessions");
      await expect(page.getByTestId("page-panel-sessions").getByTestId("page-session-row").first()).toBeVisible();
    },
  },
  {
    task: "AJ-E3604",
    name: "project-apps",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await openProjectPage(page, theme, size, "ai-juggler", "busy", "apps");
      await expect(page.getByTestId("project-apps-tab")).toBeVisible();
    },
  },
  // AJ-E3613 — first run: the Welcome, every setup step, Add an app.
  ...FIRST_RUN_SCENES.map((scene): Scene => ({ task: "AJ-E3613", name: `first-run-${scene.name}`, sizes: scene.sizes, full: scene.full, open: scene.open })),
  // AJ-E3605 — Pools: the screen, a pool's canvas and inspector, the List view, setting up, the wizard.
  ...POOL_SCENES.map((scene): Scene => ({ task: "AJ-E3605", name: scene.name, sizes: scene.sizes, full: scene.full, open: scene.open })),
];

async function shoot(page: Page, path: string, full: boolean): Promise<void> {
  await settle(page);
  if (!full) {
    await page.screenshot({ path, type: "jpeg", quality: 82 });
    return;
  }
  const size = page.viewportSize()!;
  const tall = await page.evaluate(() => {
    const scrollers = [...document.querySelectorAll<HTMLElement>("main *")].filter((node) => node.scrollHeight > node.clientHeight + 4 && getComputedStyle(node).overflowY !== "visible");
    return Math.max(window.innerHeight, ...scrollers.map((node) => node.scrollHeight + node.getBoundingClientRect().top + 40));
  });
  await page.setViewportSize({ width: size.width, height: Math.min(6000, Math.ceil(tall)) });
  await settle(page);
  await page.screenshot({ path, type: "jpeg", quality: 82 });
  await page.setViewportSize(size);
}

test.describe("calm captures", () => {
  test.skip(!STAGE, "set AIJ_CALM_CAPTURE=before|after to capture");
  for (const scene of SCENES.filter((s) => !ONLY || s.task === ONLY)) {
    for (const size of scene.sizes) {
      for (const theme of ["dark", "light"] as const) {
        test(`${scene.task} ${scene.name} ${size.width} — ${theme}`, async ({ page }) => {
          test.setTimeout(gateTime(60_000));
          const dir = resolve(process.cwd(), `../docs/qa/evidence/${scene.task}/captures`);
          mkdirSync(dir, { recursive: true });
          await scene.open(page, theme, size);
          if (scene.name !== "tasks-plan") await page.mouse.move(0, 0);
          await shoot(page, resolve(dir, `${scene.name}-${size.width}-${theme}-${STAGE}.jpg`), scene.full === true);
        });
      }
    }
  }
});
