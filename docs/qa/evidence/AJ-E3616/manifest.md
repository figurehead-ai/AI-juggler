# Evidence manifest — AJ-E3616

Task: AJ-E3616 (the Floor's HUD and list, calm where it applies, E36,
D-117).
Status: **IN-PROGRESS**: the audit (R1) is written before any change;
the rows below are filled as the pass lands.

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
| R1 an audit of the Floor's HUD (labels, flags, the View menu, hover cards, counts) and the Floor list against the four levels | below, "The audit (2026-11-30, R1)" | every element listed with its level | written before the first code change | PENDING | — | 2026-11-30 | — |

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
