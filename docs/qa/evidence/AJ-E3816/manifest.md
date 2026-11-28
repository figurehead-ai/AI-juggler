# Evidence manifest: AJ-E3816 (the Watches view: list, edit and expire watches in rich mode)

Rows by requirement written 2026-11-28 on release/0.5.3 (Opus); the two pre-push walks of
2026-11-20 follow unchanged under "Earlier walks" (their captures are checked and stamped).

The run: vitest `ui/src/components/watches/` (watches, watch-doors, watches-loading,
watches-timing and the rest), 2026-11-28, all passed; `cargo test -p juggler-app --lib --
features::watches`, 2026-11-28 (Opus), every Rust test below passed.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | vitest `watches.test.tsx` "lists each watch by its echo, names bold, with its target, chips and state; one primary", "the full echo is on screen…", "without a Bot route there is no Ask Bot"; `watch-doors.test.tsx` "the centre's Watches link and Settings' Manage watches open the page"; the second walk (create, Go to, chips: [w2-2](captures/w2-2-watch-created.jpg), [w2-5](captures/w2-5-go-to-watched-chip.jpg)) | every watch in plain words; reachable from the header and from Bot, Ask Bot only with Bot's AI ready | passed; walked 2026-11-20 | PASS (test) | 2026-11-28 | Opus |
| R2 | vitest "New watch: the picker orders Open now, then Recent, then All with counts", "only what every chosen target's App can report is offered (D-127)…", "the live echo is the backend's words for the draft, and Watch makes it", "Edit: …saves by id", "removes at once and Undo brings it back, by id"; walked ([w2-1](captures/w2-1-new-watch-form.jpg), [w2-4](captures/w2-4-edit.jpg), [w2-7](captures/w2-7-removed-undo-toast.jpg)) | create with the picker and the closed set, no AI; edit; remove | passed; walked | PASS (test) | 2026-11-28 | Opus |
| R3 | vitest "Until it ends is offered only when every target is a session", "the live echo is…" (Today suggested), "Edit: …"; walked: Edit › Always saved ([w2-4](captures/w2-4-edit.jpg)) | until it finishes, today, always; changeable any time | passed; walked | PASS (test) | 2026-11-28 | Opus |
| R4 | vitest `watches.test.tsx` "AJ-E3816 Ended: is folded with its count, then each reason in the code's words with its way forward", "Renew brings an ended watch back by id", "R4: an orphaned watch (its target removed) can be removed, by id" (7809172b0); `watches::tests::a_removed_target_ends_its_watch_with_a_reason`; `watches::tests::store_tests::an_ended_watch_says_why_and_an_edit_renews_it` | an expired or orphaned watch says why in plain words; Renew or Remove | passed | PASS (test) | 2026-11-28 | Opus |
| R4 seen on the real Mac (an ended and a removed-target watch) | captures in both themes | checked by eye | not walked | walk batch (D-137) | | |
| R5 | vitest "many: the toolbar, compact rows ten at a time…", `watches-loading.test.tsx` (skeletons, empty, error with Retry), `watch-doors.test.tsx`; `watches::tests::store_tests::the_list_is_paged` | paged, lazy, cached at once, a door on every object | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: opens in under 150 ms with 50 watches | vitest `watches-timing.test.tsx` (965e9b985; jsdom CPU time with `cpuTimed`, as `screens/home-timing.test.tsx`): the `many` frame (47 watching, 3 paused, 31 ended) | ≤ 150 ms | first open's first render about 14–17 ms CPU; a later visit's first render, ten of 50 rows from the remembered list, best of three about 15–26 ms CPU; the first open's rows after the stand-in's read about 40–48 ms wall | PASS (test) | 2026-11-28 | Opus |
| N-09 "Finishes" offered for an ended session (second walk) | fixed e1c9d7bf9: the form says, under Watch what, "It isn't running now: the watch tells you once it's resumed." (Bot's watch card's words, 01e44da4a) when every picked target is a session this Mac knows has ended; Finishes stays offered, since a resumed session that finishes tells you; vitest "N-09: a session that has ended says…" | the form says it can't happen now | passed | FIXED (test) | 2026-11-28 | Opus |
| N-10 "Pause: …" and "Resume : …" | fixed in bccfc1fc1 (one `aria-label` each); vitest "N-10: Pause and Resume are named in one form, the action then the watch's words" (e1c9d7bf9) | one form, no space before a colon | passed | FIXED (test) | 2026-11-28 | Opus |
| Gates: the a11y gate, the design-quality review, the plain-words lint | `python3 scripts/plain_words_lint.py`; the a11y gallery and the review | no finding | `plain-words-lint: OK`; a11y and review not run in this wave | PASS (lint); the rest walk batch (D-137) | 2026-11-28 | Opus |
| Visual: empty, a few, expired, the create form, both themes, narrow and wide | captures | checked by eye | light theme only so far (the second walk) | walk batch (D-137) | | |

**N-09's usability answers (PAT-USE, written before the fix):** (1) someone making a watch from a
session page whose session has ended expects "Finishes" to tell them when it finishes; (2) a
newcomer sees one muted line under the picked session saying it isn't running and that the watch
tells them once it is resumed, every condition still named as before; (3) its value is a watch
that otherwise looks as if it could fire now, said once, in the form where it is made, in Bot's
card's own words; (4) when a picked session is running, or the Mac can't place it, nothing shows;
(5) it causes no system prompt (Watch's notification prompt is unchanged, PAT-OSP); (6) the
surprise it removes is a watch that never fires and no word why.

Left, so the task stays IN-PROGRESS: the walk batch (R4 on the real Mac, dark and narrow captures,
the a11y gate and the design review).

## Earlier walks

### The first pre-push walk (2026-11-20)

Watches page.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| create, edit, pause, resume, remove + undo, quiet hours, App chip, Go to | not walked | | Mac in use | NOT WALKED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| Create from a session | session page › Watch… › Watch | form with a live "Looks like this" preview | New watch form (Watch what, For what, Until, Quiet hours) with a notification preview; Watch → the Watches page, "1 of 50", toast "Watching." within 6 s of the press (driver steps included). The form offers "Finishes" for a session that has already ended (finding N-09) | WORKS with finding | captures/w2-1-new-watch-form.jpg, captures/w2-2-watch-created.jpg |
| Pause, Resume | Pause: …, Resume : … | state shown | "Paused since 11:48 AM" then "Waiting". The two buttons' names differ in form ("Pause: …" and "Resume : …", a space before the colon: finding N-10) | WORKS | captures/w2-3-paused.jpg |
| Edit | Edit › Always › Save changes | changes at once | "Until you remove it" saved; the page header says "Made 11:47 AM · never told you" | WORKS | captures/w2-4-edit.jpg |
| Go to; the session's chip | More › Go to “api · started 10:56 AM” | opens the session; chip "Watched · 1" | opened; "Watched · 1" beside Ask Bot about this | WORKS | captures/w2-5-go-to-watched-chip.jpg |
| An App watch and its chip | App page › Watch… › Asks you › Watch | chip on the App page | App watch "finishes, or asks you. Until midnight today." made; the App page shows "Watched · 1", which opens Watches filtered to that App | WORKS | captures/w2-6-app-page-watched-chip.jpg |
| Remove and Undo | More › Remove; pressed Undo | undo for a few seconds | toast "Watch removed: …" with "Undo (4s)"; the first removal's Undo was missed (the toast lasts 5 s; each driver step takes 1 to 3 s), the second Undo restored the watch | WORKS | captures/w2-7-removed-undo-toast.jpg |
| Quiet hours | Quiet hours link on Watches | the setting | opens Settings › Notifications with "Watches you set" on by default and "Manage watches · 1"; the quiet-hours fold stays closed ("More: quiet hours 22:00-07:00") | WORKS | captures/w2-8-quiet-hours-notifications.jpg |
