/**
 * AJ-E3618 (D-126): the making and editing kit, every piece on one page
 * (`?kit`, the design preview only), in both themes, wide and at the
 * narrowest window, so the kit is held beside the d126 kit mock at full
 * size before any screen is rebuilt on it (AJ-E3619). axe 0 critical or
 * serious on each. Every capture is a gate state (99-kit).
 */
import AxeBuilder from "@axe-core/playwright";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, GATE_NOW, test } from "./axe-gallery";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-kit");
test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

const SIZES = [
  { width: 1440, height: 900 },
  { width: 1024, height: 680 },
] as const;

for (const theme of ["dark", "light"] as const) {
  for (const size of SIZES) {
    test(`the kit, every piece — ${size.width}x${size.height} ${theme}`, { tag: "@gate" }, async ({ page }) => {
      await page.clock.setFixedTime(GATE_NOW);
      await page.addInitScript((theme) => localStorage.setItem("aij.theme", theme), theme);
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize(size);
      await page.goto("/?kit");
      const sheet = page.getByTestId("kit-sheet");
      await expect(sheet).toBeVisible();
      await expect(page.getByTestId("kit-piece")).toHaveCount(9);
      // The pieces a rich screen's check (VALIDATION N6) reads.
      for (const kit of ["radio-card", "toggle-row", "check-row", "section", "summary", "carry", "preview", "preview-strip", "step-marks", "flow-head", "recommended"]) {
        await expect(page.locator(`[data-kit="${kit}"]`).first()).toBeAttached();
      }
      // One filled primary on the page (D-126: one per view).
      await expect(page.locator("[data-primary]")).toHaveCount(1);
      // An app icon below the fold waits to be seen before it is read
      // (AppIcon's useOnScreen): bring each one still waiting into view
      // until every icon has landed, then go back to the top for the
      // whole-page capture.
      const waiting = page.locator('[data-testid="app-icon"][data-state="loading"]');
      for (let left = await waiting.count(); left > 0; left = await waiting.count()) {
        await waiting.first().scrollIntoViewIfNeeded();
        await expect.poll(() => waiting.count()).toBeLessThan(left);
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.mouse.move(0, 0);
      const results = await new AxeBuilder({ page }).analyze();
      const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
      expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on the kit, ${theme}`).toEqual([]);
      await page.screenshot({ path: resolve(OUT, `kit-${size.width}x${size.height}-${theme}.png`), fullPage: true });
    });
  }
}
