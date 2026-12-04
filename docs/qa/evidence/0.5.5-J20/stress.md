# 0.5.5 J20 stress measurement (growing lists at their worst case)

Spec: `ui/tests/visual/growing-lists-stress.spec.ts` (fixtures `ui/tests/visual/fixtures/stress-lists.ts`), Chromium preview build, 1440x900, offline. One scroll = to the top, down to the bottom, back to the top. 10 scrolls per list.
Run: `AJ_LOAD_GATE=1 AJ_STRESS=1 AJ_STRESS_SCROLLS=10 pnpm exec playwright test tests/visual/growing-lists-stress.spec.ts` (`just load-gate` runs it, minus Bot's 1,000-turn case). Raw numbers: `stress-<case>.json`.
Heap = CDP `Runtime.getHeapUsage` `usedSize` after two `HeapProfiler.collectGarbage` (never `performance.memory`), after scroll 1 and after scroll 10. The 10-scroll runs gave different values at scroll 1 and 10; the earlier 1-scroll probe files had both fields equal because they were one scroll (overwritten).
fps = `requestAnimationFrame` gaps while a real wheel (600 events of 90 px, 16 ms apart) scrolls the list, load-gate switch only. Machine under load from a parallel Rust build, headless software raster: indicative, not the reference Mac.

## After the J28 and J29 fixes (2026-12-04, 80c4098ff and e5d06fe33)

Run: `AJ_STRESS=1 AJ_STRESS_SCROLLS=10 AJ_STRESS_PASS_S=120 AIJ_PW_PORT=4394 pnpm exec playwright test tests/visual/growing-lists-stress.spec.ts` (every list type, Bot at its default 1,000 turns; no fps: that waits for a quiet-Mac run). 6 passed, no page errors on any list. Raw numbers in `stress-<case>.json` (Bot's: `stress-bot-thread.json`).

| List | Fixture | Rows mounted max (budget < 200) | Heap after scroll 1 | Heap after scroll 10 | Change | Both ends every scroll |
|---|---|---|---|---|---|---|
| Home feed | 5,000 posts | 36 | 15.40 MB | 15.84 MB | +2.9 % | yes (was NO: J29) |
| Session conversation | 2,000 turns | 24 | 15.80 MB | 15.58 MB | -1.4 % | up: yes; down: not by this harness (finding 3; `growing-lists.spec.ts` proves both ends) |
| Bot thread | 1,000 turns | 28 | 13.76 MB | 14.08 MB | +2.3 % | yes (was a crash above 200: J28) |
| Processes | 5,000 rows | 29 | 15.69 MB | 16.13 MB | +2.9 % | yes |
| Pool messages | 3,000 in one thread | 34 | 13.92 MB | 14.46 MB | +3.9 % | yes |
| Tasks (a pool's list) | 5,000 | 39 | 15.18 MB | 15.70 MB | +3.5 % | yes |

## Before the fixes (the first run)

| List | Fixture | Rows mounted max (budget < 200) | Heap after scroll 1 | Heap after scroll 10 | Change | Both ends every scroll | fps median / p95 / max frame | Frames over 16.7 ms |
|---|---|---|---|---|---|---|---|---|
| Home feed | 5,000 posts | 36 | 15.72 MB | 15.98 MB | +1.7 % | NO (see finding 2) | 62.5 / 18 ms / 43 ms | 31.2 % |
| Session conversation | 2,000 turns | 24 | 15.77 MB | 15.57 MB | -1.3 % | up: yes; down: not by this harness (see note) | 62.5 / 18 ms / 37 ms | 31.3 % |
| Bot thread | 200 turns (the most it survives) | 30 | 13.31 MB | 13.58 MB | +2.0 % | yes | 62.5 / 18 ms / 20 ms | 30.3 % |
| Bot thread | 1,000 turns | CRASH: React error #185 on load | n/a | n/a | n/a | n/a | n/a | n/a |
| Processes | 5,000 rows (125 sessions x 40) | 29 | 15.67 MB | 16.10 MB | +2.7 % | yes | 59.9 / 16.7 ms / 16.8 ms | 28.0 % |
| Pool messages | 3,000 in one thread | 34 | 13.90 MB | 14.44 MB | +3.9 % | yes | 62.5 / 18 ms / 19 ms | 29.9 % |
| Tasks (a pool's list) | 5,000 | 39 | 15.17 MB | 15.68 MB | +3.4 % | yes | 62.5 / 18 ms / 20 ms | 31.2 % |

Before (pre-J20 build) exists only for the conversation (`conversation-before.json`: 2,000 turns mounted, 22.68 -> 22.72 MB). No pre-J20 build of the other lists was run (it would need a second checkout and build); the design doc's before figures for them are estimates.

## Against the budgets
- Rows mounted: all under ~200 (24 to 39). PASS for the six lists that open.
- Heap: the design doc's budget is "after scroll 10 within +10 % of scroll 1, no upward trend". All within it (-1.3 % to +3.9 %). Two points only (scrolls 1 and 10), so "no upward trend" is not shown by a series; no list is near +10 %.
- 60 fps (p95 <= 16.7 ms): NOT met as measured. p50 is 16 ms (62.5 fps) everywhere, but p95 is 18 ms on five lists (16.7 ms on Processes) and about 30 % of frames are over 16.7 ms. The gaps are quantised (16 / 17 / 18 ms), so this is mostly a 16.7 ms budget against a loaded Mac's rAF jitter; the max frame is 19 to 43 ms, with no long stalls except the feed's 43 ms. Needs a rerun on an idle reference Mac before it is called PASS or FAIL.

## Findings
1. FIXED (J28, 80c4098ff). Bot's thread crashes above 200 turns (BLOCKER for the J20 claim "1,000 turns"). Cause: once turns were let go below, the row standing for them was drawn at its measured height minus the gap, and the last row has no gap after it, so each commit measured it 18-20 px shorter and remeasured: use-list-window's layout effect past React's limit. Two loops fed it: an Earlier read from far down was let go as it came, and the newest page read back jumped the reader to the end (where it was let go again). Regression: `bot-thread-kept.test.tsx` at 201, 1,000 and 5,000 turns in the real component (fails on the old code). In the preview, with `__AIJ_BOT__.turns` holding 201 or more turns, opening Bot's page ends in "Bot couldn't be shown" (Minified React error #185, maximum update depth, from `use-list-window`) before any scroll. 5, 30, 100, 150, 200 turns are fine; 201, 250, 300, 1,000 crash, independent of the days the turns span and of the scroll step. That is `BOT_KEPT` (200). Repro: `AJ_STRESS=1 AJ_STRESS_BOT_TURNS=201 pnpm exec playwright test tests/visual/growing-lists-stress.spec.ts -g bot-thread` (see `stress-bot-thread-1000-crash.json`). The vitest `bot-kept.test.ts` and the component tests do not catch it because they do not mount the window over a trimmed list in a browser. Not root-caused (Bot is builder E's).
2. FIXED (J29, 80c4098ff and e5d06fe33). The Home feed cannot be read past about the 60th to 100th card. Real, two causes: Load more pressed with the reader up the list (off screen: assistive tech, a script, this harness) let go the reader's own page at the top of the 10 kept, the window read it again and let go the page just read, so the feed went nowhere (Load more now takes the reader to the end first); and, read at this pace, an app icon set its state to a new equal object on every mount, chaining the window's renders into React's update-depth error (the feed went blank; the icon now sets nothing when unchanged). Regression: `growing-lists.spec.ts` J29 reads 5,000 posts to the oldest and back at this pace, no errors (fails on the old code). With 5,000 posts, after three automatic pages and one "Load more" click the harness reaches `s:p99` (day "Yesterday", s:p56 on other scrolls) and no further: Load more is present and clicked but the list does not go on within 30 to 120 s. Either a harness limit or a real stall; the existing `home-feed-gallery` paging test only proves the first four pages. Needs a human check on the feed with 5,000 posts.
3. Conversation: the down pass of my harness does not report the bottom reached (the existing `growing-lists.spec.ts` proof does, with `data-pages-below`); that spec's before/after numbers stand.

## Not measured
- Tasks' plan view (a plan of 1,000, flattened tree): not driven; the list view was.
- Pool messages used a thread; threads list and shared docs not at scale.
- By hand in the real app (WKWebView, Activity Monitor): UNPROVEN, a walk-batch row (needs the maintainer's Mac and the real app, driven by hand).
