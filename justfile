# AI Juggler — developer tasks. Standards: docs/plan/QUALITY.md.
# `just verify` is the local gate; CI runs the same checks.

default: verify

# CLT-only macOS machines need the Swift-bridge link shim (no-op
# elsewhere; see scripts/ensure_swift_runtime.sh).
swift-flags := if os() == "macos" { `./scripts/ensure_swift_runtime.sh | tail -1 | sed 's/^RUSTFLAGS=//'` } else { "" }
export RUSTFLAGS := swift-flags

# CI's verify on this Mac: the static checks (CI's `static` job), then
# every test (CI's test partitions, doctests and the dev-bridge job);
# scripts/ci_parity.py keeps the two in step.
# Full local gate — everything CI's verify enforces.
verify:
    just verify-static
    just verify-tests

# Preflight runs these first and stops at a failure (they took minutes
# to find what a 55-minute run found, #198).
# The checks that run no test, cheapest first: lints, fmt, clippy ×3, rustdoc, cargo-deny.
# Every line of a gate, carrying on past failures, then every failure listed
# (nested `just X` lines expanded too): `just keep-going verify-static`.
# Use it whenever a gate may hold more than one problem (D-137).
keep-going recipe:
    python3 scripts/keep_going.py {{recipe}}

verify-static:
    ./scripts/ensure_swift_runtime.sh > /dev/null
    just evidence
    just terminology
    python3 scripts/rust_tests.py --selftest
    python3 scripts/bundle_check.py --selftest
    bash scripts/qa/lab_env.sh --selftest
    python3 -I scripts/qa/bot_real_model_facts.py selftest
    # D-194 (2026-12-09): the UI typecheck, so a type break can't pass static.
    # Never a silent pass: without ui/node_modules it fails, unless the
    # caller typechecks itself after its UI install (scripts/preflight.sh
    # sets AIJ_UI_CHECKS_LATER=1: `pnpm build` is `tsc -b && vite build`;
    # light's and static's `ui: tsc`).
    if [ -d ui/node_modules ]; then cd ui && ./node_modules/.bin/tsc -b --noEmit; elif [ "${AIJ_UI_CHECKS_LATER:-}" = 1 ]; then echo "ui typecheck: runs after the UI install (the preflight's)"; else echo "ui typecheck: ui/node_modules missing, so the UI typecheck can't run: pnpm --dir ui install --offline, then run this again" >&2; exit 1; fi
    just tool-literals
    just ai-broker
    just bot-tools
    just platform
    just webview
    python3 scripts/guard_fixture_same.py --selftest
    python3 scripts/guard_fixture_same.py
    # AJ-E3872: guide pages that may be stale (a report; it never fails).
    python3 -I scripts/guide_staleness.py --selftest
    python3 -I scripts/guide_staleness.py
    python3 scripts/portable_paths.py --selftest
    python3 scripts/gate_flaky.py --selftest
    python3 scripts/portable_paths.py
    python3 scripts/spawn_lint.py --selftest
    python3 scripts/spawn_lint.py
    python3 scripts/cleartext_lint.py --selftest
    python3 scripts/cleartext_lint.py
    python3 scripts/env_read_lint.py --selftest
    python3 scripts/env_read_lint.py
    python3 -I scripts/gyrus_budgets.py --selftest
    python3 -I scripts/growing_list_lint.py --selftest
    python3 -I scripts/growing_list_lint.py
    python3 -I scripts/testing_provenance_lint.py --selftest
    python3 -I scripts/testing_provenance_lint.py
    python3 -I scripts/kill_by_port_lint.py --selftest
    python3 -I scripts/kill_by_port_lint.py
    # Bot memory v2 §4: kinds are data (no new match over kind names outside the registry).
    python3 -I scripts/check_kinds_as_data.py --selftest
    python3 -I scripts/check_kinds_as_data.py
    scripts/heavy.sh --selftest
    python3 scripts/helper_identity_lint.py --selftest
    python3 scripts/helper_identity_lint.py
    python3 scripts/migration_clash.py --selftest
    python3 scripts/migration_clash.py
    python3 scripts/js_number_lint.py --selftest
    python3 scripts/js_number_lint.py
    python3 scripts/architecture_fresh.py --selftest
    python3 scripts/architecture_fresh.py
    just structure
    python3 scripts/fuzz_light.py --selftest
    python3 scripts/fuzz_light.py
    just task-counts
    just stats-doc
    just polling-audit
    just release-selftest
    python3 scripts/capabilities.py check
    python3 scripts/tool_versions.py --selftest
    python3 scripts/claude_compat_check.py --selftest
    LC_ALL=en_US.UTF-8 ./scripts/qa/runtime_lab_snapshot.sh selftest
    just qa-kit
    python3 scripts/ci_parity.py --selftest
    python3 scripts/ci_parity.py
    python3 scripts/visual_specs_check.py --selftest
    python3 -I scripts/visual_gate_matched.py --selftest
    python3 scripts/visual_specs_check.py
    # Dead and copied code (knip, jscpd), found while a batch is built, not only at the preflight; it needs the UI's packages (CI runs it in `ui`).
    # Never a silent pass (0.5.10: a fresh worktree has no ui/node_modules, and AJ-E3888's copies passed its static run): without the packages it fails, unless the caller runs it itself after its UI install (scripts/preflight.sh sets AIJ_UI_CHECKS_LATER=1).
    if [ -d ui/node_modules ]; then python3 scripts/debt_baseline.py; elif [ "${AIJ_UI_CHECKS_LATER:-}" = 1 ]; then echo "debt-baseline: runs after the UI install (the preflight's 'ui: dead and copied code' step)"; else echo "debt-baseline: ui/node_modules missing, so the dead- and copied-code check can't run: pnpm --dir ui install --offline, then run this again" >&2; exit 1; fi
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy --workspace --all-targets --no-default-features -- -D warnings
    cargo clippy -p juggler-app --all-targets --features lab-bridge -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
    just supply-chain
    just stats-events
    cargo deny check
    cargo deny --manifest-path crates/juggler-local-ai/Cargo.toml check

# nextest: .config/nextest.toml (a process per test, the timing-sensitive
# ones apart, no retries); nextest doesn't run doctests, cargo test does.
# Every test: nextest, the doctests, the dev-bridge tests, no fixture left running.
verify-tests:
    python3 scripts/disk_guard.py "verify-tests"
    cargo nextest run --workspace --no-fail-fast
    ./scripts/ts_types_fresh.sh
    cargo test --workspace --doc
    just dev-bridge-tests
    ./scripts/leaked_fixtures.sh
    just dev-bridge-check
    just floor-harness-check

# ADR-0038 §3: the world model's exact budgets (factor 1), in the thread's
# CPU time, in a release build, one size at a time, on the reference Mac:
# 10k links by the budgets; at 100k and 1M each operation within its
# budget or, past it, within 1.1x the last release tag's gyrus by an
# interleaved A/B, every run (amended 2026-12-15 and 2026-12-16;
# scripts/gyrus_budgets.py says how). CI runs the
# suite at a stated runner factor (AIJ_BUDGET_FACTOR=4).
gyrus-budgets:
    python3 -I scripts/gyrus_budgets.py

# The test bridge's own tests (docs/qa/DEV-BRIDGE.md), read-only and with
# the lab write mode (ADR-0027).
dev-bridge-tests:
    cargo test -p juggler-app --features dev-bridge --lib dev_bridge
    cargo test -p juggler-app --features lab-bridge --lib dev_bridge

# Preflight's fast mode passes the packages scripts/affected_crates.py names.
# The tests (and doctests) of some packages only.
test-packages +packages:
    python3 scripts/disk_guard.py "test-packages"
    cargo nextest run --no-fail-fast {{ prepend("-p ", packages) }}
    cargo test --doc {{ prepend("-p ", packages) }}

# ADR-0025: release notes, the static checks (stops at a failure), the
# tests of the packages the change can affect, vitest and the UI build,
# at low priority on a snapshot of the commit; GitHub runs every gate.
# Stamps the commit for scripts/hooks/pre-push and `just merge`.
preflight base="origin/main":
    ./scripts/preflight.sh --base {{base}}

# `just verify`, the UI job, the world model's budgets, and the visual and
# a11y gates when ui/ changed. Heavy (hours), opt-in: the old whole-of-CI
# run on this Mac, stamped like `preflight`, for when GitHub can't be
# used. A merge never needs it (D-199): GitHub's CI on the pull request
# and `preflight-static` are the merge's gate.
# The whole of CI on this Mac (hours; opt-in, never needed for a merge).
preflight-full base="origin/main":
    ./scripts/preflight.sh --full --base {{base}}

# CI's three clippy variants on Linux, in a container. Opt-in (also
# `scripts/preflight.sh --linux`): Linux checks are advisory until Linux's
# first release (D-52); the macOS clippy in `verify-static` gates.
linux-clippy:
    ./scripts/linux_clippy.sh

# What the pre-push hook runs on a push to any branch but main: the notes,
# the static checks, the UI's lint and the copied-code check; no tests.
# The local half of the merge's gate (`just merge`).
preflight-static base="origin/main":
    ./scripts/preflight.sh --static --base {{base}}

# Ready, then a merge commit pinned to its head, only when GitHub's CI
# passed that head (verify; Happo's review when it posted one) and a
# local preflight (`preflight-static` at least) did. `--rerun-failed`
# re-runs only the failed jobs; `--dry-run` says what it would do.
# Nightly cuts the next version from main each night (nightly.yml).
# Merge a feature or fix's pull request into main (D-199; docs/RELEASING.md).
merge pr *args:
    ./scripts/merge_pr.sh {{pr}} {{args}}

alias release-merge := merge

# The light check (2026-11-11: CI is the heavy gate and builds the
# release candidate): static, the changed packages' tests, vitest for the
# changed UI files, lint, tsc. Stamped like `preflight`. Its base: the
# branch's upstream unless `--base REF` is given.
preflight-light *args:
    ./scripts/preflight.sh --light {{args}}

# The pre-push hook: the static checks on a push to any branch; a direct
# push to main (never the way in: `just merge`) needs preflight-full.
hooks:
    git config core.hooksPath scripts/hooks

# D-20 / D-24: the release scripts' self-tests (versions, what ships,
# nightly notes, channel requirements, usage stats collected). A release
# only runs them for real once a night.
# AJ-E2323 R2: the move's full-disk faults on a real (temporary) 400 MB disk
# image; opt-in, so routine test runs on a shared Mac stay light. Run once
# per release candidate.
move-faults:
    cargo test --offline -p juggler-handover --test move_faults -- --ignored --test-threads=1

release-selftest:
    python3 scripts/gate_passed.py --selftest
    python3 scripts/keep_going.py --selftest
    python3 scripts/disk_guard.py --selftest
    python3 scripts/trim_target.py --selftest
    python3 scripts/affected_crates.py --selftest
    python3 scripts/ci_scope.py --selftest
    python3 scripts/ci_scope.py --check
    python3 scripts/release_version.py --selftest
    python3 scripts/release_ships.py --selftest
    python3 scripts/ci_green.py --selftest
    python3 scripts/nightly_notes.py --selftest
    python3 scripts/downgrade_note.py --selftest
    python3 scripts/promotion_rules.py --selftest
    python3 scripts/stats_config_check.py --selftest
    python3 scripts/apple_retry.py --selftest
    bash scripts/sign_macos.sh --selftest
    bash scripts/ci/test_archive.sh --selftest
    python3 scripts/updater_sig_check.py --selftest
    python3 scripts/plugin_package.py --selftest
    python3 scripts/release_scope.py --selftest
    python3 scripts/gate_watch.py --selftest
    python3 -I scripts/qa/compat_run.py --selftest
    python3 scripts/release_scope.py report 0.4 >/dev/null
    python3 scripts/signoff_record.py --selftest

# AJ-E809: the weekly dogfood report from runs.csv (exit 1 until beta-exit is met).
dogfood-report:
    python3 scripts/dogfood_report.py

# AJ-E805: the load proof on the reference Mac — SPEC budgets plus the
# >10 % regression rule against ui/tests/visual/load-baseline.json;
# writes docs/qa/evidence/AJ-E805/ui-load.json and the load captures.
load-gate:
    cd ui && AJ_LOAD_GATE=1 pnpm exec playwright test tests/visual/load.spec.ts
    # 0.5.5 J20: the growing lists' fps, rows mounted and heap (docs/qa/evidence/0.5.5-J20/stress-*.json)
    cd ui && AJ_LOAD_GATE=1 AJ_STRESS=1 pnpm exec playwright test tests/visual/growing-lists-stress.spec.ts --grep-invert bot-thread
    # AJ-E1906: 200 task rows in under 100 ms (a wall clock, so timed here only).
    cd ui && AJ_LOAD_GATE=1 pnpm exec vitest run src/pages/tasks/tasks.test.tsx -t "200 tasks"
    # AJ-E817: the palette's open and keystroke budgets (AJ-E2901).
    cd ui && AJ_LOAD_GATE=1 pnpm exec vitest run src/components/palette/palette-timing.test.ts
    cargo test -p juggler-app --test load_budgets -- --nocapture
    cargo test -p juggler-app --test load_budgets -- --ignored --test-threads=1 --nocapture
    cargo test -p juggler-handover --test pack_load -- --nocapture
    # AJ-E2902: "Usage cost cuts, 2,000 sessions", and the dollars reconciled.
    cargo test -p juggler-app --test cost_cuts_load -- --ignored --nocapture
    # AJ-E817: tokens/min over 100k events, the old 5 ms budget reported only.
    cargo test -p juggler-core --test quality_signals -- --ignored --nocapture

# The system's own file events reach the folder wake (not in the default
# run: FSEvents' delivery time is the OS's, minutes on a loaded Mac; the
# product never waits on it, each user's fallback bounds a change's delay).
fs-events-live:
    cargo test -p juggler-adapters --lib folder_wake -- --ignored --nocapture

# AJ-E3013: the desktop-member host checks against this Mac's running
# Claude app, read-only (they read processes, code signatures, the app's
# fuse wire, and ask who holds one profile lock; they start, lock and
# change nothing). Each release candidate runs them (docs/qa/0.4-walks/
# release-candidate.md §2), so a Claude app update that breaks one is
# caught before the release. Needs the Claude app running, with a
# Code-tab session.
desktop-host-checks:
    cargo test -p juggler-platform --lib -- --ignored --exact code_sign::tests::the_installed_claude_app_and_its_claude_code_pass safe_fs::tests::the_running_claude_app_holds_its_instances_storage_lock
    cargo test -p juggler-app --lib -- --ignored --exact features::agent_bridge::attest::tests::the_running_claude_apps_profiles_pass_the_instance_checks
    cargo test -p juggler-adapters --lib -- --exact claude_peer::tests::the_installed_claude_apps_fuses_stay_off

# AJ-E805: every sub-second timer or sleep in shipped code says why.
polling-audit:
    python3 scripts/polling_audit.py > /dev/null

# Usage-statistics doc gate (AJ-E1106): docs/usage-stats.md is generated
# from stats/schema.v1.json and must not drift.
stats-doc:
    python3 scripts/gen_usage_stats_doc.py --check

# Usage-statistics types gate (AJ-E1102): the typed events are generated
# from the schema, and the `stats` feature really leaves the crate out.
stats-events:
    python3 scripts/gen_stats_events.py --check
    ./scripts/stats_feature_check.sh

# Evidence-store gate (AJ-E801): link resolution + secret scan + index freshness.
# AJ-E2814 (D-57): every gallery family's captures have a critique written
# for them (its allowlist of older families only shrinks).
# AJ-E3872: the guide pages Bot answers from that may be stale, to read
# before a release (a report; it never fails).
guide-staleness:
    python3 -I scripts/guide_staleness.py

evidence:
    ./scripts/evidence_check.sh
    python3 scripts/critique_check.py --selftest
    python3 scripts/critique_check.py
    # 0.5.10: no selftest's git acts on the repo a hook runs for (one made the shared repo bare).
    python3 scripts/scratch_git_check.py

# Terminology gate (AJ-E108): legacy user-facing nouns cannot creep back;
# AJ-E1535: nor can developer words on screen (its allowlist only shrinks);
# AJ-E2801: nor a system select, checkbox or radio outside the shared controls;
# AJ-E1550: nor a bright line outside focus, hover or attention (PAT-SURF);
# AJ-E1558: nor a Settings, edit or picker choice built from neutral tokens alone (D-126).
terminology:
    ./scripts/terminology_lint.sh
    python3 scripts/plain_words_lint.py --selftest
    python3 scripts/plain_words_lint.py
    python3 scripts/native_controls_lint.py --selftest
    python3 scripts/native_controls_lint.py
    python3 scripts/design_tokens_lint.py --selftest
    python3 scripts/design_tokens_lint.py
    python3 scripts/rich_mode_lint.py --selftest
    python3 scripts/rich_mode_lint.py
    python3 scripts/text_input_lint.py --selftest
    python3 scripts/text_input_lint.py
    python3 scripts/private_data_lint.py --selftest
    python3 scripts/private_data_lint.py
    python3 scripts/hooks/private_terms.py --selftest
    python3 scripts/qa/anonymize.py --selftest
    python3 scripts/qa/presence_check.py --selftest
    python3 -I scripts/qa/lab_seed_worktrees.py --selftest
    python3 scripts/png_metadata_lint.py --selftest
    python3 scripts/png_metadata_lint.py
    python3 scripts/docs_links_check.py

# AJ-E1525 (ADR-0019 §5): no tool-id literal outside the adapters; the
# allowlist of today's sites only shrinks.
tool-literals:
    python3 scripts/tool_literal_lint.py --selftest
    python3 scripts/tool_literal_lint.py

# AJ-E3835 (ADR-0041 §8): no AI engine call, name or helper start
# outside the broker and the engines; no allowlist.
ai-broker:
    python3 scripts/ai_broker_lint.py --selftest
    python3 scripts/ai_broker_lint.py

# AJ-E3836 (ADR-0040 §3.1): Bot's tools and agent loop reach only read
# paths; nothing in them writes.
bot-tools:
    python3 scripts/bot_tools_lint.py --selftest
    python3 scripts/bot_tools_lint.py

# AJ-E2003: the web views' capabilities, CSP, navigation guard and the
# one browser opener stay narrow.
webview:
    python3 scripts/webview_lint.py --selftest
    python3 scripts/webview_lint.py

# Cross-platform readiness (docs/research/cross-platform-readiness.md §5.1):
# no new macOS- or Unix-only assumption outside the platform seams; the
# allowlist of today's sites only shrinks.
platform:
    python3 scripts/platform_lint.py --selftest
    python3 scripts/platform_lint.py
    python3 scripts/keychain_lint.py --selftest
    python3 scripts/keychain_lint.py
    python3 scripts/os_prompt_lint.py --selftest
    python3 scripts/os_prompt_lint.py
    python3 scripts/stand_in_app_lint.py --selftest
    python3 scripts/stand_in_app_lint.py

# AJ-E2011 (ENGINEERING-GUIDE A1/A6, A3/T1/I3/I4, C.10): the crate graph,
# the IPC rules and the size budget; and no new direct read of the
# machine's disk or memory outside a seam (#198). Each allowlist only
# shrinks.
structure:
    python3 scripts/check_layering.py --selftest
    python3 scripts/check_layering.py
    python3 scripts/ipc_audit.py --selftest
    python3 scripts/ipc_audit.py
    python3 scripts/size_budget.py --selftest
    python3 scripts/size_budget.py
    python3 scripts/allow_reasons.py --selftest
    python3 scripts/allow_reasons.py
    python3 scripts/machine_state_lint.py --selftest
    python3 scripts/machine_state_lint.py

# Trim a shared build target safely (dry run unless --apply): older copies of
# each artifact past 3 h and old incremental folders; refuses while a build
# uses it. Run after every merge, RC build and big agent build (2026-11-19).
trim-target dir *flags:
    python3 scripts/trim_target.py {{dir}} {{flags}}

# The docs that quote task counts and ranges agree with the epic files.
task-counts:
    python3 scripts/check_task_counts.py --selftest
    python3 scripts/check_task_counts.py
    python3 scripts/trim_target.py --selftest

# UI gate (AJ-E806): typecheck + build. Visual (AJ-E803) and a11y (AJ-E804)
# gates attach to UI-changing PRs; perf (AJ-E805) at milestones.
ui:
    pnpm --dir ui lint
    pnpm --dir ui build

fmt:
    cargo fmt --all

lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy --workspace --all-targets --no-default-features -- -D warnings

test:
    python3 scripts/disk_guard.py "test"
    cargo nextest run --workspace
    cargo test --workspace --doc

# Real Claude Code and Codex on accounts whose owner agreed, in a new
# throwaway project: it spends a little usage and adds the lab's sessions
# to the accounts. Arguments: a new project folder, two Claude config
# folders, a Codex home, and the report's path (keep it out of the
# repository: it holds real paths). `probe` names the probe MCP server and
# skill the set-up step is checked with (planted on A, removed after). Each
# hop's measured fidelity is written beside the report (`<out>.fidelity.md`).
# AJ-E1539: the live switching lab (read the test's header first).
switch-lab project claude_a claude_b codex out probe="aij-lab-probe":
    cargo test -p juggler-app --test switch_lab_live --no-run
    ./scripts/qa/lab_env.sh \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{project}}" \
      AIJ_LAB_CLAUDE_A="{{claude_a}}" AIJ_LAB_CLAUDE_B="{{claude_b}}" \
      AIJ_LAB_CODEX="{{codex}}" AIJ_LAB_OUT="{{out}}" AIJ_LAB_PROBE="{{probe}}" \
      cargo test -p juggler-app --test switch_lab_live -- --ignored --nocapture switch_lab_live --exact

# D-51 in the live lab: a note planted in Claude A's notes for the throwaway
# project travels to B (ticked, then undone) and into Codex's handover (ticked).
switch-lab-notes project claude_a claude_b codex out:
    cargo test -p juggler-app --test switch_lab_live --no-run
    ./scripts/qa/lab_env.sh AIJ_LAB_SUITE=notes \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{project}}" \
      AIJ_LAB_CLAUDE_A="{{claude_a}}" AIJ_LAB_CLAUDE_B="{{claude_b}}" \
      AIJ_LAB_CODEX="{{codex}}" AIJ_LAB_OUT="{{out}}" \
      cargo test -p juggler-app --test switch_lab_live -- --ignored --nocapture switch_lab_notes_live --exact

# D-127 in the live lab: Claude → Claude, Copy and Move, every area checked
# with no model call on B (only A spends, with file checkpoints on).
switch-lab-c2c project claude_a claude_b out probe="aij-lab-probe":
    cargo test -p juggler-app --test switch_lab_live --no-run
    ./scripts/qa/lab_env.sh AIJ_LAB_SUITE=c2c AIJ_LAB_FILE_HISTORY=1 \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{project}}" \
      AIJ_LAB_CLAUDE_A="{{claude_a}}" AIJ_LAB_CLAUDE_B="{{claude_b}}" \
      AIJ_LAB_OUT="{{out}}" AIJ_LAB_PROBE="{{probe}}" \
      cargo test -p juggler-app --test switch_lab_live -- --ignored --nocapture switch_lab_c2c_live --exact

# D-127's "the target answers", the other way round (the maintainer,
# 2026-11-19): conversation `source`, already on claude_from (no turn there),
# copied by the switch to claude_to, which answers from it (one turn on TO).
switch-lab-c2c-answer project claude_from claude_to source out:
    cargo test -p juggler-app --test switch_lab_live --no-run
    ./scripts/qa/lab_env.sh AIJ_LAB_SUITE=c2c-answer \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{project}}" \
      AIJ_LAB_CLAUDE_FROM="{{claude_from}}" AIJ_LAB_CLAUDE_TO="{{claude_to}}" \
      AIJ_LAB_SOURCE="{{source}}" AIJ_LAB_OUT="{{out}}" \
      cargo test -p juggler-app --test switch_lab_live -- --ignored --nocapture switch_lab_c2c_answer_live --exact

# AJ-E1539 labs 12+ (0.1.8): switches from a session another app runs and the
# old path, on one Claude profile and the Codex home (see switch_lab_live.rs).
switch-lab-outside root claude codex out probe="aij-lab-probe" journeys="j1,j2,j3":
    cargo test -p juggler-app --test switch_lab_live --no-run
    ./scripts/qa/lab_env.sh AIJ_LAB_SUITE=outside \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{root}}" \
      AIJ_LAB_CLAUDE_A="{{claude}}" AIJ_LAB_CODEX="{{codex}}" AIJ_LAB_OUT="{{out}}" \
      AIJ_LAB_PROBE="{{probe}}" AIJ_LAB_JOURNEYS="{{journeys}}" \
      cargo test -p juggler-app --test switch_lab_live -- --ignored --nocapture switch_lab_outside_live --exact

# AJ-E1803 / AJ-E1902: the live agent labs, messaging or tasks (read the
# header of crates/juggler-app/tests/agent_labs_live.rs first). Real Claude
# Code (one profile, in place) and Codex (its home, in place) in a new
# throwaway project; `out` (a new folder, 0700) gets the report, the
# bridge's logs and the before/after snapshots (names, sizes and times only).
# claude_b (optional): a second lab Claude profile, for the tasks lab's
# switch step.
agent-lab suite project claude codex out claude_b="":
    cargo build -p juggler-agentbridge --bin juggler-agent
    cargo test -p juggler-app --test agent_labs_live --no-run
    mkdir -p "{{out}}" && chmod 700 "{{out}}"
    AJ_LAB_OUT="{{out}}" ./scripts/qa/runtime_lab_snapshot.sh take before-{{suite}} "{{claude}}" "{{codex}}" {{ if claude_b != "" { quote(claude_b) } else { "" } }}
    ./scripts/qa/lab_env.sh AIJ_LAB_SUITE="{{suite}}" \
      AIJ_LAB_DATA="$(mktemp -d)/data" AIJ_LAB_PROJECT="{{project}}" \
      AIJ_LAB_CLAUDE="{{claude}}" AIJ_LAB_CODEX="{{codex}}" AIJ_LAB_OUT="{{out}}" \
      {{ if claude_b != "" { "AIJ_LAB_CLAUDE_B=" + quote(claude_b) } else { "" } }} \
      AIJ_LAB_AGENT="${CARGO_TARGET_DIR:-$(pwd)/target}/debug/juggler-agent" \
      cargo test -p juggler-app --test agent_labs_live -- --ignored --nocapture agent_lab_live --exact; \
      status=$?; \
      AJ_LAB_OUT="{{out}}" ./scripts/qa/runtime_lab_snapshot.sh take after-{{suite}} "{{claude}}" "{{codex}}" {{ if claude_b != "" { quote(claude_b) } else { "" } }}; \
      AJ_LAB_OUT="{{out}}" ./scripts/qa/runtime_lab_snapshot.sh diff before-{{suite}} after-{{suite}} > "{{out}}/snapshot-{{suite}}.txt"; \
      exit $status

# AJ-E808: render the provider-pair fidelity register (a test fails on drift).
fidelity-register:
    mkdir -p docs/qa/evidence/AJ-E808
    cargo run -q -p juggler-handover --example fidelity_register > docs/qa/evidence/AJ-E808/register.md

# AJ-E210: regenerate the E2 validation gate report from the matrix.
e2-gate:
    ./scripts/e2_gate_report.sh > docs/qa/gate-E2-validation.md

# AJ-E710: the Fleet gate's automated portion, filed as evidence.
gate-e7:
    mkdir -p docs/qa/evidence/AJ-E710
    ./scripts/gate_e7.sh > docs/qa/evidence/AJ-E710/automated-$(date +%Y-%m-%d).md

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# AI Juggler Dev (D-23) has its own data folder, Keychain items, Fleet port
# and single-instance lock: it runs next to an installed AI Juggler or AI
# Juggler Nightly and never touches their data.
# Run the app as AI Juggler Dev (UI hot-reload + Rust rebuild on change).
dev: dev-icon agent-bridge
    cargo tauri dev --config crates/juggler-app/tauri.dev.conf.json

# AJ-E1704: the agent bridge beside the dev build's executable (where the
# app looks for it; a release bundle carries it in Contents/MacOS).
agent-bridge:
    cargo build -q -p juggler-agentbridge --bin juggler-agent

# AJ-E1531: the replica, a throwaway HOME shaped like a heavy real user's
# Mac, for every walk and journey. It refuses a HOME that isn't a replica.
replica_home := env_var_or_default("AIJ_REPLICA_HOME", "/tmp/aij-replica")
target_dir := env_var_or_default("CARGO_TARGET_DIR", "target")

# AJ-E3301: the 0.4 validation kit's own checks — the scenario files, the
# pools and Accounts reference models and the all-pairs arrays (current, every pair covered).
qa-kit:
    python3 -I scripts/qa/scenario.py --selftest
    python3 -I scripts/qa/scenario.py check
    python3 -I scripts/qa/pool_oracle.py --selftest
    python3 -I scripts/qa/account_oracle.py --selftest
    python3 -I scripts/qa/pairwise.py --selftest
    python3 -I scripts/qa/pairwise.py check
    python3 -I scripts/qa/lab_dev_place.py --selftest

# AJ-E3301: a scenario's lab: setup | open | teardown, e.g. `just lab-scenario setup P3`.
lab-scenario cmd id:
    scripts/qa/lab_scenario.sh {{cmd}} {{id}}

# AJ-E3870, every release from 0.5.9 (docs/RELEASING.md, Each release): the
# "back after a night away" walk's lab, NA1. `just night-away walk <app>` seeds it and
# replays the night through the app's own report runner (five or more Bot
# reports posted since a last look 11 h back), then opens AI Juggler Dev on
# it: the release candidate's app (`scripts/qa/fetch_rc.sh <sha>` prints its
# path) or a local Dev build. Walk docs/qa/0.5-walks/NA1.md; then
# `just night-away teardown`.
night-away action="walk" app="":
    #!/usr/bin/env bash
    set -euo pipefail
    lab=/tmp/aij-lab-na1
    case "{{action}}" in
      walk)
        [ -e "$lab" ] && scripts/qa/lab_scenario.sh teardown NA1 --home "$lab"
        scripts/qa/lab_scenario.sh setup NA1 --home "$lab"
        if [ -n "{{app}}" ]; then export AIJ_DEV_APP="{{app}}"; fi
        scripts/qa/lab_scenario.sh open NA1 --home "$lab"
        echo "night-away: walk docs/qa/0.5-walks/NA1.md (every lens and the Reports view, light and dark), then: just night-away teardown"
        ;;
      teardown) scripts/qa/lab_scenario.sh teardown NA1 --home "$lab" ;;
      *) echo "night-away: walk [app] | teardown" >&2; exit 2 ;;
    esac

# Build the replica HOME (AIJ_REPLICA_HOME, default /tmp/aij-replica).
replica:
    python3 -I scripts/replica.py build --home {{replica_home}}

# AJ-E3210: the split folder (a Claude app profile and its CLI on two
# sign-ins, the app wrote last), added to the replica.
replica-split:
    python3 -I scripts/replica.py split --home {{replica_home}}

# Live sessions on the replica while a walk runs (Ctrl-C stops them all).
replica-live minutes="60" *args="":
    cargo build -q -p juggler-adapters --bins
    python3 -I scripts/replica.py live --home {{replica_home}} --harness {{target_dir}}/debug/fake-harness --desktop {{target_dir}}/debug/fake-desktop --minutes {{minutes}} {{args}}

# Compare the backend's read models with the oracle on the replica (AJ-E1529).
# The replica's stand-in apps out of LaunchServices' records, then deleted
# (before removing a replica home by hand).
replica-teardown:
    python3 -I scripts/replica.py teardown --home {{replica_home}}

replica-oracle:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test -q -p juggler-app --test qa_real_readonly --no-run 2> /dev/null
    bin=$(ls -t {{target_dir}}/debug/deps/qa_real_readonly-* | grep -v '\.d$' | sed -n 1p)
    work=$(mktemp -d)
    env -i HOME={{replica_home}} USER="$USER" TMPDIR="$TMPDIR" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        AIJ_QA_REAL_DATA="$work/data" AIJ_QA_REAL_OUT="$work/harness.json" AIJ_QA_ICONS=1 "$bin" --ignored --nocapture > "$work/harness.log" 2>&1
    dirs=()
    for d in {{replica_home}}/.claude-*/; do dirs+=(--claude-dir "$d"); done
    for d in {{replica_home}}/.codex-*/; do dirs+=(--codex-dir "$d"); done
    HOME={{replica_home}} python3 -I scripts/qa/real_truth.py "${dirs[@]}" --compare "$work/harness.json"
    rm -rf "$work"

# L2 for pools on the replica (AJ-E3304): the reference model's scenario
# made through the Pools commands, every session's Pools tab checked.
replica-pools:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test -q -p juggler-app --test pools_l2 --no-run 2> /dev/null
    bin=$(ls -t {{target_dir}}/debug/deps/pools_l2-* | grep -v '\.d$' | sed -n 1p)
    work=$(mktemp -d)
    python3 -I scripts/replica.py truth --home {{replica_home}} > "$work/truth.json"
    python3 -I scripts/qa/pool_oracle.py l2-setup --truth "$work/truth.json" > "$work/setup.json"
    env -i HOME={{replica_home}} USER="$USER" TMPDIR="$TMPDIR" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        AIJ_QA_REAL_DATA="$work/data" AIJ_QA_POOLS="$work/setup.json" AIJ_QA_REAL_OUT="$work/harness.json" "$bin" --ignored --nocapture > "$work/harness.log" 2>&1 || { tail -40 "$work/harness.log"; exit 1; }
    python3 -I scripts/qa/pool_oracle.py l2-check --truth "$work/truth.json" --setup "$work/setup.json" --harness "$work/harness.json"
    rm -rf "$work"

# The replica as the UI's Playwright fixture, made by the backend's readers.
replica-fixture:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test -q -p juggler-app --test qa_real_readonly --no-run 2> /dev/null
    bin=$(ls -t {{target_dir}}/debug/deps/qa_real_readonly-* | grep -v '\.d$' | sed -n 1p)
    work=$(mktemp -d)
    env -i HOME={{replica_home}} USER="$USER" TMPDIR="$TMPDIR" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        AIJ_QA_REAL_DATA="$work/data" AIJ_QA_REAL_OUT="$work/harness.json" AIJ_QA_ICONS=1 "$bin" --ignored --nocapture > "$work/harness.log" 2>&1
    python3 -I scripts/qa/replica_fixture.py "$work/harness.json" ui/tests/visual/fixtures/replica.json
    rm -rf "$work"

# The README's screenshots, both themes, from the replica's fixture only
# (`just replica-fixture` makes it, refusing any HOME but the replica's):
# docs/assets/readme/. Never real data.
readme-shots:
    cd ui && AIJ_README_VERSION="${AIJ_README_VERSION:-$(git describe --tags --abbrev=0 --match 'v[0-9]*' | sed 's/^v//')}" AIJ_README_SHOTS=1 AIJ_PW_PORT=${AIJ_PW_PORT:-4595} pnpm exec playwright test readme-shots

# Cargo, rustup and corepack keep their own homes while HOME is the replica.
# Run AI Juggler Dev on the replica HOME.
replica-walk: dev-icon
    CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" COREPACK_HOME="${COREPACK_HOME:-$HOME/.cache/node/corepack}" HOME={{replica_home}} cargo tauri dev --config crates/juggler-app/tauri.dev.conf.json

# AI Juggler Dev with the read-only test bridge: the real UI in a browser
# against this build's backend and data, for QA without Accessibility
# (docs/qa/DEV-BRIDGE.md). Then `just dev-bridge-url` for the page.
dev-bridge: dev-icon agent-bridge
    AIJ_DEV_BRIDGE=1 cargo tauri dev --config crates/juggler-app/tauri.dev.conf.json --features dev-bridge

# A fresh AI Juggler Dev data folder for a walk on real data: the setups
# found on this computer, used where they are, named "Account A–Z", with
# limits_probe_allowed = off. Starts no tool and writes no tool's folder;
# refuses if the Dev data folder exists (docs/qa/DEV-BRIDGE.md).
dev-bridge-data:
    cargo run -q -p juggler-app --features dev-bridge --example dev_walk_data

# The page for the running bridge (reads its 0600 token file).
dev-bridge-url:
    python3 scripts/dev_bridge_url.py

# The bridge never ships: off by default, in no release workflow, and a
# release build with it doesn't compile.
dev-bridge-check:
    ./scripts/dev_bridge_check.sh

# The Floor's harness and its test input (AJ-E3514): tested, and never in
# a shipped build.
floor-harness-check:
    cargo test -p juggler-app --features floor-harness --lib floor::drive
    ./scripts/floor_harness_check.sh

# Release-mode build of AI Juggler Dev (unsigned, never updates): the
# .app in $CARGO_TARGET_DIR/release/bundle/macos (the release candidate).
# The same script CI's `rc-dev-app` job runs (it ships juggler-agent
# beside the app and checks the bundle). Release candidates are built on
# GitHub now: `scripts/qa/fetch_rc.sh <sha>` fetches one.
app:
    scripts/build_dev_app.sh

# A release candidate check (0.4.1, the rc8 blocker): the built app, given
# a database from before the update in a throwaway home, shows the
# updating window and then its main window, and quits cleanly on TERM.
# `db`: an old juggler.sqlite whose update takes over 300 ms (the synthetic
# one: AIJ_KEEP_V49=<file> cargo test --release -p juggler-app --test
# first_open_measure -- --ignored). Every release candidate runs it.
first-open-check db app=("${CARGO_TARGET_DIR:-target}/release/bundle/macos/AI Juggler Dev.app"):
    scripts/qa/first_open_window_check.sh "{{app}}" "{{db}}"

# The Dev edition's marked icon (generated; target/ is not committed).
dev-icon:
    scripts/build_dev_app.sh icon

# AJ-E803 visual regression gate (in the pinned Playwright container):
# compare the deterministic matrix with the approved baselines.
visual-gate:
    ./scripts/visual_gate.sh

# AJ-E804: the accessibility gate (per release candidate): axe on every
# gallery state, the six keyboard flows, 200 % zoom / reduced motion,
# the contrast table — evidence in docs/qa/evidence/AJ-E804/.
a11y-gate:
    ./scripts/a11y_gate.sh

# Re-render the baselines after an intentional UI change; the PR then
# needs a "## Visual baselines" note per changed screen.
visual-baselines:
    ./scripts/visual_gate.sh --update

# The gate's self-test: a seeded 2 px button shift must fail.
visual-selftest:
    ./scripts/visual_gate.sh --selftest

# D-21 full sweep (AJ-E811): render the WHOLE gallery at the merge-base
# with `base` and at `head` in the pinned container and report every
# state that differs (target/visual-sweep/). For new or rebuilt screens
# and on demand; the core gate above runs on every UI PR.
visual-sweep base="origin/main" head="HEAD":
    ./scripts/visual_sweep.sh --base {{base}} --head {{head}}

# AJ-E2007: cargo-vet with an exemption list that only shrinks, the SBOM script.
# (cargo deny check runs in verify-static itself.)
supply-chain:
    cargo machete
    cargo vet --locked
    cargo vet --locked --manifest-path crates/juggler-local-ai/Cargo.toml
    python3 scripts/vet_exemptions.py --selftest
    python3 scripts/vet_exemptions.py
    python3 scripts/js_sbom.py --selftest
