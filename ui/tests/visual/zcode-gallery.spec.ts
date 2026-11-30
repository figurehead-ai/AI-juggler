/**
 * AJ-E1605 R7 visual: the screens with ZCode in them, from fixtures only:
 * Add account's tool chooser lists it, and a ZCode App's page (its
 * sessions run through its app server, never a terminal; its limits are
 * the plan's caps the user sets). Both themes, axe 0 critical/serious.
 * Captures go to the task's evidence folder and are looked at before they
 * are committed by name.
 */
import { type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, scan, test } from "./axe-gallery";
import { goTo } from "./fixtures";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/AJ-E1605");
const T0 = new Date(2026, 10, 1, 15, 0, 0).getTime();

const FIXTURE = {
  accounts: [
    { id: "zcode-glm", provider: "zcode", label: "GLM Pro", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
    { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  ],
  profiles: [],
  sessions: [],
  projects: [],
  stats: { accounts: 2, profiles: 0, active_sessions: 0, ledger_degraded: false },
};

/** ZCode found by its app bundle, never claimed verified. */
const INSTALLS = [
  { provider: "claude-code", display_name: "Claude Code", install_url: "https://claude.com/download", status: "installed", version: "2.1.296", binary: "/usr/local/bin/claude", notes: [], verified_against: ["2.1.x"], kind: "terminal", single_instance_note: null },
  { provider: "zcode", display_name: "ZCode", install_url: "", status: "unverified", version: "0.16.9", binary: "/Applications/ZCode.app/Contents/Resources/glm/zcode.cjs", notes: ["ZCode — built from its engine; not yet checked live"], verified_against: [], kind: "terminal", single_instance_note: null },
];

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function seed(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, installs, theme: t, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_PROVIDER_INSTALLS__ = installs;
      w.__AIJ_PLACES__ = { places: [], sessions: {} };
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: FIXTURE, installs: INSTALLS, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

async function shoot(page: Page, name: string, theme: string) {
  await page.mouse.move(0, 0);
  await page.screenshot({ path: resolve(OUT, `${name}-${theme}.png`) });
  const bad = (await scan(page)).filter((finding) => finding.impact === "critical" || finding.impact === "serious");
  expect(bad.map((finding) => `${finding.id}: ${finding.targets[0]}`), `axe on ${name}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`Add account lists ZCode — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await goTo(page, "Accounts");
    await page.getByTestId("add-account").click();
    await expect(page.getByTestId("provider-cards")).toContainText("ZCode");
    await shoot(page, "add-account-zcode", theme);
  });

  test(`a ZCode App's page — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await goTo(page, "Accounts");
    await page.locator('[data-profile="zcode-glm"]').getByTestId("profile-open").click();
    await expect(page.getByTestId("app-page")).toBeVisible();
    // The app it is, never a CLI: its name and its mark (its adapter's data).
    await expect(page.getByTestId("page-name")).toHaveText("ZCode · GLM Pro");
    await expect(page.getByTestId("app-page").getByTestId("app-kind").first()).toHaveAttribute("data-kind", "desktop");
    // Its app ships no terminal UI: the page says how its sessions run.
    await expect(page.getByTestId("app-page")).toContainText("runs through ZCode's app server");
    await expect(page.getByTestId("app-page")).not.toContainText("runs in a terminal");
    await shoot(page, "app-page-zcode", theme);
  });
}
