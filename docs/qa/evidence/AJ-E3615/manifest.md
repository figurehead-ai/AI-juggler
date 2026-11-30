# Evidence manifest — AJ-E3615

Task: AJ-E3615 (the menu-bar menu and notifications, calm, E36, D-117).
Status: **IN-PROGRESS**: the audit (R1) is written before any change;
the rest follows below as it lands. R5 (the Sonnet persona walk, a day
with a crash and two asks, verified by Opus) is **PENDING** for the
release walk batch (D-137).

The pass follows the screen-pass template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md); the menu and the
notifications are native (the system draws them), so the budget is a
Rust test over the tray's model and the notification path, and the web
parts (the gallery's drawing of the menu, Settings › Notifications) get
the Playwright budget and captures.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the menu-bar icon's states, the menu's rows and every notification kind against the four levels | below, "The audit (2026-11-30, R1)": the code read (`features/notifications/{tray,views,mod,batch,engine,prefs}.rs`, `os_prompts/notify.rs`, `components/NotificationSettings.tsx`) on the tree before the pass | every state, row and kind listed with its level | 27 lines: 10 over or under the budget, 17 at their level; committed before the first code change | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona walk (a day with a crash and two asks), verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on the menu-bar item and the notifications | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |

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
| N4 | A session finishes (`finished`) | ended on its own | 1 | 2: `finished` is not in the table, so it falls to "a need until placed" | none | at its level in `item_of`, but the table disagrees | `finished` placed in the table as a note (L1); waits for the minute's batch, silent |
| N5 | A session leaves something running (`left_behind`) | processes left | 1 | 1 (`leftovers`) | none | at its level | kept |
| N6 | An account is almost out of room (`quota`) | the first or last warning | 2 always | 1 with nothing live on it, 2 at ≤ 10 % under live work, 3 out under live work (`quota`, from the notice's meter and live sessions) | none | over when nothing runs on the Account (an L1 told at once); under when it ran out under live work (an L3 told like an L2) | the level from the notice's own facts (`notice_level`), as the rail and the centre read it |
| N7 | A session crashes and is restarted (`crash`) | a crash AI Juggler started again | 1 | 2: `restarted` is not in the table | none | at its level in `item_of` (AI Juggler recovered it; nothing waits on the user), but the table disagrees | `restarted` placed in the table as a note (L1), as "kept alive" is |
| N8 | A session stops with an error | `failed`, not restarted (or the third crash in ten minutes, AJ-E1509) | — | 3 (`failed`) | — | **under: an L3 never reaches the user outside AI Juggler**; no kind, no switch (`Kind::of_status` maps only waits, stuck, limit and finished) | told under the existing crash switch, relabelled "A session crashes or stops with an error" (no new setting); held a moment so a crash AI Juggler restarts is told once, as the restart (N7), not first as a failure |
| N9 | An account has room again (`reset`) | its window reset | 1 | 2: `reset` is not in the table | none | at its level in `item_of` (good news), but the table disagrees | `reset` placed in the table as a note (L1) |
| N10 | This Mac is getting tight (`this_mac`) | tight or under pressure | 2 always | 2 tight, 3 at critical pressure (`room`, `critical`) | none | under at critical pressure (H33: the top bar and This Mac say L3) | the level from the room's own pressure |
| N11 | Watches and reminders (`watch`, on by default) | a watch met | the need's own level (AJ-E3817) | 1 for a watch on a calm event | none | at its level | kept |
| N12 | The digest (`digest`) | a digest made | 1 | 2: `digest` is not in the table | none | at its level in `item_of`, but the table disagrees | `digest` placed in the table as a note (L1) |
| N13 | The sound | any notification | — | — | none for any kind | under at L3: a session that broke reaches the user exactly as quietly as a finish; the proposal's §(b) Motion row gives the sound to L3 only | the system's default sound on a notification that holds an L3, none otherwise; the macOS per-app "Play sound" switch still governs it |
| N14 | Consolidated notification (several in a minute) | two or more | the highest first (`Group::of`) | — | none | at its level | its sound by its highest level (N13) |

**Totals.** 27 lines. Over or under the budget, 10: T1, T3, T4, M2, M3,
M4, N6, N8, N10, N13 (and N4, N7, N9, N12 agree in behaviour but not
in table: four kinds that make the backend's second level table, which
this pass removes). At their level, 17.

**Not changed, with reasons.** The count's colour beside the icon (the
system draws menu-bar titles in one ink; the alert mark carries the
level). No new setting: the L3 failure rides the existing crash switch,
the sound follows the level and macOS's own per-app sound switch, and the
icon's L2 mark follows the kinds the user already turned on. The in-app
banners (an Account almost out of room) are AJ-E3614's.
