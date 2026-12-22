/**
 * 0.5.11 (the maintainer's Accounts: the third App's name cut to five
 * letters beside its count and buttons): an App row under an Account with a long
 * name, in a narrow window. The name shows whole whenever it alone fits
 * the row (what follows wraps under it as one group), the count and the
 * buttons stay on one line each, and nothing wraps a word to a line.
 * `AIJ_SHOTS=<dir>` also writes each width's card there.
 */
import { expect, test } from "@playwright/test";
import { allStatuses, goTo } from "./fixtures";

const T0 = 1_728_800_000_000;
const LONG = { id: "claude-book", provider: "claude-code", label: "Acme Studio Client Workspace", plan: "max-20x", login_state: "logged_in" };
const NAME = `Claude Code CLI · ${LONG.label}`;

for (const width of [560, 760, 1280]) {
  test(`an App with a long name keeps it whole — ${width}`, async ({ page }) => {
    const fixture = {
      ...allStatuses,
      accounts: [...allStatuses.accounts.slice(0, 2), LONG, ...allStatuses.accounts.slice(2)],
      profiles: [...allStatuses.profiles, { id: "p-9", name: "Main", account_id: LONG.id, account_label: LONG.label, provider: "claude-code", model: null, default_cwd: null }],
    };
    await page.addInitScript(
      ({ fixture, t0 }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", "dark");
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture, t0: T0 },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "dark" });
    await page.setViewportSize({ width, height: 900 });
    await page.goto("/");
    await goTo(page, "Accounts");
    const row = page.locator(`[data-testid="profile-row"][data-profile="${LONG.id}"]`);
    await row.scrollIntoViewIfNeeded();
    const label = row.getByTestId("account-label");
    await expect(label).toHaveText(NAME);
    if (process.env.AIJ_SHOTS) {
      await page.getByTestId("account-card").filter({ has: row }).screenshot({ path: `${process.env.AIJ_SHOTS}/long-name-${width}.png` });
    }
    // Whole: nothing of it is cut off.
    const cut = await label.evaluate((el) => el.scrollWidth > el.clientWidth + 1);
    expect(cut, `${NAME} is cut at ${width} px`).toBe(false);
    // The count and the buttons, each on one line.
    for (const id of ["account-activity", "profile-open"]) {
      const box = await row.getByTestId(id).evaluate((el) => ({ h: el.getBoundingClientRect().height, line: parseFloat(getComputedStyle(el).lineHeight) || 20 }));
      expect(box.h, `${id} on one line at ${width} px`).toBeLessThan(box.line * 1.9 + 12);
    }
  });
}
