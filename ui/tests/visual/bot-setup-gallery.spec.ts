/**
 * AJ-E3871: setting AI Juggler up with Bot, in both themes at 1280:
 * Bot's start screen with the one-time offer and with Continue setup,
 * each step's card under Bot's answer (the pool step disabled with its
 * reason when there is no project yet), a card once its step is done,
 * the Keep running step opened inside its card (permissions open the
 * setup wizard at its own step), and the line under an answer without a
 * card. Axe on each (0 critical or serious). Mocked
 * data only: nothing is looked up, written or downloaded.
 *
 * Captures go to `AIJ_BOT_SETUP_OUT` when it names a folder (the gallery
 * family 99-bot-setup); without it the states are walked and scanned.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { BOT_NOW, STATES } from "../../src/preview/bot";
import { allStatuses } from "./fixtures";

const OUT = process.env.AIJ_BOT_SETUP_OUT ? resolve(process.env.AIJ_BOT_SETUP_OUT) : null;

test.beforeAll(() => {
  if (OUT) mkdirSync(OUT, { recursive: true });
});

const ORDER = ["name", "apps", "add", "permissions", "keep_running", "pools", "reports", "tasks", "tour"];

/** Each step's card as the backend builds it (`bot::setup::card`), and
 * Bot's answer above it, as a model would write it. */
const STEPS: Record<string, { title: string; page: string; answer: string; asked: string }> = {
  add: { title: "Adding your apps", page: "first-run", asked: "Next setup step", answer: "Next, let's bring in your apps. I see the Claude app and the ChatGPT app on this computer; adding them lets AI Juggler show their sessions and usage in one place." },
  permissions: { title: "Permissions", page: "first-run", asked: "Next setup step", answer: "A few permissions make AI Juggler more useful, like jumping straight to a session's own window. Each one is optional, and I'll show you the dialog before your computer asks." },
  keep_running: { title: "Keep running", page: "keep-work-going", asked: "Next setup step", answer: "AI Juggler can keep working sessions going: it starts with your computer and keeps it awake while an agent works. Here are the switches." },
  pools: { title: "Pools", page: "pools", asked: "Next setup step", answer: "Pools let several agents share one plan of tasks in a project. AI Juggler never starts, stops or types into your sessions for a pool; your agents pick up the work." },
  reports: { title: "Reports and notifications", page: "bot", asked: "Next setup step", answer: "I write you a briefing on each project: what moved, what's stuck, what needs you. You choose how often and what's in it, and whether you get a notification." },
  tasks: { title: "Tasks", page: "tasks", asked: "Next setup step", answer: "Your agents write and run tasks themselves; AI Juggler shows them under Tasks in the header so you can see what's planned, working and blocked. There's nothing to set here." },
  tour: { title: "A quick tour", page: "whats-open", asked: "Next setup step", answer: "Last one: a one-minute tour of the screens, if you'd like it. You've set up everything else you wanted." },
};

const NO_PROJECT = "Pools need a project first: work in a project folder in any of your apps, and it shows up here.";

interface Walk {
  state: string;
  done: string[];
  skipped?: string[];
}

function info(walk: Walk) {
  const skipped = walk.skipped ?? [];
  const next = ORDER.find((id) => !walk.done.includes(id) && !skipped.includes(id)) ?? null;
  return { state: walk.state, next, number: next ? ORDER.indexOf(next) : 0, of: 8, done: walk.done, skipped };
}

function turn(id: string, question: string, answer: string, card: unknown) {
  return {
    id, cursor: id, at_ms: BOT_NOW - 30_000, question, lang: "en", outcome: "answered", scope: null, rows: [], total: 0, tallies: [], unknown: null, shortcut: null,
    looked: { reach: "run", scope: null, memories: 1, run: `run-${id}`, steps: 2, records: 0 },
    written: { parts: [{ text: answer, cites: [] }], model_name: "Apple's on-device model", on_this_mac: true },
    memory: null, used: [], live: false, redacted: false, flagged: false, card,
  };
}

async function open(page: Page, theme: "dark" | "light", seed: { turns: unknown[]; walk: Walk | null }): Promise<void> {
  const ready = STATES.empty!;
  await page.addInitScript(
    ({ fixture, theme: t, now, jobs, turns, setup }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_BOT__ = { turns };
      w.__AIJ_AI_JOBS__ = jobs;
      w.__AIJ_BOT_SETUP__ = setup ? { info: setup } : {};
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => now;
    },
    { fixture: allStatuses, theme, now: BOT_NOW, jobs: ready.jobs, turns: seed.turns, setup: seed.walk ? info(seed.walk) : null },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto("/");
  await page.getByTestId("header-bot").click();
  await expect(page.getByTestId("bot-panel")).toBeVisible();
}

async function shot(page: Page, name: string): Promise<void> {
  await page.mouse.move(0, 0);
  await page.waitForTimeout(150);
  if (OUT) await page.screenshot({ path: `${OUT}/${name}-1280.png` });
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`), `axe on ${name}`).toEqual([]);
}

for (const theme of ["dark", "light"] as const) {
  test(`the offer, once, on Bot's start screen — ${theme}`, async ({ page }) => {
    await open(page, theme, { turns: [], walk: null });
    await expect(page.getByTestId("bot-setup-offer")).toBeVisible();
    await shot(page, `offer-${theme}`);
  });

  test(`Continue setup, part-way — ${theme}`, async ({ page }) => {
    await open(page, theme, { turns: [], walk: { state: "paused", done: ["name", "apps", "add"], skipped: ["permissions"] } });
    await expect(page.getByTestId("bot-setup-entry")).toContainText("Continue setup");
    await shot(page, `continue-${theme}`);
  });

  for (const [topic, step] of Object.entries(STEPS)) {
    test(`the ${topic} step's card — ${theme}`, async ({ page }) => {
      const number = ORDER.indexOf(topic);
      const blocked = topic === "pools" ? NO_PROJECT : null;
      const card = { card: "setup", topic, number, of: 8, title: step.title, page: step.page, blocked };
      const done = ORDER.slice(0, number);
      await open(page, theme, { turns: [turn(`t-${topic}`, step.asked, step.answer, card)], walk: { state: "walking", done } });
      const shown = page.getByTestId("bot-setup-card");
      await expect(shown).toBeVisible();
      await shown.scrollIntoViewIfNeeded();
      if (topic === "pools") await expect(page.getByTestId("bot-setup-primary")).toBeDisabled();
      await shot(page, `card-${topic}-${theme}`);
    });
  }

  test(`a step done: Done, then Next step — ${theme}`, async ({ page }) => {
    const step = STEPS.reports!;
    const card = { card: "setup", topic: "reports", number: 6, of: 8, title: step.title, page: step.page, blocked: null };
    await open(page, theme, { turns: [turn("t-done", step.asked, step.answer, card)], walk: { state: "walking", done: [...ORDER.slice(0, 6), "reports"] } });
    await expect(page.getByTestId("bot-setup-step-done")).toContainText("Done.");
    await page.getByTestId("bot-setup-card").scrollIntoViewIfNeeded();
    await shot(page, `card-done-${theme}`);
  });

  test(`keep running opened inside the card: the wizard's switches and Usage readings — ${theme}`, async ({ page }) => {
    const step = STEPS.keep_running!;
    const card = { card: "setup", topic: "keep_running", number: 4, of: 8, title: step.title, page: step.page, blocked: null };
    await open(page, theme, { turns: [turn("t-keep", step.asked, step.answer, card)], walk: { state: "walking", done: ORDER.slice(0, 4) } });
    await page.getByTestId("bot-setup-primary").click();
    await expect(page.getByTestId("usage-app-launch")).toBeVisible();
    await page.getByTestId("bot-setup-card").scrollIntoViewIfNeeded();
    await shot(page, `card-keep-running-open-${theme}`);
  });

  test(`permissions open setup at its Permissions step — ${theme}`, async ({ page }) => {
    const step = STEPS.permissions!;
    const card = { card: "setup", topic: "permissions", number: 3, of: 8, title: step.title, page: step.page, blocked: null };
    await open(page, theme, { turns: [turn("t-perm", step.asked, step.answer, card)], walk: { state: "walking", done: ORDER.slice(0, 3) } });
    await page.getByTestId("bot-setup-primary").click();
    await expect(page.getByTestId("setup-title")).toBeVisible();
  });

  test(`under way, an answer without a card has the walk's line — ${theme}`, async ({ page }) => {
    const answer = "Nice to meet you, Sam. Which AI apps do you use? I already see the Claude app, the ChatGPT app and Cursor on this computer.";
    await open(page, theme, { turns: [turn("t-foot", "Call me Sam", answer, null)], walk: { state: "walking", done: ["name"] } });
    await expect(page.getByTestId("bot-setup-foot")).toContainText("Setting up · 1 of 8");
    await shot(page, `foot-${theme}`);
  });
}
