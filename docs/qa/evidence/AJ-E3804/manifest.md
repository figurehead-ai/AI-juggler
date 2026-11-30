# Evidence manifest: AJ-E3804 (Bot: the icon, the panel, calm design and accessibility)

## Requirement verdicts (2026-11-28, release/0.5.3, Opus)

One row per requirement as the task text reads after its 2026-11-28 rewrite. "walk batch (D-137)" rows are proven only by the next walk batch; the two 0.5 walks below are kept as recorded.

| Req | Verdict | Proof |
|---|---|---|
| R1 icon top right, always shown, tooltip, ⌘J, focus ring | walk batch (D-137) | Built 8c76d145d; D-144's "Set up Bot" with no AI is AJ-E3823's. The 0.5 walk found the icon and the docked panel; the shortcut and focus ring weren't walked (no global key allowed). |
| R2 side panel beside the screen, stays while navigating, closes with Esc and the icon | walk batch (D-137) | Esc closing the panel (and, while an answer runs, stopping it first): vitest `bot-running.test.tsx` "Esc inside Bot stops the answer and leaves the panel open; the next Esc closes it". Beside the content: the 0.5 walk's Home row. |
| R3 the conversation, an input, a clear thinking state, Stop for a running answer, one suggested question per empty state | PASS | Thinking and Stop built 2026-11-28. Rust: `features::bot::running::ask_tests::stop_ends_a_general_answer_and_keeps_only_the_question`, `…::stop_ends_a_grounded_answer_before_any_retry`, `…::an_ask_nobody_stops_answers_as_before`, `features::bot::running::tests::an_ask_is_stopped_by_its_own_id_and_leaves_the_list_when_it_ends`, `…::a_stopped_ask_starts_no_generation_and_each_keeps_its_deadline`, `features::ai::run::tests::a_stop_mid_answer_ends_the_helper_and_is_no_failure` (the Apple helper, a fake that answers in 5 s, is let go and reaped within 3 s of Stop; no failure logged). Vitest `bot-running.test.tsx` (7: the question at once with Thinking…, Ask becoming Stop; Still thinking… after 10 s, nothing animated; Stopping… and a second press doing nothing; Stopped. with nothing of the answer, announced; Esc; Esc meant for another screen; Ask again with its chip). Empty state's suggestions: `bot.test.tsx` "empty, AI ready: what Bot is, what it does today, three questions, the box". The stopped and thinking states in both themes: walk batch (D-137). |
| R4 sources as links that open their record | PASS | vitest `bot.test.tsx` "lookup: the lead, the rows as source links, Looked at" and "beta: written by AI, checked, …". |
| R5 calm model, the app's row and header patterns, short labels | walk batch (D-137) | The design-quality critique with captures. |
| R6 keyboard-operable, a finished answer announced once politely, Reduce Motion, Increase Contrast, the a11y gate | walk batch (D-137) | The announcement (stopped included): `bot-running.test.tsx`; "Thinking…" is an `output` (polite status) with no animation (MOT-2). The a11y gate and keyboard-only run: walk batch. |
| R7 D-136's parts: the scope chip from a session, App or project page, one click widening; day dividers; New topic divider | PASS | vitest `bot-topic-scope.test.tsx` "the session / App / project page's door fills the chip, and × widens it in one click", "a scoped answer widens in one click", "× asks about everything before it is asked", "New topic starts empty, Earlier bringing back what came before"; `bot.test.tsx` "rides on the question, and × asks about everything", "newtopic and long: dividers for the topic and the day, Earlier pages", "New topic shows its divider at once, before anything is asked". |

## Earlier walks, as recorded (the pre-push walk, 2026-11-20, and the second walk)

Bot: icon, panel, page, sheet, scope, memory, history.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| R1 icon with tooltip, shortcut, focus ring | pressed Bot in the header (by its accessibility name) | opens the panel | Icon found as `Bot`; panel docked right in one step (not timed; feels instant) | WORKS (shortcut Cmd+J, focus ring not walked: no global key allowed) | captures/bot-1-panel-empty.jpg |
| R2 panel beside content, stays while navigating | Home with the panel open | content not covered | Home reflowed to the left of the 340 px panel; nothing covered | WORKS | captures/bot-1-panel-empty.jpg |
| R3 empty state, suggested questions | read the empty panel | one suggestion per state from the words file | Three suggestions; the third is German ("Was hängt gerade fest?") in an English app: finding F-03 | FINDING | captures/bot-1-panel-empty.jpg |
| R4 answers link their sources | asked "What changed today?" | records as links | Answer lists session rows (App, Account, project, time) with links; count disagrees with Home (finding F-04) | WORKS with finding | (text read; capture bot-3 not kept) |
| Look-up "What's blocked?" | typed and Return | honest empty answer | "I found nothing that matches right now." + "Looked at every session, task and pool" | WORKS | captures/bot-2-blocked.jpg |
| Full page, 1024 sheet, scope chip and x, Remember/Forget, What Bot remembers, Watch this, New topic, search, clear | not walked | | The Mac was in use; the driver stopped each step | NOT WALKED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| R1/R3 empty panel, no model | opened Bot with Apple's model not offered (app run from /tmp) | look-up panel | "Look things up", four go-straight cards, "Watch a session…"; no German | WORKS | captures/w2-1-panel-no-model.jpg |
| F-03 three English examples | Models › Use it (Apple, Beta), opened Bot | "Try one": What needs me? / What finished today? / What's blocked? | exactly those three, all English | FIXED, confirmed | captures/w2-2-panel-empty-model-f03.jpg |
| Full page, Expand and Back | pressed Expand to the Bot page, then Back to the panel | page with the conversation and "What Bot remembers" | Page shows the whole conversation, search box, "What Bot remembers 0" tab and a side card; Back returns to the docked panel. Under 1 s each (not timed to ms). Layout: the side card sits top right; the notes tab leaves the left half empty beside "Your notes" | WORKS (layout: see W-03) | captures/w2-3-full-page.jpg |
| Sheet at 1024 px wide | tried to set the window to 1024x800 through System Events | sheet under 1100 px | Dev's window does not resize through accessibility (size stays 1701x1348) | NOT WALKED (walk kit) | |
| "Ask Bot about this" from an App page, chip, x | App page of Claude Code CLI · Personal · personal, Ask Bot about this, asked "What's running?", pressed the chip's x | chip "About: …"; question scoped; x returns to everything | chip "About: Claude Code CLI · Personal · personal" above the field and the field's hint; the answer's "Looked at every session in Claude Code CLI · Personal · personal"; x gives "Ask about your sessions, tasks, pools or usage…" | WORKS | captures/w2-4-ask-bot-app-scope-chip.jpg |
| "Ask Bot about this" from a session, chip, x | session page "api · started 10:56 AM", Ask Bot about this, then x | the same | chip "About: api · started 10:56 AM", x removed it | WORKS | captures/w2-5-ask-bot-session-scope-chip.jpg |
| Menu "Remember this…" | More ways to ask › Remember this… | the field gets "Remember:" and the cursor | the field is filled with "Remember:" but the cursor is not in it: the first typed words went nowhere; a click or a `focus` was needed (finding N-04) | WORKS with finding | |
| Watch a session… from Bot's menu | More ways to ask › Watch a session… | a way to pick a session | it asks "What's running?" and answers "I found nothing that matches right now." on a lab with nothing running: no way on to an ended session (finding N-05). Watches were made from the session and App pages instead (AJ-E3816) | WORKS with finding | |
