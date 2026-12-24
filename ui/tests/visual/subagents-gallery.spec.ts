/**
 * AJ-E1520 gallery: who works for a session. The tab: one line of counts,
 * the session at the root, what works now (its subagents and the sessions
 * it started, theirs under them), what finished by day; a search, most
 * tokens first, nothing matching; a subagent's own page (working with its
 * processes, done with its result and files, failed with its reason) and
 * its conversation; the Usage tab's line to them; a session of 437.
 *
 * Then the Overview's list beside the same tab, in the five states the
 * 2026-12-24 complaint asked for (a started session at work, nothing
 * working, 374 finished, one failed, none at all) and with started
 * sessions in every state a rail row has, each checked to say one
 * number on the tab, the Overview, the header's line and the rail's row.
 * Both themes, 1280×800 and 1024×700, axe 0 critical/serious on each.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, gate, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, expectRail } from "./fixtures";
import { session as THEIRS } from "./typed-conversation-page";
import { agent, RUNNING_CONVERSATION, SESSION_T0, SUBAGENT_ITEMS as ITEMS } from "./fixtures/session-calm";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/88-subagents");
const T0 = SESSION_T0;
const SESSION = "sess-2";
/** The running session's conversation (fixtures.ts). */
const CONVERSATION = RUNNING_CONVERSATION;
const MIN = 60_000;

/** A session the size of the largest seen: 437 in 40 turns. */
const BIG = Array.from({ length: 437 }, (_, n) =>
  agent(`g${n}`, {
    task: `Part ${n} of the migration: move the ${["cart", "tax", "orders", "users", "search"][n % 5]} module`,
    status: n < 3 ? "running" : n % 97 === 5 ? "failed" : "done",
    started_ms: T0 - n * 3 * MIN,
    ended_ms: n < 3 ? null : T0 - n * 3 * MIN + 2 * MIN,
    duration_ms: n < 3 ? 2 * MIN : 2 * MIN,
    own_tokens: 20_000 + ((n * 7919) % 90_000),
    asked: `Turn ${Math.floor(n / 11)}: move the next modules`,
    asked_ms: T0 - Math.floor(n / 11) * 33 * MIN,
  }),
);

const text = (speaker: string, words: string, at: number) => ({ speaker, blocks: [{ kind: "text", text: words, steps: [], hidden: 0 }], at_ms: at, model: null });

const FIXTURE = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) => (session.id === SESSION ? { ...session, subtask_count: 3 } : session)),
  subagents: {
    [CONVERSATION]: {
      live: true,
      session_tokens: 2_100_000,
      items: ITEMS,
      turns: {
        n1: [
          text("you", "Find where the suite's fixtures are written.", T0 - 8 * MIN),
          { speaker: "assistant", blocks: [{ kind: "text", text: "They're written by `tests/fixtures/build.ts` before each run.", steps: [], hidden: 0 }], at_ms: T0 - 7 * MIN, model: null },
        ],
      },
    },
    big: { live: true, session_tokens: 30_000_000, items: BIG },
  },
};

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function seed(page: Page, theme: "dark" | "light", size = { width: 1280, height: 800 }, fixture: unknown = FIXTURE) {
  await page.addInitScript(
    ({ fixture, theme, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.density", "comfortable");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expectRail(page);
}

async function shoot(page: Page, name: string, theme: string, size = "1280x800") {
  await page.mouse.move(0, 0);
  await page.screenshot({ path: resolve(OUT, `${name}-${size}-${theme}.png`) });
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${name}`).toEqual([]);
}

async function openTab(page: Page, folded = false) {
  // The open rail settled first: Needs you arriving after the click pushed
  // the selected row back out of view (CI, #198). Folded (1024), it has
  // no Needs you list.
  if (!folded) await expect(page.getByTestId("rail-needs-you")).toContainText(/Needs you\s*5/);
  await page.locator(`[data-instance-id="${SESSION}"]`).first().click();
  if (!folded) await expect(page.locator("[data-testid='rail'] [data-rail-selected='true']").first()).toBeInViewport();
  await page.getByRole("tab", { name: "Subagents" }).click();
  await expect(page.getByTestId("session-subagents")).toBeVisible();
}

for (const theme of ["dark", "light"] as const) {
  test(`the Subagents tab: what works first, then the days, a search, most tokens, none matching — ${theme}`, gate("88-subagents"), async ({ page }) => {
    await seed(page, theme);
    await openTab(page);
    const tab = page.getByTestId("session-subagents");
    await expect(tab.getByTestId("subagents-summary")).toHaveText("3 working now·10 subagents");
    await expect(tab.getByTestId("tree-root")).toContainText("This session");
    await expect(tab.getByTestId("tree-heading")).toHaveText(["Working now3", "Finished7"]);
    await expect(tab.getByTestId("tree-day").first()).toHaveAttribute("data-open", "true");
    await shoot(page, "tab-tree", theme);
    await tab.getByTestId("subagents-search").fill("file:tax.ts");
    await expect(tab.getByTestId("subagent-row")).toHaveCount(1);
    await shoot(page, "tab-search", theme);
    await tab.getByTestId("subagents-search").fill("");
    await tab.getByTestId("subagents-sort").click();
    await page.getByRole("menuitemradio", { name: /Most tokens/ }).click();
    // One list, the most first: no days.
    await expect(tab.getByTestId("subagent-row")).not.toHaveCount(1);
    await expect(tab.getByTestId("tree-day")).toHaveCount(0);
    await shoot(page, "tab-most-tokens", theme);
    await page.getByRole("radio", { name: /Needs attention/ }).click();
    await tab.getByTestId("subagents-search").fill("nothing like this");
    await expect(tab.getByTestId("subagents-none-match")).toBeVisible();
    await shoot(page, "tab-none-match", theme);
  });

  test(`a subagent's page: running with its processes, done with its result, failed, its conversation — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await openTab(page);
    await page.getByTestId("subagent-task").filter({ hasText: "Run the full test suite" }).click();
    await expect(page.getByTestId("subagent-title")).toHaveText("Run the full test suite and report failures");
    await expect(page.getByTestId("subagent-process")).toBeVisible();
    await shoot(page, "detail-running", theme);
    await page.getByTestId("subagent-child").filter({ hasText: "Find where" }).click();
    await expect(page.getByTestId("subagent-result")).toBeVisible();
    await shoot(page, "detail-done", theme);
    await page.getByTestId("subagent-open-conversation").click();
    await expect(page.getByTestId("last-turn")).toHaveCount(2);
    await shoot(page, "detail-conversation", theme);
    await page.getByTestId("subagent-back").click();
    // Esc goes back one step (AJ-E2811 R1): to the parent's page, then the list.
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("subagent-title")).toHaveText("Run the full test suite and report failures");
    await page.keyboard.press("Escape");
    await page.getByTestId("subagent-task").filter({ hasText: "Review how parse errors" }).click();
    await expect(page.getByTestId("subagent-failure")).toBeVisible();
    await shoot(page, "detail-failed", theme);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("session-subagents")).toBeVisible();
  });

  test(`the narrower window, the Usage tab's line, and the session's line — ${theme}`, async ({ page }) => {
    await seed(page, theme, { width: 1024, height: 700 });
    await openTab(page, true);
    await shoot(page, "tab-tree", theme, "1024x700");
    await page.getByTestId("subagent-task").filter({ hasText: "Run the full test suite" }).click();
    await shoot(page, "detail-running", theme, "1024x700");
    await page.keyboard.press("Escape");
    await page.getByRole("tab", { name: "Usage" }).click();
    await expect(page.getByTestId("usage-subagents-line")).toContainText("of this session's tokens");
    // AJ-E2812 R1: the three that used most, each a link to its page.
    await expect(page.getByTestId("usage-subagents-most")).toContainText("Used most:");
    await shoot(page, "usage-line", theme, "1024x700");
    await page.getByTestId("usage-subagents-open").click();
    await expect(page.getByTestId("subagents-sort")).toHaveAttribute("data-value", "tokens");
  });

  test(`the session's row says three subagents work, and its page's line opens their tab — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    // AJ-E1554: the row's mark is "3", its name says it whole.
    const count = page.getByRole("button", { name: "Open its subagents: 3 subagents working" });
    await expect(count).toBeVisible();
    // The rail settled first: Needs you arriving later pushes rows down.
    await expect(page.getByTestId("rail-needs-you")).toContainText(/Needs you\s*5/);
    // Its row can sit below the rail's fold (Open now holds six rows).
    await count.scrollIntoViewIfNeeded();
    await expect(count).toBeInViewport();
    await shoot(page, "row-count", theme);
    // By its title: D-118's one-line row puts "+3 agents" (its own way to
    // the Subagents tab) over the row's middle, where a bare click lands.
    await page.locator(`[data-instance-id="${SESSION}"]`).first().click({ position: { x: 24, y: 14 } });
    await page.getByRole("tab", { name: "Overview" }).click();
    const line = page.getByTestId("session-subagents-line");
    await expect(line).toContainText("3 working now · 10 subagents");
    await line.getByRole("button").click();
    await expect(page.getByTestId("session-subagents")).toBeVisible();
  });

  test(`a session of 437 subagents opens by day and windowed — ${theme}`, async ({ page }) => {
    const big = { ...FIXTURE, subagents: { ...FIXTURE.subagents, [CONVERSATION]: FIXTURE.subagents.big } };
    await seed(page, theme, { width: 1280, height: 800 }, big);
    await openTab(page);
    await expect(page.getByTestId("subagents-summary")).toContainText("437 subagents");
    await expect(page.getByTestId("tree-day").first()).toHaveAttribute("data-open", "true");
    await shoot(page, "tab-437", theme);
  });
}

const DAY = 24 * 60 * MIN;

/** `n` finished on the day `days` ago, the first `failed` of them failed. */
const finished = (days: number, n: number, tokens: number, failed = 0) =>
  Array.from({ length: n }, (_, i) =>
    agent(`d${days}-${i}`, {
      task: ["Read the tax tables", "Review the parser's errors", "Check the rounding helper", "Write the missing tests", "Map the checkout's callers"][i % 5],
      status: i < failed ? "failed" : "done",
      started_ms: T0 - days * DAY - (i + 1) * 4 * MIN - 5 * MIN,
      ended_ms: T0 - days * DAY - (i + 1) * 4 * MIN,
      duration_ms: 5 * MIN,
      own_tokens: Math.round(tokens / n),
      model: "claude-opus-5-6",
    }),
  );

const HISTORY = [...finished(0, 1, 3_200_000), ...finished(4, 2, 46_000_000, 1), ...finished(6, 11, 344_000_000)];
const KID = "started-1";

type Case = { name: string; items: unknown[]; started?: Record<string, unknown>[]; subtasks: number; work?: { sessions: number; subagents: number }; counts: string | null; working: number; left?: number };

/** A session it started, with the conversation its rail row is made from. */
const theirs = (id: string, title: string, minutes: number, row: Record<string, unknown>, says: Record<string, unknown>) => {
  const last_activity_ms = T0 - 9 * MIN;
  return { conversation_id: id, title, state: says.state, live: true, duration_ms: minutes * MIN, last_activity_ms, tokens: minutes * 210_000, ...row, conversation: { ...THEIRS, id, title, viewed_ms: null, last_activity_ms, ...says } };
};

const CASES: Case[] = [
  {
    name: "started-working",
    items: HISTORY,
    started: [{ conversation_id: KID, title: "Finish the batch of checkout fixes", state: "working", live: true, duration_ms: 95 * MIN, last_activity_ms: T0 - MIN, tokens: 18_400_000 }],
    subtasks: 0,
    work: { sessions: 1, subagents: 2 },
    counts: "3 working now · 14 subagents · 1 session it started",
    working: 3,
  },
  {
    name: "started-states",
    items: HISTORY,
    started: [
      theirs("st-background", "Run the long checks", 40, { standing: "working" }, { state: "working_background", still_running: { at_work: true, subagents: 2, commands: 1, servers: 0, short: "3 running", note: "2 subagents and 1 command still running", hint: "It finished its reply, and 2 subagents and 1 command it started are still running." } }),
      theirs("st-asks", "Pick the release name", 12, { standing: "waiting", need: "asks" }, { state: "asks_you" }),
      theirs("st-snoozed", "Choose the new icon", 55, { standing: "waiting", need: "asks", snoozed: true }, { state: "asks_you" }),
      theirs("st-paused", "Port the old reports", 80, { standing: "paused" }, { state: "done_review", paused: { at_ms: T0 - 9 * MIN, resets_at_ms: null } }),
      theirs("st-review", "Watch the nightly build", 25, { standing: "finished", need: "review" }, { state: "done_review" }),
      theirs("st-idle", "Tidy the changelog", 8, { standing: "finished" }, { state: "idle" }),
    ],
    subtasks: 0,
    work: { sessions: 1, subagents: 0 },
    counts: "1 working now · 14 subagents · 6 sessions it started",
    working: 1,
  },
  {
    name: "left-running",
    items: [
      agent("w1", { task: "Check the build after the merge", status: "running", started_ms: T0 - 26 * 60 * MIN, ended_ms: null, last_activity_ms: T0 - MIN, duration_ms: 26 * 60 * MIN, own_tokens: 4_100_000 }),
      agent("l1", { task: "Compare the two exports", status: "left", started_ms: T0 - 20 * 60 * MIN, ended_ms: null, last_activity_ms: T0 - 19 * 60 * MIN, duration_ms: 60 * MIN, own_tokens: 900_000 }),
      ...HISTORY,
    ],
    subtasks: 1,
    counts: "1 working now · 16 subagents",
    working: 1,
    left: 1,
  },
  { name: "nothing-working", items: HISTORY, subtasks: 0, counts: "14 subagents", working: 0 },
  { name: "finished-374", items: [...finished(0, 9, 21_000_000), ...finished(1, 48, 120_000_000), ...finished(2, 130, 410_000_000, 3), ...finished(5, 187, 640_000_000)], subtasks: 0, counts: "374 subagents", working: 0 },
  { name: "one-failed", items: finished(0, 1, 1_100_000, 1), subtasks: 0, counts: "1 subagent", working: 0 },
  { name: "none", items: [], subtasks: 0, counts: null, working: 0 },
];

const KID_ITEMS = [
  agent("k1", { task: "Check the build after the merge", status: "running", started_ms: T0 - 3 * MIN, ended_ms: null, duration_ms: 3 * MIN, own_tokens: 410_000, model: "claude-opus-5-6" }),
  agent("k2", { kind: "Explore", task: "Find every caller of the old totals", status: "running", started_ms: T0 - 2 * MIN, ended_ms: null, duration_ms: 2 * MIN, own_tokens: 96_000, model: "claude-haiku-4-5" }),
];

const world = (one: Case) => ({
  ...allStatuses,
  sessions: allStatuses.sessions.map((session) => (session.id === SESSION ? { ...session, subtask_count: one.subtasks, ...(one.work ? { started_work: one.work } : {}) } : session)),
  subagents: {
    [CONVERSATION]: { live: true, session_tokens: 900_000_000, items: one.items, started: one.started ?? [] },
    [KID]: { live: true, title: "Finish the batch of checkout fixes", items: KID_ITEMS },
  },
});

for (const theme of ["dark", "light"] as const) {
  for (const one of CASES) {
    test(`who works for it, the Overview beside the tab: ${one.name} — ${theme}`, async ({ page }) => {
      await seed(page, theme, { width: 1280, height: 800 }, world(one));
      await expect(page.getByTestId("rail-needs-you")).toContainText(/Needs you\s*5/);
      const row = page.locator(`[data-instance-id="${SESSION}"]`).first();
      await row.click({ position: { x: 24, y: 14 } });
      await page.getByRole("tab", { name: "Overview" }).click();
      const mark = page.locator("[data-rail-row]").filter({ has: page.locator(`[data-instance-id="${SESSION}"]`) }).first().getByTestId("row-subagents");
      if (one.working > 0) await expect(mark).toHaveText(String(one.working));
      else await expect(mark).toHaveCount(0);
      if (one.counts === null) {
        await expect(page.getByTestId("session-subagents-line")).toHaveCount(0);
        await expect(page.getByRole("tab", { name: "Subagents" })).toHaveCount(0);
        await expect(page.getByTestId("switcher-list")).toHaveCount(0);
        await shoot(page, `overview-${one.name}`, theme);
        return;
      }
      await expect(page.getByTestId("session-subagents-line")).toContainText(one.counts);
      const list = page.getByTestId("switcher-list");
      if (one.working > 0) await expect(list.getByTestId("switcher-working").getByRole("heading")).toHaveText(`Working now · ${one.working}`);
      else await expect(list.getByTestId("switcher-working")).toHaveCount(0);
      if (one.left) await expect(list.getByTestId("switcher-left").getByRole("heading")).toHaveText(`Left running · ${one.left}`);
      // The narrow list has the rail's short word, its hint the whole one.
      if (one.name === "started-states") {
        const state = list.getByTestId("switcher-working").getByTestId("row-state");
        await expect(state).toHaveText("In background");
        await expect(state).toHaveAttribute("title", /^Working in background\. .*2 subagents and 1 command/);
      }
      await shoot(page, `overview-${one.name}`, theme);
      await page.getByRole("tab", { name: "Subagents" }).click();
      const tab = page.getByTestId("session-subagents");
      await expect(tab.getByTestId("subagents-summary")).toHaveText(one.counts.replaceAll(" · ", "·"));
      if (one.working > 0) await expect(tab.getByTestId("tree-heading").first()).toHaveText(`Working now${one.working}`);
      if (one.left) await expect(tab.getByTestId("tree-heading").nth(1)).toHaveText(`Left running${one.left}`);
      await shoot(page, `tab-${one.name}`, theme);
    });
  }

  test(`0.3.4: the Overview switches its conversation to a subagent's, in place, and back — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await page.locator(`[data-instance-id="${SESSION}"]`).first().click();
    const list = page.getByTestId("switcher-list");
    await expect(list).toBeVisible();
    await expect(page.getByTestId("switcher-own")).toHaveAttribute("aria-current", "true");
    await expect(page.getByTestId("switcher-working").getByTestId("switcher-subagent")).toHaveCount(3);
    await expect(page.getByTestId("switcher-done-toggle")).toContainText("Finished · 7");
    await shoot(page, "switcher-own", theme);
    await page.getByTestId("switcher-done-toggle").click();
    await page.getByTestId("switcher-subagent").filter({ hasText: "Find where the suite's fixtures are written" }).click();
    await expect(page.getByTestId("last-turn")).toHaveCount(2);
    await expect(page.getByTestId("switcher-back")).toBeVisible();
    await shoot(page, "switcher-subagent", theme);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("switcher-own")).toHaveAttribute("aria-current", "true");
  });
}
