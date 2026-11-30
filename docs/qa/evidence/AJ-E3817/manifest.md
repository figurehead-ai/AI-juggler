# Evidence manifest: AJ-E3817 (watch alerts through the existing notification path: quiet hours, consolidation, dismissal)

Rows by requirement written 2026-11-28 on release/0.5.3 (Opus). Built in 529549af9. The pre-push
walks of 2026-11-20 follow under "Earlier walks": no session could finish there (every stand-in App
of T16 needed a sign-in, K2 holds only ended sessions).

The run: `cargo test -p juggler-app --lib -- features::watches features::notifications`,
2026-11-28 after abd1442c3 (Opus), 192 passed, none failed. Vitest: `ui/src/lib/feed-words.test.ts`,
`ui/src/components/watches/watch-doors.test.tsx`.

**The finish, proven on its own event path (e3cd30451).**
`watches::tests::live_tests::a_stand_in_session_that_finishes_is_told_through_the_real_exit_path`
starts a session the way the lab bridge's `launch_session` route does (that route is the window's
`launch::commands::launch_session`, whose body is `launch::launch_profile_as`; the test calls
`launch_profile_as`), with a stand-in program in place of the tool, through the Claude Code
adapter's own command line. The stand-in waits for a gate file, then exits 0. Its exit reaches the
supervisor, and the app's own forwarder (`sessions::lifecycle::spawn_forwarder`, started as
`lib.rs` starts it) runs `lifecycle::forward`, which stores the session as finished and calls
`notifications::session_status(…, "finished")`. That is the call every tool's exit makes; nothing
on the path reads which program ran. The watch, made by the window's own create command
(`watches_create_impl`), fires on its thread; the centre tells it once ("Your watch"); after the
minute's batch one system alert goes out, "Finished its turn · your watch", and it is never
repeated. So a synthetic finish through the lab bridge's stand-in drives the same event path as a
real one. Live finishes of signed-in tools stay for the sign-in sitting.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | `watches::tests::live_tests::a_session_status_fires_a_watch_on_its_thread`, `quiet_hours_hold_an_alert_unless_its_watch_breaks_through`, `a_stand_in_session_that_finishes_is_told_through_the_real_exit_path`; `notifications::batch_tests::quiet_hours_hold_watch_alerts_and_release_everything_as_one`, `a_watch_set_to_go_through_quiet_hours_does`, `coming_to_the_front_drops_what_waits` | the one path: its level, quiet hours, consolidation, dismissal; no second channel | passed | PASS (test) | 2026-11-28 | Opus |
| R2 | `notifications::batch_tests::seven_agents_finishing_in_a_minute_are_one_notification_naming_them`, `quiet_hours_hold_watch_alerts_and_release_everything_as_one` (three alerts, two of them watches, as one), `a_watch_and_its_need_in_one_burst_are_one_line_marked_asked`; `notifications::consolidation_tests::seven_finishes_in_a_minute_reach_the_system_as_one_notification`, `a_need_goes_at_once_and_quiet_hours_release_what_they_held_as_one` | several watches in one window: one alert that names them | passed | PASS (test) | 2026-11-28 | Opus |
| R3 the words and the link | `live_tests::a_session_status_fires_a_watch_on_its_thread` (the target's name and what happened, "Your watch"), `a_stand_in_session_that_finishes…` ("Finished its turn · your watch"); vitest `feed-words.test.ts` ("api finished · your watch"), `watch-doors.test.tsx` "a watch alert has Edit watch, which opens its watch by id" | names the watch and the event; links to the session or object | passed | PASS (test) | 2026-11-28 | Opus |
| R3 dismissal | `live_tests::dismissing_an_alert_keeps_its_watch` (abd1442c3: the centre's Dismiss removes the notice; an "always" watch stays active and keeps hearing); `live_tests::a_session_status_fires_a_watch_on_its_thread` (a "once" watch ends after its alert, by its own lifetime) | dismissing never deletes the watch; only its own lifetime ends it | passed | PASS (test) | 2026-11-28 | Opus |
| R4 never repeated | `notifications::batch_tests::a_key_is_told_once`, `a_watch_on_a_need_just_told_is_not_a_second_notification`; `watches::tests::a_flickering_agent_is_told_once_per_five_minutes`; `live_tests::a_fire_missed_while_closed_is_replayed_on_start_and_told_once` | one event, one alert | passed | PASS (test) | 2026-11-28 | Opus |
| R4 on the feed, pinned if a need | `feed/items.rs` keeps a `watch` notice as a feed item (`EARLIER_KINDS`) by its session; a watch on a need is folded into that need, which Needs you pins (`watch_alerts::is_need`) | the item on Home's feed; a need pinned | not seen on a screen | walk batch (D-137) | | |
| R5 | `watches::tests::no_watch_alert_path_reaches_off_the_mac` (abd1442c3: the watches' and the notification path's shipped sources name no network crate or socket, and none of the modules that send) | nothing leaves the Mac | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: delivery within 1 s of the event | a need goes at once (`consolidation_tests::a_need_goes_at_once…`); a calm finish waits for the minute's batch by design (R2) | within 1 s for a need | not timed on the real Mac | walk batch (D-137) | | |
| The Sonnet lab walk: quiet hours, a grouped alert, dismissal, on screen | a lab whose sessions finish (the event path is proven above) | verified by Opus | not walked | walk batch (D-137) | | |
| A live finish of a signed-in tool | a real tool's session in the lab | told as above | not run | sign-in sitting | | |
| Visual: the alert, the grouped alert, the feed item, both themes; the a11y gate on the alert | captures | checked by eye | not captured | walk batch (D-137) | | |

Still open from the status line: other apps' states on start, which waits for AJ-E3705.

## Earlier walks

### The first pre-push walk (2026-11-20)

Watch alerts.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| grouped alert, quiet hours, "· your watch" | not walked | | needs live sessions finishing; Mac in use | NOT WALKED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| Grouped alert, quiet hours hold, "· your watch" | needs live sessions finishing | | BLOCKED: every stand-in App of T16 (the only lab with a start-able tool) "needs its sign-in" (10 need you), and a sign-in is the maintainer's step; K2 holds only ended sessions. Nothing fired | NOT WALKED (credential-gated) | |
| "Watches you set" setting | read Settings › Notifications | on by default, quiet hours explained | on, with the sentence "Quiet hours hold it, unless that watch is set to tell you even then"; "A session finishes" and "The digest" are off by default | WORKS | captures/w2-8-quiet-hours-notifications.jpg (in AJ-E3816) |
