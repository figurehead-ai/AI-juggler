/**
 * Switch set-up gallery (switch-setup-items.md): the switch's list of what
 * the other account lacks, in four states, both themes, axe 0
 * critical/serious on each:
 * - used and missing, can set up (ticked, and a server that needs you);
 * - used and missing, turned on by the other account, its steps open;
 * - nothing used is missing: the rest under one closed line;
 * - nothing missing at all: one line.
 * Captured is the list itself, so the switch dialog around it can change
 * without moving these.
 *
 * 0.3.5 (the maintainer, 2026-11-02): the last screen whole, simple by
 * default — where it continues (Desktop or CLI, always both; Desktop
 * greyed with why when the target has none), what goes along in one
 * coloured line and opened, the coloured step marks, the done step on
 * Desktop, and the cards stacked on a narrow window.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, gate, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, expectRail, openSwitch, switchRows, openRailSession } from "./fixtures";
import { EXAMPLE_SETUP, EXAMPLE_SETUP_NOTES, EXAMPLE_SETUP_READY, EXAMPLE_SETUP_UNUSED } from "../../src/preview/switch-setup";
import { EXAMPLE_DESTINATIONS_DESKTOP, EXAMPLE_DESTINATIONS_NO_DESKTOP } from "../../src/preview/switch-destinations";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/96-switch-setup");

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

/** A one-click switch: the list sits in its only step. */
const ONE_CLICK = {
  mechanism: "transplant",
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  score: 1,
  warnings: [],
  zombies: [],
  diff_snapshotted: false,
  source_live: false,
  source_keeps_running: false,
  experimental_copy: "The source stays resumable.",
  door: "one-click" as const,
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: { carried: ["chat transcript"], regenerated: [], dropped: [] },
};

async function openWith(page: Page, theme: "dark" | "light", setup: unknown, preflight: Record<string, unknown> = ONE_CLICK, size = { width: 1280, height: 1400 }, targets: unknown[] | null = null) {
  await page.addInitScript(
    ({ fixture, theme: t, preflight, setup: s, targets: rows }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_SWITCH_PREFLIGHT__ = preflight;
      w.__AIJ_SWITCH_SETUP__ = s;
      if (rows) w.__AIJ_SWITCH_TARGETS__ = rows;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => 1_728_800_000_000;
    },
    { fixture: structuredClone(allStatuses), theme, preflight, setup, targets },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expectRail(page);
  await openRailSession(page, "sess-4");
  await openSwitch(page);
  await switchRows(page).first().click();
  await expect(page.getByTestId("switch-flow")).toBeVisible();
}

async function axeClean(page: Page, what: string) {
  const results = await new AxeBuilder({ page }).include("[data-testid='switch-flow']").analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`used and missing, can set up — ${theme}`, gate("96-switch-setup"), async ({ page }) => {
    await openWith(page, theme, EXAMPLE_SETUP_READY);
    const list = page.getByTestId("switch-setup");
    await expect(list.getByRole("checkbox", { name: /release-notes/ })).toBeChecked();
    await expect(list.getByRole("checkbox", { name: /github/ })).not.toBeChecked();
    await list.screenshot({ path: resolve(OUT, `can-set-up-${theme}.png`) });
    await axeClean(page, "the list, can set up");
  });

  test(`used and missing, turn on — ${theme}`, async ({ page }) => {
    await openWith(page, theme, EXAMPLE_SETUP);
    const list = page.getByTestId("switch-setup");
    await list.getByRole("button", { name: "Show me how to turn on computer-use" }).click();
    await expect(list.getByTestId("turn-on-steps")).toContainText("Sign in to claude.ai as Personal.");
    await expect(list.getByTestId("switch-setup-unused")).not.toHaveAttribute("data-open", "true");
    await list.screenshot({ path: resolve(OUT, `turn-on-${theme}.png`) });
    await axeClean(page, "the list, steps open");
  });

  test(`all unused, collapsed — ${theme}`, async ({ page }) => {
    await openWith(page, theme, EXAMPLE_SETUP_UNUSED);
    const list = page.getByTestId("switch-setup");
    await expect(list.getByTestId("switch-setup-summary")).toHaveText("Personal has everything this conversation used.");
    await expect(list.getByTestId("switch-setup-unused")).toContainText("not used in this conversation");
    await list.screenshot({ path: resolve(OUT, `unused-${theme}.png`) });
    await axeClean(page, "the list, all unused");
  });

  test(`nothing missing — ${theme}`, async ({ page }) => {
    await openWith(page, theme, { ...EXAMPLE_SETUP, offers: [] });
    // Nothing missing: no list before the switch (the screen stays
    // short); Details says the target has it all.
    await expect(page.getByTestId("switch-setup")).toHaveCount(0);
    const details = page.getByTestId("switch-details");
    if ((await details.getAttribute("data-open")) === null) await page.getByTestId("switch-details-toggle").click();
    await expect(details).toContainText("Personal already has 3 of the 3 things this app has set up.");
    // D-178: the sheet is taller with How and the stop choice always in
    // place; the dialog, scrolled to Details, is what the person sees.
    await details.scrollIntoViewIfNeeded();
    await page.mouse.move(0, 0);
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `nothing-missing-${theme}.png`) });
    await axeClean(page, "nothing missing");
  });
}

/** The maintainer's case: a conversation the Claude app runs, switched to
 * an account that lacks only this project's notes. */
const FROM_DESKTOP = {
  ...ONE_CLICK,
  door: "wizard" as const,
  wizard_steps: ["Target", "What's carried", "Confirm"],
  wizard_reasons: ["This switch hasn't been proven on a real setup yet."],
  source_live: true,
  source_keeps_running: true,
  source_outside: true,
  source_app: "Claude",
  experimental_copy: "Beta: the whole session is carried over, with its subagents and file history. The source stays resumable.",
  // J36 follow-up: one source and one target throughout, as the backend
  // answers: the conversation is on Work Max, the profile row picked below
  // (Personal) is the App it continues in, and the set-up check
  // (NOTES_ONLY) is from Work Max to Personal.
  source_account: "Work Max",
  destinations: EXAMPLE_DESTINATIONS_DESKTOP,
};
/** AJ-E213: the Claude app profile Personal as a row of its own (its
 * place id): a switch to it continues in Desktop. */
const PROFILE_ROW = {
  recipe_id: "recipe-personal", provider: "claude-code", account_id: "claude-personal", account_label: "Personal",
  badge: "Same conversation, another account · Beta", validated: false, cross_provider: false, drops: [], score: 0.62,
  top_factors: ["80% headroom"], factors: [["80% headroom", 0.36]], confidence: "Computed", tte_min: 262, filtered_reason: null, suggested: true,
  place_id: "app:claude-app:/Users/you/Profiles/Personal", app_id: "app:claude-app:/Users/you/Profiles/Personal",
};
const NOTES_ONLY = { ...EXAMPLE_SETUP_NOTES, offers: EXAMPLE_SETUP_NOTES.offers.filter((offer) => offer.kind === "memory").map((offer) => ({ ...offer, note: null })) };

async function toConfirm(page: Page) {
  for (const step of ["Step 2 of 3", "Step 3 of 3"]) {
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-steps")).toContainText(step);
  }
  await expect(page.getByTestId("switch-step-confirm")).toBeVisible();
}

for (const theme of ["dark", "light"] as const) {
  test(`AJ-E213 confirm — a Claude app profile's row continues in it — ${theme}`, async ({ page }) => {
    await openWith(page, theme, NOTES_ONLY, FROM_DESKTOP, undefined, [PROFILE_ROW]);
    await page.getByTestId("switch-step-target").screenshot({ path: resolve(OUT, `where-target-step-${theme}.png`) });
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-step-carried")).toBeVisible();
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `where-carried-step-${theme}.png`) });
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-step-confirm")).toBeVisible();
    await expect(page.getByTestId("switch-where-desktop")).toBeVisible();
    await expect(page.getByTestId("switch-confirm")).toHaveText("Switch to Personal");
    // J36 follow-up: the set-up block names the same target the other way
    // round from the source, as the title and the button do.
    await expect(page.getByTestId("switch-title")).toHaveText("Switch to Personal");
    await expect(page.getByTestId("switch-setup-summary")).toHaveText("Personal has everything else Work Max has set up.");
    await expect(page.getByTestId("switch-notes-question")).toHaveText("Work Max's notes for this project (3) aren't on Personal: copy them?");
    await expect(page.getByTestId("switch-step-confirm")).toContainText("from Work Max");
    await expect(page.getByTestId("switch-details")).not.toHaveAttribute("data-open", "true");
    await page.mouse.move(0, 0);
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `where-desktop-${theme}.png`) });
    await axeClean(page, "the last step, Desktop");
    await page.getByTestId("switch-carry-summary-toggle").click();
    await page.getByTestId("switch-carry-summary").screenshot({ path: resolve(OUT, `where-carry-open-${theme}.png`) });
    await axeClean(page, "what goes along, open");
  });

  test(`AJ-E213 confirm — a CLI App's row continues in a terminal — ${theme}`, async ({ page }) => {
    await openWith(page, theme, { ...EXAMPLE_SETUP, offers: [] }, { ...ONE_CLICK, source_live: true, destinations: EXAMPLE_DESTINATIONS_NO_DESKTOP });
    await expect(page.getByTestId("switch-where-cli")).toBeVisible();
    await expect(page.getByTestId("switch-confirm")).toHaveText("Switch to Personal");
    await page.mouse.move(0, 0);
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `where-cli-row-${theme}.png`) });
    await axeClean(page, "a CLI row");
  });

  test(`0.3.5 done — opened on Desktop — ${theme}`, async ({ page }) => {
    await openWith(page, theme, NOTES_ONLY, FROM_DESKTOP, undefined, [PROFILE_ROW]);
    await toConfirm(page);
    await page.getByTestId("switch-confirm").click();
    await expect(page.getByTestId("switch-done-where")).toHaveText(/^Opened in Claude app · /);
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `where-done-desktop-${theme}.png`) });
    await axeClean(page, "done on Desktop");
  });

  test(`0.5.1 F69 done — sent to Desktop, not seen open — ${theme}`, async ({ page }) => {
    await page.addInitScript(() => {
      (window as unknown as Record<string, unknown>).__AIJ_SWITCH_EXECUTE_NOT_SEEN__ = true;
    });
    await openWith(page, theme, NOTES_ONLY, FROM_DESKTOP, undefined, [PROFILE_ROW]);
    await toConfirm(page);
    await page.getByTestId("switch-confirm").click();
    await expect(page.getByTestId("switch-done-where")).toHaveText(/^Sent to Claude app · /);
    await expect(page.getByTestId("switch-done-open")).toBeVisible();
    await page.getByTestId("switch-flow").screenshot({ path: resolve(OUT, `where-done-sent-${theme}.png`) });
    await axeClean(page, "sent to Desktop, not seen open");
  });

  test(`0.3.5 confirm — narrow window — ${theme}`, async ({ page }) => {
    await openWith(page, theme, NOTES_ONLY, FROM_DESKTOP, { width: 560, height: 900 }, [PROFILE_ROW]);
    await toConfirm(page);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `where-narrow-${theme}.png`) });
  });
}
