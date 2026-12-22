/**
 * Every test file's setup. Async waits (waitFor, findBy…) get 10 s instead
 * of Testing Library's 1 s, and a test 30 s instead of 5: under a loaded
 * full run (the whole suite in parallel beside a Rust build) the 1 s
 * default ran out in a different settings or first-run test each time
 * (#198). A wait still returns the moment its condition holds, so a
 * passing test is no slower; only a real failure takes longer to say so.
 */
import { configure } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach } from "vitest";
import { forgetSharedReads } from "../lib/shared-read";
import { forgetPaged } from "../lib/paged";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSide } from "../lib/side-panel";
import { installPreview } from "../lib/preview-hooks";

configure({ asyncUtilTimeout: 10_000 });

// 0.3.4: what screens keep between visits (the last answers, scroll
// positions, a session's tabs) never carries from one test to the next.
afterEach(forgetSharedReads);

// D-118: Home's feed starts empty in every test (a test seeds its items as
// `__AIJ_FEED__`), and nothing it kept (its pages, its first page, its
// filters and folds) carries to the next.
// (tests/bundle run in Node: no window there.)
const hasWindow = typeof window !== "undefined";
beforeEach(() => {
  if (hasWindow) Reflect.set(window, "__AIJ_FEED__", []);
});
afterEach(() => {
  forgetPaged();
  if (!hasWindow) return;
  forgetFeedState();
  // AJ-E2114: a page's side column, hidden, floated or narrow, never
  // carries to the next test (what's kept is the test's own storage).
  forgetSide();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
  Reflect.deleteProperty(window, "__AIJ_FEED_CALLS__");
});

// 0.5.11 (main's CI on ae7ed41bc, switch-flow's Esc test): animation
// frames keep coming on the real clock all file long, as a browser's do.
// jsdom draws its frames (requestAnimationFrame, its focus fix-up) on a
// `setInterval` it starts only when one is asked for and stops when none
// is; it calls the global one, which `vi.useFakeTimers()` replaces. A DOM
// change under fake timers (the undo toast's countdown) started it on the
// fake clock, `vi.useRealTimers()` dropped that clock, and jsdom, still
// holding the dead interval, never started another: no frame came for the
// rest of the file, so the switch's Esc never gave the keyboard back. A
// frame always waiting, asked with jsdom's own function kept from before
// any test, keeps its interval running on the real clock from here on.
if (hasWindow && typeof window.requestAnimationFrame === "function") {
  const nextFrame = window.requestAnimationFrame.bind(window);
  const keepFramesComing = () => void nextFrame(keepFramesComing);
  keepFramesComing();
}

// AJ-E2018: the app loads the design preview's data before its first
// render (main.tsx); a test file gets it before its first test. It loads
// after the file's own imports, as lib/bridge.ts's fixtures once did, so a
// `vi.hoisted` `__AIJ_FIXTURE__` still seeds it.
beforeAll(async () => installPreview(await import("../preview/hooks")));
