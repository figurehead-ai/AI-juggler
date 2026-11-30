/**
 * AJ-E3605 (D-117, Pools, calm, on 0.4.6's calm pool redesign): what the
 * calm pass opens, shared by its before-and-after captures
 * (`calm-captures.spec.ts`) and its attention budget ((xxii) in
 * `attention-budget.spec.ts`). The canvas pool of the 0.3 gallery
 * (`pool-canvas.ts`: a lead and five members on three tools, two asking,
 * one at its limit, one ended, a message waiting for Deliver and a chain
 * paused at the hop limit): the Pools screen; the pool's canvas at fit and
 * at 100 %, a node's ask and a paused line opened on their node; the
 * inspector (its side column since AJ-E2114) on the pool, a member, a line
 * and the pool's settings; the List view; a pool still being set up; the
 * new-pool wizard's first and last steps. Invented names only.
 */
import { expect, type Page } from "@playwright/test";
import { GATE_NOW } from "../axe-gallery";
import { goTo } from "../fixtures";
import { canvasSeed } from "./pool-canvas";

type Theme = "dark" | "light";
type Size = { width: number; height: number };
const WIDE: Size = { width: 1280, height: 800 };
const NARROW: Size = { width: 1024, height: 700 };

async function openWith(page: Page, theme: Theme, size: Size, extra: Record<string, unknown> = {}): Promise<void> {
  await page.clock.setFixedTime(GATE_NOW);
  await page.addInitScript(
    ({ theme: t, seed }) => {
      Object.assign(window, seed);
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { theme, seed: { ...canvasSeed(GATE_NOW), ...extra } },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible({ timeout: 20_000 });
}

async function poolsScreen(page: Page): Promise<void> {
  await goTo(page, "Pools");
  await expect(page.getByTestId("pools-screen")).toBeVisible();
  await expect(page.getByTestId("pool-card-tile").first()).toBeVisible();
}

/** The Checkout team's canvas (under 1100 px a pool opens as rows until
 * the canvas is chosen). */
async function canvas(page: Page, theme: Theme, size: Size, extra: Record<string, unknown> = {}): Promise<void> {
  await openWith(page, theme, size, extra);
  await poolsScreen(page);
  await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
  if (size.width < 1100) {
    await expect(page.getByTestId("pool-card").first()).toBeVisible();
    await page.getByTestId("pool-mode-canvas").click();
  }
  await expect(page.getByTestId("pool-canvas")).toBeVisible();
  await expect(page.getByTestId("canvas-node")).toHaveCount(6);
}

async function fullCards(page: Page): Promise<void> {
  await page.getByTestId("canvas-zoom").click();
  await expect(page.getByTestId("canvas-zoom")).toHaveText("100%");
}

/** A scene: what it shows, where (`area`), and how it is opened. */
interface PoolScene {
  name: string;
  sizes: Size[];
  full?: boolean;
  area: string;
  open: (page: Page, theme: Theme, size: Size) => Promise<void>;
}

const PAGE = "[data-testid='pool-page']";
const SCREEN = "[data-testid='pools-screen']";
const WIZARD = "[data-testid='new-pool']";

export const POOL_SCENES: PoolScene[] = [
  {
    name: "pools-screen",
    sizes: [WIDE, NARROW],
    full: true,
    area: SCREEN,
    open: async (page, theme, size) => {
      await openWith(page, theme, size);
      await poolsScreen(page);
    },
  },
  {
    name: "pool-canvas",
    sizes: [WIDE, NARROW],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await expect(page.getByTestId("inspect-stream")).toBeVisible();
    },
  },
  {
    name: "pool-canvas-full",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await fullCards(page);
      await expect(page.locator('[data-node="s-copy"]').getByTestId("node-ask")).toBeVisible();
      await expect(page.locator('[data-node="s-review"]').getByTestId("node-paused")).toBeVisible();
    },
  },
  {
    name: "pool-node-ask",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await page.locator('[data-node="s-copy"]').getByTestId("node-need").click();
      await expect(page.locator('[data-node="s-copy"]').getByTestId("node-popover").getByTestId("node-ask")).toBeVisible();
    },
  },
  {
    name: "pool-node-paused",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await page.locator('[data-node="s-review"]').getByTestId("node-need").click();
      await expect(page.locator('[data-node="s-review"]').getByTestId("node-popover").getByTestId("node-paused")).toBeVisible();
    },
  },
  {
    name: "pool-inspect-member",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await page.locator('[data-node-name="s-copy"]').click();
      await expect(page.getByTestId("inspect-node").getByTestId("ask-card")).toHaveCount(1);
    },
  },
  {
    name: "pool-inspect-edge",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await page.getByTestId("pool-mode-list").click();
      await page.getByTestId("pool-list-edges").getByRole("button", { name: /Planner → Fix the cart totals/ }).click();
      await page.getByTestId("pool-mode-canvas").click();
      await expect(page.getByTestId("inspect-edge")).toBeVisible();
    },
  },
  {
    name: "pool-settings",
    sizes: [WIDE],
    full: true,
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      if (await page.getByTestId("pool-edit-setup").isVisible()) await page.getByTestId("pool-edit-setup").click();
      await page.getByTestId("inspect-open-settings").click();
      await expect(page.getByTestId("inspect-pool")).toBeVisible();
    },
  },
  {
    name: "pool-list",
    sizes: [WIDE, NARROW],
    full: true,
    area: PAGE,
    open: async (page, theme, size) => {
      await canvas(page, theme, size);
      await page.getByTestId("pool-mode-list").click();
      await expect(page.getByTestId("pool-card")).toHaveCount(6);
    },
  },
  {
    name: "pool-setting-up",
    sizes: [WIDE],
    area: PAGE,
    open: async (page, theme, size) => {
      const seed = canvasSeed(GATE_NOW);
      const rule = (member: string, kind: string, role: string) => ({ member, kind, role, level: null, joined_at: 1, sessions: 0, session_ids: [] });
      await openWith(page, theme, size, {
        __AIJ_POOLS__: { ...seed.__AIJ_POOLS__, pools: [...seed.__AIJ_POOLS__.pools, { id: "pool-web", name: "Web team", rules: [] }] },
        __AIJ_POOL_RULES__: { "pool-web": { members: [rule("app:cli:claude-work", "app", "member"), rule("app:cli:claude-personal", "app", "reviewer"), rule("all", "everyone", "member")], talk: [], lead_next: "cli:claude-work" } },
        __AIJ_AGENT_BRIDGE__: { asked: false, on: false },
      });
      await poolsScreen(page);
      await page.getByTestId("pool-card-tile").filter({ hasText: "Web team" }).click();
      await expect(page.getByTestId("planned-team").getByTestId("planned-card")).toHaveCount(3);
    },
  },
  {
    name: "new-pool-start",
    sizes: [WIDE],
    area: WIZARD,
    open: async (page, theme, size) => {
      await openWith(page, theme, size);
      await poolsScreen(page);
      await page.getByTestId("pools-new").click();
      await expect(page.getByTestId("new-pool")).toBeVisible();
    },
  },
  {
    name: "new-pool-review",
    sizes: [WIDE],
    area: WIZARD,
    open: async (page, theme, size) => {
      await openWith(page, theme, size);
      await poolsScreen(page);
      await page.getByTestId("pools-new").click();
      await expect(page.getByTestId("new-pool")).toBeVisible();
      // Next until the review shows (its steps follow what is open here).
      for (let step = 0; step < 9 && !(await page.getByTestId("new-pool-step-review").isVisible()); step++) await page.getByTestId("new-pool-next").click();
      await expect(page.getByTestId("new-pool-review-rows")).toBeVisible();
    },
  },
];
