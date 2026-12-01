# Evidence manifest — AJ-E3616

Task: AJ-E3616 (the Floor's HUD and list, calm where it applies, E36,
D-117).
Status: **IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet persona
glance and walk by hand, verified by Opus) is **PENDING** for the release
walk batch (D-137).

The pass follows the screen-pass template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md). The Floor is native
(wgpu, D-68): the web budget test cannot read its HUD, so the HUD's
levels and colours are held by Rust tests over what the overlay is given
and draws, and its captures come from the Floor's own offscreen capture
path (`crates/juggler-floor-render/tests/golden.rs`, opt-in into
`AJ_FLOOR_EVIDENCE`). The Floor list is a web page and gets the
Playwright budget.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the Floor's HUD (labels, flags, the View menu, hover cards, counts) and the Floor list against the four levels | below, "The audit (2026-11-30, R1)": the code read on the tree before the pass (3fc5c6092) | every element listed with its level | 39 lines: 21 over or under the budget, 18 at their level; committed before the first code change | PASS | 4d46a8959 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass where it applies: the HUD's colour accents aligned to L2 and L3 only; the tools' looks and logos untouched; the Floor list's rows on the rail's grammar; every collapsible kept | the level from the feed: `FloorSession.level`/`probably` and `FloorAccount.level` (`juggler-floor/src/snapshot.rs`), worked out once in `features/floor/feed.rs` (`seen_level`, `room_level`, by `attention_level`; parked till its reset 0 and "Parked"); the HUD: `flags.rs` (`ink`, `edge`, `paper_ink`, `DANGER`, `WARNING`, `HOT_LEVEL`; `FlagAsk.level`: what broke placed first, only L2 and L3 join, a note gives way), `overlay.rs` (desk flags by the session's level, App flags count only L2 and L3, joined flags their highest level, the floor line's parts and edge by level, the card's state word on paper by level, the opened note on the controls' accent), `overlay/controls.rs` (tab counts neutral, red only while an L3 is on the floor; the Mac chip by `room`'s level), `scene/mod.rs` (`need_level`, `floor_summary` with levels, what broke first; a session at L0 needs nothing), `scene/tower.rs` (`waiting` = L2 and L3, `broken`), `scene/frame.rs` (no need balloon at L0; gauges steady in the room's level), `tex.rs` (balloons and badges by level; the range dash in the overlay's glyphs); the list: `floor-list-model.ts` (`levelOf`, `isWaiting` = L2/L3, `anyBroken`, order by level), `FloorRows.tsx` (`RowMark`: the rail's `.level-mark`, a quiet ✓, the glyph muted; `data-level`), `FloorList.tsx` (the count in ink, red while something broke; notes by tone). Rust: `cargo test -p juggler-floor --lib` (123, incl. `scene::overlay_tests::{the_huds_colours_are_the_feeds_levels, an_accounts_room_flag_is_its_room_level, a_floors_count_is_neutral_and_red_only_when_something_broke, hot_is_the_one_tables_heavy}`, `flags::tests::a_note_gives_way_and_what_broke_goes_first`, the battery test rewritten), `-p juggler-floor-render` (golden 3 + offscreen 1; the gallery's frames drawn on Metal), `-p juggler-app --lib features::floor` (39, incl. `every_seat_carries_the_one_rules_level`, `a_seats_level_is_the_one_tables`, `an_accounts_room_level_follows_the_sessions_on_it`); vitest `src/pages/floor` (15, incl. the four of "AJ-E3616 the Floor list, calm") | as the requirement | all pass. Red only for L3, amber only for L2, on the flag (edge and word) or the list row (mark and word); a done session plain with a quiet tick; a limit amber, not red; a parked session no flag, no balloon, "Parked"; LOW and OUT plain when nothing runs on the Account; a floor's count 7 (a crash now counted), red while it broke; the building line "1 CRASHED · 1 OUT · 3 WAITING · 1 STUCK · 1 HOT · 4 LOW". The App flag's edge keeps its App's accent; the scene, logos, looks, signs and decay untouched. The list has no folds and the View menu none to keep (R1's L11, V1) | PASS | 42d81f7c7, ada643912, 100a0f8f6 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Floor list; the HUD's signal table checked against `attentionLevel()` in the Floor's own tests | Playwright `attention-budget.spec.ts` (xxiii) on the preview's company (`src/preview/floor.ts`: a crash, two asks, stuck, a limit, a review), both themes, 1280 and 1024 (`AIJ_PW_PORT=4716 pnpm exec playwright test tests/visual/attention-budget.spec.ts -g xxiii`); the HUD's table in Rust: `the_huds_colours_are_the_feeds_levels` (every state at its level, middle and far bands: red iff L3, amber iff L2, each flag's level the level it stands for, no L2/L3 count lost), `a_seats_level_is_the_one_tables` (the feed's levels against `ui/src/lib/fixtures/attention-levels.json`, the table `attentionLevel()` is held to), `hot_is_the_one_tables_heavy` | (i)–(v) and (vii) per area; every row's `data-level` `attentionLevel()`'s; red iff L3 and amber iff L2 on the HUD | (xxiii) 4 passed; a mutation run (the ✓ of a review painted amber) failed (i) as it should, then restored; Rust as R2 | PASS | f0321bff0, ada643912, 42d81f7c7 | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe on the Floor list; the HUD's text contrast over the scene, day and night | axe in (xxiii) on the list, both themes, 1280 and 1024; `the_huds_words_hold_their_contrast_day_and_night`: each level's ink (`ink(0..=3)`) on a flag's dark chip (`[0.11, 0.1, 0.15]` at 92 %) composited over a white day sky, a black night and the day sky's blue, and each level's paper ink on the hover card; the list's mark and word colours are the app's tokens, already gated by `contrast.spec.ts` | axe 0 critical/serious; ≥ 4.5:1 | axe 0 on all four; every HUD ink ≥ 4.5:1 on every backdrop (the test asserts it) | PASS | ada643912, f0321bff0 | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on the Floor and the Floor list | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | 100a0f8f6 | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | the HUD from its own capture path: `captures/hud-{floor-home,floor-far,building,card-crash,close}-{day,night}-{before,after}.jpg` (`AJ_FLOOR_EVIDENCE=<dir> cargo test -p juggler-floor-render --test golden the_calm_hud_captures -- --ignored`, before on a04e3414a, after on ada643912; 1280×800 at 2×, Metal); the list: `captures/floor-list-1280-{dark,light}-{before,after}.jpg` (the preview's company, before in a clean worktree at 42d81f7c7, after on 100a0f8f6); each opened by eye | a note per pair | 5 HUD shots × day and night and the list in both themes, each described below | PASS (the Floor's golden frames change: CI's software-Vulkan run re-approves them once, each opened, not committed here) | ada643912, 100a0f8f6 | 2026-11-30 | Claude Opus (self) |

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 3fc5c6092. Read from the code: the HUD is
`crates/juggler-floor/src/overlay.rs` and `overlay/controls.rs` (quads
over the frame), its flags `flags.rs`, its words and counts
`scene/mod.rs` (`needs_of`, `floor_summary`, `room_words`) and
`scene/tower.rs`, its balloons and badges `tex.rs` (`MARKS`,
`ui_atlas`), the board's gauges `scene/frame.rs` (`gauge`); the feed
`crates/juggler-app/src/features/floor/feed.rs`; the View menu
`features/floor/window.rs` (`VIEW`, `show_view_menu`); the Floor list
`ui/src/pages/floor/`. The golden frames `floor-1`, `building`, `hover`
and `mac-alert` show the HUD as it is.

The budget (D-117, the proposal's §(g) phase C): the Floor keeps its
playful scene; its colour accents follow the four levels: amber for L2,
red for L3, once per item; L1 a note (a quiet glyph, never a fill or a
status hue on words); L0 calm. The tools' looks, logos, signs and decay
are identity and art and stay as they are. The level comes from the one
rule (`attention_level()`, the mirror of the window's
`attentionLevel()`), worked out in the feed and passed to the renderer,
never worked out again there (the task's handover note).

**The root cause.** The Floor has no level at all: the feed hands it a
drawn state (`FloorState`) and the HUD paints each `Need` its own hue
(`Need::colour`: eight hues, red, yellow, orange, blue, orange-red,
green, red, amber), whatever the need's level. So a done session (L1)
is green, a session at its limit (L2) is drawn in the crash's red, a
session parked until its reset (L0 in the rail) is flagged OUT, an
Account low with nothing running on it (L1) is amber, and a crash (L3)
is left out of every count.

### The controls row

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| C1 | The floor tabs | always | dark chips, the floor in view with an accent underline | calm (selection, L0) | the lift | kept |
| C2 | A tab's "!N" | sessions wait on that floor | the count in the ask's yellow | over: an amber count (the bell's count is neutral at L2, AJ-E3602 R3); under: counts asks, stuck, ready and limit, never a crash (L3); counts a parked session (L0) | the rail's Needs you count | the floor's L2 and L3 sessions counted by their level; the tab's own ink, red only while one on it broke |
| C3 | The lift's stack | more than one floor | the floor in view a filled accent block, the floors above and below dark chips with "!N" | the fill is "you are here" (selection); the counts as C2 | the tabs | the counts as C2 |
| C4 | View | always | a dark chip, accent underline, a small arrow | calm | — | kept |
| C5 | This Mac's chip | an overload alert | "MAC MEMORY: HIGH", the state and the underline amber, red when critical | at its level (`room`: L2, L3 when critical) but in the ask's and the crash's own hues, not the app's status colours | This Mac, the top bar | the level's colours (the app's dark warning and danger) |
| C6 | The hint line | always | grey words on a dark backing | calm | — | kept |
| C7 | The first-open line | until clicked | light words on a dark chip | calm | — | kept |
| C8 | "OPENED IN AI JUGGLER" | a click opened something | a paper note with a green edge | over: the success hue on an echo of the user's own click (L0) | — | the controls' accent edge, as the tabs' underline |

### The flags (middle band: a desk; far band and building: an App)

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| F1 | A desk's flag: its edge and word | a need balloon in the middle band | the need's hue: CRASHED red, ASKS yellow, STUCK orange, READY blue, DONE green, OUT (asleep at a limit) red | over: DONE (L1) green words and edge; OUT at a limit (L2) drawn as L3; READY (L2) in the accent; a parked session (L0) flagged; L2 in three hues | the person's pose and balloon | the edge and word by the session's level: red at L3, amber at L2, plain ink and a grey edge at L1; no flag at L0 |
| F2 | A flag's badge | every flag that needs you | a 9 px square filled in the need's hue (DONE green, OUT red, LOW amber, HOT orange) | over: a fill for a note (DONE, LOW and OUT with nothing running) | the word beside it | the room and done badges quiet: a neutral square with the glyph (the gauge, the tick in its quiet hue); the ask, stuck and crash badges in the level's hue (they are only ever L2 or L3) |
| F3 | An App's flag far out | something needs you in the App | the App's own kit accent on the edge (identity), the top need's words in its hue, "N WAITING" | at its level for the edge (identity, kept); over: "N WAITING" counts done sessions (L1) and the Account's low room; the words take the top need by kind, not by level (an Account out under live work, L3, sorts after a done) | the desks' flags | count only L2 and L3 ("N WAITING", or the one kind's words); a flag of notes only says its note in plain ink; the words take the highest level |
| F4 | LOW and OUT on an App's flag | its Account low (≤ 25 % left) or out | amber LOW, red OUT, always | over: low or out with nothing running on it is L1 (`quota`); out under live work is L3, at 10 % or less under live work L2 | the Account's sign and the board | the Account's level from the feed (`quota` with its room and live sessions): plain ink at L1, amber at L2, red at L3 |
| F5 | HOT | an App working the Mac hard | orange-red | at L2 (`heavy`) in its own hue | This Mac, the fire on the busiest desk | amber |
| F6 | A name flag | middle band, or all names | plain words, the kind badge | calm | the area's sign | kept |
| F7 | A joined flag ("N WAITING · M PLACES") | flags with no room | the ask's yellow whatever it holds; a done flag can join an ask's | over and under: a crash joined to an ask is amber; a note adds to "WAITING" | — | its words in the highest level it holds; only L2 and L3 join (a note with no room gives way, as a name does, and comes back closer) |
| F8 | The order flags are placed in | crowded | by kind (crashed, asks, stuck, ready, hot, done, out, low) | under: an Account out under live work (L3) placed after a done (L1) | — | by level first, then kind |

### The building view

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| B1 | A floor's line ("APPS 1–8 · 4 WAITING · 1 CRASHED · 2 LOW") | something needs you on it | each part in its need's hue (yellow, red, orange, blue, red, amber, orange-red), the edge the first part's hue | over: up to seven hues on one line; LOW (L1 with nothing running) amber; the edge takes WAITING's yellow when something broke | the floor's tab count | each part in its level's colour (L1 plain ink); what broke first; the edge the highest level's |
| B2 | "ALL CALM" | nothing needs you | grey | calm | — | kept |
| B3 | A floor line's hover | pointer on a line | a paper card of the Apps that need you | calm | — | kept |

### The hover

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| H1 | The hover label | pointer on a thing | a paper label, dark words | calm | — | kept |
| H2 | A person's card: the state word | the card open | ASKS and DONE in a brown-amber, the rest their need's hue darkened (READY blue) | over: DONE (L1) amber, READY in the accent | the flag over the desk | the session's level: red at L3, amber at L2, the card's grey ink below |
| H3 | The card's badge | a need | the need's filled badge | as F2 | F2 | as F2 |
| H4 | The card's buttons | the card open | Open in AI Juggler filled ink, Open in its app outlined | calm: one filled button | — | kept |

### The scene (the moving part)

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| S1 | Balloons up close | a need, up close | `!` yellow, `?` orange, `X` red, `Z` red, a green tick, the cat's heart pink | over: the asleep `Z` (a limit, L2) in the crash's red; a parked session's `Z` (L0); the done tick a green fill (L1); L2 in two hues | the person's pose | `!`, `?` and `Z` amber (L2), `X` red (L3), the tick a quiet balloon with its tick in the success hue; no need balloon over a session at L0 (its pose says it); the heart kept (art) |
| S2 | The board's gauges and the signs' batteries | an Account measured | green, yellow, amber blinking under 20 %, red out | over: a blink (a loop on a signal) and amber for low room nothing runs on (L1) | F4 | steady; red at L3, amber at L2, the accent below (the window's `roomTone`) |
| S3 | People's poses, smoke (10 min), the fire, the bob of a balloon, walkers | the scene | motion | art, governed by Settings › The Floor's Motion (Calm 4 fps, Off still) and Reduce Motion; the proposal keeps motion for the Floor | — | kept |
| S4 | The tools' looks, logos (30–40 % on each node), signs, decay | always | identity and art | not status | — | untouched |

### The View menu

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| V1 | Show, Arrange, Labels, Light, Look, each a heading over its checked choices, separators | View clicked | the system's menu | calm; its sections are headings in one flat menu, no folds | Settings › The Floor | kept (nothing to fold, nothing coloured) |

### The Floor list (`ui/src/pages/floor/`)

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| L1 | A row's glyph and word | its session "waits" (asks, stuck, limit, ready, crashed, done) | the glyph amber, the word semibold | over: done (L1) amber; a parked limit (L0) amber; under: a crash (L3) amber, not red; no `data-level` | the rail's row | the rail's grammar: the level's mark (the amber dot, a ring when worked out, the red ✕) and the word in its level's colour at L2 and L3; a quiet ✓ at L1; the glyph muted below; `data-level` the feed's level |
| L2 | "Waiting on you N" | always | the count amber | over: an amber count; counts done sessions (L1) | the summary | counts L2 and L3; the count in ink, red only while one broke (the bell's rule) |
| L3 | The summary ("N sessions waiting") | sessions wait | words | over: counts done sessions | Needs you's count beside it | counts L2 and L3 |
| L4 | The order of an App's rows and of a floor's Apps | always | waiting first (asks, crashed and done mixed) | under: a crash after an ask | the rail's order | by level: L3, L2, then notes, then live, ended last |
| L5 | "No Apps on the Floor yet", "Nothing on the Floor matches" | empty, or nothing matches | a note in a hairline box | over: an edge round a note (containers by tone) | — | the note on `surface-2`, no edge |
| L6 | An App's header | always | a `surface-2` band, the App's icon and dot, its note muted, Show on the Floor ghost | calm | the rail's App header | kept |
| L7 | The floor's sticky head, its Accounts line and columns | always | section title, ink-2 facts, muted labels | calm | — | kept |
| L8 | Open the Floor | always | a secondary button | calm (no fill on the page) | ⌘⇧M | kept |
| L9 | The search field | always | an input's quiet edge | calm | — | kept |
| L10 | What the row in focus asks | resting on a row | a floating card with its rim | calm | the Floor's card | kept |
| L11 | Folds | — | the list has no folds: each floor is a section with a sticky head | — | — | nothing to keep or add |

**Totals.** 39 lines. Over or under the budget, 21: C2, C3, C5, C8,
F1, F2, F3, F4, F5, F7, F8, B1, H2, H3, S1, S2, L1, L2, L3, L4, L5. At
their level, 18.

**Not changed, with reasons.** An area flag's edge keeps its App's kit
accent (identity, as an App's colour is everywhere). The lift's filled
block is "you are here", a selection, not status. The scene's motion
is the Floor's play, under its Motion setting and Reduce Motion. The
logos, looks, signs and decay are art (the requirement). The View menu
is the system's.

## The captures (R7)

- `hud-floor-home-*`: the first floor from its home view (a flag over
  each desk that needs you). Before: ASKS yellow, STUCK orange, CRASHED
  red, DONE green with a green-filled badge, the two sessions asleep at
  their limit OUT in the crash's red, the tab "APPS 1 10 !6" (the range
  dash missing, the count yellow, the crash not in it). After: ASKS,
  STUCK and both OUTs amber (L2), CRASHED alone red (L3), DONE in plain
  words with a quiet tick badge and a grey edge (L1); the tab "APPS 1–10
  !7" with the crash counted and the count red because it broke; the
  two ASKS flags no longer merge into "2 WAITING" with the done one.
- `hud-floor-far-*`: zoomed out, a flag per App. Before: "2 WAITING"
  where one asks and one finished; "4 WAITING 3 PLACES" and "2 WAITING 2
  PLACES" in yellow; OUT red and LOW amber though nothing waits on that
  room. After: "1 ASKING" twice (the done not counted); the crash's App
  "2 WAITING" red (a crash and HOT); the joined flag red because it holds
  the Account out under live work; "LOW · 14% LEFT" in plain words (a
  note: low, nothing at 10 % or less).
- `hud-building-*`: the floor lines. Before: "3 WAITING · 1 CRASHED · 1
  STUCK · 1 OUT · 4 LOW · 1 HOT", six hues, the edge yellow. After: "1
  CRASHED · 1 OUT · 3 WAITING · 1 STUCK · 1 HOT · 4 LOW": what broke
  first in red, what waits in amber, LOW plain; the edge red. "ALL CALM"
  unchanged.
- `hud-card-crash-*`: a crashed person's card beside This Mac's critical
  chip. The card's CRASHED and its badge are red before and after (L3);
  the chip's red is now the app's danger (`#ff8578`) and its badge the
  quiet gauge; the flags behind take R2's colours.
- `hud-close-*`: a desk up close. The ask's `!` balloon goes from yellow
  to the app's amber; the done tick from a green balloon to a quiet paper
  one with its tick in green; the people, the desk, the sign and the
  logo unchanged.
- `floor-list-1280-*`: the Floor list. Before: every waiting glyph amber
  (the review's ✓, the crash's ✕, the limit's ⏸ alike), the words bold
  ink, "5 sessions waiting" and "Waiting on you 5" amber (the review
  counted), the crash's App third. After: the rail's marks: the amber dot
  for "Asks you" and "Limit reached", a ring for "Probably stuck", the red
  ✕ for "Stopped with an error", their words in their level's colour; the
  review a quiet ✓ with ink-2 words; "4 sessions waiting" and "Waiting on
  you 4" with the 4 red (something broke); the App holding the crash
  second, before the App with only a review.

## Design critique (R6)

VALIDATION §5's lines on the built HUD (the after captures, the Rust
tests, the code) and the Floor list (its captures, the budget). Both are
monitoring surfaces (calm), so line 19 (rich-mode colour) does not apply.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | Watch many sessions at once and find the ones that need you: the red and amber flags are now exactly those, the counts say how many. |
| 2 | Prominence and prime space | 4 | What broke is placed first and listed first (flags, floor lines, list rows); a crowded note gives way before what waits does. |
| 3 | Default and folding | 4 | Labels by zoom unchanged (Smart); nothing new to set; no folds to keep. |
| 4 | Mode | 4 | Calm: two status hues, each only where its level is; the scene keeps its play. |
| 5 | Matches the mock-up | 4 | The rail's marks (calm r2's amber dot, ring and ✕, a quiet ✓) carried into the list; the Floor keeps D-68's round-2 look, logos at 30–40 %, identity untouched; no mock draws the HUD's colours, the proposal's phase C asks exactly this. |
| 6 | Areas and spacing | 4 | Unchanged placement and sizes; flags never overlap (the gallery's test). The card can still sit over flags (as before; noted). |
| 7 | Colour | 4 | Red and amber only on L3 and L2; the App's accent on its area flag (identity); the accent only on selection and the user's own click. |
| 8 | Type and hierarchy | 4 | The overlay's pixel type; a note's words plain, a need's in its level's colour; the list's words in their level's colour, semibold, never colour alone. |
| 9 | Actions | 4 | Unchanged: Open in AI Juggler the card's one fill; the list's Show on the Floor ghost, Open the Floor secondary. |
| 10 | Serious and destructive choices | 4 | None here. |
| 11 | Doors and in-place | 4 | Every flag still opens what it marks; a row still shows its App on the Floor. |
| 12 | Words | 4 | The rail's words in the list ("Parked" for a parked session now too); the Floor's ASKS, STUCK, CRASHED, DONE, OUT, LOW unchanged; "APPS 1–10" reads as a range again. |
| 13 | States and speed | 4 | Calm, a need, a crash, notes only, parked, crowded: each drawn and tested; the gauges no longer blink, so a low Account no longer keeps the Floor redrawing. |
| 14 | Consistency | 5 | One level everywhere: worked out once in the feed by the shared rule, held to the shared table; the Floor, its list and the rail agree. |
| 15 | Accessibility by hand | 4 | Shape and words carry every level (the balloon's letter, the flag's word, the list's mark and word); 4.5:1 on every backdrop; axe clean on the list. VoiceOver on the list is R5's. |
| 16 | Hand walk | 4 | Every scene drawn and opened by day and by night, the list in both themes; the live walk is R5's. |
| 17 | System prompts | 4 | None caused. |
| 18 | Usability reasoning | 4 | The six answers hold: (2)'s flags, counts and marks are what the captures show; (6)'s watch-fors each have their guard (the done tick and word, "Parked", the red count, a note giving way only when crowded). |

**Critique notes.** Left, with reasons: far out, a session asleep at its
limit is told by its Account's OUT, not a flag of its own (as before);
the hover card may cover flags behind it (as before, the card is the
thing being read); the list's paged box keeps PagedList's shared look.
The Floor's golden frames (`crates/juggler-floor-render/tests/golden/`)
change with this pass: CI's software-Vulkan run writes them and they are
re-approved once, each opened, by the coordinator (not committed here).
