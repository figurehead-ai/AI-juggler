/**
 * A session's page open in front is looking at it: when the session fails,
 * gets room again or finishes work while its page is open in front, it is
 * marked seen, as opening it does; hidden or in the back, not until the
 * window comes to front on it. And a mark is added to what's stored: the
 * window lets none go (the backend trims, keeping those that hold a need
 * back).
 */
import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { appSettingGet, appSettingSet } from "./ipc/settings";
import { markSeen, parseSeen, resetSeen, useLookingAt, useSeen } from "./seen";

const KEY = "conversation_seen";

beforeEach(async () => {
  resetSeen();
  await appSettingSet(KEY, "");
});

afterEach(() => {
  vi.restoreAllMocks();
});

function inFront(front: boolean): void {
  vi.spyOn(document, "hasFocus").mockReturnValue(front);
}

it.each(["failed", "resume", "review"])("a page open in front when its session's need turns %s marks it seen", (need) => {
  inFront(true);
  const { result: seen } = renderHook(() => useSeen());
  const before = Date.now();
  const none: { now: string | null } = { now: null };
  const { rerender } = renderHook(({ now }: { now: string | null }) => useLookingAt("s:s-dock", now), { initialProps: none });
  expect(seen.current["s:s-dock"]).toBeUndefined();
  rerender({ now: need });
  expect(seen.current["s:s-dock"]).toBeGreaterThanOrEqual(before);
});

it("a need a look doesn't end, or no page, marks nothing", () => {
  inFront(true);
  const { result: seen } = renderHook(() => useSeen());
  renderHook(() => useLookingAt("c:acct-work/c-quay", "asks"));
  renderHook(() => useLookingAt(null, "failed"));
  expect(seen.current).toEqual({});
});

it("in the back it waits until the window comes to front on the page", () => {
  inFront(false);
  const { result: seen } = renderHook(() => useSeen());
  renderHook(() => useLookingAt("c:acct-work/c-quay", "review"));
  expect(seen.current["c:acct-work/c-quay"]).toBeUndefined();
  inFront(true);
  act(() => {
    window.dispatchEvent(new Event("focus"));
  });
  expect(seen.current["c:acct-work/c-quay"]).toBeTypeOf("number");
});

it("a mark is added to what's stored, and none is let go here", async () => {
  const stored: Record<string, number> = {};
  for (let n = 0; n < 400; n += 1) stored[`c:acct-work/c-${n}`] = 1_000 + n;
  await appSettingSet(KEY, JSON.stringify(stored));
  markSeen("acct-work", "c-new", 9_000);
  await waitFor(async () => {
    const now = parseSeen(await appSettingGet(KEY));
    expect(Object.keys(now)).toHaveLength(401);
    expect(now["c:acct-work/c-0"]).toBe(1_000);
    expect(now["c:acct-work/c-new"]).toBe(9_000);
  });
});
