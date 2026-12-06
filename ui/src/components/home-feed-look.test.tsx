/**
 * 0.5.7 (D-176): Home keeps the user's last look whenever it has been in
 * front 10 s, with or without an away card. Only the card kept it before,
 * and the card needs a kept look to show, so none ever showed.
 */
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useLookedAt } from "./HomeFeedAway";
import * as park from "../lib/ipc/park";

let focused = true;

beforeEach(() => {
  focused = true;
  vi.useFakeTimers();
  vi.spyOn(document, "hasFocus").mockImplementation(() => focused);
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("the last look on Home", () => {
  it("is kept after 10 s in front, not before", () => {
    const seen = vi.spyOn(park, "overnightSummarySeen").mockResolvedValue(undefined);
    renderHook(() => useLookedAt(true));
    act(() => void vi.advanceTimersByTime(9_000));
    expect(seen).not.toHaveBeenCalled();
    act(() => void vi.advanceTimersByTime(1_500));
    expect(seen).toHaveBeenCalledOnce();
  });

  it("isn't kept while AI Juggler sits behind the user's apps", () => {
    const seen = vi.spyOn(park, "overnightSummarySeen").mockResolvedValue(undefined);
    focused = false;
    renderHook(() => useLookedAt(true));
    act(() => void vi.advanceTimersByTime(60_000));
    expect(seen).not.toHaveBeenCalled();
    // Brought to the front: 10 s later it is a look.
    focused = true;
    act(() => {
      window.dispatchEvent(new Event("focus"));
      vi.advanceTimersByTime(10_500);
    });
    expect(seen).toHaveBeenCalledOnce();
  });

  it("leaves it to the away card while one shows", () => {
    const seen = vi.spyOn(park, "overnightSummarySeen").mockResolvedValue(undefined);
    renderHook(() => useLookedAt(false));
    act(() => void vi.advanceTimersByTime(60_000));
    expect(seen).not.toHaveBeenCalled();
  });
});
