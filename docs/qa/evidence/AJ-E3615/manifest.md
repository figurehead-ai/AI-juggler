# Evidence manifest — AJ-E3615

Task: AJ-E3615 (the menu-bar menu and notifications, calm, E36, D-117).
Status: **IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet persona
walk, a day with a crash and two asks, verified by Opus) is **PENDING**
for the release walk batch (D-137).

The pass follows the screen-pass template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md); the menu and the
notifications are native (the system draws them), so the budget is a
Rust test over the tray's model and the notification path, and the web
parts (the gallery's drawing of the menu, Settings › Notifications) get
the Playwright budget and captures.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the menu-bar icon's states, the menu's rows and every notification kind against the four levels | below, "The audit (2026-11-30, R1)": the code read (`features/notifications/{tray,views,mod,batch,engine,prefs}.rs`, `os_prompts/notify.rs`, `components/NotificationSettings.tsx`) on the tree before the pass | every state, row and kind listed with its level | 27 lines: 10 over or under the budget, 17 at their level; committed before the first code change | PASS | a4a9af739 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: the icon's alert only at L3 (and L2 when the user's notification settings ask); the menu's rows at their levels with one count; notifications and their sound tied to the level through the existing settings and mutes; no new setting | `tray.rs` `build` (the alert, what broke first, a need's line with its level and its words), `apply` (a need's row an `IconMenuItem` with its mark, the icon's mark set only when it changes, the item's VoiceOver label); `tray_marks.rs` (the marks drawn at run time); `mod.rs` `level_of`, `item_of`, `Outgoing::sound`; `engine.rs` `Kind::Failed`, `FAILED_HOLD_MS`, `Kind::model`/`of_need`/`happened`; `restart.rs` (`failure_restarting`, `failure_stays`); `os_prompts/notify.rs` (the default sound only when `sound`); `prefs.rs` (`Kind::Failed` under `crash`, `allows_need`); Settings' crash switch relabelled. Rust: `cargo test -p juggler-app --lib features::notifications` (91 incl. `tray::tests` 13, `tray_marks::tests` 3, `engine::tests::a_failure_waits_a_moment_and_a_restart_in_it_takes_its_place`, `every_kind_is_its_models_kind_and_back`, `consolidation_tests::{a_session_that_breaks_is_told_after_a_moment_with_the_sound, a_crash_restarted_in_the_moment_is_not_told_as_a_failure (and the crash switch off), a_notifications_level_comes_from_its_own_facts}`), `features::sessions::restart` 6, `os_prompts` 23, `features::watches` 117, `features::digest` 28, `features::schedule`, `--test notification_model` 28, `--test system_notifications` 11; vitest `src/screens/system-notifications.test.tsx` 7 | as the requirement | all pass. The icon: red at L3 (unless muted), amber only for a need whose kind the user turned on, none for a note or nothing; the menu: what broke first, each need one row with its mark, the notes one line, one count (the bell's); a notification's level from the one table or the notice's own facts (N6, N10), something that happened a note (N4, N7, N9, N12, by `Kind::happened`, the shared table unchanged); the sound only for L3; a session that stopped with an error told under the crash switch after 10 s, never when AI Juggler restarts it. No new setting: the crash switch renamed, Settings' 11 switches as they were | PASS | 9d22e72ae | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget rules applied to the menu's rendered rows (a test over the tray's model: one loud row per L2/L3 item, none for L0–L1) | Rust: `tray::tests::one_loud_line_per_need_and_none_for_notes_or_calm`, `what_broke_comes_first_and_is_never_cut_off`, `the_icon_marks_l3_and_asked_l2_only`; Playwright `attention-budget.spec.ts` (xx) on the builder's scenes (`fixtures/tray-scenes.json`: calm, typical, asked, broken, notes), both themes, drawn as the gallery draws the menu | one marked line per L2/L3 listed, none else; L3 first; the alert only for L3 or an asked L2 | Rust 3/3; (xx) 10 passed (with the gallery's menu state, 11 in 43.8 s) | PASS | 9d22e72ae | 2026-11-30 | Claude Opus (self) |
| R4 the menu's contrast in both macOS appearances, and VoiceOver labels naming the level in words | `tray_marks::tests::the_marks_hold_three_to_one_on_light_and_dark_menus` (amber `#b8770f` and red `#e5484d` against white, `#f0f0f0`, `#2c2c30`, `#1e1e1e`, `#323232`; WCAG 1.4.11); the shape tells L3 (✕) from L2 (dot, ring) without the hue; the words: an L3 line says what broke (`what_broke_is_named_in_words_on_its_line_and_on_hover`), the item's label and hover say the count and what broke ("AI Juggler · 3 things need you: 1 out of room, 1 stopped with an error, 1 waits on you"), `broken_word` held to the window's `brokenWord()` (`the_broken_words_are_the_windows`); axe on the drawn menu in (xx) | ≥ 3:1 on both; words for every level; axe 0 critical/serious | 3.05–4.56:1 on every menu; words on every L3 line and in the label; axe 0 on all ten | PASS (the label on the running app is read by the walk batch with VoiceOver, R5) | 9d22e72ae | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona walk (a day with a crash and two asks), verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on the menu-bar item and the notifications | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | 9d22e72ae | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures of the menu and each notification kind, each with what changed | `captures/tray-{calm,typical,asked,broken,notes}-{dark,light}-{before,after}.jpg` and `captures/settings-notifications-1280-{dark,light}-{before,after}.jpg` (`menu-bar-captures.spec.ts`, `AIJ_CALM_CAPTURE=before` on a4a9af739, the tree before the pass, its builder writing the same scenes; `after` on 8fe5068c9 plus this pass; both in a clean worktree); each opened by eye; the notification kinds below, "Each notification kind, before and after" (the system draws the banners; their words are unchanged but N8's) | a note per capture pair | 5 menu scenes × 2 themes (asked: typical's day with "A session waits for you" on, which changed nothing before) and the Settings pane, each described below | PASS (a live banner of each kind is the walk batch's: showing one needs the system's notification permission, which a test never presses) | 9d22e72ae | 2026-11-30 | Claude Opus (self) |

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 67130c36e. Read from the code, since the
system draws the menu and the banners: the tray's model
(`tray.rs` `build`, drawn by `apply`), the views that feed it
(`views.rs` `refresh_on`: the one count, the open needs, Open now), the
notification path (`mod.rs` `session_status`, `model_event`,
`show_due_at`, `item_of`, `words`; `engine.rs`; `batch.rs`; `prefs.rs`;
`os_prompts/notify.rs`, the only caller of the notification plugin) and
Settings › Notifications (`NotificationSettings.tsx`). The menu as the
builder makes it is the gallery's `tests/visual/fixtures/tray-menu.json`.

The budget for a surface outside the window (D-117, the proposal's §(b)
Motion row and §(g) phase C): the menu-bar icon's alert state and a
notification's sound are for L3, and for L2 only where the user's own
notification settings ask; L0 and L1 never interrupt. Each need is loud
once in the menu (its own row), in the same count and words as the bell
and the rail.

### The menu-bar item

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| T1 | The icon | always | the App's icon in full colour, never changing | under: an L3 (a session stopped with an error, an Account out under live work, the Mac at critical pressure) looks exactly like a calm day from another app; the only change is the count's digits | the bell's red badge at L3 (AJ-E3602 R3) has no twin here | the alert state: a small mark on the icon, red at L3, amber at L2 only when a kind the user turned on in Settings › Notifications waits; none at L0–L1 or for a muted need |
| T2 | The count beside the icon | L2 or L3 open | the bell's number, plain text | at its level: neutral as the bell's badge at L2 (AJ-E3602 R3) | the bell, the rail, Home's title, the badge (one count) | kept |
| T3 | The tooltip | always | "AI Juggler · 2 things need you" | at its level, but an L3 is not named: VoiceOver and the hover say "2 things need you" when one of them broke | the rail's count words (`levelCountWords`: "5, 2 stopped with an error, 3 wait on you") | name what broke in the same words |
| T4 | VoiceOver on the status item | always | reads the button's title, the bare count ("2") | under: no words for what it is or how loud | — | the item's accessibility label names AI Juggler, the count and what broke, in words |

### The menu

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| M1 | "Needs you · N" | always | a heading (disabled line) | calm, at its level | the rail's head, the centre's "Needs you · N" | kept |
| M2 | A need's row | each L2 or L3 need, up to five | an enabled line, the notice's title and how long it waited | at its level (one row per counted need, D-117), but all rows look the same: an L3 row and an L2 row are told apart only by reading | the rail's row (its level mark), the centre's row | each row carries its level's mark as the rail does (an amber dot at L2, a hollow ring when inferred, a red ✕ at L3), words unchanged |
| M3 | The order of the rows | more than five counted | oldest first (`ORDER BY created_at`) | under: an L3 that came after five asks is cut into "and N more…", the one thing that broke hidden behind what waits | the rail's flood rule (AJ-E3602 R5: what broke first, never grouped away) | L3 rows first, then the rest oldest first |
| M4 | An L3 row's words | an L3 whose title doesn't say it | the title only | under: the level is said only by the title's words; "Work Max is almost out of room · 0%" doesn't say "out of room" | the rail's `brokenWord` | the broken word after the title when the title doesn't already say it |
| M5 | "and N more…" | more than five | an enabled line to the centre | calm, at its level | — | kept |
| M6 | "To review · N" | L1 notes open | one enabled line to the centre, uncounted | at its level: L1 listed apart, never counted (AJ-E3602 R2) | the rail's "To review" | kept, no mark |
| M7 | "Nothing needs you" | none counted | a note | calm | Home's and the rail's empty words | kept |
| M8 | "Open now · N · M working" and the Apps line | always | a heading and a note | calm (L0) | Open now in the rail | kept |
| M9 | Open AI Juggler, New session…, The Floor, Quit | always | enabled lines | calm (L0) | the app's own menus | kept |

### The system notifications

Every kind is off until the user turns it on, but the watches
(AJ-E1510 R1, AJ-E3817); quiet hours, Accounts left out, mutes, snoozes
and AI Juggler in front all hold a notification (`show_due_at`'s gate);
the first L2 or L3 of a minute goes at once and the rest wait for the
minute's one notification (ADR-0036 §1.7, `batch.rs`). Before this pass
no notification plays a sound (`notify.rs` sets none), and each kind's
level is a second table in `item_of`.

| ID | Kind (switch) | Condition | Level `item_of` gives | Level the one table gives | Sound | Loud? | Fix |
|---|---|---|---|---|---|---|---|
| N1 | A session waits for you (`waiting`) | asks you, after the wait the user set | 2 | 2 (`asks`) | none | at its level: told at once only because the user turned it on | level read from the one table; silent, as today |
| N2 | A session looks stuck (`stuck`) | no output for a while | 2 | 2 (`stuck`) | none | at its level | as N1 |
| N3 | A session hits its usage limit (`limit`) | at its limit | 2 | 2 (`limit`; the notice carries no "no room" fact, as the window's `noticeLevel()`) | none | at its level | as N1 |
| N4 | A session finishes (`finished`) | ended on its own | 1 | 2: `finished` is not in the table, so it falls to "a need until placed" | none | at its level in `item_of`, but the table disagrees | a note (L1) by the notification path's own rule (something that happened asks nothing: `Kind::happened`), the shared table unchanged; waits for the minute's batch, silent |
| N5 | A session leaves something running (`left_behind`) | processes left | 1 | 1 (`leftovers`) | none | at its level | kept |
| N6 | An account is almost out of room (`quota`) | the first or last warning | 2 always | 1 with nothing live on it, 2 at ≤ 10 % under live work, 3 out under live work (`quota`, from the notice's meter and live sessions) | none | over when nothing runs on the Account (an L1 told at once); under when it ran out under live work (an L3 told like an L2) | the level from the notice's own facts (`notice_level`), as the rail and the centre read it |
| N7 | A session crashes and is restarted (`crash`) | a crash AI Juggler started again | 1 | 2: `restarted` is not in the table | none | at its level in `item_of` (AI Juggler recovered it; nothing waits on the user), but the table disagrees | a note (L1) by the same rule, as "kept alive" is |
| N8 | A session stops with an error | `failed`, not restarted (or the third crash in ten minutes, AJ-E1509) | — | 3 (`failed`) | — | **under: an L3 never reaches the user outside AI Juggler**; no kind, no switch (`Kind::of_status` maps only waits, stuck, limit and finished) | told under the existing crash switch, relabelled "A session crashes or stops with an error" (no new setting); held a moment so a crash AI Juggler restarts is told once, as the restart (N7), not first as a failure |
| N9 | An account has room again (`reset`) | its window reset | 1 | 2: `reset` is not in the table | none | at its level in `item_of` (good news), but the table disagrees | a note (L1) by the same rule |
| N10 | This Mac is getting tight (`this_mac`) | tight or under pressure | 2 always | 2 tight, 3 at critical pressure (`room`, `critical`) | none | under at critical pressure (H33: the top bar and This Mac say L3) | the level from the room's own pressure |
| N11 | Watches and reminders (`watch`, on by default) | a watch met | the need's own level (AJ-E3817) | 1 for a watch on a calm event | none | at its level | kept |
| N12 | The digest (`digest`) | a digest made | 1 | 2: `digest` is not in the table | none | at its level in `item_of`, but the table disagrees | a note (L1) by the same rule |
| N13 | The sound | any notification | — | — | none for any kind | under at L3: a session that broke reaches the user exactly as quietly as a finish; the proposal's §(b) Motion row gives the sound to L3 only | the system's default sound on a notification that holds an L3, none otherwise; the macOS per-app "Play sound" switch still governs it |
| N14 | Consolidated notification (several in a minute) | two or more | the highest first (`Group::of`) | — | none | at its level | its sound by its highest level (N13) |

**Totals.** 27 lines. Over or under the budget, 10: T1, T3, T4, M2, M3,
M4, N6, N8, N10, N13 (and N4, N7, N9, N12 agree in behaviour but not
in table: four kinds that make the backend's second level table, which
this pass removes; amended 2026-11-30: the four are notes by the
notification path's rule for what happened, not by a change to the
shared table, the coordinator's call). At their level, 17.

**Not changed, with reasons.** The count's colour beside the icon (the
system draws menu-bar titles in one ink; the alert mark carries the
level). No new setting: the L3 failure rides the existing crash switch,
the sound follows the level and macOS's own per-app sound switch, and the
icon's L2 mark follows the kinds the user already turned on. The in-app
banners (an Account almost out of room) are AJ-E3614's.

## Each notification kind, before and after (R7)

The system draws the banners; what a banner says is unchanged except the
new kind (N8). What changed is when it comes and whether it sounds.

| Kind | Level before → after | When | Sound before → after |
|---|---|---|---|
| A session waits for you | 2 → 2 | at once (the first need of a minute) | none → none |
| A session looks stuck | 2 → 2 | at once | none → none |
| A session hits its usage limit | 2 → 2 | at once | none → none |
| A session finishes | 1 → 1 | in the minute's one notification | none → none |
| A session leaves something running | 1 → 1 | in the minute's batch | none → none |
| An account is almost out of room, nothing live on it | 2 → **1** | at once → **in the minute's batch** | none → none |
| An account at 10 % or less under live work | 2 → 2 | at once | none → none |
| An account out under live work | 2 → **3** | at once | none → **the system's sound** |
| A session crashes and is restarted | 1 → 1 | in the minute's batch | none → none |
| A session stops with an error (new, under the crash switch) | never told → **3** | **after 10 s, unless AI Juggler restarts it** | — → **the system's sound** |
| An account has room again | 1 → 1 | in the minute's batch | none → none |
| This Mac is getting tight | 2 → 2 | at once | none → none |
| This Mac under critical pressure | 2 → **3** | at once | none → **the system's sound** |
| Watches and reminders | the need's own (AJ-E3817) | unchanged | none → the sound only on a watch of something broken |
| The digest | 1 → 1 | in the minute's batch | none → none |
| Several in a minute (one notification) | the highest | at the minute's end | the sound when one of them broke |

## The captures (R7)

- `tray-calm-*`: nothing needs you. Unchanged: no count, no mark,
  "Nothing needs you" (before and after the same picture).
- `tray-typical-*`: an ask and an Account almost out under two live
  sessions, a review. After: each of the two needs carries the rail's
  amber dot; the review stays one plain "To review · 1" line; the icon
  carries no mark (no kind's notifications are on).
- `tray-asked-*`: the same day with "A session waits for you" on. Before:
  exactly typical's picture (the settings changed nothing in the menu
  bar). After: the icon wears the small amber mark, cut out of its
  corner, beside the count 2, and the rows their amber dots.
- `tray-broken-*`: six asks, then one session that stopped with an
  error, and a review. Before: the five oldest asks fill the list and the
  broken one is hidden in "and 2 more…". After: "“api” stopped with an
  error" is the first row with a red ✕; four asks follow with their amber
  dots, then "and 2 more…"; the icon wears the red mark.
- `tray-notes-*`: a review and low room nothing runs on. Unchanged words
  ("Nothing needs you", "To review · 2"); no mark anywhere.
- `settings-notifications-1280-*`: the crash switch read "A session
  crashes and is restarted" / "It crashed and AI Juggler started it
  again, if you let it."; it reads "A session crashes or stops with an
  error" / "It stopped with an error, or crashed and AI Juggler started
  it again." Nothing else on the pane moved.

## Design critique (R6)

VALIDATION §5's lines on the built menu (the after captures, the Rust
model's tests, the code) and the notification path. The menu-bar item is
a monitoring surface (calm), so line 19 (rich-mode colour) does not
apply; Settings' one changed row keeps its rich row.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | From another app: is anything broken, how many wait, open it. The icon answers the first, the count the second, a row the third. |
| 2 | Prominence and prime space | 4 | What broke now leads the list instead of hiding behind five asks; the actions keep their places. |
| 3 | Default and folding | 4 | Five rows and "and N more…", the notes one line, as before; nothing new to set. |
| 4 | Mode | 4 | Calm: marks only where a need is, the alert only for L3 or an asked L2. |
| 5 | Matches the mock-up | 4 | The rail's marks (the calm r2 mock's amber dot, ring and ✕) carried into the menu; the bell's rule (neutral count, red only for broken) carried to the icon. No mock draws the menu-bar item; the approved notification design of 27 October is kept. |
| 6 | Areas and spacing | 4 | The system's own menu; the mark image indents a need's words a little past the headings, which reads as a list under its head. |
| 7 | Colour | 4 | Amber and red only on marks, at 3:1 on both menus; no colour on words, headings or actions. |
| 8 | Type and hierarchy | 4 | The system's menu type; headings disabled, rows enabled, as before. |
| 9 | Actions | 4 | Unchanged: Open AI Juggler, New session…, The Floor, Quit last. |
| 10 | Serious and destructive choices | 4 | Quit still asks as ⌘Q does; nothing here acts on a session. |
| 11 | Doors and in-place | 4 | Each row opens its notice; "and N more…" and "To review" open the centre. |
| 12 | Words | 4 | The rail's words: "stopped with an error", "out of room", "waits on you"; the switch says what it covers. |
| 13 | States and speed | 4 | Calm, typical, asked, broken, notes all drawn; the icon set again only when its mark changes; no timer added (the failure's hold is released by the existing tick). |
| 14 | Consistency | 5 | One level rule everywhere: the table for needs, the notice's facts for an Account and the Mac; the same marks, counts and words as the rail and the bell. |
| 15 | Accessibility by hand | 4 | Shape and words carry every level; the label names what broke; axe clean on the drawn menu. VoiceOver on the live item is R5's. |
| 16 | Hand walk | 4 | Every scene drawn and opened in both appearances; the live walk is R5's. |
| 17 | System prompts | 4 | No new prompt: the crash switch goes through the `notifications` entry's sheet; the sound obeys macOS's per-app switch. |
| 18 | Usability reasoning | 4 | The six answers hold: (2)'s marks and order are what the captures show; (6)'s watch-fors each have their guard (the label's words, the ✕ shape, the restart told once, a test for each). |

**Critique notes.** Left, with reasons: the count beside the icon stays
one ink (the system draws menu-bar titles monochrome; the mark carries
the level); amber and red alert marks differ by hue only on the icon
(it is 18 pt; the label and the first row say which). The gallery's
`96-notification-centre` tray-menu capture changes when the coordinator
retakes the baselines (the marks); its critique needs that note then.
