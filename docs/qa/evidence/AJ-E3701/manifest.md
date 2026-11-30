# Evidence manifest — AJ-E3701

Task: AJ-E3701 (Home in two columns, E37, D-118), requirements as
rewritten 2026-11-28 (D-145's runway colours, PAT-COLOR-4's icons, the
860 px stacking threshold). Status: **IN-PROGRESS**: R1 to R5 and the
paint and fold budgets pass; R6 (Home's calm pass: the audit, the budget
gate re-run, contrast and axe, the persona walk, the critique and the
before and after captures) and the 60 fps scroll are left for the walk
batch (D-137).

Built in 8cf35fecb; the Playwright specs f842c9cf6 and 3cf2a9a70; the
2026-11-18 Home fixes; on 2026-11-28 the narrow strip's faded icons and
order fixed (d47f73489) and the tests 8039988f7, e789cee75, bb8494c12.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 two columns under a fixed head: the feed `minmax(480px, 1fr)` read at 720 px at most, the right `clamp(320px, 30%, 400px)`, 24 px apart, each its own scroller (`overflow-y: auto`, `overscroll-behavior: contain`) with the scroll-edge hairline | vitest `ui/src/screens/home-places.test.tsx` "the pinned zone and the feed share the left column; Apps and Runway the right (D-118 R1)" and "lays the two columns out as AJ-E3701 R1 sizes them: …" (the grid's `grid-cols-[minmax(480px,1fr)_clamp(320px,30%,400px)]`, `gap-6`, `max-w-[720px]`, each column `overflow-y-auto overscroll-contain scroll-edge`); Playwright `ui/tests/visual/home-feed-gallery.spec.ts` "home feed — two columns, only the columns scroll — 1024x680 / 1280x800" (3cf2a9a70) | the declared sizes exactly; the page never scrolls, only a column | vitest pass 2026-11-28; the measured widths at 1024, 1280 and 1440 are the walk batch's captures (Visual testing, below) | PASS | 8cf35fecb, bb8494c12 | 2026-11-28 | Claude Opus (self) |
| R2 Your apps (compact rows, the App icon in full colour, profile, "n open", the needs mark, a ghost Open or Start; running first, a muted "Not running" group; past 8 "Show all") and Runway by account (the semantic bar: green above 50 % left, amber and "Low" at or under 25 % (`LOW_LEFT`, D-145), a full red bar with the "Out · resets …" chip when out, a dashed track and "Not measured yet · Measure its limits ›" when unknown) | vitest `ui/src/screens/home-places.test.tsx` "Your apps (D-118): a compact row per running app and profile, …; eight, then Show all", "Your apps is never empty for someone with an Account: …", "the strip keeps the list's order: … every icon in full colour (PAT-COLOR-4)", "Runway by account: each with its profiles; the way to measure one that isn't", "Runway by account groups the profiles signed in to one account", "an App's room is Runway by account's alone (D-118): its row never repeats it"; `ui/src/components/home-runway-colours.test.tsx` "is Low at 25 % left and under, never at 26", "gives each state its one colour, Out the whole width, unknown a dashed track", "green at 60 % left, teal at 26, amber and Low at 25, a full red bar and the Out chip when out", "an Account not measured yet draws no coloured bar …"; `ui/src/components/home-runway-out.test.tsx` (the Out chip, the facts line, F43's chip that says Out once, its tooltip and spoken name "Out of room until …") | as R2; Low at 25 % not 26 %; Out full width in `bg-danger-strong` | pass 2026-11-28. The Your apps icons' tooltip still says "Muted while nothing here needs you…" (`toneTip()` in `lib/app-folder.ts`; AJ-E3601 R3's open words, outside this batch's files) | PASS | 8cf35fecb, 8039988f7, d47f73489 | 2026-11-28 | Claude Opus (self) |
| R3 Your apps, Runway and the pinned zone fold, the state remembered per viewer (localStorage in a try/catch), chevrons as D-117 point 3 | vitest `ui/src/components/home-section-fold.test.tsx` "$label folds, stays folded on the next visit, and opens again" (Needs you now, Your apps, Runway by account), "keeps each section's fold apart", "names the chevron with its count, the pinned zone's in words with its level", "still folds with no storage (a private window), for this visit only"; the chevron at rest, on hover and focus: `ui/tests/visual/attention-budget.spec.ts` item (vii) | `aria-expanded` toggles; `aij.home.fold.<id>` kept "closed"/"open"; reopens as left; works with storage throwing | 6 tests pass 2026-11-28 | PASS | 8039988f7 | 2026-11-28 | Claude Opus (self) |
| R4 below 860 px of main area the columns stack, feed first: one page (the pinned zone and about 12 items) then Show more, no automatic paging; "Apps & runway ↓" in the head; under 640 px Your apps a strip of icons | vitest `ui/src/lib/feed-rollup.test.ts` "AJ-E3701 R4 — Home's layout by its main area's width"; `ui/src/screens/home-places.test.tsx` "stacks under 860 px of main area, the feed first, with Apps & runway ↓ in the head; a strip of App icons under 640 (AJ-E3701 R4)"; `ui/src/components/home-feed.test.tsx` "stacked: one page's first 12 cards, then Show more; never paging by itself" | 860 px the line (69e65a5e1); feed first in document order; 12 cards, then 30, one request | pass 2026-11-28 | PASS | 8cf35fecb, 69e65a5e1 | 2026-11-28 | Claude Opus (self) |
| R5 no Accounts keeps the Welcome and first run unchanged; the rail's Needs you unchanged | vitest `ui/src/screens/home.test.tsx` "no accounts: the welcome, with Get started first (AJ-E1545)"; `ui/src/count-agreement.test.tsx` "the bell, Home and the rail show one Needs you count, the model's own needs included" and "a note is listed but never counted, and the three counts still agree (D-117)" | the Welcome shown; one count in the rail, the bell and Home | pass 2026-11-28 | PASS | 8cf35fecb | 2026-11-28 | Claude Opus (self) |
| R6 Home's calm pass: the audit of Home's loud elements against the budget; the calm look (the head's title in ink, the pinned zone's count carrying the colour); the attention-budget test on Home's fixtures; contrast and axe, both themes; a Sonnet persona glance and walk by hand, verified by Opus; the design-quality critique; before and after captures on the review page | the calm look in code: `ui/src/components/HomeSection.tsx` (the count's level, home-section-fold.test.tsx "names the chevron with its count, …"), `ui/src/screens/home.test.tsx` "one count in sight, its parts in its spoken name …"; the budget gate on Home ran green 2026-11-18 and 2026-11-19 (the AJ-E3603 manifest) before the story feed (AJ-E3713) changed the stream; the rest per the task | one loud mark per need; axe 0 critical or serious; scores recorded | the audit refresh on 0.5.3, the gate re-run, the walk, the critique and the captures are not done | walk batch (D-137) | — | 2026-11-28 | — |
| Performance budget: the layout paints from cached data in 100 ms or less after Home opens; a fold in 16 ms or less | vitest `ui/src/screens/home-timing.test.tsx` "draws both columns in its first render, and on the next visit the feed's last page with them, each in 100 ms or less" and "folds and unfolds a section in 16 ms or less (the median of five)" (CPU time, `cpuTimed`; jsdom, slower than the app's WebKit; the places fixture, two Accounts, a 30-post feed) | first render ≤ 100 ms with both columns; a second visit's first render holds the cached posts and no skeleton, ≤ 100 ms (best of three); fold and unfold medians ≤ 16 ms | first open 43–56 ms, cached 49–81 ms, fold 0.1–0.6 ms, unfold 0.4–3.8 ms over five runs | PASS | e789cee75 | 2026-11-28 | Claude Opus (self) |
| Performance budget: each column scrolls at 60 fps; `idle.spec.ts` green (Home draws only on a change) | a timed Playwright scroll on the busy feed; `ui/tests/visual/idle.spec.ts` | 60 fps; idle green | idle green in the 2026-11-18 run; the scroll not measured | walk batch (D-137) | — | 2026-11-28 | — |
| Visual testing: Home at 1024, 1280 and 1440, stacked at 900, both themes; all-clear, typical, busy and flood; each section collapsed and open | `ui/tests/visual/home-gallery.spec.ts`, `home-feed-gallery.spec.ts` (the folded states), captures opened by eye | the measured widths and gap as R1; as the mock | not captured on 0.5.3 | walk batch (D-137) | — | 2026-11-28 | — |

## Design reference (not evidence)

The Home feed mock the maintainer approved on 2026-11-14 (D-118), rendered
from `docs/research/home-feed/mock-home-feed.html` with generic fixture
names only. Each image shows the wide layout (1280 px window) and the
stacked narrow one (about 900 px). Opened and checked by eye on
2026-11-14 before it was committed.

- `mock-home-feed-dark.png`: dark theme.
- `mock-home-feed-light.png`: light theme.

## Notes: design calls taken in the build (D-118)

- Stacking threshold: 960 px of the main area at first, 860 px since
  69e65a5e1 (2026-11-16, "only narrow widths stack"), as the spec has it,
  so a 1280 px window with the rail open keeps two columns. Below 640 px Your apps is a strip of icons.
- Level-1 notes left Home's needs zone: "to review" lives under the feed's
  Finished chip, leftovers under Clean up.
- The feed's chips are Home's only filter row.
- Built in 8cf35fecb; the Playwright specs followed in f842c9cf6.
- 2026-11-28: under 640 px the strip drew every remembered App at 70 %
  (PAT-COLOR-4: never faded) and sorted a running App with nothing open
  among the closed; now in full colour and in the list's order, what
  isn't running after a divider (d47f73489).

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here (secret scan ran)
- [x] Paths hashed or generalised where they reveal private layout
- [x] Transcript excerpts scrubbed of personal content
