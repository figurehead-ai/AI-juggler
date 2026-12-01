/**
 * AJ-E1518 gallery: the Privacy page (from More; a line opened to its
 * tests; the tools' terms at the end) and the terms line while an account
 * is added. Both themes, axe 0 critical/serious on each.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, gate, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, goTo, settingsPane } from "./fixtures";
import { PREVIEW_TOOLS } from "../../src/preview/tools";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/84-privacy");

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function open(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, theme }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", theme);
      // AJ-E1522: a pinned clock, so the capture is the same every run.
      Date.now = () => 1_728_800_000_000;
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { fixture: structuredClone(allStatuses), theme },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
}

async function axeClean(page: Page, what: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`the Privacy page — ${theme}`, gate("84-privacy"), async ({ page }) => {
    await open(page, theme);
    // 0.1.5: one place for Privacy: More's Privacy opens Settings › Privacy.
    await goTo(page, "Privacy");
    await expect(page.getByTestId("settings-pane-privacy").getByRole("heading", { level: 2, name: "Privacy" })).toBeVisible();
    await expect(page.getByTestId("privacy-page")).toBeVisible();
    await expect(page.getByTestId("privacy-claim").first()).toBeVisible();
    await page.screenshot({ path: resolve(OUT, `page-${theme}.png`) });
    await axeClean(page, "the Privacy page");

    // A line opened: the tests that check it, each linked.
    const line = page.getByTestId("privacy-claim").filter({ hasText: "no requests to" });
    await line.getByRole("button", { expanded: false }).click();
    await expect(line.getByTestId("privacy-tests")).toContainText("only_the_listed_crates_can_reach_the_network");
    await line.scrollIntoViewIfNeeded();
    await expect(line.getByTestId("privacy-tests")).toBeInViewport();
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    await page.screenshot({ path: resolve(OUT, `tests-open-${theme}.png`) });
    await axeClean(page, "a line opened to its tests");

    // The tools' terms, at the end.
    const terms = page.getByTestId("privacy-terms");
    await terms.scrollIntoViewIfNeeded();
    // AJ-E1548 R11: closed until opened.
    await expect(page.getByTestId("privacy-terms-disclosure-toggle")).toHaveAttribute("aria-expanded", "false");
    await page.getByTestId("privacy-terms-disclosure-toggle").click();
    // One row per tool in the catalog that has terms (a new tool adds one).
    await expect(page.getByTestId("privacy-terms-row")).toHaveCount(PREVIEW_TOOLS.filter((tool) => tool.terms !== null).length);
    // The last row whole at the screen's foot (a new tool makes the list
    // longer; scrolled to the list's top, its last row was cut mid-line).
    await page.getByTestId("privacy-terms-row").last().evaluate((row) => row.scrollIntoView({ block: "end" }));
    // Painted where it scrolled to, not mid-scroll. Whole to the pixel: the
    // scroller moves by whole pixels and the row's foot can sit at a
    // fraction (0.5.1: 780.42 in a scroller ending at 780, 99.5 % shown),
    // so 99 %; a row cut mid-line shows well under 80 %.
    await expect(page.getByTestId("privacy-terms-row").last()).toBeInViewport({ ratio: 0.99 });
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    await page.screenshot({ path: resolve(OUT, `terms-${theme}.png`) });
  });

  test(`the terms line in Add account — ${theme}`, async ({ page }) => {
    await open(page, theme);
    await goTo(page, "Accounts");
    await page.getByTestId("add-account").click();
    // AJ-E1601: with a service a found tool runs through, Add account asks which tool first.
    const chooser = page.getByRole("dialog", { name: "Add an app: which tool?" });
    await chooser.getByTestId("provider-card").filter({ hasText: "Claude Code" }).getByTestId("provider-choose").click();
    // AJ-E3619: a card chooses; the one primary goes on.
    await chooser.getByTestId("provider-continue").click();
    // AJ-E1548 R11: the terms closed until opened.
    await expect(page.getByTestId("first-run-terms-toggle")).toHaveAttribute("aria-expanded", "false");
    await page.getByTestId("first-run-terms-toggle").click();
    const line = page.getByTestId("terms-line");
    await expect(line).toBeVisible();
    // The setups found, not the look for them.
    await expect(page.getByText(/^Looking for /)).toHaveCount(0);
    await expect(line.getByRole("button", { name: /Terms/ })).toBeVisible();
    await page.screenshot({ path: resolve(OUT, `add-account-${theme}.png`) });
    await axeClean(page, "Add account with the terms line");
  });

  test(`Settings › Privacy holds every line — ${theme}`, async ({ page }) => {
    await open(page, theme);
    await goTo(page, "Settings");
    await settingsPane(page, "Privacy");
    await expect(page.getByTestId("privacy-page")).toBeVisible();
    await expect(page.getByTestId("privacy-claim").first()).toBeVisible();
  });
}
