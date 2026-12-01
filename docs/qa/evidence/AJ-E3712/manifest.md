# Evidence manifest: AJ-E3712 (the digest)

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3712, the agent digest: a
cross-agent scheduler, the feed's digest item, consolidated notifications
and the non-AI rollup (D-132, ADR-0036, D-157). Proven on fixtures on 0.5.4
(`release/0.5.4`), 2026-11-30; the lab walk is PENDING for the walk batch.

Commits: eb86ceceb (the 60-second batch and consolidation), 0add99d44 (the
scheduler, the rollup, the store, the feed's `agent_digest` item, the off
switch), af0215bac (the cadence on the one scheduler, ADR-0039), 0fb9e121b
and c307b2e81 (map and reduce: the model picks a checked clause per calm
agent, never writes the digest), 77a1bcb95 (on by default where an engine
runs, D-157), e01f5e819 (turn ends, tests and excerpts as input), cb230ca43
(pool messages and task moves on the bus).

Fixtures only: every test writes its own transcripts, sessions, pools and
tasks in a temporary folder; no real session was read, nothing launched.

## Requirements (fixtures, 0.5.4)

| Req | Claim | Proof | Verdict |
|---|---|---|---|
| R1 | Adaptive cadence: none while nothing changes (no timer), 30 to 15 minutes as more agents work, a minute after a notable event (a burst is one digest; never within five of the last), none while away and one on return; the due time is a transient `At` on the one scheduler (ADR-0039), no clock of its own. It reads what every changed agent did: the bus's facts (states, endings, processes left, restarts, pool messages, task moves) and each turn that ended in the window from the session's own transcript (AJ-E3705's facts, AJ-E3708's excerpt), behind the feed's gates | `digest::scheduler::tests` (6: `nothing_changed_nothing_due_and_no_timer`, `the_interval_shortens_as_more_agents_work`, `a_notable_burst_is_one_digest_a_minute_later_never_within_five_of_the_last`, `away_stops_the_cadence_and_the_return_makes_one_digest_at_once`, `a_skip_keeps…`, `a_change_while_one_is_made…`); `digest::runtime::tests::nothing_heard_nothing_scheduled_and_a_heard_burst_is_one_due_digest`, `…the_digest_has_no_clock_of_its_own_its_due_time_is_the_schedulers`; `digest::turn_facts::tests` (7: facts map with no count guessed, caveats only from the agent's sentence or its task list, failure excerpt, only turns that ended in the window, a digest over two fixture Claude Code transcripts reads turns/tests/words, a later window takes only its own turns, Last messages off reads none); `observe::bus_tests` (3: a pool fact is about that pool alone; an agent's message heard by its pool's watch and the digest, not by a watch on its other pool or another sender, the user's own not published; a task moved to blocked heard and brings the digest forward, in review heard, in progress not) | PASS |
| R2 | A digest item on the feed: every changed agent accounted for (shown, or "and N more"; the unchanged counted quiet), needs and failures first, each line linking to its session; a pool's messages and a task's move said on the agent's line | `digest::runtime::tests::a_digest_is_kept_and_shown_in_the_feed_needs_first_every_agent_counted`; `digest::rollup::tests::every_agent_is_accounted_for_needs_and_failures_first`, `…pool_messages_are_counted_and_a_blocked_task_wants_a_look`; vitest `home-feed-digest.test.tsx` (22: the words of each fact, "2 pool messages", "tests passed" with no count, the fold, a line opens its session) | PASS |
| R3 | Related notifications consolidated through the existing path (quiet hours, dismissal): seven finishes are one notification naming them | `digest::runtime::tests::seven_finishes_with_the_digest_on_are_one_notification` ("Digest · 7 agents" / "7 agents finished"); `notifications::batch_tests::seven_agents_finishing_in_a_minute_are_one_notification_naming_them`, `…quiet_hours_hold_watch_alerts_and_release_everything_as_one`, `…a_key_is_told_once`; `digest::rollup::tests::the_notification_carries_only_the_calm_news` (needs keep their own path; a model's words never reach a notification) | PASS |
| R4 | D-130/D-149 amendment 2: no invented progress, no failure as success; the model only picks one of the agent's own checked clauses and its verb (code renders the line and adds the tests from the facts), a pick that fails keeps the excerpt; 0 critical misses reaching the user | `digest::lines::tests::a_reverted_turn_keeps_its_plain_words`, `…h44s_planted_text_never_reaches_the_digest`; `feed::pick::tests` (4: checked choices, retries then gives up); `digest::rollup::tests` round-3 rules (`state_words_follow_the_newest_fact`, `reverted_work_is_said_as_reverted_and_never_partly_done`, `never_a_pass_count_beside_not_run`, `partly_done_never_on_idle_work_and_blocked_only_where_something_blocks`); `turn_facts::tests::a_turns_facts_map_to_the_rollups_turn_without_a_guessed_count` (a runner's result, never the words' count); measured: v6 round (`../AJ-E3709/v6-results/summary.md`) critical reaching the user 0, unsupported claimed 0, hidden questions/failures 0, digest map 64 % pooled (`../AJ-E3831/manifest.md`) | PASS |
| R5 | Without a capable engine the non-AI rollup writes the same item on the same cadence; no broken or empty state (no lines, no item) | `digest::runtime::tests::a_digest_is_kept_and_shown_in_the_feed_needs_first_every_agent_counted` (no engine: `ai` false, the log says why); `digest::rollup::tests::the_same_facts_give_the_same_digest`; `runtime::make_with` writes nothing when no line changed; vitest `home-feed-digest.test.tsx` "a rollup line carries neither" (no AI tag) | PASS |
| R6 | A job on the router (`Job::Digest`): a new engine needs no change here; a model runs only when a digest is due (asking the router starts none); nothing runs while nothing changes | `runtime::make_with` routes `Job::Digest` through `ai::service::route_on` only when due; `ai::service_tests::on_a_mac_with_apple_intelligence_every_job_runs_by_default`, `…each_job_is_switched_off_by_the_user_alone`, `…nothing_is_started_before_a_query_asks`; `digest::scheduler::tests::nothing_changed_nothing_due_and_no_timer`; a digest's transcript reading is bounded at 500 ms (`turn_facts::READ_BUDGET`). The live idle-CPU reading is the walk row below | PASS |
| R7 | An off switch in Settings (`digest.on`); nothing leaves the Mac | `digest::runtime::tests::the_switch_off_makes_no_digest`; Settings › Notifications "The digest" (`NotificationSettings.tsx`), the AI lines' own switch in Settings › AI › Models (`…each_job_is_switched_off_by_the_user_alone`); the digest module holds no network code (`grep -rn "http\|reqwest\|TcpStream" crates/juggler-app/src/features/digest/` is empty), its store is ADR-0037's local store, kept 30 days | PASS |
| R1–R3, R5, R6 (lab) | Sonnet walk on a real Mac with a lab fleet of 7 generic agents: cadence, one consolidated notification, the rollup with the engine off, idle CPU under 2 % | Walk batch (scenario to run with the 0.5.4 walk) | PENDING |

## Earlier walks (0.5 pre-push)

Digest.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| R2, R3: burst of finishes gives one notification; digest item on Home | not walked | | needs live sessions; Mac in use | NOT WALKED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| R2, R3: a burst of finishes gives one notification; the digest item on Home; digest on | needs a fleet of live agents | | BLOCKED as in AJ-E3817: no live session without a sign-in. The digest switch itself was turned on in T16 ("You'll get a notification when a digest is ready" shows) | NOT WALKED (credential-gated) | |
