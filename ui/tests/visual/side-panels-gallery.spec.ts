/**
 * AJ-E2114 / AJ-E3834 gallery: a page's side column and Bot's two modes,
 * as the coordinator approved them (2026-11-30). A session page at 1024,
 * 1280 and 1440, with Bot open by the room's rule (docked at 1440, floating
 * at 1280 and 1024, the hint at the pin the first time) and pinned docked;
 * the column folded to its edge and floated over the conversation; hidden
 * by the user; Home narrow with its edge and floated column; a pool's
 * inspector folded. Both themes, axe 0 critical/serious on each, and the
 * edge's name at 200 % zoom.
 *
 * 0.5.10 (the maintainer, a repeat complaint: "You can't put an icon that
 * will collapse the panel outside of it"): on Home, a session's page, a
 * pool's page and the Bot page, the column's toggle is inside the column,
 * at its top left, its icon's centre on its first heading's, overlapping
 * nothing; hidden, the edge left in its place has it at its top. Shown
 * and hidden, both themes.
 *
 * Captures go to `AIJ_SIDE_OUT` when it names a folder; without it (the
 * a11y gate in CI) the states are walked and scanned, nothing written.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, goTo } from "./fixtures";
import { askingTurns, workingTurns } from "./fixtures/session-chat";
import { canvasSeed } from "./fixtures/pool-canvas";
import { BOT_NOW, STATES } from "../../src/preview/bot";

const OUT = process.env.AIJ_SIDE_OUT ? resolve(process.env.AIJ_SIDE_OUT) : null;
const T0 = 1_728_800_000_000;

test.beforeAll(() => {
  if (OUT) mkdirSync(OUT, { recursive: true });
});

const conversation = (id: string, extra: Record<string, unknown>) => ({
  id,
  tool: "claude-code",
  account_id: "claude-work",
  account_label: "Work Max",
  project_id: "proj-1",
  cwd: "/Users/you/Dev/web-app",
  title: null,
  git_branch: "main",
  started_ms: T0 - 3_600_000,
  last_activity_ms: T0 - 180_000,
  tokens: { input: 52_000, output: 9_400, cache_read: 210_000, cache_write: 4_100 },
  live: false,
  session_id: null,
  places: [],
  pid: null,
  state: null,
  viewed_ms: null,
  background: false,
  inactive: false,
  ...extra,
});

const member = (id: string) => ({ id, folder: `~/Library/Application Support/ClaudeCodeProfiles/${id}`, plan: null, renewal_date: null, fee_usd: null });
const account = (key: string, ids: string[], extra: Record<string, unknown> = {}) => ({
  key,
  tool: "claude-code",
  state: "signed_in",
  email: "o…@work.com",
  organisation: null,
  reason: null,
  profiles: ids.map(member),
  plan: "Max",
  renewal_date: null,
  fee_usd: null,
  differs: [],
  ...extra,
});

const profile = (id: string, label: string, signedIn = true, provider = "claude-code") => ({
  id,
  provider,
  label,
  plan: null,
  login_state: signedIn ? "logged_in" : "logged_out",
  cleanup_opt_in: false,
  renewal_date: null,
  preview_opt_in: false,
  in_place: true,
});

const asking = conversation("asks-1", {
  title: "Fix the flaky checkout test",
  live: true,
  state: "asks_you",
  places: [{ app: "Claude", app_id: "claude-app", profile: "Work Max", instance: "Work", pid: 4242, label: "Claude · Work" }],
  pid: 4242,
  viewed_ms: T0 - 120_000,
});
const working = conversation("work-1", {
  tool: "codex",
  account_id: "codex-main",
  account_label: "Codex",
  cwd: "/Users/you/Dev/shop-api",
  // A long title: one line, an ellipsis, all of it on hover.
  title: "Add pagination to the orders endpoint with page and limit, a default of 50, a maximum of 200, and the total for page counts",
  live: true,
  state: "working",
  places: [{ app: "ChatGPT", app_id: "chatgpt", profile: "Codex", instance: null, pid: 5151, label: "ChatGPT" }],
  pid: 5151,
  last_activity_ms: T0 - 60_000,
  // Not counted yet: Usage says so, and its tab stays.
  tokens: null,
});
const ended = conversation("ended-1", { title: "Move the orders API to v2", account_id: "claude-personal", account_label: "Personal", last_activity_ms: T0 - 5 * 3_600_000 });

const PAGE_FIXTURE = {
  ...allStatuses,
  // A second profile on Work's account: it shares Work's runway.
  accounts: [...(allStatuses.accounts as unknown[]), profile("claude-work-2", "Work 2"), profile("codex-main", "Codex", true, "codex")],
  conversations: [asking, working, ended],
  subscriptions: [account("work", ["claude-work", "claude-work-2"], { plan: "Max" }), account("me", ["claude-personal"], { email: "o…@me.com", plan: "Pro" })],
  last_messages: {
    "asks-1": { state: "shown", redacted: 1, turns: askingTurns(T0) },
    "work-1": { state: "shown", redacted: 0, layout: "folded", turns: workingTurns(T0) },
    "822e4125-e07d-4866-9954-ec9295efb079": {
      state: "shown",
      redacted: 0,
      turns: [
        { speaker: "you", text: "Read the model from the new store and keep the old one as a fallback." },
        { speaker: "assistant", text: "Done: the read model comes from the store, and the old path stays behind a flag until the migration lands." },
      ],
    },
  },
};

const RUNWAY = (t0: number) => [
  {
    account: "claude-work",
    five_hour: { state: "tracking", percentage: 38, resets_at_ms: t0 + 2 * 3_600_000, burned_tokens: 0, measured_at_ms: t0 - 60_000 },
    weekly: { state: "tracking", percentage: 59, resets_at_ms: t0 + 4 * 86_400_000, burned_tokens: 0, measured_at_ms: t0 - 60_000 },
    renewal: { state: "none", label: "", entered_by_user: false },
    forecast: { state: "none" },
  },
];


async function seed(page: Page, theme: "dark" | "light", width: number, height: number, kept: Record<string, string> = {}) {
  await page.addInitScript(
    ({ fixture, theme, t0, runway, kept }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_SETTINGS__ = {};
      w.__AIJ_QUOTA_DISPLAY__ = runway;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      for (const [key, value] of Object.entries(kept)) localStorage.setItem(key, value);
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: PAGE_FIXTURE, theme, t0: T0, runway: RUNWAY(T0), kept },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width, height });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

async function openAsking(page: Page) {
  await page.getByTestId("rail").locator("[data-conversation-id]").filter({ hasText: "Fix the flaky checkout test" }).first().click();
  await expect(page.getByTestId("conversation-page")).toBeVisible();
}

async function shoot(page: Page, name: string, what: string) {
  await page.mouse.move(0, 0);
  if (OUT) await page.screenshot({ path: resolve(OUT, `${name}.png`) });
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`session, Bot by the room: docked at 1440, the column on its edge, floated — ${theme}`, async ({ page }) => {
    await seed(page, theme, 1440, 900);
    await openAsking(page);
    await page.getByTestId("header-bot").click();
    await expect(page.getByTestId("bot-panel")).toHaveAttribute("data-docking", "docked");
    await expect(page.getByTestId("session-overview")).toHaveAttribute("data-side", "collapsed");
    await expect(page.getByTestId("side-edge")).toBeVisible();
    // One toggle per state: folded, the edge's is the control, none in the header.
    await expect(page.getByTestId("side-toggle")).toHaveCount(0);
    await shoot(page, `session-bot-docked-1440-${theme}`, "Bot docked, the column on its edge");
    await page.getByTestId("side-edge-toggle").click();
    await expect(page.getByTestId("side-float")).toBeVisible();
    await expect(page.getByTestId("side-edge-toggle")).toHaveAttribute("aria-expanded", "true");
    await shoot(page, `session-bot-docked-floated-1440-${theme}`, "the column floated");
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("side-float")).toHaveCount(0);
  });

  for (const [width, height] of [[1280, 800], [1024, 768]] as const) {
    test(`session, Bot floating by the room at ${width}, the hint once, then pinned — ${theme}`, async ({ page }) => {
      await seed(page, theme, width, height);
      await openAsking(page);
      await page.getByTestId("header-bot").click();
      const bot = page.getByTestId("bot-panel");
      await expect(bot).toHaveAttribute("data-docking", "overlay");
      await expect(bot).toHaveAttribute("role", "dialog");
      await expect(page.getByTestId("bot-pin-hint")).toBeVisible();
      // Under the floating Bot the page keeps its own layout.
      await expect(page.getByTestId("session-side")).toBeAttached();
      await shoot(page, `session-bot-floating-${width}-${theme}`, `Bot floating at ${width}`);
      await page.getByTestId("bot-pin").click();
      await expect(bot).toHaveAttribute("data-docking", "docked");
      await expect(page.getByTestId("side-edge")).toBeVisible();
      await shoot(page, `session-bot-pinned-${width}-${theme}`, `Bot pinned at ${width}`);
    });
  }

  test(`session at 1024, no Bot: the column beside the conversation (the page keeps 924 px) — ${theme}`, async ({ page }) => {
    await seed(page, theme, 1024, 768);
    await openAsking(page);
    await expect(page.getByTestId("session-side")).toBeVisible();
    await expect(page.getByTestId("side-edge")).toHaveCount(0);
    await expect(page.getByTestId("side-toggle")).toHaveAttribute("aria-expanded", "true");
    await shoot(page, `session-nobot-1024-${theme}`, "session at 1024, no Bot");
  });

  test(`session, no Bot, the column hidden by the user at 1440 — ${theme}`, async ({ page }) => {
    await seed(page, theme, 1440, 900);
    await openAsking(page);
    await page.getByTestId("side-toggle").click();
    await expect(page.getByTestId("side-edge")).toBeVisible();
    await expect(page.getByTestId("side-toggle")).toHaveCount(0);
    await expect(page.getByTestId("side-edge-toggle")).toBeFocused();
    await shoot(page, `session-hidden-1440-${theme}`, "the column hidden");
    await page.keyboard.press("Alt+Meta+KeyB");
    await expect(page.getByTestId("session-side")).toBeVisible();
  });

  test(`Home narrow (1120, the list open): the right column on its edge, floated — ${theme}`, async ({ page }) => {
    await seed(page, theme, 1120, 800);
    await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "narrow");
    // The needs read (their marks on the edge's icons too), not "Checking what needs you…".
    await expect(page.getByTestId("home-heading")).toHaveText(/need you/);
    await expect(page.getByTestId("side-edge")).toBeVisible();
    await expect(page.getByTestId("side-toggle")).toHaveCount(0);
    await shoot(page, `home-narrow-1120-${theme}`, "Home narrow");
    await page.getByTestId("side-edge-toggle").click();
    await expect(page.getByTestId("side-float").getByTestId("home-side")).toBeVisible();
    await shoot(page, `home-narrow-floated-1120-${theme}`, "Home's column floated");
  });
}

/** The column's toggle is inside the column (`data-side-panel`), the
 * first thing at its top left, its icon centred on `heading` (within
 * 2 px) and clear of it; hidden, the edge has it at its top. Captures
 * both states. */
async function insideTheColumn(page: Page, side: string, heading: string, name: string, theme: string, drawn?: string) {
  const toggle = page.getByTestId("side-toggle");
  await expect(toggle).toHaveCount(1);
  await expect(toggle).toBeVisible();
  const column = page.locator(`[data-side-panel='${side}']`);
  await expect(column.getByTestId("side-toggle")).toHaveCount(1);
  const icon = (await toggle.locator("svg").boundingBox())!;
  const head = (await page.locator(heading).first().boundingBox())!;
  // `drawn`: the box the column draws (a pool's slot is `display: contents`).
  const box = (await (drawn ? page.locator(drawn) : column).first().boundingBox())!;
  // Centred on the heading's line, never over it, inside the column.
  expect(Math.abs(icon.y + icon.height / 2 - (head.y + head.height / 2)), `${name}: the icon's centre on its heading's`).toBeLessThanOrEqual(2);
  expect(icon.x + icon.width, `${name}: clear of its heading`).toBeLessThanOrEqual(head.x);
  expect(icon.x, `${name}: inside the column`).toBeGreaterThanOrEqual(box.x);
  expect(icon.y, `${name}: inside the column`).toBeGreaterThanOrEqual(box.y);
  await shoot(page, `${name}-shown-${theme}`, `${name}, the column shown`);
  await toggle.click();
  const edge = page.getByTestId("side-edge");
  await expect(edge).toBeVisible();
  await expect(page.getByTestId("side-toggle")).toHaveCount(0);
  const back = edge.getByTestId("side-edge-toggle");
  await expect(back).toBeFocused();
  const top = (await edge.boundingBox())!;
  const at = (await back.boundingBox())!;
  expect(at.y - top.y, `${name}: the edge's toggle at its top`).toBeLessThanOrEqual(12);
  await shoot(page, `${name}-hidden-${theme}`, `${name}, the column hidden`);
  await back.click();
  await expect(page.getByTestId("side-toggle")).toBeVisible();
}

for (const theme of ["dark", "light"] as const) {
  test(`the toggle is inside the column: Home, a session — ${theme}`, async ({ page }) => {
    await seed(page, theme, 1440, 900);
    await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
    await expect(page.getByTestId("home-heading")).toHaveText(/need you/);
    await expect(page.getByTestId("home-apps")).toBeVisible();
    await insideTheColumn(page, "home", "#home-apps-h", "inside-home", theme);
    await openAsking(page);
    await expect(page.getByTestId("session-side")).toBeVisible();
    await insideTheColumn(page, "session", "[data-testid='switch-account']", "inside-session", theme);
  });

  test(`the toggle is inside the column: a pool — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ theme, seed, t0 }) => {
        Object.assign(window, seed);
        localStorage.setItem("aij.theme", theme);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { theme, seed: canvasSeed(T0), t0: T0 },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await expect(page.getByTestId("rail")).toBeVisible();
    await goTo(page, "Pools");
    await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
    await expect(page.getByTestId("pool-canvas")).toBeVisible();
    await expect(page.getByTestId("pool-inspector")).toBeVisible();
    const heading = (await page.locator("#pool-inspector-title").isVisible()) ? "#pool-inspector-title" : "#pool-checklist-title, #pool-ready-title";
    await insideTheColumn(page, "pool", heading, "inside-pool", theme, "[data-testid='pool-inspector']");
  });

  test(`the toggle is inside the column: the Bot page — ${theme}`, async ({ page }) => {
    const state = STATES.full!;
    await page.addInitScript(
      ({ fixture, theme, now, state }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_BOT__ = JSON.parse(JSON.stringify(state.bot));
        w.__AIJ_AI_JOBS__ = state.jobs;
        w.__AIJ_WATCH_VIEW__ = state.watches ?? {};
        localStorage.setItem("aij.theme", theme);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => now;
      },
      { fixture: allStatuses, theme, now: BOT_NOW, state },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 860 });
    await page.goto("/");
    await page.getByTestId("header-bot").click();
    await page.getByTestId("bot-expand").click();
    await expect(page.getByTestId("bot-page-side")).toBeVisible();
    await insideTheColumn(page, "bot", "[data-testid='bot-page-side'] h3", "inside-bot", theme);
    await page.getByRole("radio", { name: /What Bot remembers/ }).click();
    await expect(page.getByTestId("bot-memory-side")).toBeVisible();
    await insideTheColumn(page, "bot-memory", "[data-testid='bot-memory-side'] .section-label", "inside-bot-memory", theme);
    await page.getByTestId("bot-memory-view").getByRole("radio", { name: "Map" }).click();
    await expect(page.getByTestId("bot-map-side")).toBeVisible();
    await insideTheColumn(page, "bot-map", "[data-testid='bot-map-side'] > div:first-child > :not(button)", "inside-bot-map", theme);
  });
}

test("at 200 % text the edge's name is whole or gives way to the icon alone, never cut", async ({ page }) => {
  await seed(page, "light", 720, 450);
  await page.evaluate(() => {
    document.documentElement.style.fontSize = "200%";
  });
  await openAsking(page);
  const edge = page.getByTestId("side-edge");
  await expect(edge).toBeVisible();
  const label = page.getByTestId("side-edge-label");
  const whole = await label.evaluate((el) => el.scrollHeight <= el.clientHeight + 1);
  await expect(label).toHaveAttribute("data-fits", whole ? "true" : "false");
  await expect(page.getByTestId("side-edge-toggle")).toHaveAttribute("aria-label", /About this session/);
  await edge.scrollIntoViewIfNeeded();
  if (OUT) await edge.screenshot({ path: resolve(OUT, "session-edge-zoom200-light.png") });
});
