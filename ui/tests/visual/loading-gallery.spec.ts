/**
 * The standing loading rule (maintainer, 2026-12-18): what a screen looks
 * like while its data is read. Usage with its reads held (every tile, the
 * time chart, the donuts, the heatmap, the lists and the cost cuts as
 * their skeletons, past 3 s so the slow line says what it reads), a
 * project's Overview the same, and Home and Accounts while their first
 * lists load. Both themes at 1280×800; axe 0 critical/serious on each.
 * Reduced motion, as every capture: the bones still, no shimmer. Every
 * state is in the gate, light and dark: the rule is about how it looks.
 */
import { gate, test, expect } from "./axe-gallery";
import { goTo } from "./fixtures";
import { family, open, shot, THEMES } from "./gallery-04";

const OUT = family("99-loading");
const SIZE = { width: 1280, height: 800 };
const USAGE_HANG = { __AIJ_USAGE_HANG__: true };

for (const theme of THEMES) {
  test(`Usage while it reads — ${theme}`, gate(`99-loading-usage-${theme}`), async ({ page }) => {
    await open(page, theme, SIZE, USAGE_HANG);
    await goTo(page, "Usage");
    const dashboard = page.getByTestId("usage-dashboard");
    await expect(dashboard.getByTestId("stat-hold").first()).toBeVisible();
    await expect(dashboard.getByTestId("stat-value")).toHaveCount(0);
    // Past 3 s: the slow line, inside the chart, says what it reads.
    await expect(page.getByTestId("usage-over-time").getByTestId("loading-slow")).toHaveText(/^Reading \d+ apps?' session files…$/);
    await shot(page, OUT, `usage-${theme}`);
    await page.getByTestId("usage-cuts").scrollIntoViewIfNeeded();
    await expect(page.getByTestId("cost-by-account-skeleton")).toBeVisible();
    await shot(page, OUT, `usage-cuts-${theme}`);
  });

  test(`a project's Overview while it reads — ${theme}`, gate(`99-loading-project-${theme}`), async ({ page }) => {
    await open(page, theme, SIZE, USAGE_HANG, { "aij.rail.view.v1": JSON.stringify({ group: "project" }) });
    await page.getByTestId("rail").getByTestId("rail-project").first().click();
    await expect(page.getByTestId("crumb-projects")).toBeVisible();
    await page.getByRole("tab", { name: "Overview" }).click();
    await expect(page.getByTestId("project-visual-overview").getByTestId("stat-hold").first()).toBeVisible();
    await expect(page.getByTestId("project-visual-overview").getByTestId("chart-skeleton").first()).toBeVisible();
    await shot(page, OUT, `project-overview-${theme}`);
  });

  test(`Home and Accounts while their lists load — ${theme}`, gate(`99-loading-home-${theme}`), async ({ page }) => {
    await open(page, theme, SIZE, { __AIJ_LOAD_HANG__: true });
    await expect(page.getByTestId("home-loading")).toBeVisible();
    // Past 3 s: each area's own slow line (the rail's sessions say theirs).
    await expect(page.getByTestId("loading-state").filter({ has: page.getByTestId("home-loading") }).getByTestId("loading-slow")).toHaveText("Still loading Home…");
    await shot(page, OUT, `home-${theme}`);
    await goTo(page, "Accounts");
    await expect(page.getByTestId("profiles-loading")).toBeVisible();
    await expect(page.getByText("Still loading your accounts…")).toBeVisible();
    await shot(page, OUT, `accounts-${theme}`);
  });
}
