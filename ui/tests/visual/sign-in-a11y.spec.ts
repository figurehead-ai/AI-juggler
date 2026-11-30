import { expect, test } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { readyHome, type FixtureSet } from "./fixtures";

/**
 * AJ-E1615 R4: the a11y gate on the Sign in terminal page, the screen
 * the sign-in fixes touched besides Home and the rail (whose axe runs are
 * in a11y.spec.ts). Home's Needs-you row opens it by its own Sign in
 * button; axe reports no critical or serious violation, in both themes.
 * A Kimi Code App signs in, so the page names its own tool.
 */
const fixture: FixtureSet = {
  ...readyHome,
  accounts: [
    { id: "kimi-a", provider: "kimi-code", label: "lab A", plan: null, login_state: "logged_out" },
    { id: "a2", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in" },
  ],
};

async function seriousOf(page: import("@playwright/test").Page) {
  const scan = async () =>
    (await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze()).violations.filter(
      (v) => ["serious", "critical"].includes(v.impact ?? ""),
    );
  let serious = await scan();
  // AJ-E806: one confirmatory re-scan after a settle beat.
  if (serious.length > 0) {
    await page.waitForTimeout(400);
    serious = await scan();
  }
  return serious;
}

for (const theme of ["dark", "light"] as const) {
  test(`sign-in terminal page — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture: f, theme: t }) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = f;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    const row = page.getByRole("listitem", { name: /lab A needs its sign-in/ }).or(page.getByRole("group", { name: /lab A needs its sign-in/ }));
    await row.first().getByRole("button", { name: /^Sign in to .*lab A$/ }).click();
    const panel = page.getByTestId("sign-in-panel");
    await expect(panel).toBeVisible();
    await expect(panel).toContainText("Kimi Code");
    await expect(panel).not.toContainText("Anthropic");
    const serious = await seriousOf(page);
    expect(serious.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
  });
}
