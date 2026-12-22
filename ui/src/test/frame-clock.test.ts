import { expect, it, vi } from "vitest";

/** A frame asked for now: true when it comes, false if a second of real
 * time passes first (none ever would, before the fix in setup.ts). */
function frameComes(): Promise<boolean> {
  return new Promise((resolve) => {
    const late = setTimeout(() => resolve(false), 1_000);
    requestAnimationFrame(() => {
      clearTimeout(late);
      resolve(true);
    });
  });
}

// 0.5.11 (main's CI on ae7ed41bc): a DOM change under fake timers put
// jsdom's frame interval on the fake clock, and after `vi.useRealTimers()`
// no frame came for the rest of the file (setup.ts keeps it on the real one).
it("frames still come after a test changed the page under fake timers", async () => {
  const focused = document.createElement("button");
  document.body.append(focused);
  focused.focus();
  // With nothing asked for, jsdom's frame interval would stop by now.
  await new Promise((resolve) => setTimeout(resolve, 50));
  vi.useFakeTimers();
  try {
    // With something focused, a DOM change asks jsdom for its focus fix-up.
    document.body.append(document.createElement("div"));
  } finally {
    vi.useRealTimers();
  }
  expect(await frameComes()).toBe(true);
  document.body.replaceChildren();
});
