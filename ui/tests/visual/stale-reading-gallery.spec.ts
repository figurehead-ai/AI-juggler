/**
 * D-181 (item 1g, the maintainer's report on 0.5.6): the Runway said "29%
 * left" from a day-old reading of the Claude app while the week was nearly
 * used up. An old reading never reads as current now. The usage world
 * (tests/visual/fixtures/usage-world.ts), its Max account's week read a
 * day ago at 71% used, in both stale states:
 * - with an estimate of the use since (100% used): "About 0% left now
 *   (estimated) · last reading 29% left, from the Claude app, 1 day ago";
 * - with none: "29% left 1 day ago".
 * Usage's Runway card and Home's Your apps rows (0.5.8: each App with its
 * Account's runway: "About 0% left (estimated)", "29% left · … · as of
 * 1 day ago"), at 1280, dark and
 * light; axe 0 critical/serious on each.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { goTo } from "./fixtures";
import { PROJECT_GIT, QUOTA_DISPLAY, T0, USAGE_WORLD } from "./fixtures/usage-world";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-stale-reading");
const VIEWPORT = { width: 1280, height: 800 } as const;
const HOUR = 3_600_000;

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

/** The usage world with Max's week read 26 h ago at 71% used (its 5 hours
 * reset since), `projected` the estimate of the use since, if any. */
function staleWorld(projected: number | null) {
  return QUOTA_DISPLAY.map((display) => {
    if (display.account !== "claude-work") return display;
    const weekly = display.weekly as Record<string, unknown>;
    const five = display.five_hour as Record<string, unknown>;
    return {
      ...display,
      model_weeks: [],
      five_hour: { ...five, state: "reset", percentage: null, last_used_pct: 0, resets_at_ms: null, reset_basis: null, measured_at_ms: T0 - 26 * HOUR },
      weekly: { ...weekly, state: "stale", percentage: 71, projected_pct: projected, measured_at_ms: T0 - 26 * HOUR, resets_at_ms: T0 + 4 * 24 * HOUR },
    };
  });
}

async function seed(page: Page, theme: "dark" | "light", projected: number | null) {
  await page.clock.setFixedTime(T0);
  await page.addInitScript(
    ({ world, quota, git, theme }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = world;
      w.__AIJ_QUOTA_DISPLAY__ = quota;
      w.__AIJ_PROJECT_GIT__ = git;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { world: USAGE_WORLD, quota: staleWorld(projected), git: PROJECT_GIT, theme },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(VIEWPORT);
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

async function shoot(page: Page, name: string) {
  await page.mouse.move(0, 0);
  await page.waitForTimeout(150);
  await page.screenshot({ path: resolve(OUT, `${name}.png`) });
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${name}`).toEqual([]);
}

const STATES = [
  { key: "estimate", projected: 100, usage: "About 0% left now (estimated)", note: "last reading 29% left, from the Claude app, 1 day ago", home: "About 0% left (estimated)", age: null },
  { key: "no-estimate", projected: null, usage: "29% left 1 day ago", note: "from the Claude app", home: "29% left", age: "as of 1 day ago" },
] as const;

for (const state of STATES) {
  for (const theme of ["dark", "light"] as const) {
    test(`stale reading, ${state.key}: Usage's Runway — ${theme}`, async ({ page }) => {
      await seed(page, theme, state.projected);
      await goTo(page, "Usage");
      const card = page.getByTestId("usage-account").filter({ hasText: "Max" }).first();
      await expect(card).toBeVisible();
      const week = card.getByTestId("window-gauge").filter({ hasText: "This week" }).first();
      await expect(week).toContainText(state.usage);
      await expect(week).toContainText(state.note);
      await card.scrollIntoViewIfNeeded();
      await shoot(page, `usage-${state.key}-1280-${theme}`);
    });

    test(`stale reading, ${state.key}: Home's Your apps — ${theme}`, async ({ page }) => {
      await seed(page, theme, state.projected);
      await goTo(page, "Home");
      const row = page.getByTestId("home-app-runway").filter({ hasText: "Max" }).first();
      await expect(row.getByTestId("home-app-figure")).toHaveText(state.home);
      if (state.age) await expect(row).toContainText(state.age);
      // In the middle of its column, so the row and what's around it show.
      await row.evaluate((el) => el.scrollIntoView({ block: "center" }));
      await shoot(page, `home-${state.key}-1280-${theme}`);
    });
  }
}
