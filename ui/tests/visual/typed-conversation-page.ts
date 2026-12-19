/**
 * The typed conversation's page (AJ-E3401), shared by its gallery and by
 * the WebKit check of its pictures (0.5.7 item 1e): the session, its
 * fixture, opening it from the rail, and waiting for its pictures.
 */
import { expect, type Page } from "@playwright/test";
import { allStatuses } from "./fixtures";
import { typedTurns } from "./fixtures/typed-conversation";

export const T0 = 1_728_800_000_000;

export const session = {
  open: true,
  id: "typed-1",
  tool: "claude-code",
  account_id: "claude-work",
  account_label: "Work Max",
  project_id: "proj-1",
  cwd: "/Users/you/Dev/web-app",
  title: "Fix the checkout total",
  git_branch: "main",
  started_ms: T0 - 3_600_000,
  last_activity_ms: T0 - 60_000,
  tokens: { input: 52_000, output: 9_400, cache_read: 210_000, cache_write: 4_100 },
  live: true,
  session_id: null,
  places: [{ app: "Claude", app_id: "claude-app", profile: "Work Max", instance: "Work", pid: 4242, label: "Claude · Work" }],
  pid: 4242,
  state: "idle",
  viewed_ms: T0 - 120_000,
  background: false,
  inactive: false,
};

export const FIXTURE = {
  ...allStatuses,
  conversations: [session],
  last_messages: { "typed-1": { state: "shown", redacted: 0, turns: typedTurns(T0) } },
};

/** Opens the typed conversation at `width` in `theme`. */
export async function open(page: Page, theme: "dark" | "light", width: number, fixture: typeof FIXTURE = FIXTURE) {
  await page.addInitScript(
    ({ fixture, theme, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_SETTINGS__ = {};
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
  await page.getByTestId("rail").locator("[data-conversation-id]").filter({ hasText: "Fix the checkout total" }).first().click();
  await expect(page.getByTestId("conversation-page")).toBeVisible();
  await expect(page.getByTestId("last-turn")).toHaveCount(2);
}

/** Every picture in view drawn (the preview draws them on a canvas). */
export async function picturesDrawn(page: Page) {
  const scroll = page.getByTestId("last-messages-scroll");
  for (const at of [0, 0.5, 1]) {
    await scroll.evaluate((box, at) => {
      box.scrollTop = (box.scrollHeight - box.clientHeight) * at;
    }, at);
    await page.waitForTimeout(150);
  }
  await expect(page.locator("[data-testid='conversation-image'][data-state='shown']")).toHaveCount(2);
}
