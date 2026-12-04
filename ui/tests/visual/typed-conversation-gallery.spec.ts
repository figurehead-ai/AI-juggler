/**
 * AJ-E3401 gallery: the typed conversation on a fixture with each block
 * kind (`fixtures/typed-conversation.ts`): the default view (pictures at
 * their held height, the plan, the subagent card, the code block with its
 * colours, links, the turn's cost), the run opened onto an output and a
 * diff with its thinking, the picture viewer, and a link's confirmation.
 * AJ-E3402: the find bar (⌘F) on a match and on the next older one.
 * AJ-E3403: the composer under it (a session AI Juggler can answer), with
 * a picture chip and the `/` list open.
 * AJ-E3404: in the same spot, the choice for a Claude app session AI
 * Juggler can't send to (why, Go to, Continue here…), its explanation open.
 * AJ-E3405: the quick-reply sheet from Home's Needs you (a session waiting
 * on you, typed into its terminal), over Home.
 * Both themes, 1280 and 1024, axe 0 critical/serious on each. The images
 * are for the walk batch's review page, never committed.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";
import { typedTurns } from "./fixtures/typed-conversation";

const DIR = resolve(process.cwd(), "../docs/qa/evidence/_gallery/99-typed-conversation");
const T0 = 1_728_800_000_000;

test.beforeAll(() => mkdirSync(DIR, { recursive: true }));

const session = {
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

const FIXTURE = {
  ...allStatuses,
  conversations: [session],
  last_messages: { "typed-1": { state: "shown", redacted: 0, turns: typedTurns(T0) } },
};

/** AJ-E3403: a session AI Juggler drives (the fixture's running one, its
 * runtime seeded for the preview), whose composer can answer it. */
const DRIVEN_ID = "sess-2";
const DRIVEN_CONVERSATION = "822e4125-e07d-4866-9954-ec9295efb079";
const RUNTIME = { kind: "driven", label: "Claude Code without a terminal", beta: true, state: "idle", asks: [], can_steer: false, fell_back: null, error: null, error_end: null, limits: [], cut_off: null };
const DRIVEN = {
  ...allStatuses,
  sessions: allStatuses.sessions.map((one) => (one.id === DRIVEN_ID ? { ...one, runtime: RUNTIME } : one)),
  last_messages: { [DRIVEN_CONVERSATION]: { state: "shown", redacted: 0, turns: typedTurns(T0) } },
};
const DRIVEN_CAPS = {
  [DRIVEN_ID]: {
    route: "driven",
    waiting: null,
    images: { max_bytes: 5_000_000, max_count: 8, media_types: ["image/png", "image/jpeg", "image/gif", "image/webp"] },
    images_why: null,
    steer: false,
    commands: [
      { name: "review", description: "Review the open diff", source: "project" },
      { name: "release", description: "Cut a release", source: "skill" },
      { name: "standup", description: "Write the standup", source: "user" },
    ],
    files: true,
    voice: "Sends as your message",
  },
};

/** AJ-E3405: the fixture's waiting session (`sess-3`), answered by typing
 * into AI Juggler's terminal for it. */
const WAITING_ID = "sess-3";
const TYPED_CAPS = { [WAITING_ID]: { ...DRIVEN_CAPS[DRIVEN_ID], route: "terminal", images: null, images_why: "Pictures go only to sessions AI Juggler runs without a terminal", commands: [], voice: "Typed into its terminal as your message" } };

async function openHome(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, theme, t0, caps }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_SETTINGS__ = {};
      w.__AIJ_REPLY__ = caps;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: allStatuses, theme, t0: T0, caps: TYPED_CAPS },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("home-needs")).toBeVisible();
}

async function openDriven(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, theme, t0, caps, id }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_SETTINGS__ = {};
      w.__AIJ_REPLY__ = caps;
      w.__AIJ_RUNTIME__ = { [id]: { session_id: id, runtime: fixture.sessions.find((one: { id: string }) => one.id === id).runtime, items: [], streaming: null, model: null, written: true } };
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: DRIVEN, theme, t0: T0, caps: DRIVEN_CAPS, id: DRIVEN_ID },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
  await page.getByTestId("rail").locator(`[data-instance-id="${DRIVEN_ID}"]`).first().click();
  await expect(page.getByTestId("driven-panel")).toBeVisible();
}

/** AJ-E3404: the same conversation, open in the Claude app (its window's
 * place says so), which AI Juggler can't send to. */
const HELD = { ...FIXTURE, conversations: [{ ...session, places: [{ ...session.places[0], kind: "desktop", shown: "Claude app" }] }] };

async function open(page: Page, theme: "dark" | "light", width: number, fixture: typeof FIXTURE = FIXTURE) {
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

async function axe(page: Page, name: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${name}`).toEqual([]);
}

async function shoot(page: Page, name: string) {
  await page.mouse.move(0, 0);
  await page.getByTestId("last-messages").screenshot({ path: resolve(DIR, `${name}.png`) });
  await axe(page, name);
}

/** Every picture in view drawn (the preview draws them on a canvas). */
async function picturesDrawn(page: Page) {
  const scroll = page.getByTestId("last-messages-scroll");
  for (const at of [0, 0.5, 1]) {
    await scroll.evaluate((box, at) => {
      box.scrollTop = (box.scrollHeight - box.clientHeight) * at;
    }, at);
    await page.waitForTimeout(150);
  }
  await expect(page.locator("[data-testid='conversation-image'][data-state='shown']")).toHaveCount(2);
}

for (const theme of ["dark", "light"] as const) {
  for (const width of [1280, 1024]) {
    test(`the typed conversation at rest — ${theme} ${width}`, async ({ page }) => {
      await open(page, theme, width);
      await picturesDrawn(page);
      await expect(page.getByTestId("plan-card")).toContainText("Plan · 1 of 3 done");
      await expect(page.getByTestId("subagent-card")).toContainText("Explore");
      await expect(page.getByTestId("turn-usage")).toHaveText(/tokens · \$0\.06/);
      await expect(page.getByTestId("md-code-lang")).toHaveText("ts");
      await expect(page.getByTestId("md-image-link")).toHaveText("Image: rounding chart on cdn.example.com");
      // The code's colours come once it is in view.
      await page.getByTestId("md-code").scrollIntoViewIfNeeded();
      await expect(page.getByTestId("md-code")).toHaveAttribute("data-highlighted", "true");
      await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = 0));
      await shoot(page, `rest-${theme}-${width}`);
      await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = box.scrollHeight));
      await shoot(page, `rest-end-${theme}-${width}`);
    });
  }

  test(`the run opened: output, diff and thinking — ${theme}`, async ({ page }) => {
    await open(page, theme, 1280);
    await page.getByTestId("last-turn-fold-toggle").click();
    const toggles = page.getByTestId("step-detail-toggle");
    await expect(toggles).toHaveText(["Output · 6 lines · exit 1", "Diff +2 −1"]);
    await toggles.nth(0).click();
    await toggles.nth(1).click();
    await expect(page.getByTestId("output-block")).toBeVisible();
    await expect(page.getByTestId("diff-view")).toBeVisible();
    await page.getByTestId("thinking-toggle").click();
    await expect(page.getByTestId("thought")).toBeVisible();
    await page.getByTestId("last-turn-fold").scrollIntoViewIfNeeded();
    await shoot(page, `opened-${theme}`);
  });

  test(`find in the conversation — ${theme}`, async ({ page }) => {
    await open(page, theme, 1280);
    await page.getByTestId("last-messages-scroll").focus();
    await page.keyboard.press("ControlOrMeta+f");
    await expect(page.getByTestId("conversation-find-bar")).toBeVisible();
    await page.getByTestId("conversation-find-input").fill("rounding");
    await expect(page.getByTestId("conversation-find-count")).toHaveText(/^1 of \d+$/);
    await page.waitForTimeout(200);
    await shoot(page, `find-${theme}`);
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("conversation-find-count")).toHaveText(/^2 of \d+$/);
    await page.waitForTimeout(200);
    await shoot(page, `find-older-${theme}`);
  });

  test(`the composer: a picture chip and the / list — ${theme}`, async ({ page }) => {
    await openDriven(page, theme);
    const composer = page.getByTestId("composer");
    await expect(composer).toBeVisible();
    await page.getByTestId("composer-input").fill("Is the rounding right now?");
    await page.mouse.move(0, 0);
    await page.getByTestId("driven-panel").screenshot({ path: resolve(DIR, `composer-${theme}.png`) });
    await axe(page, `composer-${theme}`);
    // A picture as a chip (a 1×1 PNG, as if pasted).
    await page.getByTestId("composer-file").setInputFiles({
      name: "shot.png",
      mimeType: "image/png",
      buffer: Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64"),
    });
    await expect(page.getByTestId("composer-chips").locator("img")).toHaveCount(1);
    await page.getByTestId("composer-input").fill("/re");
    await expect(page.getByTestId("composer-picker")).toBeVisible();
    await page.getByTestId("driven-panel").screenshot({ path: resolve(DIR, `composer-slash-${theme}.png`) });
    await axe(page, `composer-slash-${theme}`);
  });

  test(`the reply area's choice for a Claude app session (AJ-E3404) — ${theme}`, async ({ page }) => {
    await open(page, theme, 1280, HELD);
    const held = page.getByTestId("reply-held");
    await expect(held).toHaveAttribute("data-held", "desktop");
    // J32 (0.5.5): the header's words for the same action, Go to it's hint
    // in "What does this mean?" (no line of its own above), and the choice
    // compact: the turns keep most of the card at 1280×800.
    await expect(page.getByTestId("reply-held-go-to")).toHaveText("Go to it");
    await expect(page.getByTestId("reply-held-continue")).toHaveText("Continue here…");
    await expect(page.getByTestId("last-messages-answer")).toHaveCount(0);
    const card = (await page.getByTestId("last-messages").boundingBox())!.height;
    const area = (await page.getByTestId("last-messages-foot").boundingBox())!.height;
    expect(area, "the reply area's share of the card").toBeLessThanOrEqual(card * 0.25);
    await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = box.scrollHeight));
    await shoot(page, `reply-held-${theme}`);
    await page.getByTestId("reply-held-explain").locator("button").first().click();
    await expect(page.getByTestId("switch-learn-more")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.getByTestId("reply-area").screenshot({ path: resolve(DIR, `reply-held-explain-${theme}.png`) });
    await axe(page, `reply-held-explain-${theme}`);
  });

  test(`the quick-reply sheet from Needs you (AJ-E3405) — ${theme}`, async ({ page }) => {
    await openHome(page, theme);
    // Past the first three, the rest wait behind "+n more need you".
    const more = page.getByTestId("home-needs-more");
    if (await more.isVisible()) await more.click();
    const reply = page.locator(`[data-home-item][data-session-id="${WAITING_ID}"] [data-testid="need-reply"]`);
    await expect(reply).toHaveText(/^Reply…/);
    await reply.click();
    const sheet = page.getByTestId("quick-reply");
    await expect(sheet).toBeVisible();
    await expect(sheet).toHaveAttribute("data-session", WAITING_ID);
    await expect(page.getByTestId("composer-input")).toBeFocused();
    await page.getByTestId("composer-input").fill("Yes, go ahead with the migration.");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(DIR, `quick-reply-${theme}.png`) });
    await axe(page, `quick-reply-${theme}`);
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();
  });

  test(`the picture viewer and a link's confirmation — ${theme}`, async ({ page }) => {
    await open(page, theme, 1280);
    await picturesDrawn(page);
    await page.getByTestId("last-messages-scroll").evaluate((box) => (box.scrollTop = 0));
    await page.locator("[data-testid='conversation-image'][data-state='shown']").first().click();
    await expect(page.getByTestId("image-viewer")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(DIR, `viewer-${theme}.png`) });
    await axe(page, `viewer-${theme}`);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("image-viewer")).toBeHidden();
    await page.getByTestId("md-link").first().click();
    await expect(page.getByTestId("open-link-address")).toHaveText("https://docs.example.com/payments/rounding");
    await page.screenshot({ path: resolve(DIR, `open-link-${theme}.png`) });
    await axe(page, `open-link-${theme}`);
  });
}
