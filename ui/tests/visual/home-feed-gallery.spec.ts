/**
 * D-118 (AJ-E3701 / AJ-E3702, "Visual testing") gallery: Home's two columns
 * and its activity feed — two columns at 1024 (the rail as icons), 1280
 * and 1440; stacked at 1120 with the rail open (≈ 816 px of main area,
 * under the 860 px stack point: a real window size that stacks); both
 * themes, on the all-clear, typical, busy (every kind of feed item, a
 * rollup, the away digest) and flood fixtures; each section folded; the
 * empty feed; the paging quality gate (three pages by themselves, then
 * Load more, never more than one page a request).
 * Captures are written locally; the baselines come from CI.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, gate, test } from "./happo";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import type { FixtureSet } from "../../src/preview/fixtures";
import { placesConversations } from "../../src/preview/places";
import { allStatuses } from "./fixtures";
import { STATES as BOT } from "../../src/preview/bot";
import { feedItem } from "../../src/preview/feed";
import { jobs as modelJobs } from "../../src/preview/ai-models";
import { away, BUSY_AWAY, busyFeed, digestFeed, manyFeed, MOCK_T0, mockHome, releaseWalkFeed, standupHome, STORY_T0, storyHome } from "./fixtures/home-feed";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/68-home-feed");
const T0 = 1_728_800_000_000;

const allClear: FixtureSet = { ...allStatuses, sessions: allStatuses.sessions.filter((s) => s.status === "running" && !s.attention) };
/** The typical fixture with the preview's desktop Apps open (two Claude
 * profiles, Terminal, ChatGPT), so Your apps has rows to fold. */
const withApps: FixtureSet = Object.assign({ ...allStatuses }, { conversations: placesConversations(T0) });
/** Forty sessions (the flood): the fixture's, repeated under their own ids. */
const flood: FixtureSet = {
  ...allStatuses,
  sessions: Array.from({ length: 40 }, (_, n) => {
    const base = allStatuses.sessions[n % allStatuses.sessions.length]!;
    return { ...base, id: `${base.id}-f${n}`, label: `${base.label ?? "Session"} ${n + 1}` };
  }),
};

/** The layout each width's main area gives (lib/home-layout: two columns
 * from 860 px of main area; the rail folds to 60 px icons under 1,100 px
 * and is 264 px open). */
const WIDTHS = [
  { name: "1024", width: 1024, height: 768, layout: "columns" }, // the rail as icons: ≈ 924 px of main area
  { name: "1280", width: 1280, height: 800, layout: "columns" }, // the rail open: ≈ 976
  { name: "1440", width: 1440, height: 900, layout: "columns" },
  { name: "narrow-1120-rail-open", width: 1120, height: 800, layout: "narrow" }, // the rail open: ≈ 816, the right column folds to its edge (AJ-E2114)
] as const;

/** `globals`: more `window.__AIJ_*__` seams (the mock state's quota, places, messages). */
type Seams = { feed?: unknown[]; summary?: unknown; storage?: Record<string, string>; globals?: Record<string, unknown>; now?: number };

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function seed(page: Page, fixture: FixtureSet, theme: "dark" | "light", size: { width: number; height: number }, seams: Seams = {}) {
  await page.addInitScript(
    ({ fixture, theme, t0, seams }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(seams.globals ?? {})) w[key] = value;
      if (seams.feed) w.__AIJ_FEED__ = seams.feed;
      if (seams.summary) w.__AIJ_SUMMARY__ = seams.summary;
      for (const [key, value] of Object.entries(seams.storage ?? {})) localStorage.setItem(key, value);
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture, theme, t0: seams.now ?? T0, seams },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize(size);
  await page.goto("/");
  await expect(page.getByTestId("home")).toBeVisible();
}

async function axeClean(page: Page, what: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

/** Busy's whole feed: the away divider and digest, a quoted message, a rollup. */
async function expectWholeBusyFeed(page: Page) {
  await expect(page.getByTestId("feed-away")).toBeVisible();
  await expect(page.getByTestId("feed-digest")).toBeVisible();
  await expect(page.getByTestId("feed-quote")).toBeVisible();
  await expect(page.getByTestId("feed-rollup")).toBeVisible();
  await expectNoTwice(page);
}

/** R5: what happened while away is the digest's only, never a stream
 * card as well (the 54-summary capture of CI run 43857640404 showed the
 * digest's three twice). Opens Show all first, so every line counts. */
async function expectNoTwice(page: Page) {
  const all = page.getByTestId("feed-digest-all");
  if ((await all.count()) > 0 && (await all.getAttribute("aria-expanded")) === "false") await all.click();
  const ids = (testId: string) =>
    page.getByTestId(testId).evaluateAll((nodes) => nodes.flatMap((node) => (node.getAttribute("data-feed-ids") ?? "").split(" ").filter(Boolean)));
  const digest = await ids("feed-digest-item");
  const stream = await ids("feed-card");
  expect(digest.length, "the digest has lines").toBeGreaterThan(0);
  expect(digest.filter((id) => stream.includes(id)), "no item both a card and a digest line").toEqual([]);
  if ((await all.count()) > 0) await all.click(); // back to the three
}

const STATES: Array<{ name: string; fixture: FixtureSet; seams: Seams }> = [
  { name: "all-clear", fixture: allClear, seams: {} },
  { name: "typical", fixture: allStatuses, seams: {} },
  { name: "busy", fixture: allStatuses, seams: { feed: busyFeed(T0), summary: BUSY_AWAY(T0) } },
  { name: "flood", fixture: flood, seams: {} },
];

for (const theme of ["dark", "light"] as const) {
  for (const size of WIDTHS) {
    for (const state of STATES) {
      test(`home feed — ${state.name} — ${size.name} — ${theme}`, gate("68-home-feed"), async ({ page }) => {
        await seed(page, state.fixture, theme, size, state.seams);
        // The layout follows the main area's width (AJ-E3701 R4; AJ-E2114: narrow under 860 px).
        await expect(page.getByTestId("home")).toHaveAttribute("data-layout", size.layout);
        const narrow = size.layout === "narrow";
        // AJ-E2114 R2 (H17): narrow, the right column folds to its edge beside
        // the feed, never stacked under it; in two columns it is beside it.
        await expect(page.getByTestId("home-side")).toHaveCount(narrow ? 0 : 1);
        await expect(page.getByTestId("side-edge")).toHaveCount(narrow ? 1 : 0);
        await expect(page.getByTestId("home-side-link")).toHaveCount(0);
        if (state.name === "busy") {
          await expect(page.getByTestId("feed-card").first()).toBeVisible();
          await expectWholeBusyFeed(page);
        }
        await page.mouse.move(0, 0);
        await page.screenshot({ path: resolve(OUT, `${state.name}-${size.name}-${theme}.png`) });
        if (narrow) {
          // The edge floats the column over the feed; Esc puts it back.
          await page.getByTestId("side-edge-toggle").click();
          await expect(page.getByTestId("side-float").getByTestId("home-side")).toBeVisible();
          await axeClean(page, `home feed ${state.name} ${size.name} floated`);
          await page.keyboard.press("Escape");
          await expect(page.getByTestId("side-float")).toHaveCount(0);
        }
        await axeClean(page, `home feed ${state.name} ${size.name}`);
      });
    }
  }

  // Each right-column section, and the pinned zone, folded (kept in aij.home.fold.<id>),
  // with desktop Apps open so Your apps is there to fold.
  for (const fold of ["home-needs-now", "home-apps", "home-runway"] as const) {
    test(`home feed — ${fold} folded — 1280 — ${theme}`, async ({ page }) => {
      await seed(page, withApps, theme, { width: 1280, height: 800 });
      await page.getByTestId(`${fold}-fold`).click();
      await expect(page.getByTestId(`${fold}-fold`)).toHaveAttribute("aria-expanded", "false");
      expect(await page.evaluate((id) => localStorage.getItem(`aij.home.fold.${id}`), fold)).not.toBeNull();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `folded-${fold}-1280-${theme}.png`) });
      await axeClean(page, `home ${fold} folded`);
    });
  }

  test(`home feed — the empty feed — 1280 — ${theme}`, async ({ page }) => {
    await seed(page, allClear, theme, { width: 1280, height: 800 }, { feed: [] });
    await expect(page.getByTestId("feed-empty")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `empty-1280-${theme}.png`) });
    await axeClean(page, "home feed empty");
  });

  test(`home feed — the away digest, shown in place — 1280 — ${theme}`, async ({ page }) => {
    await seed(page, allStatuses, theme, { width: 1280, height: 800 }, { feed: digestFeed(T0), summary: away(T0, 9) });
    await expect(page.getByTestId("feed-away")).toBeVisible();
    await expectNoTwice(page);
    // The pinned zone shows, so its label does (the 54-summary state).
    await expect(page.getByTestId("home-needs-now-section")).toBeVisible();
    await expect(page.getByTestId("home-needs-now-fold")).toBeInViewport({ ratio: 1 });
    // Back as Home opened: the night is the digest's, the older one under it.
    await expect(page.getByTestId("feed-card")).toHaveCount(1);
    await page.getByTestId("feed-away").scrollIntoViewIfNeeded();
    await page.screenshot({ path: resolve(OUT, `away-1280-${theme}.png`) });
  });
}

/**
 * D-118 R1: in two columns only the columns scroll. The page's own
 * scroller (`home-scroll`) has nothing to scroll, each column fills the
 * height under the head to the work area's foot, and scrolling the feed
 * moves only the feed. CI run 43857640404: a row's absolutely placed words
 * escaped the columns, gave the page a scroll of its own, and a scroll
 * moved both columns up and left a gap under them.
 */
for (const size of [{ width: 1024, height: 680 }, { width: 1280, height: 800 }]) {
  test(`home feed — two columns, only the columns scroll — ${size.width}x${size.height}`, async ({ page }) => {
    await seed(page, allStatuses, "dark", size, { feed: busyFeed(T0), summary: BUSY_AWAY(T0) });
    await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
    await expect(page.getByTestId("feed-card").first()).toBeVisible();
    const boxes = () =>
      page.evaluate(() => {
        const at = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`)!;
        const outer = at("home-scroll");
        const work = outer.parentElement!.closest("main")!;
        const box = (node: HTMLElement) => node.getBoundingClientRect();
        return {
          outer: { scroll: outer.scrollHeight, client: outer.clientHeight, top: outer.scrollTop },
          // J33: Home runs edge to edge, over the work area's padding.
          foot: box(work).bottom,
          main: { top: box(at("home-main")).top, bottom: box(at("home-main")).bottom, scroll: at("home-main").scrollHeight, client: at("home-main").clientHeight },
          side: { top: box(at("home-side-scroll")).top, bottom: box(at("home-side-scroll")).bottom },
          sideFirst: box(at("home-side")).top,
        };
      });
    // At rest the feed column isn't scrolled: the pinned zone shows under
    // its label, with no scrolled-edge rule over it (the 54-summary capture
    // of CI run 43857640404 had the column scrolled 36 px by its own
    // scrollIntoViewIfNeeded, the label above the view and the rule showing).
    await expect(page.getByTestId("home-main")).not.toHaveAttribute("data-scrolled");
    await expect(page.getByTestId("home-needs-now-fold")).toBeInViewport({ ratio: 1 });
    const before = await boxes();
    expect(before.outer.scroll, "the page has no scroll of its own").toBe(before.outer.client);
    expect(Math.abs(before.main.bottom - before.foot), "the feed column reaches the work area's foot").toBeLessThanOrEqual(1);
    expect(Math.abs(before.side.bottom - before.foot), "the right column reaches the work area's foot").toBeLessThanOrEqual(1);
    expect(before.main.bottom, "…which is the window's foot").toBeGreaterThan(size.height - 1);
    expect(before.main.scroll, "busy's feed is longer than its column").toBeGreaterThan(before.main.client);
    // Scroll the feed to its end: the page and the right column stay put.
    await page.getByTestId("home-main").evaluate((node) => node.scrollTo(0, node.scrollHeight));
    await page.mouse.move(size.width / 3, size.height / 2);
    await page.mouse.wheel(0, 2_000);
    await expect.poll(() => page.getByTestId("home-main").evaluate((node) => node.scrollTop)).toBeGreaterThan(0);
    const after = await boxes();
    expect(after.outer.top, "the page did not scroll").toBe(0);
    expect(after.outer.scroll).toBe(after.outer.client);
    expect(after.side, "the right column did not move").toEqual(before.side);
    expect(after.sideFirst, "nor did its contents").toBe(before.sideFirst);
    expect(after.main.top, "the feed column's box stayed under the head").toBe(before.main.top);
    expect(after.main.bottom).toBe(before.main.bottom);
  });
}

/** The toolbar's boxes: the chips' row, each chip, the picker and the ⋯,
 * with whether any of them is cut (its words wider than its box, or past
 * the toolbar's edge). */
async function toolbarBoxes(page: Page) {
  return page.getByTestId("feed-toolbar").evaluate((bar) => {
    const box = (node: Element) => {
      const r = node.getBoundingClientRect();
      return { left: r.left, right: r.right, top: r.top, bottom: r.bottom };
    };
    const at = (id: string) => bar.querySelector(`[data-testid="${id}"]`)!;
    // AJ-E3713: Showing: sits on the state chips' row under the tabs now.
    const parts = [...bar.querySelectorAll('[data-testid^="feed-chip-"]'), at("feed-more")];
    const edge = box(bar);
    const cut = parts
      .filter((node) => {
        const r = box(node);
        const words = node.scrollWidth > node.clientWidth + 0.5;
        return words || r.left < edge.left - 0.5 || r.right > edge.right + 0.5;
      })
      .map((node) => node.getAttribute("data-testid"));
    return { bar: edge, chips: box(at("feed-chip")), more: box(at("feed-more")), cut };
  });
}

/** D-118: the ⋯ holds the end of the chips' row down to the feed column's
 * minimum (480 px) — at 1200 with the rail open (≈ 548 px) it wrapped onto
 * a line of its own, an empty band over the first day — and nothing in
 * the toolbar is cut. */
test("home feed — the toolbar keeps the ⋯ on the chips' row — 1200 rail open and a 480 px column", async ({ page }) => {
  await seed(page, allStatuses, "dark", { width: 1200, height: 900 });
  await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
  const check = async (what: string) => {
    const { bar, chips, more, cut } = await toolbarBoxes(page);
    expect(more.top, `${what}: the ⋯ starts on the chips' row`).toBeGreaterThanOrEqual(chips.top - 0.5);
    expect(more.top, `${what}: the ⋯ starts on the chips' row`).toBeLessThan(chips.bottom);
    expect(Math.abs(more.right - bar.right), `${what}: the ⋯ at the row's end`).toBeLessThanOrEqual(0.5);
    expect(cut, `${what}: nothing in the toolbar cut`).toEqual([]);
    return bar.right - bar.left;
  };
  // The rail open at 1200 leaves the feed column ≈ 548 px: under the
  // chips + picker + ⋯ on one line.
  expect(await check("1200 rail open")).toBeLessThan(576);
  // The column's minimum (minmax(480px, 1fr)); no real window gives it
  // (the columns stack first), so the feed's box is held there.
  await page.getByTestId("feed-filters").evaluate((node) => {
    (node as HTMLElement).style.width = "480px";
  });
  expect(await check("480 px column")).toBeCloseTo(480, 0);
});

/**
 * AJ-E3702's quality gate (R8), as 0.5.5 J20 step 3 (153b0e925) reads it:
 * 5,000 items, each its own card, in the two columns (1440 wide; stacked,
 * the feed pages differently: one page, then Show more). The feed no
 * longer stops after three pages: each time the reader reaches the end of
 * what is kept, the next page is read by itself, one page (30) a request,
 * and nothing more while the reader stays; no page is ever read twice
 * (only the first may be, AJ-E3712's notices re-read); Load more (the
 * keyboard's way, J29: it goes to the end first) reads exactly one more.
 */
test("home feed paging — 5,000 items: the next page as the end nears, a page a request, none read twice, then Load more", async ({ page }) => {
  await seed(page, allStatuses, "dark", { width: 1440, height: 900 }, { feed: manyFeed(T0, 5_000) });
  await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
  const main = page.getByTestId("home-main");
  // The pages asked for, by where each starts: the first page may be read
  // again (AJ-E3712: a notices change re-reads it, as the preview's
  // stand-in makes once its first tick works Needs you out), never
  // counted as one more page.
  const asked = () => page.evaluate(() => (window as unknown as { __AIJ_FEED_CALLS__?: Array<{ cursor: string | null; limit: number }> }).__AIJ_FEED_CALLS__ ?? []);
  const pages = async () => new Set((await asked()).map((call) => call.cursor)).size;
  // Every page after the first asked once: a second read of one is waste.
  const readTwice = async () => {
    const later = (await asked()).map((call) => call.cursor).filter((cursor) => cursor !== null);
    return later.filter((cursor, at) => later.indexOf(cursor) !== at);
  };
  await expect(page.getByTestId("feed-card").first()).toBeVisible();
  await page.waitForTimeout(300);
  expect(await pages()).toBe(1);
  // The reader at the end of what is kept: the next page, one, each time.
  for (let n = 2; n <= 4; n++) {
    await main.evaluate((node) => node.scrollTo(0, node.scrollHeight));
    await expect.poll(pages).toBe(n);
    // Staying there asks for nothing more (the page that landed moved the end on).
    await page.waitForTimeout(300);
    expect(await pages()).toBe(n);
  }
  await expect(page.getByTestId("feed-load-more")).toBeAttached();
  for (const call of await asked()) expect(call.limit).toBe(30);
  // Load more, pressed from up the list (J29), reads exactly one more page.
  await main.evaluate((node) => node.scrollTo(0, 0));
  await page.getByTestId("feed-load-more").evaluate((button) => (button as HTMLButtonElement).click());
  await expect.poll(pages).toBe(5);
  await page.waitForTimeout(300);
  expect(await pages()).toBe(5);
  expect(Math.max(...(await asked()).map((call) => call.limit))).toBe(30);
  expect(await readTwice()).toEqual([]);
});

/**
 * The approved mock-up's data ("mock" state, 1280x800, both themes): the
 * mock's two needs, five apps, runway and feed, for side-by-sides with
 * the design refs' mock-home-feed-<theme>.png. Read in UTC and en-US so
 * the times are the mock's. Capture only this:
 *   playwright test home-feed-gallery -g "the mock-up's data"
 */
test.describe("the mock-up's data", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — mock — 1280 — ${theme}`, async ({ page }) => {
      const mock = mockHome(MOCK_T0);
      await seed(page, mock.fixture, theme, { width: 1280, height: 800 }, {
        feed: mock.feed,
        summary: mock.summary,
        now: MOCK_T0,
        globals: { __AIJ_QUOTA_DISPLAY__: mock.quota, __AIJ_PLACES__: mock.places, __AIJ_MESSAGES__: mock.messages, __AIJ_NOTICES__: mock.notices },
      });
      await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
      await expect(page.getByTestId("feed-card").first()).toBeVisible();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `mock-1280-${theme}.png`) });
    });
  }
});

/**
 * AJ-E3713: the approved story-feed mock's data ("story" state, 1280 by
 * the mock's own 1560 height, both themes), for side-by-sides with
 * `AIJuggler-design-refs/story-feed/mock-story-feed-<theme>.png`: Less
 * like this on the switch post (its why open), the pool post followed,
 * and the first post's More like this hovered (its tip). Capture only this:
 *   playwright test home-feed-gallery -g "the story mock's data"
 */
test.describe("the story mock's data", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — story — 1280 — ${theme}`, gate("68-home-feed"), async ({ page }) => {
      const story = storyHome(STORY_T0);
      await seed(page, story.fixture, theme, { width: 1280, height: 1560 }, {
        feed: story.feed,
        summary: story.summary,
        now: STORY_T0,
        globals: { __AIJ_QUOTA_DISPLAY__: story.quota, __AIJ_PLACES__: story.places, __AIJ_MESSAGES__: story.messages, __AIJ_NOTICES__: story.notices, __AIJ_WATCH_VIEW__: story.watchView, __AIJ_AI_JOBS__: BOT.empty!.jobs },
      });
      await expect(page.getByTestId("home")).toHaveAttribute("data-layout", "columns");
      const posts = page.getByTestId("feed-card");
      await expect(posts).toHaveCount(5);
      // The thread under the first post; the pool post followed.
      await expect(posts.nth(0).getByTestId("feed-followup")).toHaveText(/^↳ 2 min later · Login refactor finished/);
      await expect(posts.nth(3).getByTestId("feed-follow")).toHaveText("Following");
      // Bot's AI is ready here (Ask Bot shows); the scheduler answers, so
      // a post about something offers Remind me (AJ-E2027).
      await expect(posts.nth(0).getByTestId("feed-ask-bot")).toBeVisible();
      await expect(posts.nth(0).getByTestId("feed-remind")).toBeVisible();
      // Less like this on the switch: kept, its why open, the post in place.
      await posts.nth(1).getByTestId("feed-less-like").click();
      await expect(posts.nth(1).getByTestId("feed-why")).toContainText("You'll see fewer switch posts.");
      await expect(page.getByTestId("feed-day")).toHaveText(["Today", "This morning"]);
      await axeClean(page, "home feed story");
      await posts.nth(0).getByTestId("feed-more-like").hover();
      await expect(page.getByTestId("feed-gesture-tip")).toHaveText("More like this");
      await page.screenshot({ path: resolve(OUT, `story-1280-${theme}.png`) });
    });
  }
});

/**
 * AJ-E3705 Part B (0.5.3 P0): the Claude app's Code-tab sessions told as
 * at a stand-up (the approved mock, `AIJuggler-design-refs/
 * story-feed-standup/`), in three states, both themes, 1280:
 * - `standup-template`: no engine runs (the feed's AI job off): the
 *   stand-up templates: a done report led by its own words, the title's
 *   chip on the meta line; an answer quoted; three sessions of one App
 *   rolled up; an error; a morning's thread of three turns;
 * - `standup-ai`: an engine runs (D-157: on by default): the AI line in
 *   the lead's place, tagged AI, the facts and the status still code's;
 * - `standup-off`: Last messages off: the fallback (how long each was
 *   busy) and the feed's one note (Turn on · Not now).
 * No post says "worked on", "was active" or "activity in".
 *   playwright test home-feed-gallery -g "the stand-up feed"
 */
test.describe("the stand-up feed", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  const AI = modelJobs({ feed: { state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: "recommended" } });
  const LINES = {
    parser: { state: "shown", turn: "t-parser", line: "Done: the date parser reads ISO week dates, and the old formats still work", excerpt: "I rewrote the date parser so it reads ISO week dates.", model: "Apple's on-device model" },
    steps: { state: "shown", turn: "t-steps", line: "Answered: tag first, run the Nightly job, then Promote moves it to Beta", excerpt: "Tag first, then run the Nightly job; Promote moves it to Beta.", model: "Apple's on-device model" },
  };
  const STATES = [
    { name: "standup-template", off: false, jobs: modelJobs(), lines: {} },
    { name: "standup-ai", off: false, jobs: AI, lines: LINES },
    { name: "standup-off", off: true, jobs: modelJobs(), lines: {} },
  ] as const;
  for (const theme of ["dark", "light"] as const) {
    for (const state of STATES) {
      test(`home feed — ${state.name} — 1280 — ${theme}`, gate("68-home-feed"), async ({ page }) => {
        const home = standupHome(STORY_T0, state.off);
        await seed(page, home.fixture, theme, { width: 1280, height: 1560 }, {
          feed: home.feed,
          summary: home.summary,
          now: STORY_T0,
          globals: {
            __AIJ_QUOTA_DISPLAY__: home.quota, __AIJ_PLACES__: home.places, __AIJ_MESSAGES__: home.messages, __AIJ_NOTICES__: home.notices,
            __AIJ_AI_JOBS__: state.jobs, __AIJ_FEED_LINES__: state.lines,
            __AIJ_APP_SETTINGS__: state.off ? { show_last_messages: "0" } : {},
          },
        });
        const posts = page.getByTestId("feed-card");
        await expect(posts.first()).toBeVisible();
        const sentences = await page.getByTestId("feed-sentence").allTextContents();
        const followups = await page.getByTestId("feed-followup").allTextContents();
        for (const line of [...sentences, ...followups]) expect(line).not.toMatch(/\bworked on\b|\bwas active\b|\bactivity in\b/iu);
        if (state.off) {
          await expect(page.getByTestId("feed-read-note")).toHaveCount(1);
          // 0.5.5 D-169 (8803a0dc0): each session's name leads its post's
          // head, so the words start at "Was busy".
          for (const line of sentences) expect(line).toMatch(/^Was busy ((for \d+ minutes|until [^.]+) [a-z ]+|overnight[^,.]*, until [^.]+)\. Open it to see what changed\.$/u);
          expect(await page.getByTestId("feed-head-name").allTextContents()).toEqual(["Date parser", "Release steps", "Gallery lazy loading"]);
        } else {
          await expect(page.getByTestId("feed-read-note")).toHaveCount(0);
          // 0.5.3 H14: the rollup's three sessions are named once, in its
          // sentence (chips that open them): no list under it.
          await expect(page.getByTestId("feed-rollup")).toHaveCount(0);
          await expect(page.getByTestId("feed-sentence").filter({ hasText: /had 3 sessions/u })).toHaveCount(1);
          // Two threads, each one conversation's, under its one post: the
          // gallery's morning (three turns), and (0.5.5 J18, 9e9d7169f)
          // Release notes stopped at its weekly limit twice (the older stop
          // under the newer). Never a conversation posted twice.
          await expect(page.getByTestId("feed-thread")).toHaveCount(2);
          for (const title of ["Gallery lazy loading", "Release notes"]) {
            const post = posts.filter({ hasText: title });
            await expect(post, title).toHaveCount(1);
            await expect(post.getByTestId("feed-thread"), title).toHaveCount(1);
          }
          if (state.name === "standup-ai") {
            await expect(page.getByTestId("feed-summary-line").first()).toHaveText(LINES.parser.line);
          } else {
            // 0.5.5 (D-169): the title the lead said is the head's name.
            await expect(page.getByTestId("feed-head-name").first()).toHaveText("Date parser");
            expect(sentences[0]).toBe("Rewrote the date parser so it reads ISO week dates. 4 files changed, and all 92 tests pass. Finished; nothing waits on you.");
          }
        }
        await axeClean(page, `home feed ${state.name}`);
        await page.mouse.move(0, 0);
        await page.screenshot({ path: resolve(OUT, `${state.name}-1280-${theme}.png`) });
      });
    }
    // 0.5.3 H18: in a 390 px window the first post's header ("Claude app ·
    // work-max · api · Date parser") ran over its time; the meta now
    // shrinks and clips, and no post's time sits under its words.
    test(`home feed — standup-template — 390 — ${theme}`, gate("68-home-feed"), async ({ page }) => {
      const home = standupHome(STORY_T0, false);
      await seed(page, home.fixture, theme, { width: 390, height: 1800 }, {
        feed: home.feed,
        summary: home.summary,
        now: STORY_T0,
        globals: {
          __AIJ_QUOTA_DISPLAY__: home.quota, __AIJ_PLACES__: home.places, __AIJ_MESSAGES__: home.messages, __AIJ_NOTICES__: home.notices,
          __AIJ_AI_JOBS__: modelJobs(), __AIJ_FEED_LINES__: {}, __AIJ_APP_SETTINGS__: {},
        },
      });
      const posts = page.getByTestId("feed-card");
      await expect(posts.first()).toBeVisible();
      for (const post of await posts.all()) {
        const who = await post.locator("[id$='-who']").first().boundingBox();
        const time = await post.locator("p time").first().boundingBox();
        if (!who || !time) continue;
        expect(who.x + who.width, "the header's words end before its time").toBeLessThanOrEqual(time.x + 0.5);
      }
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `standup-template-390-${theme}.png`) });
    });
  }
});

/**
 * 0.5.2 (the RW1 walk): the digest beside the finished post it tells,
 * its sessions named as the rail names them in their state now (G21); a
 * diff stat's names shown by keyboard focus (G22); a Codex thread leaned
 * less, folded once its why closed, its App's thread in another project
 * left alone (G24).
 */
for (const theme of ["dark", "light"] as const) {
  test(`home feed — 0.5.2 the digest beside its posts, a diff stat's names, a lean — 1280 — ${theme}`, async ({ page }) => {
    await seed(page, allStatuses, theme, { width: 1280, height: 1000 }, { feed: releaseWalkFeed(T0) });
    const digest = page.getByTestId("feed-digest");
    await expect(digest).toBeVisible();
    await expect(digest.getByTestId("digest-line")).toHaveText(["Add retries to the sync job · ended", "Fix the flaky login test · working", "docs · finished"]);
    // The finished post stays a post, its diff stat with it.
    const post = page.locator('[data-testid="feed-card"][data-session-id="sess-6"]');
    await expect(post.getByTestId("feed-changes")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.getByTestId("feed").screenshot({ path: resolve(OUT, `g21-digest-beside-posts-1280-${theme}.png`) });
    await axeClean(page, `the digest beside its posts ${theme}`);
    // G22: the names by keyboard.
    await post.getByTestId("feed-changes").focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("feed-changes-tip")).toBeVisible();
    await expect(page.getByTestId("feed-changes-names")).toHaveText(/src\/sync\/retry\.ts/);
    // The post and the tip under its stat (the tip is drawn over the page).
    const box = (await post.boundingBox())!;
    await page.screenshot({ path: resolve(OUT, `g22-diff-stat-names-${theme}.png`), clip: { x: box.x, y: box.y, width: box.width, height: box.height + 40 } });
    // G24: less on the delete thread, its why closed: it folds; the patch
    // thread (another project) stays.
    const del = page.locator('[data-testid="feed-card"]').filter({ hasText: "Remove the old handlers module" });
    await del.getByTestId("feed-less-like").click();
    await expect(del.getByTestId("feed-why")).toBeVisible();
    await del.getByTestId("feed-less-like").click();
    await expect(page.getByTestId("feed-folded")).toHaveText("1 post shown less · Show");
    await expect(page.locator('[data-testid="feed-card"]').filter({ hasText: "Add a retry helper to the API client" })).toBeVisible();
    await page.mouse.move(0, 0);
    await page.getByTestId("feed").screenshot({ path: resolve(OUT, `g24-less-folded-1280-${theme}.png`) });
    await axeClean(page, `a post leaned less, folded ${theme}`);
  });
}

/**
 * AJ-E3831 (D-154): the feed's AI summary, its opt-in Beta on: a finished
 * turn's post with the summary tagged AI (whose, Beta, the agent's own
 * words one tap away, This is wrong), the words opened, and a post whose
 * every draft was refused showing the agent's words in the line's place.
 */
for (const theme of ["dark", "light"] as const) {
  test(`home feed — the AI summary of a turn (Beta) — 1280 — ${theme}`, async ({ page }) => {
    const cli = { kind: "app", name: null, provider: "claude-code", folder: "claude-work", folder_label: "Work Max", desktop: false } as const;
    const post = (id: string, ago: number, subject: string, project: string) =>
      feedItem({ id: `l:${id}`, at_ms: T0 - ago, kind: "finished", category: "finished", level: 1, coalesce: `s:${id}`, subject, author: cli, facts: { project, duration_ms: 14 * 60_000 }, target: { session_id: id } });
    const ready = { state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: "recommended" } as const;
    await seed(page, allStatuses, theme, { width: 1280, height: 900 }, {
      feed: [post("sum-1", 3 * 60_000, "Add priorities and calendar sync", "kestrel"), post("sum-2", 25 * 60_000, "Fix the cron range end", "fennel")],
      globals: {
        __AIJ_AI_JOBS__: modelJobs({ feed: ready, chat: ready }),
        __AIJ_FEED_LINES__: {
          "sum-1": { state: "shown", turn: "t-sum-1", line: "Partly done: added the priority option and due-date checks · open: calendar sync · 6 tests pass", excerpt: "Two of the three are done, and the 6 tests pass. I haven't done the calendar sync.", model: "Apple's on-device model" },
          "sum-2": { state: "plain", turn: "t-sum-2", line: null, excerpt: "I fixed the bug, but I couldn't run the tests.", model: null },
        },
      },
    });
    await expect(page.getByTestId("feed-summary-line")).toHaveText(/Partly done: added the priority option/);
    await expect(page.getByTestId("feed-summary-plain")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.getByTestId("feed").screenshot({ path: resolve(OUT, `ai-summary-1280-${theme}.png`) });
    await axeClean(page, `the AI summary ${theme}`);
    await page.getByTestId("feed-summary-words-toggle").click();
    await expect(page.getByTestId("feed-summary").getByTestId("feed-summary-words")).toBeVisible();
    await page.mouse.move(0, 0);
    await page.getByTestId("feed").screenshot({ path: resolve(OUT, `ai-summary-words-1280-${theme}.png`) });
    await axeClean(page, `the AI summary, its words open ${theme}`);
  });
}

/**
 * 0.5.2 G63 (RW1 F-RW2-9): new items arrive while the reader is scrolled
 * down: the "↑ 1 new update" pill rides a band of the page's colour at
 * the column's top, the post sliding under it, never its words beside
 * the pill.
 */
for (const theme of ["dark", "light"] as const) {
  test(`home feed — 0.5.2 the new-update pill over a scrolled feed — 1280 — ${theme}`, async ({ page }) => {
    // One unread earlier notice: the bell's Read all tells the model's
    // change (the stand-in's), which reads the feed's first page again.
    const unread = { id: 40, kind: "renewal", needs: false, title: "Renews in 6 days", detail: "", project_id: null, project: null, target: { session_id: null, conversation_id: null, account_id: null, project_id: null, page: null, task_id: null, pool_id: null }, facts: { window: null, resets_at_ms: null, sessions: null, version: null, channel: null, attempt: null, tries: null, account: null }, action: null, meter: null, created_ms: T0 - 3_600_000, unread: true, snoozed_until_ms: null, muted: false, dismissed: false };
    await seed(page, allStatuses, theme, { width: 1280, height: 800 }, { feed: [...releaseWalkFeed(T0), ...manyFeed(T0 - 6 * 3_600_000, 12)], globals: { __AIJ_NOTICES__: { earlier: [unread] } } });
    await expect(page.getByTestId("feed-card").first()).toBeVisible();
    const column = page.getByTestId("home-main");
    // Scrolled so a post's header sits at the column's top, where the pill goes.
    await column.evaluate((box) => {
      const cards = [...box.querySelectorAll<HTMLElement>("[data-testid=feed-card]")];
      const second = cards[1] ?? cards[0]!;
      box.scrollTop = second.offsetTop - 6;
      box.dispatchEvent(new Event("scroll"));
    });
    expect(await column.evaluate((box) => box.scrollTop)).toBeGreaterThan(4);
    const arrived = { ...manyFeed(T0 + 60_000, 1)[0]!, id: "l:g63", coalesce: "s:g63", subject: "Bump the lockfile" };
    await page.evaluate((item) => {
      const w = window as unknown as { __AIJ_FEED__: unknown[] };
      w.__AIJ_FEED__ = [item, ...w.__AIJ_FEED__];
    }, arrived);
    await page.getByTestId("notification-bell").click({ timeout: 5_000 });
    await page.getByTestId("notices-read-all").click({ timeout: 5_000 });
    await expect(async () => {
      await page.getByTestId("notification-centre").press("Escape", { timeout: 1_000 }).catch(() => undefined);
      await expect(page.getByTestId("notification-centre")).toHaveCount(0, { timeout: 1_000 });
    }).toPass({ timeout: 8_000 });
    const pill = page.getByTestId("feed-new-pill");
    await expect(pill).toBeVisible({ timeout: 10_000 });
    await expect(pill).toHaveText("↑ 1 new update");
    // Nothing of a post's text shows beside the pill: the band covers the row.
    const band = (await page.getByTestId("feed-new-band").boundingBox())!;
    const pillBox = (await pill.boundingBox())!;
    expect(band.y).toBeLessThanOrEqual(pillBox.y);
    await page.mouse.move(0, 0);
    const box = (await column.boundingBox())!;
    await page.screenshot({ path: resolve(OUT, `g63-new-pill-scrolled-1280-${theme}.png`), clip: { x: box.x, y: box.y, width: Math.min(box.width, 760), height: 240 } });
    await axeClean(page, `the new-update pill ${theme}`);
  });
}

/**
 * AJ-E3704 (the journal gaps' four items): a switch at its measured
 * finish with how long it took (W1), an Account window's crossings and
 * its reset as one card (W4, W5), yesterday's usage in one quiet line
 * (W10), and a finished session with the files it changed and left (S12).
 */
test.describe("the journal gaps' items", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — AJ-E3704 a switch's finish, runway crossings, a day's usage, files left — 1280 — ${theme}`, async ({ page }) => {
      const account = { kind: "account", name: "Work Max", provider: null, folder: "claude-work", folder_label: null, desktop: false } as const;
      const cli = { kind: "app", name: null, provider: "claude-code", folder: "claude-work", folder_label: "Work Max", desktop: false } as const;
      const resets = T0 - 20 * 60_000;
      const windowCard = `rw:Work Max:5-hour:${Math.floor(resets / 60_000)}`;
      const crossing = (id: string, ago: number, phase: string, meter: number | null) =>
        feedItem({
          id, at_ms: T0 - ago, kind: "runway", category: "switches", level: 1, coalesce: windowCard, subject: "Work Max", author: account,
          facts: { window: "5-hour", meter, phase, resets_at_ms: resets, sessions: 0 },
          target: { account_id: "claude-work" },
        });
      const yesterday = Date.UTC(2024, 9, 12);
      const feed = [
        feedItem({
          id: "w:7", at_ms: T0 - 10 * 60_000, kind: "switch", category: "switches", level: 1, coalesce: "w:edge-7", subject: "Wire the export button",
          facts: { project: "web-app", project_id: "proj-web", from_label: "Work Max", from_provider: "claude-code", to_label: "Personal", to_provider: "codex", mechanism: "resume", fidelity: "full", duration_ms: 40_000 },
          target: { project_id: "proj-web" },
        }),
        feedItem({ id: "n:30", at_ms: T0 - 15 * 60_000, kind: "reset", category: "switches", level: 1, coalesce: windowCard, subject: "Work Max", author: account, facts: { window: "5-hour", resets_at_ms: resets }, target: { account_id: "claude-work" } }),
        crossing("n:29", 95 * 60_000, "out", 0),
        crossing("n:28", 150 * 60_000, "lower", 9),
        crossing("n:27", 200 * 60_000, "low", 22),
        feedItem({
          id: "l:41", at_ms: T0 - 50 * 60_000, kind: "finished", category: "finished", level: 1, coalesce: "s:sess-api", subject: "api", author: cli,
          facts: { project: "web-app", project_id: "proj-web", duration_ms: 42 * 60_000, dirty_files: 3, edited_files: 5 },
          target: { session_id: "sess-api", project_id: "proj-web" },
        }),
        feedItem({
          id: `u:${yesterday}`, at_ms: yesterday + 86_400_000 - 1, kind: "usage_day", category: "other", level: 0,
          facts: { project: "web-app", usage_day: { day_ms: yesterday, tokens: 1_400_000, sessions: 18, accounts: 3, busiest: "web-app", top: { account: "Work Max", window: "weekly", used: 92 } } },
        }),
      ];
      await seed(page, allStatuses, theme, { width: 1280, height: 1000 }, { feed });
      const sentences = page.getByTestId("feed-sentence");
      await expect(sentences.filter({ hasText: "AI Juggler copied it over from" })).toContainText("in under a minute.");
      // One card per Account window: the first crossing, then the next, out
      // of room, and the reset as its thread.
      const window = page.getByTestId("feed-card").filter({ hasText: "Work Max dropped to 22% of its 5-hour window." });
      await expect(window).toHaveCount(1);
      for (const line of ["dropped to 9% of its 5-hour window.", "ran out of its 5-hour window.", "has room again: its 5-hour window reset."]) await expect(window).toContainText(line);
      await expect(sentences.filter({ hasText: "finished" }).filter({ hasText: "api" })).toContainText("It changed 5 files; 3 are not committed.");
      await expect(sentences.filter({ hasText: "Yesterday:" })).toContainText("1.4M new tokens across 3 accounts and 18 sessions. web-app was the busiest. Work Max reached 92% of its weekly window.");
      await page.mouse.move(0, 0);
      const shot = await page.getByTestId("feed").screenshot({ path: resolve(OUT, `e3704-journal-gaps-1280-${theme}.png`) });
      // Also in the run's own output (the pinned container mounts only ui/).
      writeFileSync(test.info().outputPath(`e3704-journal-gaps-1280-${theme}.png`), shot);
      await axeClean(page, `the journal gaps' items ${theme}`);
    });
  }
});

/**
 * AJ-E3706 (what agents shipped): a turn's post with its own pull request
 * and commit, the pull request's card (opened, then merged as the app's
 * record showed: one card), its link and look-up, a folder's commits at a
 * session's end (the folder's, never the agent's), and a task's closing
 * note quoted.
 */
test.describe("what agents shipped", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — AJ-E3706 a turn's PR and commit, a PR's card, a folder's commits, a task's note — 1280 — ${theme}`, async ({ page }) => {
      const app = { kind: "app", name: null, provider: "claude-code", folder: "claude-work", folder_label: "Work Max", desktop: true, turn_ends: true } as const;
      const cli = { kind: "app", name: null, provider: "codex", folder: "codex-home", folder_label: "Personal", desktop: false } as const;
      const pr = { host: "github.com", repo: "acme/web-app", number: 142, url: "https://github.com/acme/web-app/pull/142", title: "Add the export button" };
      const turn = { request: "Add the export button", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: 12, tools: [], commands: 4, commands_failed: 0, tests: "passed", test_runs: 1 };
      const feed = [
        feedItem({
          id: "n:51", at_ms: T0 - 4 * 60_000, kind: "pr", category: "finished", level: 0, coalesce: "pr:github.com/acme/web-app#142", subject: "PR #142", author: app,
          facts: { pr: { ...pr, state: "merged" } }, target: { conversation_id: "conv-export", account_id: "claude-work" },
        }),
        feedItem({
          id: "n:50", at_ms: T0 - 20 * 60_000, kind: "pr", category: "finished", level: 1, coalesce: "pr:github.com/acme/web-app#142", subject: "PR #142", author: app,
          facts: { pr: { ...pr, state: null, auto_fix: true } }, target: { conversation_id: "conv-export", account_id: "claude-work" },
        }),
        feedItem({
          id: "c:claude-work:conv-export", at_ms: T0 - 21 * 60_000, kind: "finished", category: "finished", level: 1, coalesce: "c:claude-work:conv-export", subject: "Export button", author: app,
          facts: { project: "web-app", project_id: "proj-web", turn: { ...turn, shipped: { commits: [{ sha: "a1b2c3d", subject: "Fix the login race", branch: "feat/export" }], commits_more: 0, prs: [pr] } } },
          target: { conversation_id: "conv-export", account_id: "claude-work" },
        }),
        feedItem({
          id: "t:61", at_ms: T0 - 30 * 60_000, kind: "task_done", category: "pools", level: 0, subject: "Wire the export button",
          author: { kind: "agent", name: "builder-2", provider: null, folder: null, folder_label: null, desktop: false },
          facts: { pool: "Release", pool_id: "pool-rel", change: "In progress → Done", note: "CSV and JSON both covered; the PDF export is left for a follow-up." },
          target: { task_id: "task-1", pool_id: "pool-rel" },
        }),
        feedItem({
          id: "n:49", at_ms: T0 - 45 * 60_000, kind: "commits", category: "finished", level: 0, subject: "api", author: cli,
          facts: { project: "web-app", project_id: "proj-web", commits: { count: 3, branch: "feat/export" } },
          target: { session_id: "sess-api", project_id: "proj-web" },
        }),
      ];
      await seed(page, allStatuses, theme, { width: 1280, height: 1000 }, { feed });
      const sentences = page.getByTestId("feed-sentence");
      // 0.5.5 D-169 (8803a0dc0): the session's name leads the post's head, so
      // the words start at what it shipped (no title said twice).
      const turnPost = page.getByTestId("feed-card").filter({ has: page.locator('[id="feed-c_claude-work_conv-export-what"]') });
      await expect(turnPost.getByTestId("feed-head-name")).toHaveText("Export button");
      await expect(page.locator('[id="feed-c_claude-work_conv-export-what"]')).toHaveText("Opened PR #142 “Add the export button” in web-app, and committed a1b2c3d “Fix the login race”. All 12 tests pass. Finished; nothing waits on you.");
      // One card per pull request: the merge newest, its opening as its thread.
      const prCard = page.getByTestId("feed-card").filter({ hasText: "PR #142 in web-app is merged." });
      await expect(prCard).toHaveCount(1);
      await expect(prCard.getByTestId("feed-pr-link")).toHaveAttribute("href", pr.url);
      await expect(prCard.getByTestId("feed-pr-check")).toHaveCount(0);
      await expect(sentences.filter({ hasText: "new commits" })).toContainText("3 new commits on feat/export while api ran.");
      await expect(page.getByTestId("feed-card").filter({ hasText: "Wire the export button" })).toContainText("CSV and JSON both covered");
      await page.mouse.move(0, 0);
      const shot = await page.getByTestId("feed").screenshot({ path: resolve(OUT, `e3706-shipped-1280-${theme}.png`) });
      writeFileSync(test.info().outputPath(`e3706-shipped-1280-${theme}.png`), shot);
      await axeClean(page, `what agents shipped ${theme}`);
    });
  }
});

/**
 * 0.5.7 (D-177): what's new is one quiet line, not a dot on each post:
 * the busy feed seen up to 20 min ago, "↑ New since 5:53 AM" (the day
 * label's look) under its new posts, before the first seen one. Capture
 * only this:
 *   playwright test home-feed-gallery -g "the new-since line"
 */
test.describe("the new-since line", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — 0.5.7 the new-since line — 1280 — ${theme}`, async ({ page }) => {
      await seed(page, allStatuses, theme, { width: 1280, height: 900 }, { feed: busyFeed(T0), storage: { "aij.home.feed.horizon": String(T0 - 20 * 60_000) } });
      const line = page.getByTestId("feed-new-since");
      await expect(line).toHaveCount(1);
      await expect(line).toHaveText(/^↑New since 5:53\sAM$/u);
      await expect(page.getByTestId("feed-unread")).toHaveCount(0);
      await line.scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      const feed = (await page.getByTestId("feed").boundingBox())!;
      const at = (await line.boundingBox())!;
      const top = Math.max(0, at.y - 360);
      await page.screenshot({ path: resolve(OUT, `new-since-1280-${theme}.png`), clip: { x: feed.x - 16, y: top, width: feed.width + 32, height: Math.min(640, 900 - top) } });
      await axeClean(page, `the new-since line ${theme}`);
    });
  }
});

/**
 * 0.5.7: a report slot that found nothing new says so. The reports
 * filter's status line (the help line's look) reads, above the reports
 * listed, when the last check ran, what it found and when the next report
 * comes: "Checked at 1:00 PM: nothing new since the 11:30 AM report. …".
 * Capture only this:
 *   playwright test home-feed-gallery -g "the last check"
 */
test.describe("the last check", () => {
  test.use({ locale: "en-US", timezoneId: "UTC" });
  const NOW = Date.UTC(2024, 9, 13, 13, 5);
  const MIN = 60_000;
  const ready = { state: "ready", beta: true, beta_on: true, model_id: "apple-on-device", model_name: "Apple's on-device model", why: "recommended" } as const;
  const posted = feedItem({
    id: "r:r1", at_ms: NOW - 95 * MIN, kind: "bot_report", category: "reports", level: 1,
    report: {
      id: "r1", trigger: "scheduled", window_start_ms: NOW - 335 * MIN, window_end_ms: NOW - 95 * MIN, state: "posted",
      needs: [{ key: "asks", session_id: "s-web", name: "web-app", at_ms: NOW - 100 * MIN }],
      sentences: [{ text: "api and docs finished their test fixes.", cites: [0, 1] }, { text: "web-app is waiting on the login form.", cites: [2] }],
      cites: [{ kind: "session", id: "s-api", name: "api" }, { kind: "session", id: "s-docs", name: "docs" }, { kind: "session", id: "s-web", name: "web-app" }],
      records_checked: 3, model: "Apple on-device", pinned: false, reaction: null,
    },
  });
  for (const theme of ["dark", "light"] as const) {
    test(`home feed — 0.5.7 the last check beside the next report — 1280 — ${theme}`, async ({ page }) => {
      await seed(page, allStatuses, theme, { width: 1280, height: 900 }, {
        now: NOW,
        feed: [posted],
        globals: {
          __AIJ_AI_JOBS__: [...modelJobs({ chat: ready }), { ...ready, job: "report", pick: null, covers: [] }],
          __AIJ_REPORTS_NEXT__: { state: "on", next_ms: Date.UTC(2024, 9, 13, 18, 0), waits: "change", changed: 0, checked: { at_ms: NOW - 5 * MIN, found: "nothing_new", why: null, since_ms: NOW - 95 * MIN } },
        },
      });
      const status = page.getByTestId("feed-reports-status");
      await expect(status).toHaveText(/^Checked at 1:00\sPM: nothing new since the 11:30\sAM report\. The next one comes at 6:00\sPM, once something changes\.$/u);
      await page.mouse.move(0, 0);
      const feed = (await page.getByTestId("feed").boundingBox())!;
      const top = (await page.getByTestId("feed-chip").boundingBox())!.y - 12;
      await page.screenshot({ path: resolve(OUT, `last-check-1280-${theme}.png`), clip: { x: feed.x - 16, y: top, width: feed.width + 32, height: feed.y + feed.height - top + 12 } });
      await axeClean(page, `the last check ${theme}`);
    });
  }
});
