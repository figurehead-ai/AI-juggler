# Evidence manifest — AJ-E1559

Task: `docs/tasks/E15-spec-gaps.md` AJ-E1559, an app's icon never waits for
ever: its read has a deadline however the on-screen observer behaves (P2,
0.5.10). Found on PR 293's run 49150131866 attempt 1 (visual 3/4): one
`app-icon` still a skeleton on its first screen after 15 s.
Status: **DONE** (2026-12-14, release/0.5.10). **UI**: yes (the icon's
loading state only; no new words; PAT-USE in the task and in
`AppIcon.tsx`'s module doc).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `AppIcon.tsx` `useOnScreen`: besides the observer, the icon checks its own place (`inView`: a size, inside the window and inside every clipping box around it) `PLACE_CHECK_MS` (500 ms) after it is drawn and whenever anything scrolls or the window resizes (one shared listener, once a frame at most). In view, it is seen: the read starts and `useLoadDeadline` runs, and at the deadline the letters show. Vitest "an icon in view whose observer never reports is read, and shows its letters by the deadline" (a stand-in observer that never reports, a read that never answers); "scrolled into view, it is read even if the observer never reports". |
| R2 | PASS | The ref is a callback that keeps the node in state, so the effect re-runs on a new node and observes it (the old observer is disconnected). Vitest "watches the element its ref holds now, never a stale one" (a span swapped for a div: the stand-in observer is given the new node, which is then seen). |
| R3 | PASS | Out of view, the square stays still and nothing is read: vitest "an icon out of view keeps its still square and isn't read (AJ-E805)"; the existing "asks only once the icon is on screen" passes unchanged. The skeleton sweep (`skeleton-sweep.spec.ts`) no longer counts an app icon that is out of view or clipped away (it isn't shown); every other skeleton is counted as before. Vitest "an element clipped away by a scrolling box around it isn't in view". |
| R4 | PASS | `pnpm exec vitest run src/components/app-icon.test.tsx`: 17 passed (5 new). Mutations: without the place check, the never-reporting test fails; without the node in the effect's inputs, four fail. Skeleton sweep three runs in a row (`--repeat-each=3`, one worker, this Mac's installed headless shell 1248 as the pinned 1255 isn't installed here; nothing downloaded): 3 passed, 8.9 s, 8.8 s, 8.8 s. |

Quality gates: `tsc --noEmit` clean; `scripts/ui_lint.py` OK; no gallery
change (no baseline touched).
