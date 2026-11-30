/**
 * D-117 screen passes (E36): the before-and-after captures for the review
 * page, one repeatable run per stage. AJ-E3606 (Tasks) and AJ-E3608
 * (Usage) set the template; a later screen task (History, This Mac,
 * Settings, First run, the Floor…) adds its scenes to SCENES.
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
import { GATE_NOW, settle } from "./axe-gallery";
import { goTo } from "./fixtures";
import { TASKS_FIXTURE, TASKS_SEED } from "./fixtures/tasks-calm";
import { PROJECT_GIT, QUOTA_DISPLAY, T0 as USAGE_T0, USAGE_WORLD } from "./fixtures/usage-world";

const STAGE = process.env.AIJ_CALM_CAPTURE;
const ONLY = process.env.AIJ_CALM_TASK;
type Theme = "dark" | "light";
type Size = { width: number; height: number };
const WIDE: Size = { width: 1280, height: 800 };
const NARROW: Size = { width: 1024, height: 700 };

/** Usage's monthly caps: one over its cap (the one level colour Usage
 * may spend, D-117), one near, one under. */
const BUDGETS = [
  { id: "cap-acme", name: "Acme", monthly_usd: 300, account_id: null, project_ids: ["proj-web", "proj-api"], spent_usd: 243.4, unpriced: false, level: "near", seen: false },
  { id: "cap-side", name: "Side project", monthly_usd: 50, account_id: null, project_ids: ["proj-site"], spent_usd: 61.2, unpriced: true, level: "over", seen: false },
  { id: "cap-work", name: "Work", monthly_usd: 1500, account_id: "claude-work", project_ids: [], spent_usd: 412.75, unpriced: false, level: "under", seen: false },
];

interface Scene {
  task: string;
  name: string;
  sizes: Size[];
  /** The whole page (the window made as tall as its content). */
  full?: boolean;
  open: (page: Page, theme: Theme, size: Size) => Promise<void>;
}

async function start(page: Page, theme: Theme, size: Size, now: number, seams: Record<string, unknown>, storage: Record<string, string> = {}): Promise<void> {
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
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible({ timeout: 20_000 });
}

const tasks = (page: Page, theme: Theme, size: Size, storage: Record<string, string> = {}) =>
  start(page, theme, size, GATE_NOW, { __AIJ_FIXTURE__: TASKS_FIXTURE, __AIJ_TASKS__: TASKS_SEED, __AIJ_AGENT_BRIDGE__: { asked: true, on: true } }, { "aij.tasks.more": JSON.stringify(["done"]), ...storage });

const usage = (page: Page, theme: Theme, size: Size) =>
  start(page, theme, size, USAGE_T0, { __AIJ_FIXTURE__: USAGE_WORLD, __AIJ_QUOTA_DISPLAY__: QUOTA_DISPLAY, __AIJ_PROJECT_GIT__: PROJECT_GIT, __AIJ_BUDGETS__: BUDGETS });

async function usageSettled(page: Page, range = "7 days"): Promise<void> {
  await goTo(page, "Usage");
  await page.getByTestId("usage-range").getByRole("radio", { name: range, exact: true }).click();
  await expect(page.getByTestId("usage-dashboard").getByTestId("stat-value").first()).not.toHaveText("—");
  await expect(page.getByTestId("usage-dashboard").getByTestId("chart-empty")).toHaveCount(0);
}

const SCENES: Scene[] = [
  // AJ-E3606 — Tasks.
  {
    task: "AJ-E3606",
    name: "tasks-board",
    sizes: [WIDE, NARROW],
    open: async (page, theme, size) => {
      await tasks(page, theme, size);
      await goTo(page, "Tasks");
      await expect(page.getByTestId("tasks-column-ready").getByTestId("task-card")).toHaveCount(3);
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-open-review",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await tasks(page, theme, size);
      await goTo(page, "Tasks");
      await page.getByTestId("tasks-column-in_review").getByTestId("task-card-open").filter({ hasText: "Checkout copy pass" }).click();
      await expect(page.getByTestId("tasks-open").getByTestId("task-view")).toBeVisible();
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-open-blocked",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await tasks(page, theme, size);
      await goTo(page, "Tasks");
      await page.getByTestId("tasks-column-blocked").getByTestId("task-card-open").first().click();
      await expect(page.getByTestId("tasks-open").getByTestId("task-view")).toBeVisible();
    },
  },
  {
    task: "AJ-E3606",
    name: "tasks-plan",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await tasks(page, theme, size, { "aij.tasks.view": "plan" });
      await goTo(page, "Tasks");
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
      await usage(page, theme, size);
      await usageSettled(page);
    },
  },
  {
    task: "AJ-E3608",
    name: "usage-quiet",
    sizes: [WIDE],
    full: true,
    open: async (page, theme, size) => {
      await usage(page, theme, size);
      // A quiet stretch: the last 24 hours of a Friday afternoon.
      await usageSettled(page, "24 h");
    },
  },
  {
    task: "AJ-E3608",
    name: "usage-wasted",
    sizes: [WIDE],
    open: async (page, theme, size) => {
      await usage(page, theme, size);
      await usageSettled(page);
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
      await usage(page, theme, size);
      await usageSettled(page);
      await page.getByTestId("usage-review-open").click();
      await expect(page.getByTestId("review-cost")).toBeVisible();
    },
  },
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
          test.setTimeout(60_000);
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
