/**
 * AJ-E1551 — nothing moves after it appears. Cumulative layout shift,
 * measured by the browser (Chromium's `layout-shift` entries), on the
 * three moments the maintainer named: opening Home, opening a session
 * (the subagent tree used to arrive a moment later and push the page
 * over), and switching a session's tabs. Every shift counts here, even
 * one right after the click (the browser's own CLS forgives those; the
 * eye doesn't): the budget is about 0.
 *
 * A session the rail knows has subagents (the fixture's sess-1) has its
 * tree's column reserved from the first frame; the others have none.
 * Writes the numbers to `docs/qa/evidence/AJ-E1551/layout-shift.json`.
 */
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, goTo, openRailSession, railViewAs } from "./fixtures";
import { knownPlacesPreview, placesConversations } from "../../src/preview/places";
import { STORY_T0, storyHome } from "./fixtures/home-feed";

const T0 = 1_728_800_000_000;
/** About zero: a shift a person could notice is ~0.05 and more. */
const BUDGET = 0.01;
const OUT = resolve(process.cwd(), "../docs/qa/evidence/AJ-E1551");
const results: Record<string, { cls: number; shifts: number; worst: string | null }> = {};

async function seed(page: Page, theme: "dark" | "light") {
  await page.addInitScript(
    ({ fixture, theme, t0 }) => {
      (window as unknown as Record<string, unknown>).__AIJ_FIXTURE__ = fixture;
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
      // Every shift from the first paint on, with what moved.
      const store = { cls: 0, shifts: 0, worst: null as string | null, worstValue: 0 };
      (window as unknown as Record<string, unknown>).__AIJ_SHIFTS__ = store;
      new PerformanceObserver((list) => {
        for (const entry of list.getEntries() as unknown as Array<{ value: number; sources?: Array<{ node?: Node | null }> }>) {
          store.cls += entry.value;
          store.shifts += 1;
          if (entry.value > store.worstValue) {
            store.worstValue = entry.value;
            const node = entry.sources?.[0]?.node;
            const el = node instanceof Element ? node : node?.parentElement;
            store.worst = el ? `${el.tagName.toLowerCase()}${el.getAttribute("data-testid") ? `[data-testid=${el.getAttribute("data-testid")}]` : ""} ${(el.textContent ?? "").trim().slice(0, 40)}` : null;
          }
        }
      }).observe({ type: "layout-shift", buffered: true });
    },
    { fixture: allStatuses, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
}

/** 0.5.1 F54: waits until the page has settled, never for a fixed time
 * alone: no part still loading (`data-loading-parts`), and the shift count
 * and every part's place unchanged across several checks (AJ-E2316's
 * stillness wait, as the rail's captures; F47's for the Welcome). Every
 * shift from the first paint on still counts: on a loaded machine a fixed
 * 800 ms read the count while Home was still arriving (or reloaded before
 * the first visit had kept its shapes), so it raced the load instead of
 * measuring it. */
async function settled(page: Page): Promise<void> {
  await page.waitForTimeout(800);
  let last = "";
  await expect
    .poll(
      async () => {
        const now = await page.evaluate(() => {
          const store = (window as unknown as { __AIJ_SHIFTS__: { shifts: number } }).__AIJ_SHIFTS__;
          const parts = Array.from(document.querySelectorAll<HTMLElement>("[data-testid]")).map((el) => {
            const box = el.getBoundingClientRect();
            return `${el.dataset.testid}:${Math.round(box.top)}:${Math.round(box.left)}:${Math.round(box.height)}`;
          });
          return `${document.documentElement.hasAttribute("data-loading-parts")}|${store.shifts}|${parts.join(",")}`;
        });
        const same = now === last && now.startsWith("false|");
        last = now;
        return same;
      },
      { intervals: [200, 250, 250, 300, 400, 500], timeout: 20_000 },
    )
    .toBe(true);
}

/** Settles (see `settled`, then two frames), then reads and resets the count. */
async function shifts(page: Page): Promise<{ cls: number; shifts: number; worst: string | null }> {
  await settled(page);
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  return page.evaluate(() => {
    const store = (window as unknown as { __AIJ_SHIFTS__: { cls: number; shifts: number; worst: string | null; worstValue: number } }).__AIJ_SHIFTS__;
    const out = { cls: Math.round(store.cls * 10_000) / 10_000, shifts: store.shifts, worst: store.worst };
    Object.assign(store, { cls: 0, shifts: 0, worst: null, worstValue: 0 });
    return out;
  });
}

/** AJ-E1554 R1: what each rail row's parts measured at rest and under the pointer. */
const HOVER_OUT = resolve(process.cwd(), "../docs/qa/evidence/AJ-E1554");
const hovers: Record<string, { cls: number; moved: string[] }> = {};

test.afterAll(() => {
  mkdirSync(OUT, { recursive: true });
  writeFileSync(resolve(OUT, "layout-shift.json"), JSON.stringify({ budget: BUDGET, viewport: "1280x800", results }, null, 2) + "\n");
  if (Object.keys(hovers).length === 0) return;
  mkdirSync(HOVER_OUT, { recursive: true });
  writeFileSync(resolve(HOVER_OUT, "hover-hold-still.json"), JSON.stringify({ budget: BUDGET, viewport: "1280x800", hovers }, null, 2) + "\n");
});

/** Each part's box, by its test id, inside `row`. */
async function boxes(row: ReturnType<Page["locator"]>, parts: string[]): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  for (const part of parts) {
    const box = await row.locator(part).first().boundingBox();
    out[part] = box ? [box.x, box.y, box.width, box.height].map((n) => Math.round(n * 10) / 10).join(",") : "none";
  }
  return out;
}

/** Measures `row`'s parts at rest, under the pointer and under the
 * keyboard; none may move and nothing may shift. */
async function holdsStill(page: Page, name: string, row: ReturnType<Page["locator"]>, parts: string[]): Promise<void> {
  await expect(row).toBeVisible();
  const rest = await boxes(row, parts);
  // Under the pointer.
  await row.hover();
  const hovered = await boxes(row, parts);
  const hover = await shifts(page);
  // Under the keyboard (focus on its own way in).
  await page.mouse.move(0, 0);
  await row.locator("button").first().focus();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  const focused = await boxes(row, parts);
  const focus = await shifts(page);
  const moved = parts.filter((part) => hovered[part] !== rest[part] || focused[part] !== rest[part]);
  hovers[name] = { cls: Math.max(hover.cls, focus.cls), moved };
  expect(moved, `${name}: moved under the pointer or focus`).toEqual([]);
  expect(Math.max(hover.cls, focus.cls), `${name}: shifted (${hover.worst ?? focus.worst})`).toBeLessThanOrEqual(BUDGET);
  await page.mouse.move(0, 0);
  await page.locator("body").focus().catch(() => undefined);
}

for (const theme of ["dark", "light"] as const) {
  test(`opening Home holds still (${theme})`, async ({ page }) => {
    await seed(page, theme);
    // A first run has nothing kept yet; Home's places are sized from the
    // last look (D-103.6, kept in local storage). Opening Home is the
    // second launch's first frame, as the user opens the app each day.
    await page.goto("/");
    await page.getByRole("navigation", { name: "Main" }).getByRole("button", { name: "Home", exact: true }).waitFor();
    await shifts(page);
    await page.reload();
    await page.getByRole("navigation", { name: "Main" }).getByRole("button", { name: "Home", exact: true }).waitFor();
    const home = await shifts(page);
    results[`home-open-${theme}`] = home;
    expect(home.cls, `Home moved after it appeared: ${home.worst}`).toBeLessThanOrEqual(BUDGET);
  });

  test(`opening a session and switching its tabs hold still (${theme})`, async ({ page }) => {
    await seed(page, theme);
    await page.goto("/");
    await expect(page.getByTestId("rail")).toBeVisible();
    await shifts(page);
    for (const id of ["sess-1", "sess-2"]) {
      await openRailSession(page, id);
      const opened = await shifts(page);
      results[`session-open-${id}-${theme}`] = opened;
      expect(opened.cls, `opening ${id} moved: ${opened.worst}`).toBeLessThanOrEqual(BUDGET);
    }
    const tabs = page.getByRole("tablist").first().getByRole("tab");
    const count = await tabs.count();
    for (let n = 1; n < count; n += 1) {
      const name = (await tabs.nth(n).textContent())?.trim() ?? String(n);
      await tabs.nth(n).click();
      const switched = await shifts(page);
      results[`session-tab-${name}-${theme}`] = switched;
      expect(switched.cls, `the ${name} tab moved: ${switched.worst}`).toBeLessThanOrEqual(BUDGET);
    }
    // Back to Home from a session.
    await goTo(page, "Home");
    const back = await shifts(page);
    results[`home-from-session-${theme}`] = back;
    expect(back.cls, `Home moved after it appeared: ${back.worst}`).toBeLessThanOrEqual(BUDGET);
  });

  test(`a rail row, an App header and a Project lens row hold still under the pointer and the keyboard (${theme})`, async ({ page }) => {
    await seed(page, theme);
    await page.goto("/");
    const board = page.getByTestId("place-board");
    await expect(board).toBeVisible();
    await shifts(page);
    const cases: Array<[string, ReturnType<Page["locator"]>, string[]]> = [
      ["session-row", board.locator("[data-rail-row]").filter({ has: page.getByTestId("row-title") }).first(), ["[data-testid='row-title']", "[data-testid='row-gutter']", "[data-testid='row-end']", "[data-testid='row-slots']"]],
      ["app-header", board.getByTestId("place-header").first(), ["[data-testid='place-page']", "[data-testid='place-name-line']"]],
      // 0.5.1 F42: a Needs you row's tools at its why line's end; its title, why and where stay put.
      ["needs-row", page.getByTestId("rail").locator("[data-rail-row]").filter({ has: page.getByTestId("need-word") }).first(), ["[data-testid='need-word']", "[data-testid='row-end']", "[data-testid='row-slots']", "[data-testid='row-slots'] span.truncate.font-semibold"]],
    ];
    for (const [name, row, parts] of cases) await holdsStill(page, `${name}-${theme}`, row, parts);
    // 0.5.1, F11: the Project lens's row, its ⋯ at the row's end (AJ-E1554 R1).
    await railViewAs(page, { group: "project" });
    await shifts(page);
    // Its own row (the state mark first), not a Needs you row drawn by SessionRow.
    const projectRow = page.getByTestId("rail-list").locator("[data-rail-row]:has(> button[data-instance-id] > span[aria-hidden='true'])").first();
    await holdsStill(page, `project-row-${theme}`, projectRow, ["[data-instance-id]", "[data-instance-id] > span[aria-hidden]", "[data-testid='row-tools']", "button[aria-label^='Session actions']"]);
  });

  // 0.5.1 F22: the logo sat under the window's traffic lights (macOS draws
  // them over the top 28 px, to about 78 px from the left), and folded
  // Inactive apps wrapped onto two lines with its summary cut
  // ("5 apps · 16 sessi…"), at the rail's default width and its narrowest.
  test(`the rail's head clears the traffic lights and folded Inactive apps holds one line (${theme})`, async ({ page }) => {
    await seed(page, theme);
    await page.goto("/");
    const head = page.getByTestId("rail-header");
    await expect(head).toBeVisible();
    const logo = await head.getByRole("button").first().boundingBox();
    expect(logo?.x ?? 0, "the logo starts past the traffic lights").toBeGreaterThanOrEqual(78);
    // Apps with nothing open: the places desktop with its sessions ended.
    await page.addInitScript(
      ({ known, conversations }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_PLACES__ = known;
        w.__AIJ_FIXTURE__ = { ...(w.__AIJ_FIXTURE__ as object), conversations };
      },
      { known: knownPlacesPreview(T0), conversations: placesConversations(T0).map((row) => ({ ...row, live: false, places: [], pid: null, state: null })) },
    );
    await page.reload();
    const idle = page.getByTestId("place-board").locator("div:has(> [data-section='idle'])");
    await expect(idle).toBeVisible();
    const fold = idle.getByTestId("rail-section-fold");
    if ((await fold.getAttribute("aria-expanded")) === "true") await fold.click();
    const summary = idle.getByTestId("section-summary");
    await expect(summary).toBeVisible();
    for (const width of [264, 208]) {
      await page.evaluate((w) => {
        const rail = document.querySelector<HTMLElement>("[data-testid='place-board']")?.closest<HTMLElement>("[style*='width']");
        if (rail) rail.style.width = `${w}px`;
      }, width);
      await page.waitForTimeout(300);
      const line = await idle.evaluate((element) => {
        const button = element.querySelector<HTMLElement>("[data-testid='rail-section-fold']")!;
        const words = element.querySelector<HTMLElement>("[data-testid='section-summary']")!;
        const height = parseFloat(getComputedStyle(button).lineHeight) || 16;
        return { lines: Math.round(button.getBoundingClientRect().height / height), cut: words.scrollWidth > words.clientWidth + 0.5, inside: words.getBoundingClientRect().right <= button.getBoundingClientRect().right + 0.5 };
      });
      expect(line, `at ${width} px: one line, the summary whole`).toEqual({ lines: 1, cut: false, inside: true });
    }
  });
}

/** Home on the story's data, `asking` the sessions that ask you. `late`:
 * the needs read answers only when the spec says (`answerNeeds`), after
 * the hold has let the posts show; none: the needs come within the hold,
 * its clock stopped (`__AIJ_FEED_HOLD_CLOCK__`), whatever the runner's
 * speed (CI a11y 6/6 on afb4ef53f: on a loaded runner the needs came after
 * the 300 ms hold, the posts shown meanwhile moved up as the empty Needs
 * you now went, as designed for a slow read). Records the first post's
 * top each frame it changes, from its first frame, and whether Needs you
 * now's skeleton was still there in that first frame. */
async function storyWithNeeds(page: Page, asking: string[], late: { fail?: boolean } | null): Promise<void> {
  const story = storyHome(STORY_T0);
  const conversations = (story.fixture as unknown as { conversations: Array<{ id: string; state: string | null }> }).conversations.map((one) => ({
    ...one,
    state: asking.includes(one.id) ? "asks_you" : one.state === "asks_you" ? "working" : one.state,
  }));
  await page.addInitScript(
    ({ story: st, conversations: rows, now, late: seam }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = { ...st.fixture, conversations: rows };
      w.__AIJ_FEED__ = st.feed;
      w.__AIJ_SUMMARY__ = st.summary;
      w.__AIJ_QUOTA_DISPLAY__ = st.quota;
      w.__AIJ_PLACES__ = st.places;
      w.__AIJ_MESSAGES__ = st.messages;
      w.__AIJ_NOTICES__ = st.notices;
      if (seam) w.__AIJ_NEEDS_LATE__ = { ...seam };
      else w.__AIJ_FEED_HOLD_CLOCK__ = "stopped";
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      const real = Date.now;
      const start = real();
      Date.now = () => now + (real() - start);
      const seen = { tops: [] as number[], skeletonWithFirstPost: null as boolean | null };
      w.__AIJ_POST__ = seen;
      const look = () => {
        const post = document.querySelector("[data-testid=feed-card]");
        if (post) {
          const top = Math.round(post.getBoundingClientRect().top);
          if (seen.tops[seen.tops.length - 1] !== top) seen.tops.push(top);
          if (seen.skeletonWithFirstPost === null) seen.skeletonWithFirstPost = document.querySelector("[data-testid=placeholder-need]") !== null;
        }
        requestAnimationFrame(look);
      };
      requestAnimationFrame(look);
    },
    { story, conversations, now: STORY_T0, late },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
}

/** The late needs read answers now (`__AIJ_NEEDS_LATE__`). */
function answerNeeds(page: Page): Promise<void> {
  return page.evaluate(() => {
    Reflect.set(Reflect.get(window, "__AIJ_NEEDS_LATE__") as object, "answered", true);
    window.dispatchEvent(new Event("aij-needs-answer"));
  });
}

function postSeen(page: Page): Promise<{ tops: number[]; skeletonWithFirstPost: boolean | null }> {
  return page.evaluate(() => (window as unknown as { __AIJ_POST__: { tops: number[]; skeletonWithFirstPost: boolean | null } }).__AIJ_POST__);
}

/** 0.5.11 (CI a11y 6/6 on PR #312: "Remind me" opened no menu). On a first
 * run, with no shape of Needs you now kept, Home's posts are drawn only
 * once that place above them has its final size, whatever arrives: no
 * need, one, or several. The first post's top, read every frame from the
 * frame it appears in, never changes; before, it moved up 31 px as the
 * one-need skeleton gave way, and a press on a post's button released over
 * another element (the browser sends no click then). */
for (const asking of [[], ["m-1"], ["m-1", "m-2", "m-6"]]) {
  test(`Home's first post never moves as the needs arrive — ${asking.length} needs`, async ({ page }) => {
    await storyWithNeeds(page, asking, null);
    await expect(page.getByTestId("feed-card").first()).toBeVisible();
    await expect(page.getByTestId("placeholder-need")).toHaveCount(0);
    await page.locator("html:not([data-loading-parts])").waitFor({ state: "attached" });
    await expect(page.getByTestId("home-need-session")).toHaveCount(asking.length);
    // A few more frames: anything still to come has come.
    await page.waitForTimeout(500);
    expect((await postSeen(page)).tops, "the first post's top, each time it changed").toHaveLength(1);
  });
}

/** 0.5.11: a slow needs read never holds the posts already read (they
 * show while Needs you now still has its skeleton), and needs that come
 * while a press is under way wait for its release: the press on Remind
 * me opens its menu, and the post moved only once the pointer left. A
 * failed read (its loading over, nothing in it) waits the same way for a
 * pointer resting on the posts. */
for (const late of [{}, { fail: true }]) {
  const name = late.fail ? "a failed needs read" : "a slow needs read";
  test(`Home's posts show before ${name}, and never move under the pointer when it comes`, async ({ page }) => {
    await storyWithNeeds(page, ["m-1"], late);
    const post = page.getByTestId("feed-card").first();
    await expect(post).toBeVisible();
    expect((await postSeen(page)).skeletonWithFirstPost, "the posts came before the needs").toBe(true);
    const remind = post.getByTestId("feed-remind");
    await remind.hover();
    if (!late.fail) await page.mouse.down();
    // The needs read answers (Home's heading, its words drawn with the
    // needs, says nothing until they take their place); a few of the
    // hold's checks pass (one each 50 ms).
    await answerNeeds(page);
    await page.waitForTimeout(300);
    await expect(page.getByTestId("placeholder-need"), "Needs you now waits for the pointer").toHaveCount(1);
    expect((await postSeen(page)).tops, "the post under the pointer never moved").toHaveLength(1);
    if (!late.fail) {
      await page.mouse.up();
      await expect(page.getByTestId("feed-remind-choice").first(), "the press made its click").toBeVisible();
      await page.keyboard.press("Escape");
    }
    // The pointer leaves the posts: the needs take their place.
    await page.mouse.move(640, 5);
    await expect(page.getByTestId("placeholder-need")).toHaveCount(0);
    await expect(page.getByTestId("home-need-session")).toHaveCount(late.fail ? 0 : 1);
  });
}
