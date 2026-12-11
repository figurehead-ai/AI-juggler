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

R4: BUILT, NOT OFFERED — the hidden launch: `places::start::start_hidden` (`open -n -g -j`, the one
launcher), our pid only, 30 s cap, every 30 minutes per Account, one at a time, never on low
battery, lid closed or screen locked, never for a running, kept-alive or moving profile; the watch
is tested on a scripted Mac (`quota::app_launch::tests`). The lab on aij-test, from a Dev shell, by
the route's own command with a clean environment (only `CLAUDE_CONFIG_DIR` and its
`--user-data-dir`), two runs:
- by `ps`, one main process with aij-test's folder; the maintainer's five Claude processes the
  same before and after; no process of ours left; no environment read;
- the app was no longer hidden at the first look (`LSLaunchedHidden=true`, `Hidden=false`), and in
  the second run it was frontmost within a second. Our watch quit it at once both times; no
  screenshot was taken (it was gone within a second), and the evidence is `lsappinfo`'s state;
- no usage reading arrived in that time (`plan-usage-history.json`'s newest unchanged);
- the app's own start wrote its usual state in aij-test's folder (caches, preferences), none of it
  read.
So guardrail 1 can't hold: the Claude adapter doesn't offer the route, and the Settings switch shows
off and disabled with the reason. A brief visible opening instead is the maintainer's call.

R5: PASS — `READING_OLD_MS` is 15 minutes in Rust (`= probe::EVERY_MS`) and the UI: a reading past
it says its age on the Runway, Accounts, rings, room marks and Bot's rows and answers
(`old-readings.test.tsx`, `quota::headline_tests`).

R6: PASS — `probe::refresh_before_answer`, on Bot's live path before every question (no word
decides it): stale Accounts asked within 6 seconds, the background cadence's rules; a run still
going finishes on its own. Tests' models never start a tool.

Tests: quota, Bot, AI, reports, learning, watches, subscriptions and notifications lib tests; the
adapters' tests; workspace clippy; tsc; ui-lint; UI suite.
