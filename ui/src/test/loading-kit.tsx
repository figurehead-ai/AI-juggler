/**
 * AJ-E1552 — the checks every skeleton site's state test makes: its
 * skeleton while loading with "Still loading <what>…" after 3 s, no
 * skeleton once answered, and an error in plain words whose Retry reads
 * again. The standing loading rule (2026-12-18) is checked on every
 * skeleton here (`expectDesignedSkeleton`): busy, drawn with the
 * skeleton kit's bones, and nothing on screen but bones: no bare "—",
 * no lone "Loading…".
 */
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { expect, vi } from "vitest";
import { SLOW_MS } from "../lib/loading";

/** A read that never answers. */
export const never = <T,>(): Promise<T> => new Promise<T>(() => {});

/** A slow line's words: "Still loading <what>…", or a site's own
 * words of what it is doing ("Reading 3 apps' session files…"). */
export const SLOW_WORDS = /^(Still loading .+|Reading .+|Still loading)…$/;

/** A bare loading placeholder, the thing the standing loading rule
 * (2026-12-18) bans: a lone "—", or a line that only says it loads. */
export const BARE_LOADING = /^(—|–|-|…|\.\.\.|(Loading|Reading|Fetching|Looking|Checking|Getting)\b[^.!?]*(…|\.\.\.))$/;

/** The words a reader sees in `root`, line by line: every text node not
 * hidden (`aria-hidden`, `.sr-only`), not the slow line, and not an
 * action's own progress line the user just started (`data-progress`:
 * "Checking the switch to Personal…" beside the check's skeleton). */
export function shownWords(root: HTMLElement): string[] {
  const out: string[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const parent = node.parentElement;
    if (!parent || parent.closest("[aria-hidden='true'], .sr-only, [data-testid='loading-slow'], [data-progress]")) continue;
    const words = (node.textContent ?? "").trim();
    if (words) out.push(words);
  }
  return out;
}

/** The standing loading rule on a rendered loading state (`root`, the
 * document by default): it is busy, drawn with the skeleton kit's bones
 * (components/skeleton), and shows no bare "—" or lone "Loading…" in
 * place of its content. */
export function expectDesignedSkeleton(root: HTMLElement = document.body): void {
  expect(root.querySelector("[aria-busy='true']"), "a loading area says it is busy (aria-busy)").toBeTruthy();
  expect(root.querySelector("[data-bone]"), "a loading area is drawn with the skeleton kit's bones").toBeTruthy();
  expect(shownWords(root).filter((words) => BARE_LOADING.test(words)), "no bare \"—\" or lone \"Loading…\" in place of content").toEqual([]);
}

/** The skeleton `testId` is drawn to the standing loading rule, and says
 * "Still loading <what>…" (or its own words) after 3 s (fake timers on). */
export async function expectSlowSkeleton(testId: string): Promise<void> {
  const skeleton = screen.getByTestId(testId);
  expect(skeleton).toBeTruthy();
  expectDesignedSkeleton();
  expect(screen.queryByTestId("loading-slow")).toBeNull();
  await act(async () => {
    await vi.advanceTimersByTimeAsync(SLOW_MS);
  });
  expect(screen.getByTestId("loading-slow").textContent).toMatch(SLOW_WORDS);
}

/** "Couldn't load <what>." (or `words`) with Retry, the skeleton gone;
 * Retry calls `read` again. */
export async function expectErrorRetry(what: string, read: { mock: { calls: unknown[] } }, skeleton?: string, words = `Couldn't load ${what}.`): Promise<void> {
  const alert = (await screen.findAllByRole("alert")).find((node) => node.textContent?.includes(words));
  expect(alert, `an error saying "${words}"`).toBeTruthy();
  if (skeleton) expect(screen.queryByTestId(skeleton)).toBeNull();
  const before = read.mock.calls.length;
  fireEvent.click(within(alert!).getByTestId("loading-retry"));
  await waitFor(() => expect(read.mock.calls.length).toBeGreaterThan(before));
}

/** The empty words `testId` (containing `words`), and no skeleton. */
export async function expectEmpty(testId: string, words: string | RegExp, skeleton?: string): Promise<void> {
  expect((await screen.findByTestId(testId)).textContent).toMatch(words);
  if (skeleton) expect(screen.queryByTestId(skeleton)).toBeNull();
}
