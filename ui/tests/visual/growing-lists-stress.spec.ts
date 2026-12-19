/**
 * 0.5.5 J20 stress measurement (docs/design/growing-lists.md §5.6): every
 * list type at its worst case, scrolled end to end and back
 * (AJ_STRESS_SCROLLS times, default 10): the most `[data-row-key]` rows
 * ever mounted, the JS heap (CDP, after two collections) after scrolls 1
 * and the last, and whether both ends were reached. Counts only: no wall
 * clock, no asserts on speed.
 *
 * `AJ_LOAD_GATE=1` (the load gate's switch, `just load-gate`) adds the
 * 60 fps sample: requestAnimationFrame gaps while a real wheel scrolls the
 * list. Frame times are never asserted or sampled in a normal run.
 *
 * Numbers go to docs/qa/evidence/0.5.5-J20/stress-<case>.json (the spec
 * run only writes them with AJ_STRESS=1).
 *   AJ_STRESS=1 [AJ_STRESS_SCROLLS=10] [AJ_LOAD_GATE=1] pnpm exec playwright test tests/visual/growing-lists-stress.spec.ts [-g <case>]
 */
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses, goTo, groupBy, openRailGroup } from "./fixtures";
import { STATES } from "../../src/preview/bot";
import { manyFeed } from "./fixtures/home-feed";
import { longConversation } from "./fixtures/long-conversation";
import { bigMac, bigThread, botTurns, manyTasks, threadMessages } from "./fixtures/stress-lists";
import { gateTime } from "./gate-time";

const RUN = process.env.AJ_STRESS === "1";
const GATE = process.env.AJ_LOAD_GATE === "1";
const SCROLLS = RUN ? Number(process.env.AJ_STRESS_SCROLLS ?? 10) : 1;
const DIR = resolve(process.cwd(), "../docs/qa/evidence/0.5.5-J20");
const T0 = 1_728_800_000_000;
const POOL = "pool-checkout";

type Seed = Record<string, unknown>;
interface Case {
  name: string;
  rows: number;
  fixture?: Record<string, unknown> | null;
  globals: (now: number) => Seed;
  fixedClock?: boolean;
  open: (page: Page) => Promise<void>;
}

const longSession = {
  open: true,
  id: "long-1", tool: "claude-code", account_id: "claude-work", account_label: "Work Max", project_id: "proj-1", cwd: "/Users/you/Dev/web-app", title: "A long refactor",
  git_branch: "main", started_ms: T0 - 200 * 3_600_000, last_activity_ms: T0 - 30_000, tokens: { input: 52_000, output: 9_400, cache_read: 210_000, cache_write: 4_100 }, live: true,
  session_id: null, places: [{ app: "Claude", app_id: "claude-app", profile: "Work Max", instance: "Work", pid: 4242, label: "Claude · Work" }], pid: 4242, state: "working",
  viewed_ms: T0 - 120_000, background: false, inactive: false,
};
const POOLS = {
  pools: [{ id: POOL, name: "Checkout redesign" }],
  members: [
    { session_id: "sess-live-1", pool_id: POOL, role: "lead" },
    { session_id: "sess-done-1", pool_id: POOL, role: "member" },
  ],
};

const CASES: Case[] = [
  {
    name: "home-feed", rows: 5_000, globals: (now) => ({ __AIJ_FEED__: manyFeed(now, 5_000) }), fixedClock: true,
    open: async (page) => {
      await expect(page.getByTestId("home")).toBeVisible();
      await expect(page.getByTestId("feed-card").first()).toBeVisible();
    },
  },
  {
    name: "conversation", rows: 2_000, fixture: { ...allStatuses, conversations: [longSession], last_messages: { "long-1": { state: "shown", redacted: 0, turns: longConversation(T0, 2_000) } } },
    globals: () => ({}), fixedClock: true,
    open: async (page) => {
      await page.getByTestId("rail").locator("[data-conversation-id]").filter({ hasText: "A long refactor" }).first().click({ timeout: 20_000 });
      await expect(page.getByTestId("last-turn").first()).toBeVisible();
    },
  },
  {
    name: "bot-thread", rows: 1_000, fixture: allStatuses, globals: (now) => ({ __AIJ_BOT__: { turns: botTurns(now, Number(process.env.AJ_STRESS_BOT_TURNS ?? 1_000), Number(process.env.AJ_STRESS_BOT_DAYS ?? 60)), count: STATES.lookup!.bot.count }, __AIJ_AI_JOBS__: STATES.lookup!.jobs }), fixedClock: true,
    open: async (page) => {
      await page.getByTestId("header-bot").click();
      await expect(page.getByTestId("bot-panel")).toBeVisible();
      await page.getByTestId("bot-expand").click();
      await expect(page.getByTestId("bot-page")).toBeVisible();
      await expect(page.locator("[data-row-key],[data-row-index],[data-turn-id]").first()).toBeVisible({ timeout: 20_000 });
    },
  },
  {
    name: "processes", rows: 5_000, fixture: allStatuses, globals: () => ({ __AIJ_PROCESSES__: bigMac(125) }),
    open: async (page) => {
      await goTo(page, "Processes");
      await expect(page.getByTestId("processes-page")).toBeVisible();
      await expect(page.locator("[data-row-key],[data-row-index],[data-turn-id]").first()).toBeVisible({ timeout: 20_000 });
    },
  },
  {
    name: "pool-messages", rows: 3_000, fixture: null,
    globals: (now) => ({ __AIJ_POOLS__: POOLS, __AIJ_AGENT_BRIDGE__: { asked: true, on: true }, __AIJ_MESSAGES__: { threads: bigThread(now, 3_000), messages: { "thr-big": threadMessages(now, 3_000) }, docs: [], docText: {}, needs: [], paused: [], links: {} } }),
    fixedClock: true,
    open: async (page) => {
      await groupBy(page, "Pool");
      await openRailGroup(page, "Checkout redesign", page.getByTestId("pool-page"));
      await page.getByTestId("pool-panel-messages").click();
      await page.getByTestId("thread-row").first().click();
      await expect(page.getByTestId("thread-view")).toBeVisible();
      await expect(page.getByTestId("message-bubble").first()).toBeVisible({ timeout: 20_000 });
    },
  },
  {
    name: "pool-tasks", rows: 5_000, fixture: null,
    globals: (now) => ({ __AIJ_POOLS__: POOLS, __AIJ_AGENT_BRIDGE__: { asked: true, on: true }, __AIJ_TASKS__: { tasks: manyTasks(now, POOL, 5_000), details: {}, needs: [], sessions: {} } }),
    fixedClock: true,
    open: async (page) => {
      await groupBy(page, "Pool");
      await openRailGroup(page, "Checkout redesign", page.getByTestId("pool-page"));
      await page.getByTestId("pool-panel-tasks").click();
      await expect(page.locator("[data-row-key],[data-row-index],[data-turn-id]").first()).toBeVisible({ timeout: 20_000 });
    },
  },
];

async function seed(page: Page, c: Case) {
  if (c.fixedClock) await page.clock.setFixedTime(T0);
  await page.addInitScript(
    ({ fixture, globals }) => {
      const w = window as unknown as Record<string, unknown>;
      if (fixture) w.__AIJ_FIXTURE__ = fixture;
      for (const [key, value] of Object.entries(globals)) w[key] = value;
      localStorage.setItem("aij.theme", "light");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { fixture: c.fixture === undefined ? allStatuses : c.fixture, globals: c.globals(T0) },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

/** One end-to-end pass (down then back up): the most rows mounted and whether each end was reached. */
async function fullScroll(page: Page) {
  return page.evaluate(async ([cap, noclick, mult]) => {
    const rows = () => [...document.querySelectorAll<HTMLElement>("[data-row-key],[data-row-index],[data-turn-id]")];
    const scrollerOf = (el: HTMLElement): HTMLElement | null => {
      for (let p = el.parentElement; p; p = p.parentElement) {
        const y = getComputedStyle(p).overflowY;
        if ((y === "auto" || y === "scroll") && p.scrollHeight > p.clientHeight + 1) return p;
      }
      return null;
    };
    const pick = () => {
      const found = new Set(rows().map(scrollerOf).filter((p): p is HTMLElement => p !== null));
      return [...found].sort((a, b) => b.scrollHeight - a.scrollHeight)[0] ?? null;
    };
    const frames = (n: number) => new Promise<void>((done) => { let left = n; const tick = () => (--left <= 0 ? done() : requestAnimationFrame(tick)); requestAnimationFrame(tick); });
    const UP = '[data-testid$="-earlier"]';
    const DOWN = '[data-testid$="-later"],[data-testid$="-more"]:not([data-testid^="node-"]):not([data-testid^="nav-"]):not([data-testid^="rail-"]):not([data-testid^="feed-"]):not([data-testid^="home-"]),[data-testid="feed-load-more"]';
    const button = (dir: 1 | -1) => [...document.querySelectorAll<HTMLButtonElement>(dir < 0 ? UP : DOWN)].find((b) => !b.disabled && b.getClientRects().length > 0) ?? null;
    const log: string[] = [];
    const clicked = new Set<string>();
    let most = rows().length;
    const pass = async (dir: 1 | -1) => {
      let steady = 0;
      let lastHeight = -1;
      const t0 = performance.now();
      for (let step = 0; step < 6_000 && performance.now() - t0 < cap; step += 1) {
        const box = pick();
        if (!box) { await frames(2); continue; }
        box.scrollTop += dir * box.clientHeight * mult;
        await frames(1);
        const more = button(dir);
        if (more && !noclick) { clicked.add(more.dataset.testid ?? '?'); more.click(); }
        await frames(1);
        most = Math.max(most, rows().length);
        const atEnd = dir > 0 ? box.scrollHeight - box.scrollTop - box.clientHeight < 2 : box.scrollTop < 2;
        const any = document.querySelector(dir < 0 ? UP : DOWN) !== null;
        steady = atEnd && !any && box.scrollHeight === lastHeight ? steady + 1 : 0;
        lastHeight = box.scrollHeight;
        if (steady >= 8) return true;
      }
      return false;
    };

    // One scroll: to the top, down to the bottom, and back to the top.
    const times: number[] = [];
    const reached: boolean[] = [];
    const ends: string[] = [];
    for (const dir of [-1, 1, -1] as const) {
      const t = performance.now();
      reached.push(await pass(dir));
      times.push(Math.round(performance.now() - t));
      ends.push(`${rows()[0]?.dataset.rowKey}..${rows().at(-1)?.dataset.rowKey}`);
    }
    const first = reached[0]! && reached[1]!;
    const second = reached[2]!;
    const box = pick();
    log.push(`firstkey=${rows()[0]?.dataset.rowKey} lastkey=${rows().at(-1)?.dataset.rowKey} btns=${[...document.querySelectorAll('button[data-testid]')].map((b) => (b as HTMLElement).dataset.testid).filter((t) => /earlier|later|more/.test(t ?? '')).join(',')} passes_ms ${times.join('/')} reached ${reached.join('/')} ends ${ends.join(' ; ')} | clicked ${[...clicked].join(',')} | text ${document.body.innerText.slice(0, 160).replace(/\\n/g, ' ')} | pass ${first}/${second} end: top=${box?.scrollTop} h=${box?.scrollHeight} ch=${box?.clientHeight} rows=${rows().length}`);
    return { most, first, second, log };
  }, [Number(process.env.AJ_STRESS_PASS_S ?? 420) * 1_000, process.env.AJ_STRESS_NOCLICK === "1", Number(process.env.AJ_STRESS_STEP ?? 1.5)] as [number, boolean, number]);
}

async function heapAfterGc(page: Page): Promise<number> {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("HeapProfiler.enable");
  await cdp.send("HeapProfiler.collectGarbage");
  await cdp.send("HeapProfiler.collectGarbage");
  const { usedSize } = await cdp.send("Runtime.getHeapUsage");
  await cdp.detach();
  return usedSize;
}

/** Frame gaps while a real wheel scrolls the list (load gate only). */
async function fps(page: Page) {
  const box = await page.evaluate(() => {
    const rows = [...document.querySelectorAll<HTMLElement>("[data-row-key],[data-row-index],[data-turn-id]")];
    const scr = (el: HTMLElement): HTMLElement | null => { for (let p = el.parentElement; p; p = p.parentElement) { const y = getComputedStyle(p).overflowY; if ((y === "auto" || y === "scroll") && p.scrollHeight > p.clientHeight + 1) return p; } return null; };
    const found = [...new Set(rows.map(scr).filter((p): p is HTMLElement => p !== null))].sort((a, b) => b.scrollHeight - a.scrollHeight)[0]!;
    found.scrollTop = found.scrollHeight;
    const r = found.getBoundingClientRect();
    const w = window as unknown as { __gaps: number[]; __run: boolean };
    w.__gaps = [];
    w.__run = true;
    let last = performance.now();
    const tick = (now: number) => { if (w.__run) { w.__gaps.push(now - last); last = now; requestAnimationFrame(tick); } };
    requestAnimationFrame(tick);
    return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
  });
  await page.mouse.move(box.x, box.y);
  const frames = 600;
  for (let n = 0; n < frames; n += 1) {
    await page.mouse.wheel(0, -90);
    await page.waitForTimeout(16);
  }
  const gaps = await page.evaluate(() => { const w = window as unknown as { __gaps: number[]; __run: boolean }; w.__run = false; return w.__gaps.slice(1); });
  const sorted = [...gaps].sort((a, b) => a - b);
  const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))] ?? 0;
  return { frames: gaps.length, wheel_events: frames, p50_ms: +at(0.5).toFixed(1), p95_ms: +at(0.95).toFixed(1), max_ms: +Math.max(...gaps).toFixed(1), over_16_7_pct: +((gaps.filter((g) => g > 16.7).length / gaps.length) * 100).toFixed(1), fps_median: +(1000 / at(0.5)).toFixed(1) };
}

test.describe.configure({ mode: "serial" });
for (const c of CASES) {
  test(`J20 stress: ${c.name} (${c.rows} rows)${RUN ? ` — ${SCROLLS} scrolls, heap${GATE ? ", fps" : ""}` : ""}`, async ({ page }) => {
    test.setTimeout(gateTime(RUN ? Number(process.env.AJ_STRESS_TIMEOUT_M ?? 60) * 60_000 : 5 * 60_000));
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(String(e.stack ?? e).slice(0, 600)));
    page.on("console", (m) => { if (m.type() === "error") errors.push(m.text().slice(0, 600)); });
    await seed(page, c);
    await c.open(page);
    if (process.env.AJ_STRESS_DUMP) {
      const dump = await page.evaluate((process_sel) => {
        const el = document.querySelector<HTMLElement>(process_sel)!;
        const chain: string[] = [];
        for (let p: HTMLElement | null = el; p; p = p.parentElement) chain.push(`${p.tagName}[${p.dataset.testid ?? ""}] oy=${getComputedStyle(p).overflowY} sh=${p.scrollHeight} ch=${p.clientHeight}`);
        return chain.slice(0, 12);
      }, process.env.AJ_STRESS_DUMP);
      console.log(c.name, JSON.stringify(dump, null, 1));
    }
    const runs: Awaited<ReturnType<typeof fullScroll>>[] = [];
    const heap: number[] = [];
    for (let scroll = 1; scroll <= SCROLLS; scroll += 1) {
      runs.push(await fullScroll(page));
      if (RUN && (scroll === 1 || scroll === SCROLLS)) heap.push(await heapAfterGc(page));
    }
    if (process.env.AJ_STRESS_DEBUG) console.log(c.name, JSON.stringify(runs));
    if (process.env.AJ_STRESS_SHOT) await page.screenshot({ path: `${process.env.AJ_STRESS_SHOT}/${c.name}.png` });
    const most = Math.max(...runs.map((r) => r.most));
    const both = runs.every((r) => r.first && r.second);
    const frame = RUN && GATE ? await fps(page) : null;
    if (RUN) {
      mkdirSync(DIR, { recursive: true });
      const out = { case: c.name, rows: c.rows, scrolls: SCROLLS, most_rows_mounted: most, per_scroll_most: runs.map((r) => r.most), heap_after_scroll_1: heap[0] ?? null, heap_after_scroll_last: heap[heap.length - 1] ?? null, reached_both_ends_every_scroll: both, passes: runs.map((r) => ({ down_or_up_first: r.first, then: r.second, end: r.log })), fps: frame, page_errors: errors.slice(0, 5) };
      writeFileSync(resolve(DIR, `stress-${c.name}.json`), `${JSON.stringify(out, null, 2)}\n`);
    }
    expect(most, "rows mounted").toBeLessThan(200);
  });
}
