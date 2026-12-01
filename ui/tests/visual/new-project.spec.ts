import { expect, test } from "@playwright/test";
import { allStatuses, type FixtureSet, expectRail } from "./fixtures";

/**
 * AJ-E305 quality gate — flow (b) as a TESTED CONTRACT: New project
 * in ≤ 3 clicks (tile → New session's Start, 0.5.1 F68), opened with ⌘⇧N (D-50) from
 * anywhere, the recommended account preselected (last-used on the
 * dir), and the funnel seam complete (open → pick-dir → launch).
 * The no-Account state detours inline into the add-account flow and
 * keeps the pending directory (Req.7).
 */

const noProfiles: FixtureSet = {
  ...allStatuses,
  accounts: [],
  profiles: [],
  projects: [
    {
      id: "proj-1",
      root: "/Users/dev/ai-juggler",
      name: "ai-juggler",
      last_activity_ms: 1_728_800_000_000,
      active_instance: null,
      accounts_used: [],
      instance_count: 0,
      history_sessions: 0, history_last_used_ms: null, repo: null,
    },
  ],
};

for (const theme of ["dark", "light"] as const) {
  test(`flow (b): ⌘⇧N → tile → Start session in ≤3 clicks, funnel complete — ${theme}`, async ({
    page,
  }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        const log: string[] = [];
        w.__funnelLog = log;
        window.addEventListener("aij:funnel", (event) => {
          const detail = (event as CustomEvent<{ flow: string; step: string }>).detail;
          log.push(`${detail.flow}:${detail.step}`);
        });
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow

    // ⌘⇧N (D-50) is a keyboard summon — not a click.
    // The ⌘⇧N handler mounts with the shell — wait for it (AJ-E806:
    // pressing during the first frames after load is a test race).
    await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
    await page.keyboard.press("Meta+Shift+N");
    await expect(page.getByRole("heading", { name: "New project" })).toBeVisible();

    let clicks = 0;
    // Click 1: the recent-dir tile (ai-juggler, last used with Work Max).
    // AJ-E3619 rank 24: the newest folder is chosen; Continue takes it.
    await expect(page.getByRole("radio", { name: "ai-juggler" })).toBeChecked();
    await page.getByTestId("new-project-continue").click();
    clicks += 1;
    // 0.5.1 F68: New session opens on that folder and picks the App by
    // its one rule (the one last used there), said with its why.
    await expect(page.getByTestId("new-session-sheet")).toBeVisible();
    await expect(page.getByTestId("new-session-sentence")).toContainText("ai-juggler");
    await expect(page.getByTestId("launch-app")).toContainText("Work Max");

    // Click 2: Start (the chosen App + the dir).
    await page.getByTestId("launch-now").click();
    clicks += 1;
    // Preview mode has no backend — the honest error, after the
    // launch was attempted (the click contract is what's pinned).
    await expect(page.getByText("Preview mode — no backend connected.")).toBeVisible();

    expect(clicks).toBeLessThanOrEqual(3);
    expect(clicks).toBe(2);

    const funnel = (await page.evaluate(() =>
      (window as unknown as { __funnelLog: string[] }).__funnelLog,
    )) as string[];
    for (const step of ["b-new-project:open", "b-new-project:pick-dir", "b-new-project:launch"]) {
      expect(funnel).toContain(step);
    }
    const indexes = ["b-new-project:open", "b-new-project:pick-dir", "b-new-project:launch"].map(
      (step) => funnel.indexOf(step),
    );
    expect(indexes).toEqual([...indexes].sort((a, b) => a - b));
  });

  test(`flow (b): no Account detours inline and keeps the pending project — ${theme}`, async ({
    page,
  }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_RECIPES__ = [];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: noProfiles, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    // The ⌘⇧N handler mounts with the shell — wait for it (AJ-E806:
    // pressing during the first frames after load is a test race).
    await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
    await page.keyboard.press("Meta+Shift+N");
    await expect(page.getByRole("heading", { name: "New project" })).toBeVisible();
    // AJ-E3619 rank 24 (D-127): with no App, Continue isn't offered; the
    // detour is the sheet's way on from the start, the newest folder chosen.
    await expect(page.getByTestId("new-project-continue")).toHaveCount(0);
    await expect(page.getByRole("radio", { name: "ai-juggler" })).toBeChecked();
    await expect(page.getByTestId("no-account-detour")).toBeVisible();
    // AJ-E3201: the detour's words name what is set up, an app.
    await page.getByTestId("no-account-detour").getByRole("button", { name: "Add an app" }).click();
    // The add-account flow (d) opens INLINE — over the sheet, which
    // keeps the pending directory (Req.7; AJ-E1022: Add account's steps).
    await expect(page.getByTestId("first-run")).toHaveAttribute("data-mode", "add");
    // Leaving it returns to the sheet, the folder still chosen.
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("first-run")).toHaveCount(0);
    // The folder still chosen (AJ-E3619: its card, no "Starting in" line).
    await expect(page.getByRole("radio", { name: "ai-juggler" })).toBeChecked();
  });
}
