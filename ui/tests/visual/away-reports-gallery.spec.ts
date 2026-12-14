/**
 * AJ-E3870 (0.5.8, the maintainer: "this is not a bot report") gallery:
 * back after a night away with Bot reports posted meanwhile. Under All,
 * the reports stay cards in the stream and the "While you were away"
 * digest takes only the rest; under Bot reports there is no divider and
 * no digest. No row anywhere reads "Something changed.". 0.5.10: the
 * digest's rows are grouped, "Needs you" over "Also while you were away",
 * oldest first in each.
 */
import { type Locator, type Page } from "@playwright/test";
import { expect, gate, test } from "./happo";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";
import { jobs as modelJobs } from "../../src/preview/ai-models";
import { away, reportNightFeed } from "./fixtures/home-feed";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-away-reports");
const T0 = 1_728_800_000_000;
const READY = { state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: "recommended" } as const;
const REPORTS = ["r:n3", "r:n2", "r:n1"];

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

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
    { fixture: allStatuses, theme, t0: T0, feed: reportNightFeed(T0), summary: away(T0, 9), jobs: [...modelJobs({ chat: READY }), { ...READY, job: "report", pick: null, covers: [] }] },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  await expect(page.getByTestId("home")).toBeVisible();
}

const ids = (page: Page, testId: string) => idsOf(page.getByTestId(testId));
// The stream's posts in their order: Bot's reports are their own posts
// (`feed-report`, HomeFeedReport), every other row a `feed-card`.
const POSTS = '[data-testid="feed-report"], [data-testid="feed-card"]';
const idsOf = (posts: Locator) =>
  posts.evaluateAll((nodes) => nodes.flatMap((node) => (node.getAttribute("data-feed-ids") ?? "").split(" ").filter(Boolean)));

for (const theme of ["dark", "light"] as const) {
  test(`away with reports — Bot reports and All — 1280 — ${theme}`, gate("99-away-reports"), async ({ page }) => {
    await seed(page, theme);
    // Bot reports, Home's default with reports written: only reports, no digest.
    await expect(page.getByTestId("feed-chip-reports")).toHaveAttribute("aria-pressed", "true");
    // Reports are counted as the posts they are (`feed-report`); a spec
    // looking for `feed-card` found none and could never bite (0.5.9).
    await expect(page.getByTestId("feed-report")).toHaveCount(3);
    await expect(page.getByTestId("feed-card")).toHaveCount(0);
    await expect(page.getByTestId("feed-away")).toHaveCount(0);
    expect(await ids(page, "feed-report")).toEqual(REPORTS);
    await expect(page.getByTestId("feed")).not.toContainText(/Something changed/);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `reports-lens-1280-${theme}.png`) });
    // All: the reports are cards, once each, newest first; the digest has the rest.
    await page.getByTestId("feed-chip-all").click();
    await expect(page.getByTestId("feed-away")).toBeVisible();
    const stream = await idsOf(page.locator(POSTS));
    expect(stream.filter((id) => id.startsWith("r:"))).toEqual(REPORTS);
    await expect(page.getByTestId("feed-report")).toHaveCount(3);
    if ((await page.getByTestId("feed-digest-all").count()) > 0) await page.getByTestId("feed-digest-all").click();
    const digest = await ids(page, "feed-digest-item");
    expect(digest.filter((id) => id.startsWith("r:"))).toEqual([]);
    // 0.5.10: grouped by how much each matters, the order seen; one group
    // alone has no heading. Within each, oldest first.
    const labels = await page.getByTestId("feed-digest-group-label").allTextContents();
    expect(labels.length === 0 || labels.length === 2).toBe(true);
    if (labels.length) expect(labels).toEqual(["Needs you", "Also while you were away"]);
    await expect(page.getByTestId("feed-digest-words")).not.toContainText(/more update/);
    await expect(page.getByTestId("feed")).not.toContainText(/Something changed/);
    await page.getByTestId("feed-away").scrollIntoViewIfNeeded();
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `all-1280-${theme}.png`) });
  });
}
