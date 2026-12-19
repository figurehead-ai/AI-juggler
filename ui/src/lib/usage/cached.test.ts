/**
 * The kept answer: shown at once while the fresh one is read, replaced by
 * it, and never put back over it when it comes late.
 */
import { afterEach, expect, test } from "vitest";
import { cleanup, renderHook, waitFor } from "@testing-library/react";
import { clearCached, useCached } from "./cached";

afterEach(() => {
  cleanup();
  clearCached();
});

/** A promise and its resolve, for reads that answer when the test says. */
function later<T>(): { promise: Promise<T>; resolve: (value: T) => void } {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

test("the kept answer shows while the fresh one is read, then the fresh one replaces it", async () => {
  const fresh = later<string>();
  const { result } = renderHook(() => useCached("k1", () => fresh.promise, 15_000, async () => "kept"));
  await waitFor(() => expect(result.current.data).toBe("kept"));
  expect(result.current.loading).toBe(true);
  fresh.resolve("fresh");
  await waitFor(() => expect(result.current.data).toBe("fresh"));
  expect(result.current.loading).toBe(false);
});

test("a kept answer that comes after the fresh one is dropped", async () => {
  const kept = later<string | null>();
  const { result } = renderHook(() => useCached("k2", async () => "fresh", 15_000, () => kept.promise));
  await waitFor(() => expect(result.current.data).toBe("fresh"));
  kept.resolve("kept");
  await new Promise((done) => setTimeout(done, 10));
  expect(result.current.data).toBe("fresh");
});

test("nothing kept: the page waits for the fresh answer", async () => {
  const fresh = later<string>();
  const { result } = renderHook(() => useCached("k3", () => fresh.promise, 15_000, async () => null));
  await new Promise((done) => setTimeout(done, 10));
  expect(result.current.data).toBeNull();
  fresh.resolve("fresh");
  await waitFor(() => expect(result.current.data).toBe("fresh"));
});
