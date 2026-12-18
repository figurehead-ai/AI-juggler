/**
 * AJ-E3615 (D-117, the menu-bar menu and notifications, calm): the before
 * and after captures for the review page. The menu is the system's own,
 * so it is drawn from the Rust builder's output for each scene
 * (`fixtures/tray-scenes.json`, kept by `tray.rs`'s
 * `the_review_pages_scenes_are_the_builders`): calm, a typical day (two
 * that wait, one to review), one broken among six asks, notes only; and
 * Settings › Notifications, where the crash switch now names a session
 * that stops with an error. Off unless asked, as `calm-captures.spec.ts`:
 *
 *   AIJ_CALM_CAPTURE=before AIJ_PW_PORT=4471 \
 *     pnpm --dir ui exec playwright test menu-bar-captures
 *
 * JPEGs into `docs/qa/evidence/AJ-E3615/captures/`; never a baseline and
 * never the gallery. Open each one by eye before writing its note.
 */
import { expect, test } from "@playwright/test";
import { mkdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { settle } from "./axe-gallery";
import { openSettingsPane, WIDE } from "./fixtures/calm-screens";
import { trayPage, type TrayMenu } from "./fixtures/tray-menu";
import { gateTime } from "./gate-time";

const STAGE = process.env.AIJ_CALM_CAPTURE;
const DIR = resolve(process.cwd(), "../docs/qa/evidence/AJ-E3615/captures");
const SCENES = resolve(process.cwd(), "tests/visual/fixtures/tray-scenes.json");

test.describe("AJ-E3615 calm captures", () => {
  test.skip(!STAGE, "set AIJ_CALM_CAPTURE=before|after to capture");
  test.beforeAll(() => mkdirSync(DIR, { recursive: true }));
  const scenes = JSON.parse(readFileSync(SCENES, "utf8")) as Record<string, TrayMenu>;
  for (const theme of ["dark", "light"] as const) {
    for (const [name, menu] of Object.entries(scenes)) {
      test(`the menu-bar menu: ${name} — ${theme}`, async ({ page }) => {
        await page.setViewportSize({ width: 560, height: 460 });
        await page.setContent(trayPage(menu, theme));
        await expect(page.getByRole("menu")).toBeVisible();
        await page.screenshot({ path: resolve(DIR, `tray-${name}-${theme}-${STAGE}.jpg`), type: "jpeg", quality: 82 });
      });
    }
    test(`Settings › Notifications — ${theme}`, async ({ page }) => {
      test.setTimeout(gateTime(60_000));
      await openSettingsPane(page, theme, WIDE, "Notifications");
      const crash = page.getByTestId("pref-notify-crash");
      await expect(crash).toBeAttached();
      await crash.scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await settle(page);
      await page.screenshot({ path: resolve(DIR, `settings-notifications-${WIDE.width}-${theme}-${STAGE}.jpg`), type: "jpeg", quality: 82 });
    });
  }
});
