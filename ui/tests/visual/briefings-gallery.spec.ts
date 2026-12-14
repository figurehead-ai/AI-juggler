/**
 * Briefings (0.5.9, docs/design/bot-briefings.md §2 and §10 step 4)
 * gallery: back after a night away with three Bot reports posted
 * meanwhile (`briefingNightFeed`). The newest two are briefings: each
 * says its window ("From 1 AM to 6 AM today"; the middle one crosses
 * midnight), then one group a project in code's rank, its heading a link
 * to the project (or the App, "Codex, no project"), code's verdict, a
 * measured figure only where one was measured ("12 of 14 tasks", "3 of 5
 * plan steps"), its sentences and its need's links; code's rest line last.
 * The oldest was kept before groups and shows as it always did. Home's
 * Bot reports lens and Bot's Reports topic, at 1280, dark and light (axe
 * on each capture under AJ_AXE_GALLERY=1, the harness's). Capture only
 * this:
 *   playwright test briefings-gallery
 */
import { type Page } from "@playwright/test";
import { expect, gate, test } from "./happo";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";
import { jobs as modelJobs } from "../../src/preview/ai-models";
import { away, briefingNightFeed } from "./fixtures/home-feed";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-briefings");
const T0 = 1_728_800_000_000;
const READY = { state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: "recommended" } as const;
const REPORTS = ["r:b3", "r:b2", "r:b1"];

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));
test.use({ locale: "en-US", timezoneId: "UTC" });

async function seed(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, theme, t0, feed, summary, jobs }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_FEED__ = feed;
      w.__AIJ_SUMMARY__ = summary;
      w.__AIJ_AI_JOBS__ = jobs;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, theme, t0: T0, feed: briefingNightFeed(T0), summary: away(T0, 9), jobs: [...modelJobs({ chat: READY }), { ...READY, job: "report", pick: null, covers: [] }] },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  await expect(page.getByTestId("home")).toBeVisible();
}

const heads = (page: Page) => page.getByTestId("report-group-head").allTextContents();

const HEADS = [
  "storefront· waiting on you",
  "ai-juggler· moving· 12 of 14 tasks",
  "Codex, no project· done",
  "mobile-app· quiet",
  "billing-ui· moving",
  "storefront· moving· 3 of 5 plan steps",
];

for (const theme of ["dark", "light"] as const) {
  test(`briefings — Home's Bot reports after a night away — 1280 — ${theme}`, gate("99-briefings"), async ({ page }) => {
    await seed(page, theme);
    await expect(page.getByTestId("feed-chip-reports")).toHaveAttribute("aria-pressed", "true");
    const ids = await page.getByTestId("feed-report").evaluateAll((nodes) => nodes.map((node) => node.getAttribute("data-feed-ids")));
    expect(ids).toEqual(REPORTS);
    expect(await heads(page)).toEqual(HEADS);
    const windows = page.getByTestId("report-window");
    await expect(windows).toHaveText([/^From 1\sAM to 6\sAM today:$/u, /^From 9\sPM yesterday to 1\sAM today:$/u]);
    await expect(page.getByTestId("report-rest")).toHaveText(["2 other projects were quiet."]);
    await expect(page.getByTestId("report-progress")).toHaveCount(2);
    // The need's link sits in its group; the old report has no groups.
    // The need link and its cite chip have distinct accessible names.
    await expect(page.getByTestId("report-group").first().getByRole("button", { name: "Draft the migration plan", exact: true })).toBeVisible();
    await expect(page.getByTestId("report-group").first().getByRole("button", { name: /^1: open Draft the migration plan$/ })).toBeVisible();
    await expect(page.locator('[data-feed-ids="r:b1"]').getByTestId("report-group")).toHaveCount(0);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `home-reports-1280-${theme}.png`) });
    // Scrolled as a user scrolls (the wheel over the feed), never by
    // scrollIntoView, which can move a container no user can scroll.
    const older = page.locator('[data-feed-ids="r:b2"]');
    await page.mouse.move(600, 700);
    for (let i = 0; i < 20 && !(await older.evaluate((el) => el.getBoundingClientRect().top < window.innerHeight / 2)); i++) {
      await page.mouse.wheel(0, 200);
      await page.waitForTimeout(50);
    }
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `home-reports-older-1280-${theme}.png`) });
  });

  test(`briefings — Bot's Reports topic — 1280 — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await page.getByTestId("header-bot").click();
    await expect(page.getByTestId("bot-panel")).toBeVisible();
    await page.getByTestId("bot-expand").click();
    await expect(page.getByTestId("bot-page")).toBeVisible();
    await page.getByTestId("bot-tabs").getByRole("radio", { name: "Reports" }).click();
    const topic = page.getByTestId("bot-reports");
    await expect(topic.getByTestId("bot-report")).toHaveCount(3);
    expect(await topic.getByTestId("report-group-head").allTextContents()).toEqual(HEADS);
    await expect(topic.getByTestId("report-rest")).toHaveText(["2 other projects were quiet."]);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `bot-reports-1280-${theme}.png`) });
  });
}
