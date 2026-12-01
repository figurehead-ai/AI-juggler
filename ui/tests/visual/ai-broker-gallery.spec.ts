/**
 * AJ-E3835 R5 (ADR-0041 §7): the AI broker in the window, both themes at
 * 1280: the Models card while the model writes a feed summary and Bot's
 * question, two feed summaries and the digest wait (the card says
 * "Running", the job's line "Writing a feed summary", the waiting line
 * under it); and Bot's header while its own question waits behind the
 * feed summary ("Waiting for the feed summary to finish"). Then axe on
 * each (0 critical or serious). Mocked data only: nothing runs a model.
 *
 * Captures go to `test-results/ai-broker-gallery/` (the folder the
 * Docker visual gate mounts: `scripts/visual_gate.sh -c
 * playwright.config.ts tests/visual/ai-broker-gallery.spec.ts`), or to
 * `AIJ_BROKER_OUT` when it names one.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { STATES as MODELS } from "../../src/preview/ai-models";
import { BOT_NOW, STATES as BOT } from "../../src/preview/bot";
import type { AiBrokerInfo } from "../../src/lib/ipc/ai-broker";
import { allStatuses, goTo } from "./fixtures";

const OUT = resolve(process.env.AIJ_BROKER_OUT ?? "test-results/ai-broker-gallery");
const T0 = Date.UTC(2026, 10, 19, 12);
const WIDTH = 1280;

test.beforeAll(() => {
  mkdirSync(OUT, { recursive: true });
});

async function axeClean(page: Page, what: string): Promise<void> {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`), `axe on ${what}`).toEqual([]);
}

/** Bot's question waits 2.4 s behind a feed summary, as the Models
 * card's busy state, on Bot's clock. */
function botBroker(): AiBrokerInfo {
  const busy = structuredClone(MODELS.busy!.broker!);
  const shift = BOT_NOW - T0;
  return {
    ...busy,
    running: busy.running && { ...busy.running, since_ms: busy.running.since_ms + shift },
    waiting: busy.waiting.map((wait) => ({ ...wait, since_ms: wait.since_ms + shift })),
  };
}

for (const theme of ["dark", "light"] as const) {
  test(`broker models busy — ${theme}`, async ({ page }) => {
    const state = MODELS.busy!;
    await page.addInitScript(
      ({ fixture, theme: t, t0, state: s }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_AI_CATALOG__ = s.catalog;
        w.__AIJ_AI_MODELS__ = s.models;
        w.__AIJ_AI_JOBS__ = s.jobs;
        w.__AIJ_AI_ENGINE__ = s.engine;
        w.__AIJ_AI_BROKER__ = s.broker;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        localStorage.setItem("aij.settings.pane", "ai-models");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, theme, t0: T0, state },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: WIDTH, height: 800 });
    await page.goto("/");
    await goTo(page, "Settings");
    const card = page.getByTestId("models-bot");
    await expect(card.getByTestId("models-broker-doing")).toHaveText("Writing a feed summary");
    await expect(card.getByTestId("models-bot-state")).toContainText("Running");
    await expect(card).not.toContainText("Answering");
    await expect(card.getByTestId("models-broker-waiting")).toHaveText("Waiting: Bot, 2 feed summaries, the digest");
    await page.waitForTimeout(150);
    await page.screenshot({ path: `${OUT}/models-busy-${theme}.png` });
    await card.screenshot({ path: `${OUT}/models-busy-card-${theme}.png` });
    await axeClean(page, `models busy ${theme}`);
  });

  test(`broker bot waiting — ${theme}`, async ({ page }) => {
    const state = BOT.narrow!;
    await page.addInitScript(
      ({ fixture, theme: t, now, bot, jobs, engine, broker }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        // The answer is held: Bot's question stays asked.
        w.__AIJ_BOT__ = { ...JSON.parse(JSON.stringify(bot)), hold: true };
        w.__AIJ_AI_JOBS__ = jobs;
        w.__AIJ_AI_ENGINE__ = engine;
        w.__AIJ_AI_BROKER__ = broker;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => now;
      },
      { fixture: allStatuses, theme, now: BOT_NOW, bot: state.bot, jobs: state.jobs, engine: MODELS.busy!.engine, broker: botBroker() },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: WIDTH, height: 860 });
    await page.goto("/");
    await page.getByTestId("header-bot").click();
    const panel = page.getByTestId("bot-panel");
    await expect(panel).toBeVisible();
    await page.getByTestId("bot-input").fill("what needs me");
    await page.getByTestId("bot-send").click();
    await expect(page.getByTestId("bot-engine")).toContainText("Waiting for the feed summary to finish");
    await page.waitForTimeout(150);
    await page.screenshot({ path: `${OUT}/bot-waiting-${theme}.png` });
    await panel.screenshot({ path: `${OUT}/bot-waiting-panel-${theme}.png` });
    await axeClean(page, `bot waiting ${theme}`);
  });
}
