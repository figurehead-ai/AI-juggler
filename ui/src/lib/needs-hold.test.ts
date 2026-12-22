/**
 * 0.5.11: the feed's hold and Needs you now's place (`useNeedsHold`): the
 * posts wait for the needs at most `FEED_HOLD_MS`, and needs that come
 * after the posts are shown wait for no press and no pointer resting on
 * the posts (that one at most `HOVER_WAIT_MS`).
 */
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FEED_HOLD_MS, HOVER_WAIT_MS, useNeedsHold } from "./needs-hold";

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = "";
});

const press = (type: "pointerdown" | "pointerup") => document.dispatchEvent(new Event(type));

describe("Home's posts and the needs above them", () => {
  it("needs known at once (remembered): nothing held, placed at once", () => {
    const { result } = renderHook(() => useNeedsHold(true));
    expect(result.current).toEqual({ held: false, placed: true });
  });

  it("needs that come within the hold: the posts wait, the needs take their place at once", () => {
    const { result, rerender } = renderHook(({ known }) => useNeedsHold(known), { initialProps: { known: false } });
    expect(result.current).toEqual({ held: true, placed: false });
    act(() => {
      vi.advanceTimersByTime(FEED_HOLD_MS - 100);
    });
    rerender({ known: true });
    expect(result.current).toEqual({ held: false, placed: true });
  });

  it("in the design preview, a spec that stops the hold's clock gets its needs within the hold, however late", () => {
    Reflect.set(window, "__AIJ_FEED_HOLD_CLOCK__", "stopped");
    try {
      const { result, rerender } = renderHook(({ known }) => useNeedsHold(known), { initialProps: { known: false } });
      act(() => {
        vi.advanceTimersByTime(FEED_HOLD_MS * 10);
      });
      expect(result.current).toEqual({ held: true, placed: false });
      rerender({ known: true });
      expect(result.current).toEqual({ held: false, placed: true });
    } finally {
      Reflect.deleteProperty(window, "__AIJ_FEED_HOLD_CLOCK__");
    }
  });

  it("a slow needs read: the posts show after the hold; the needs wait for a press to end", () => {
    const { result, rerender } = renderHook(({ known }) => useNeedsHold(known), { initialProps: { known: false } });
    act(() => {
      vi.advanceTimersByTime(FEED_HOLD_MS);
    });
    expect(result.current).toEqual({ held: false, placed: false });
    press("pointerdown");
    rerender({ known: true });
    act(() => {
      vi.advanceTimersByTime(HOVER_WAIT_MS * 3);
    });
    expect(result.current.placed, "never during a press").toBe(false);
    press("pointerup");
    act(() => {
      vi.advanceTimersByTime(100);
    });
    expect(result.current).toEqual({ held: false, placed: true });
  });

  it("a read that fails (known, with nothing): the posts never wait on it, the place waits for a resting pointer, at most its limit", () => {
    const posts = document.createElement("section");
    posts.dataset.testid = "home-feed";
    document.body.append(posts);
    // jsdom keeps no pointer: the posts read as under it.
    const query = vi.spyOn(document, "querySelector").mockImplementation(() => posts);
    const { result, rerender } = renderHook(({ known }) => useNeedsHold(known), { initialProps: { known: false } });
    act(() => {
      vi.advanceTimersByTime(FEED_HOLD_MS);
    });
    expect(result.current.held).toBe(false);
    rerender({ known: true });
    act(() => {
      vi.advanceTimersByTime(HOVER_WAIT_MS - 200);
    });
    expect(result.current.placed, "while the pointer rests on the posts").toBe(false);
    act(() => {
      vi.advanceTimersByTime(400);
    });
    expect(result.current.placed, "what needs you never waits long").toBe(true);
    query.mockRestore();
  });

  it("a read that fails with the pointer elsewhere: placed at once", () => {
    const { result, rerender } = renderHook(({ known }) => useNeedsHold(known), { initialProps: { known: false } });
    act(() => {
      vi.advanceTimersByTime(FEED_HOLD_MS);
    });
    rerender({ known: true });
    act(() => {
      vi.advanceTimersByTime(60);
    });
    expect(result.current).toEqual({ held: false, placed: true });
  });
});
