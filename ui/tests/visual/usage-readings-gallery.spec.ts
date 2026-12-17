/**
 * AJ-E3876 (D-127 amended) gallery: Settings › Accounts › Usage readings'
 * switch when it can't act on this computer, disabled with its reason:
 * no Claude app profile among the user's apps (with Add apps, the step
 * that clears it), and every profile kept alive (the reason alone). Both
 * themes; axe 0 critical or serious on each.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-usage-readings");

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function open(page: Page, theme: "dark" | "light", block: string) {
  await page.addInitScript(
    ({ fixture, theme, block }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_LAUNCH_BLOCK__ = block;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => 1_728_800_000_000;
    },
    { fixture: structuredClone(allStatuses), theme, block },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByRole("navigation", { name: "Main" })).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "usage-readings" } })));
  await expect(page.getByTestId("usage-app-launch-why")).toBeVisible();
  await page.getByTestId("usage-app-launch").scrollIntoViewIfNeeded();
  await page.mouse.move(0, 0);
}

async function axeClean(page: Page, what: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`usage readings — no profile — ${theme}`, async ({ page }) => {
    await open(page, theme, "no_profile");
    await expect(page.getByTestId("usage-app-launch-switch")).toBeDisabled();
    await expect(page.getByTestId("usage-app-launch-why")).toContainText("none of your apps is a Claude app profile");
    await expect(page.getByTestId("usage-app-launch-fix")).toHaveText("Add apps");
    await page.screenshot({ path: resolve(OUT, `no-profile-1280-${theme}.png`) });
    await axeClean(page, `no profile ${theme}`);
  });

  test(`usage readings — all kept alive — ${theme}`, async ({ page }) => {
    await open(page, theme, "all_kept_alive");
    await expect(page.getByTestId("usage-app-launch-switch")).toBeDisabled();
    await expect(page.getByTestId("usage-app-launch-fix")).toHaveCount(0);
    await page.screenshot({ path: resolve(OUT, `all-kept-alive-1280-${theme}.png`) });
    await axeClean(page, `all kept alive ${theme}`);
  });
}
