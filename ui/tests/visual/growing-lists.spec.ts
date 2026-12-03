/**
 * 0.5.5 J20 proof (docs/design/growing-lists.md §5.6): a 2,000-turn
 * conversation scrolled end to end (newest → oldest → newest) mounts
 * under ~200 turns at every step. Counts only: no wall clock.
 *
 * `AJ_LIST_PROOF=1` runs the measurement: 10 full scrolls, the heap read
 * after a garbage collection (CDP) after scrolls 1 and 10, the most turns
 * ever mounted and the turns kept, written to
 * docs/qa/evidence/0.5.5-J20/conversation-<AJ_LIST_PROOF_LABEL>.json
 * ("before" on the build before J20, "after" on this one). The heap after
 * scroll 10 stays within +10 % of scroll 1 (asserted on "after" only).
 * Frame times (60 fps) belong to the load gate, not here.
 */
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { allStatuses } from "./fixtures";
import { longConversation } from "./fixtures/long-conversation";

const PROOF = process.env.AJ_LIST_PROOF === "1";
const LABEL = process.env.AJ_LIST_PROOF_LABEL ?? "after";
const SCROLLS = PROOF ? 10 : 1;
const TURNS = 2_000;
const DIR = resolve(process.cwd(), "../docs/qa/evidence/0.5.5-J20");
const T0 = 1_728_800_000_000;

const session = {
  id: "long-1",
  tool: "claude-code",
  account_id: "claude-work",
  account_label: "Work Max",
  project_id: "proj-1",
  cwd: "/Users/you/Dev/web-app",
  title: "A long refactor",
  git_branch: "main",
  started_ms: T0 - 200 * 3_600_000,
  last_activity_ms: T0 - 30_000,
  tokens: { input: 52_000, output: 9_400, cache_read: 210_000, cache_write: 4_100 },
  live: true,
  session_id: null,
  places: [{ app: "Claude", app_id: "claude-app", profile: "Work Max", instance: "Work", pid: 4242, label: "Claude · Work" }],
  pid: 4242,
  state: "working",
  viewed_ms: T0 - 120_000,
  background: false,
  inactive: false,
};

const FIXTURE = {
  ...allStatuses,
  conversations: [session],
  last_messages: { "long-1": { state: "shown", redacted: 0, turns: longConversation(T0, TURNS) } },
};

async function open(page: Page) {
  await page.addInitScript(
    ({ fixture, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_APP_SETTINGS__ = {};
      localStorage.setItem("aij.theme", "light");
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: FIXTURE, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
  await page.getByTestId("rail").locator("[data-conversation-id]").filter({ hasText: "A long refactor" }).first().click({ timeout: 20_000 });
  await expect(page.getByTestId("last-messages-scroll")).toBeVisible();
  await expect(page.getByTestId("last-turn").first()).toBeVisible();
}

/** One full scroll, newest → oldest → newest; the most turns mounted at
 * any step, and whether it reached both ends. */
async function fullScroll(page: Page): Promise<{ most: number; top: boolean; bottom: boolean }> {
  return page.evaluate(async () => {
    const box = document.querySelector<HTMLElement>('[data-testid="last-messages-scroll"]')!;
    const frames = (n: number) =>
      new Promise<void>((done) => {
        let left = n;
        const tick = () => (--left <= 0 ? done() : requestAnimationFrame(tick));
        requestAnimationFrame(tick);
      });
    const mounted = () => box.querySelectorAll("[data-turn-id]").length;
    let most = mounted();
    for (let step = 0; step < 400; step += 1) {
      box.scrollTop = 0;
      await frames(2);
      if (document.querySelector('[data-testid="last-messages-start"]')) break;
      const earlier = document.querySelector<HTMLButtonElement>('[data-testid="last-messages-earlier"]');
      if (earlier && !earlier.disabled) earlier.click();
      await frames(3);
      most = Math.max(most, mounted());
    }
    const top = document.querySelector('[data-testid="last-messages-start"]') !== null;
    let bottom = false;
    for (let step = 0; step < 2_000; step += 1) {
      const list = box.querySelector<HTMLElement>('[data-testid="last-messages-turns"]');
      const below = Number(list?.dataset.pagesBelow ?? 0);
      if (box.scrollHeight - box.scrollTop - box.clientHeight < 2 && below === 0) {
        bottom = true;
        break;
      }
      box.scrollTop += box.clientHeight * 2;
      await frames(3);
      most = Math.max(most, mounted());
    }
    return { most, top, bottom };
  });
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

test(`J20: a ${TURNS}-turn conversation scrolled end to end mounts under 200 turns${PROOF ? " (10 scrolls, heap)" : ""}`, async ({ page }) => {
  test.setTimeout(PROOF ? 30 * 60_000 : 5 * 60_000);
  await open(page);
  const runs: { most: number; top: boolean; bottom: boolean }[] = [];
  const heap: number[] = [];
  for (let scroll = 1; scroll <= SCROLLS; scroll += 1) {
    runs.push(await fullScroll(page));
    if (PROOF && (scroll === 1 || scroll === SCROLLS)) heap.push(await heapAfterGc(page));
  }
  const most = Math.max(...runs.map((run) => run.most));
  const kept = Number(await page.getByTestId("last-messages-turns").getAttribute("data-turns-kept"));
  if (PROOF) {
    mkdirSync(DIR, { recursive: true });
    const numbers = { label: LABEL, turns: TURNS, scrolls: SCROLLS, most_turns_mounted: most, turns_kept_at_end: Number.isNaN(kept) ? null : kept, heap_after_scroll_1: heap[0] ?? null, heap_after_scroll_10: heap[1] ?? null, reached_both_ends: runs.every((run) => run.top && run.bottom) };
    writeFileSync(resolve(DIR, `conversation-${LABEL}.json`), `${JSON.stringify(numbers, null, 2)}\n`);
  }
  if (LABEL === "before") return;
  expect(runs.every((run) => run.top && run.bottom), "reached the oldest and the newest each time").toBe(true);
  expect(most).toBeLessThan(200);
  if (PROOF) expect(heap[1]!).toBeLessThanOrEqual(heap[0]! * 1.1);
});
