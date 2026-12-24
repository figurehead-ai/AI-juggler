/**
 * 0.5.16 gallery: a session whose turn ended while something it started
 * still runs. One Claude app with a session in each state, each opened: its
 * rail row and its page's header say the same word, the reply area under
 * its messages offers Go to it alone (no "Continue here…"). Both themes,
 * axe 0 critical/serious on each. The images are for the walk batch's
 * review page, never committed.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";
import { typedTurns } from "./fixtures/typed-conversation";
import { T0, session } from "./typed-conversation-page";

const DIR = process.env.AIJ_GALLERY_DIR ?? resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-still-running");

const COMMAND = { at_work: true, subagents: 0, commands: 1, servers: 0, short: "1 running", note: "1 command still running", hint: "It finished its reply, and 1 command it started is still running." };
const AGENTS = { at_work: true, subagents: 3, commands: 0, servers: 0, short: "3 running", note: "3 subagents still running", hint: "It finished its reply, and 3 subagents it started are still running." };
const SERVER = { at_work: false, subagents: 0, commands: 0, servers: 1, short: "server on", note: "server running", hint: "It finished its reply. A server it started is still running." };
const LEFT = { at_work: false, subagents: 0, commands: 0, servers: 1, short: null, note: "1 subagent left running", hint: "It finished its reply. 1 subagent it started has shown no activity for more than 12 hours." };

/** Each state: what the backend says, and the words both places show. */
const STATES = [
  { id: "asks", title: "Pick the release name", state: "asks_you", still: COMMAND, row: "Asks you", header: /Asks you/ },
  { id: "working", title: "Fix the checkout total", state: "working", still: COMMAND, row: "Working", header: /^Working$/ },
  { id: "done", title: "Watch the nightly build", state: "done_review", still: COMMAND, row: "Done, review it", header: /Done, review it/, after: { row: "In background", header: /^Working in background$/ } },
  { id: "background", title: "Run the long checks", state: "working_background", still: COMMAND, row: "In background", header: /^Working in background$/ },
  { id: "agents", title: "Map the parsers", state: "working_background", still: AGENTS, row: "In background", header: /^Working in background$/ },
  { id: "server", title: "Try the new settings page", state: "idle", still: SERVER, row: "Idle · server on", header: /^Idle$/ },
  { id: "left", title: "Sort the old reports", state: "idle", still: LEFT, row: "Idle", header: /^Idle$/, note: "1 subagent left running" },
  { id: "idle", title: "Tidy the changelog", state: "idle", still: undefined, row: "Idle", header: /^Idle$/ },
];

const FIXTURE = {
  ...allStatuses,
  sessions: [],
  conversations: STATES.map((one, at) => ({ ...session, id: one.id, title: one.title, state: one.state, still_running: one.still, viewed_ms: null, last_activity_ms: T0 - (at + 1) * 60_000, places: [{ ...session.places[0], kind: "desktop", shown: "Claude app" }] })),
  last_messages: Object.fromEntries(STATES.map((one) => [one.id, { state: "shown", redacted: 0, turns: typedTurns(T0).slice(0, 2) }])),
};

async function open(page: Page, theme: "dark" | "light") {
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
    { fixture: FIXTURE, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

test.beforeAll(() => mkdirSync(DIR, { recursive: true }));

for (const theme of ["light", "dark"] as const) {
  for (const one of STATES) {
    test(`${one.id}, ${theme}`, async ({ page }) => {
      await open(page, theme);
      const row = page.getByTestId("rail").locator("[data-state]:has([data-testid='state-word'])").filter({ hasText: one.title }).last();
      await expect(row.getByTestId("state-word")).toHaveText(one.row);
      // Needs you read: until then the rail calms what it hasn't counted.
      await expect(page.getByTestId("rail").getByText("Needs you", { exact: true })).toBeVisible();
      await page.screenshot({ path: resolve(DIR, `${one.id}-before-${theme}.png`) });
      await page.getByTestId("rail").locator(`[data-conversation-id="${one.id}"]`).last().click();
      await expect(page.getByTestId("conversation-page")).toBeVisible();
      const said = one.after ?? one;
      await expect(page.getByTestId("session-state-chip")).toHaveText(said.header);
      await expect(row.getByTestId("state-word")).toHaveText(said.row);
      if (one.note) await expect(page.getByTestId("session-still")).toHaveText(one.note);
      await expect(page.getByText(/Continue here/)).toHaveCount(0);
      await page.mouse.move(700, 790);
      await page.screenshot({ path: resolve(DIR, `${one.id}-${theme}.png`) });
      if (one.id === "background") await page.getByTestId("last-messages-foot").screenshot({ path: resolve(DIR, `reply-area-${theme}.png`) });
      const bad = (await new AxeBuilder({ page }).analyze()).violations.filter((v) => v.impact === "critical" || v.impact === "serious");
      expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), one.id).toEqual([]);
    });
  }
}
