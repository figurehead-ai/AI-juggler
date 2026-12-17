# Evidence manifest — AJ-E3871

Task: `docs/tasks/E38-chat.md` AJ-E3871, Bot onboarding: setting up AI
Juggler by talking to Bot, skippable and resumable (P1, 0.5.10), built as
`docs/design/bot-onboarding.md` describes.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | The design was reviewed and approved before the build (its §10, "Decided in review", the coordinator 2026-12-11, and §12's correction after approval); the build follows it: the walk's topics in §4's order with permissions after adding apps (`features/bot/setup.rs` `TOPICS`), the offer on Bot's first open and from the wizard's Meet Bot step (§10.1), Set up again in Settings › AI models' Bot card (§10.3). |
| R2 | PASS | Each step is a card under Bot's answer whose button opens the app's own flow, and only that click marks it done (`BotSetupCard.tsx`; vitest `bot-setup.test.tsx` "its button opens the flow and only then is the step done"). Nothing is added by Bot: `setup_turn_tests.rs` `the_newcomer_starts_the_walk_through_the_loop` (Sam: no App or Account added after the turn) and `a_kept_name_moves_the_walk_to_what_you_use`. Permissions open setup's own Permissions step, where each prompt's priming card comes first (`openSetupPermissions`; vitest "permissions open the setup wizard at its Permissions step"); the cards raise no system prompt (critique line 17). The guardrail `bot_memory_is_bots_one_write_and_only_to_its_own_store` holds that the walk writes only Bot's own memory note and reaches no settings, accounts, tasks, pools or OS prompts. |
| R3 | PASS | Skip per topic and Skip setup, by click or in words through the loop: `a_skip_at_adding_apps_is_kept_and_continue_resumes_there`, `skipping_pools_shows_reports` (Rust); "Skip this keeps the skip and asks Bot for the next step; Skip setup skips the walk" (vitest). The state is one user-tier memory note `setup:user`, listed and forgettable (`the_newcomer_starts_the_walk_through_the_loop` checks it in What Bot remembers and forgettable). Offered once: `the_offer_is_once_and_set_up_again_starts_over` (Rust), "shows on the first visit and is kept as made at once" and "Not now skips the walk; afterwards only the quiet entry shows" (vitest); resumable: "paused part-way, the entry continues where it stopped" (vitest) and the Rust resume test. |
| R4 | PASS | With no AI model Bot shows its model setup (`BotSetup`), never the walk: vitest `bot-setup-no-ai.test.tsx` (the four no-AI states: no offer, no entry, nothing kept; with AI ready the offer shows); the wizard's Meet Bot step says Bot can walk them through the rest once a model is set up (`setup-wizard.test.tsx`, the not-ready standings). |
| R5 | PASS | Reused, not copied: Find my apps (`findMyApps`), setup's Permissions step (the wizard at `resumeAtAccess`), the wizard's `KeepRunningStep` and `TourOfferStep`, Settings' Usage readings row (moved to `UsageReadingsSwitch.tsx`, shared by Settings › Accounts and the card; `accounts-pane-tools.test.tsx` still passes), `openPoolSheet({mode:"create"})`, Report and Notification settings by their anchors, `startTour()`. |
| R6 | PASS | Tasks are explained only: `tasks_are_explained_and_none_is_written` (Rust: the tasks step's facts say agents write tasks, no task is written); the card has no flow button (vitest "tasks: nothing to click, only Next step"); the topic teaches "never create a task" (`setup_tests.rs`). |
| R7 | PASS | Each topic teaches from its guide page: the draft's facts carry that page's passage (`setup_draft.rs`; `setup_tests.rs` checks every topic's page and heading exist in the bundled guide) and the card links the page (`trustOpen({kind:"guide"})`). The walk's place is in every call's core context while it is under way (`under_way_the_model_is_given_the_walks_place`, `the_walks_line_is_given_until_it_is_done`), beside the guide passages AJ-E3872 already gives every call, whether or not the walk ran. The guide's Bot page has "Set up AI Juggler with Bot". |

Model reasoning, no keyword routing: every walk turn is a run of Bot's
agent loop, which drafts the step (`draft`, `what: setup`) from the user's
words; tests drive it with the fake engine (`setup_turn_tests.rs`, 10
tests, persona bank's newcomer Sam) and check the model call count and the
refusal of a made-up topic (`a_made_up_topic_is_refused`).

Visual: `docs/qa/evidence/_gallery/99-bot-setup/` (24 captures, both
themes, each topic's card, the offer, Continue setup, done, Keep running
opened, the line under an answer), axe clean on each, critique in its
`critique.md`; baseline notes in `docs/qa/0.5.10-baselines.md`.

Quality gates: cargo nextest Bot and AI suites 801/801 and the runtime
guardrails 8/8; vitest Bot, setup, settings and shell 51 files; tsc; clippy;
bot_tools_lint; ui_lint; plain_words_lint; terminology_lint.

Not done here: §11's measurement (offered, started, finished, skipped at
which topic, with usage-statistics consent) needs new usage-statistics
kinds and their privacy notes; a follow-up. Live engines (Apple's model
included) were not driven in this build; the walk is the same loop every
engine runs.
