# Evidence manifest: AJ-E3876 (usage readings kept fresh, D-197)

Built 2026-12-11 on release/0.5.9 (Opus). The maintainer's ruling: every Account's reading under 15
minutes, through each tool's own refresh route, never spending quota to read.

R1: PASS — `probe::due`: an Account is as fresh as its freshest folder; one older than 15 minutes
is asked through a folder not asked in that long, the stalest first; no "in use" gate.
`claude_limits_records::the_cadence_keeps_every_account_fresh_and_counts_its_folders_together`.

R2: PASS — Claude's `/usage` run: `DISABLE_AUTOUPDATER=1`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`,
`--no-session-persistence`, `--strict-mcp-config`, hooks off
(`limits_probe_tests::the_usage_run_turns_off_updates_and_other_traffic`). A run that reached the
model stops that build (`a_usage_run_that_reached_the_model_stops_that_build`;
`probe_guard::a_stopped_build_stays_stopped_until_it_changes`). Live, on the Dev lab CLI folder:
`/usage` answered with 0 turns, 0 cost, 0 tokens and no model use, exit 0, nothing on stderr.

R3: PASS (Codex: against a scripted app-server, not live-verified on a Codex account; Grok: not
live-verified) — `codex_app_server::codex_usage_is_asked_of_its_own_app_server_on_the_accounts_home`
(five-hour 12 %, weekly 40 %, plan "plus"); a folder a Codex process holds waits (`folder_in_use`).
Grok: `grok_usage` tests read `creditUsagePercent` only, and only while its service runs. No lab
account exists for either (the lab sign-ins are Claude and OpenCode).

R4: PASS (while away) — the app launch: `places::start::start_hidden` (`open -n -g -j`, the one
launcher), our pid only, 30 s cap, every 30 minutes per Account, one at a time, never on low
battery or with the lid closed, never for a running, kept-alive or moving profile; the watch is
tested on a scripted Mac (`quota::app_launch::tests`). The first lab on aij-test (a hidden launch
while the maintainer worked), from a Dev shell, by the route's own command with a clean environment
(only `CLAUDE_CONFIG_DIR` and its `--user-data-dir`), two runs:
- by `ps`, one main process with aij-test's folder; the maintainer's five Claude processes the
  same before and after; no process of ours left; no environment read;
- the app was no longer hidden at the first look (`LSLaunchedHidden=true`, `Hidden=false`), and in
  the second run it was frontmost within a second. Our watch quit it at once both times; no
  screenshot was taken (it was gone within a second), and the evidence is `lsappinfo`'s state;
- no usage reading arrived in that time (`plan-usage-history.json`'s newest unchanged);
- the app's own start wrote its usual state in aij-test's folder (caches, preferences), none of it
  read.
So guardrail 1 can't hold as a hidden launch. The maintainer chose "open it only when you're away"
(D-197): only while locked or idle 5 minutes; quit at once when the user comes back
(`quota::app_launch::tests::{the_user_coming_back_quits_it_at_once,not_telling_who_is_there_counts_as_back,away_is_locked_or_five_idle_minutes_and_back_is_input_unlocked}`).
The lab while away (aij-test, a bounded background watcher, 2026-12-11 18:14, idle 312 s): one
process with aij-test's folder; the reading came in 3 s after the launch (the newest had been from
2026-11-29); only our pid was quit; no aij-test process left; the maintainer's five Claude processes
the same before and after. The Claude adapter offers the route; the Settings switch is on by default.

R5: PASS — `READING_OLD_MS` is 15 minutes in Rust (`= probe::EVERY_MS`) and the UI: a reading past
it says its age on the Runway, Accounts, rings, room marks and Bot's rows and answers
(`old-readings.test.tsx`, `quota::headline_tests`).

R6: PASS — `probe::refresh_before_answer`, on Bot's live path before every question (no word
decides it): stale Accounts asked within 6 seconds, the background cadence's rules; a run still
going finishes on its own. Tests' models never start a tool. Only a route that has worked this start
is waited on (`probe::answerable`); one never asked or whose last run failed is the background's
(`claude_limits_records::a_question_with_no_refreshable_account_adds_no_wait`: <500 ms, not run).
Added time per answer: `/usage` on the Dev lab CLI folder 0.15-0.54 s, plus up to 1.2 s for its
reading to be read, at most once per Account per 15 minutes and only when the background hasn't got
there first. On the maintainer's shape (1 CLI-signed account, 6 app-only, 1 Codex): the six app-only
folders end `signed_out` and are never waited on; Codex waits only when its route has worked and no
Codex process holds its folder; so at most the one CLI account's run, about 0.2-1.7 s, once per
15 minutes, usually none. A persona world (fixture folders, no tools) adds none: nothing is asked.

Tests: quota, Bot, AI, reports, learning, watches, subscriptions and notifications lib tests; the
adapters' tests; workspace clippy; tsc; ui-lint; UI suite.

## 0.5.10 (usability review, 2026-12-14, release/0.5.10, Opus)

The switch was disabled only while its value loaded, so with no Claude app profile it read as a
choice that does nothing. Now the backend says why it can't act (`quota_app_launch_block`), by the
rule the launch picks a profile with; sharing that rule found the launch could pick a profile seen
running but never added (D-84), which it no longer does.

| R | Verdict | Proof |
|---|---|---|
| R7 | PASS | `quota::app_launch::tests::the_switch_says_why_it_cannot_act` (no profile: none at all, the app's default profile only, an offer never added, no app that refreshes by opening; every profile kept alive; one closed-able profile: none) and `a_fresh_mac_has_no_profile_to_open` (the real registry: the Claude app refreshes by opening; nothing added says no profile). `ui/src/screens/settings/accounts-pane-tools.test.tsx` (3): disabled with "Nothing to open yet…" and Add apps opening `found` (Settings › Desktop apps › Add apps), the hint still saying what on does; kept alive: the reason alone; able: no line, not disabled. Gallery `_gallery/99-usage-readings/{no-profile,all-kept-alive}-1280-{dark,light}.png`, axe clean, checked by eye. |
