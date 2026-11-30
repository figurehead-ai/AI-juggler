/**
 * AJ-E3701's performance budget, measured in jsdom: Home's layout paints
 * from cached data at once (≤ 100 ms after Home opens), and collapsing a
 * section takes ≤ 16 ms. Times are this process's CPU time (`cpuTimed`),
 * so another program's turn on a busy shared Mac doesn't count; jsdom is
 * slower than the app's WebKit, so a pass here is a pass there. Each
 * prints a `[perf]` line. The columns' 60 fps scroll needs a real engine
 * and is left for the walk batch (D-137).
 *
 * Fixture: the places fixture (`preview/places`: two Claude app profiles,
 * a CLI App, Codex; two asking, one to review), two Accounts, and a feed
 * of 30 finished sessions (one page).
 */
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeScreen } from "./Home";
import { ConversationsProvider } from "../lib/conversations";
import { placesConversations } from "../preview/places";
import { feedItem } from "../preview/feed";
import { needsFor } from "../test/needs-kit";
import { budgetMs, cpuTimed } from "../test/cpuTime";
import { account } from "../test/fixtures";

const NOW = Date.now();
const HOUR = 3_600_000;
const ACCOUNTS = [account({ id: "claude-work", label: "Work Max" }), account({ id: "claude-personal", label: "Personal" })];
const FEED = Array.from({ length: 30 }, (_, n) =>
  feedItem({ id: `l:${n}`, at_ms: NOW - (n + 1) * 60_000, kind: "finished", category: "finished", level: 1, coalesce: `s:${n}`, rollup: `v:finished:f${n}:-:L1`, rollup_window_ms: 2 * HOUR, scope: `f:f${n}`, subject: `Session ${n}`, target: { session_id: `s${n}` } }),
);

beforeEach(() => {
  Reflect.set(window, "__AIJ_FEED__", FEED);
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  for (const seam of ["__AIJ_FIXTURE__", "__AIJ_FEED__", "__AIJ_FEED_CALLS__"]) Reflect.deleteProperty(window, seam);
});

function draw() {
  const conversations = placesConversations(NOW);
  Reflect.set(window, "__AIJ_FIXTURE__", { conversations });
  needsFor({ sessions: [], conversations, accounts: ACCOUNTS, thisMac: null });
  return render(
    <ConversationsProvider>
      <HomeScreen sessions={[]} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} />
    </ConversationsProvider>,
  );
}

const perf = (what: string, time: { cpuMs: number; wallMs: number }) => console.info(`[perf] ${what}: ${time.cpuMs.toFixed(1)} ms CPU (${time.wallMs.toFixed(1)} ms wall)`);
const cards = (root: HTMLElement) => root.querySelectorAll("[data-testid='feed-card']").length;

describe("Home's performance budget (AJ-E3701)", () => {
  it("draws both columns in its first render, and on the next visit the feed's last page with them, each in 100 ms or less", async () => {
    const first = cpuTimed(() => draw());
    perf("Home's first open, first render", first);
    const view = first.result;
    // Both columns and the feed's place are there before any read answers.
    for (const id of ["home-main", "home-side", "home-feed", "home-runway-section"]) expect(view.queryByTestId(id), id).not.toBeNull();
    expect(first.cpuMs).toBeLessThanOrEqual(budgetMs(100));
    await waitFor(() => expect(cards(view.container)).toBeGreaterThan(0));
    view.unmount();

    // The next visits: the cached first page in the first render, no
    // skeleton. The best of three (a garbage collection landing in one
    // render is the machine's, not Home's).
    const visits = [0, 1, 2].map(() => {
      const again = cpuTimed(() => draw());
      perf("Home opened again (cached), first render", again);
      expect(cards(again.result.container)).toBeGreaterThan(0);
      expect(again.result.queryByTestId("feed-skeleton")).toBeNull();
      for (const id of ["home-main", "home-side", "home-runway-section"]) expect(again.result.queryByTestId(id), id).not.toBeNull();
      again.result.unmount();
      return again.cpuMs;
    });
    expect(Math.min(...visits)).toBeLessThanOrEqual(budgetMs(100));
  });

  it("folds and unfolds a section in 16 ms or less (the median of five)", async () => {
    const view = draw();
    await waitFor(() => expect(view.queryByTestId("home-apps-fold")).not.toBeNull());
    const median = (times: number[]) => [...times].sort((a, b) => a - b)[Math.floor(times.length / 2)]!;
    for (const id of ["home-apps-fold", "home-runway-fold"]) {
      const fold = view.getByTestId(id);
      const times = { fold: [] as number[], unfold: [] as number[] };
      for (let n = 0; n < 5; n++) {
        times.fold.push(cpuTimed(() => act(() => void fireEvent.click(fold))).cpuMs);
        expect(fold.getAttribute("aria-expanded")).toBe("false");
        times.unfold.push(cpuTimed(() => act(() => void fireEvent.click(fold))).cpuMs);
        expect(fold.getAttribute("aria-expanded")).toBe("true");
      }
      console.info(`[perf] ${id}: fold ${median(times.fold).toFixed(1)} ms, unfold ${median(times.unfold).toFixed(1)} ms CPU (medians of 5)`);
      expect(median(times.fold)).toBeLessThanOrEqual(budgetMs(16));
      expect(median(times.unfold)).toBeLessThanOrEqual(budgetMs(16));
    }
  });
});
