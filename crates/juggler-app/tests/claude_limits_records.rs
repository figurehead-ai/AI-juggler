//! The maintainer's third report: Claude accounts whose sessions all run
//! in the Claude app showed "Not measured yet" for both windows. Their
//! limits now come from Claude's own records (the app's meter, Claude
//! Code's last `/usage`, limit hits in transcripts), through one ingest
//! pass, named with their source and age; a stale reading is history; a
//! team seat with no week says so. The ignored `qa_real_readonly_*` test
//! runs the same reads on the real setup, read-only, and prints only each
//! profile's states and ages.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter};
use juggler_app::state::AppState;
use juggler_app::usage_pipeline;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

fn now() -> i64 {
    juggler_core::model::Timestamp::now().millis()
}

fn iso(ms: i64) -> String {
    // Days since the epoch to a civil date (UTC), for transcript lines.
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

struct Setup {
    state: Arc<AppState>,
    account: String,
    profile: PathBuf,
    instance: PathBuf,
}

/// A Claude profile used where it is, signed in to `acct-a` in `org-team`,
/// and a Claude app instance whose Code sessions are that sign-in's.
fn setup(root: &Path) -> Setup {
    let profile = root.join("ClaudeCodeProfiles/team-a");
    std::fs::create_dir_all(profile.join("projects/-w-p")).unwrap();
    std::fs::write(
        profile.join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"acct-a","organizationUuid":"org-team","emailAddress":"planted@example.invalid"}}"#,
    )
    .unwrap();
    let data = root.join("app-data");
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(
        ClaudeCodeAdapter::with_bin("/bin/true").with_overlays_root(data.join("overlays")),
    ));
    let state = Arc::new(AppState::init_with_registry(data, registry).unwrap());
    let account = juggler_app::features::account::import::account_import_mode_impl(
        &state,
        CLAUDE_CODE_ID,
        profile.to_str().unwrap(),
        "Team A",
        juggler_app::features::account::import::ImportRequest {
            in_place: true,
            ..juggler_app::features::account::import::ImportRequest::default()
        },
    )
    .unwrap()
    .account
    .id
    .to_string();
    let instance = root.join("ClaudeProfiles/team-a");
    std::fs::create_dir_all(instance.join("claude-code-sessions/acct-a/org-team")).unwrap();
    // The pipeline looks in the instances it has seen.
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(
            "usage_ingest_state",
            &serde_json::json!({ "app_instances": [instance.to_string_lossy()] }).to_string(),
        )
        .unwrap();
    Setup {
        state,
        account,
        profile,
        instance,
    }
}

fn meter(instance: &Path, samples: &[(i64, f64, Option<f64>)]) {
    let rows: Vec<String> = samples
        .iter()
        .map(|(t, fh, sd)| match sd {
            Some(sd) => format!(r#"{{"org":"org-team","t":{t},"u":{{"fh":{fh},"sd":{sd}}}}}"#),
            None => format!(r#"{{"org":"org-team","t":{t},"u":{{"fh":{fh}}}}}"#),
        })
        .collect();
    std::fs::write(
        instance.join("plan-usage-history.json"),
        format!(r#"{{"version":1,"samples":[{}]}}"#, rows.join(",")),
    )
    .unwrap();
}

fn display(setup: &Setup) -> juggler_app::features::quota::QuotaDisplayInfo {
    // AJ-E3210: a folder's readings are its Account's, as its sign-in was
    // last read (the window reads the Accounts as it opens).
    juggler_app::features::subscriptions::list_impl(&setup.state).unwrap();
    let storage = setup.state.storage.lock().unwrap();
    let account = storage
        .accounts()
        .get(&juggler_core::model::AccountId::new(setup.account.as_str()))
        .unwrap();
    juggler_app::features::quota::quota_display_inner(&storage, &account, now())
}

#[test]
fn an_app_only_team_seat_is_measured_from_the_apps_meter_with_its_source_and_age() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let at = now() - 20 * MIN;
    meter(
        &setup.instance,
        &[(at - 15 * MIN, 38.0, None), (at, 42.0, None)],
    );
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    let five = info.five_hour.expect("a 5-hour window");
    assert_eq!(five.percentage, Some(42.0));
    assert_eq!(five.measured_at_ms, Some(at));
    assert_eq!(five.source.as_deref(), Some("desktop_app"));
    assert_eq!(five.source_words.as_deref(), Some("the Claude app"));
    assert_eq!(
        five.resets_at_ms, None,
        "the meter has no reset, and none is made up"
    );
    // A team seat's meter has no week: said, never "not measured", and
    // never "no weekly limit": the meter can't see a model's own week.
    assert!(info.weekly.is_none());
    assert_eq!(
        info.weekly_omitted_reason.as_deref(),
        Some(
            "No all-models weekly limit in the Claude app; a weekly limit on one model shows once Claude Code checks its usage"
        )
    );
    assert!(info.model_weeks.is_empty());
}

/// F-rc3c-1 (the 0.4.6 rc3c walk): two days away, the Claude apps'
/// readings came in minutes after the start, when the first walk of every
/// transcript was stored, and until then the screens showed the old ones
/// as current. The apps' own records go in first: a screen has the app's
/// reading before the transcripts are in, and until that walk is stored,
/// the display says it's refreshing.
#[test]
fn at_start_the_apps_reading_lands_before_the_first_walk_is_stored() {
    use juggler_core::quota::WindowKind;
    const CONVERSATIONS: usize = 4;
    const CALLS: usize = 2_500;
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    meter(&setup.instance, &[(now() - 2 * MIN, 42.0, None)]);
    // A long first walk: four conversations of 2,500 calls each.
    let at = iso(now() - HOUR);
    for s in 0..CONVERSATIONS {
        let lines: String = (0..CALLS)
            .map(|n| {
                format!(
                    "{{\"type\":\"assistant\",\"sessionId\":\"s-{s}\",\"timestamp\":\"{at}\",\"requestId\":\"req-{s}-{n}\",\"uuid\":\"u-{s}-{n}\",\"message\":{{\"id\":\"msg-{s}-{n}\",\"role\":\"assistant\",\"content\":\"PLANTED\",\"usage\":{{\"input_tokens\":10,\"output_tokens\":2}}}}}}\n"
                )
            })
            .collect();
        std::fs::write(
            setup.profile.join(format!("projects/-w-p/s-{s}.jsonl")),
            lines,
        )
        .unwrap();
    }
    let shown = |setup: &Setup| {
        // AJ-E3210: a folder's readings are its Account's, as its sign-in
        // was last read (as `display` does).
        juggler_app::features::subscriptions::list_impl(&setup.state).unwrap();
        let storage = setup.state.storage.lock().unwrap();
        let account = storage
            .accounts()
            .get(&juggler_core::model::AccountId::new(setup.account.as_str()))
            .unwrap();
        juggler_app::features::quota::shown(&setup.state, &storage, &account, now())
    };
    assert!(shown(&setup).refreshing, "nothing read since the start");
    // A screen asking while the pass runs: how many calls were stored when
    // the app's reading first showed.
    let (asking, asked) = std::sync::mpsc::channel();
    let screen = {
        let state = Arc::clone(&setup.state);
        let account = setup.account.clone();
        std::thread::spawn(move || {
            asking.send(()).unwrap();
            loop {
                {
                    let storage = state.storage.lock().unwrap();
                    let usage = storage.usage();
                    if !usage
                        .samples_for_account(&account, WindowKind::FiveHour)
                        .unwrap()
                        .is_empty()
                    {
                        return usage.events_for_account(&account, 0).unwrap().len();
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        })
    };
    asked.recv().unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let calls_first = screen.join().unwrap();
    let total = CONVERSATIONS * CALLS;
    assert!(
        calls_first < total,
        "the app's reading waited for the walk: all {total} calls were stored first"
    );
    let after = shown(&setup);
    assert!(!after.refreshing, "the first walk is stored");
    assert_eq!(after.five_hour.unwrap().percentage, Some(42.0));
    let stored = setup
        .state
        .storage
        .lock()
        .unwrap()
        .usage()
        .events_for_account(&setup.account, 0)
        .unwrap()
        .len();
    assert_eq!(stored, total, "the walk stored every call");
}

/// The maintainer's report (0.1.6): "Claude runway 5 hour seems to be
/// showing, but not the 7 day one". A team seat's week is on one model
/// (`weekly_scoped`, "Fable"), with no all-models week: shown as that
/// model's week, with its source and reset, beside the 5 hours.
#[test]
fn a_team_seats_week_on_one_model_is_shown_as_that_models_week() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let fetched = now() - 5 * MIN;
    let week_reset = now() + 3 * 24 * HOUR;
    std::fs::write(
        setup.profile.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"acct-a","organizationUuid":"org-team"}},
            "cachedUsageUtilization":{{"fetchedAtMs":{fetched},"accountUuid":"acct-a","utilization":{{
            "five_hour":{{"utilization":7,"resets_at":"{}"}},"seven_day":null,
            "limits":[{{"kind":"session","group":"session","percent":7,"resets_at":"{}","scope":null,"is_active":true}},
              {{"kind":"weekly_scoped","group":"weekly","percent":0,"resets_at":"{}","severity":"normal","scope":{{"model":{{"id":null,"display_name":"Fable"}},"surface":null}},"is_active":false}}],
            "seven_day_breakdown":null,"weekly_scoped_shares":null}}}}}}"#,
            iso(now() + 2 * HOUR),
            iso(now() + 2 * HOUR),
            iso(week_reset)
        ),
    )
    .unwrap();
    // The app's meter read since, with no week (it can't see one).
    meter(&setup.instance, &[(now() - MIN, 9.0, None)]);
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    assert!(info.five_hour.is_some());
    assert!(info.weekly.is_none(), "no all-models week is made up");
    assert_eq!(
        info.weekly_omitted_reason.as_deref(),
        Some("Claude Code reports a weekly limit only for Fable")
    );
    assert_eq!(info.model_weeks.len(), 1);
    let fable = &info.model_weeks[0];
    assert_eq!(fable.model, "Fable");
    assert_eq!(
        fable.window.percentage,
        Some(0.0),
        "100% left, a real reading"
    );
    assert_eq!(fable.window.resets_at_ms, Some(week_reset / 1000 * 1000));
    assert_eq!(fable.window.source.as_deref(), Some("usage_cache"));
    assert_eq!(
        fable.window.source_words.as_deref(),
        Some("Claude Code's last usage check")
    );
    assert_eq!(fable.window.measured_at_ms, Some(fetched));
}

/// A personal plan has the whole week and a model's week beside it; the
/// model's week never stands in for the whole week.
#[test]
fn a_personal_plans_model_week_sits_beside_the_whole_week() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let fetched = now() - 5 * MIN;
    let reset = iso(now() + 3 * 24 * HOUR);
    std::fs::write(
        setup.profile.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"acct-a","organizationUuid":"org-team"}},
            "cachedUsageUtilization":{{"fetchedAtMs":{fetched},"accountUuid":"acct-a","utilization":{{
            "five_hour":{{"utilization":12,"resets_at":"{reset}"}},
            "seven_day":{{"utilization":40,"resets_at":"{reset}"}},
            "limits":[{{"kind":"weekly_all","percent":40,"resets_at":"{reset}"}},
              {{"kind":"weekly_scoped","percent":55,"resets_at":"{reset}","scope":{{"model":{{"display_name":"Fable"}}}}}}]}}}}}}"#
        ),
    )
    .unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    assert_eq!(info.weekly.unwrap().percentage, Some(40.0));
    assert_eq!(info.weekly_omitted_reason, None);
    assert_eq!(info.model_weeks.len(), 1);
    assert_eq!(info.model_weeks[0].window.percentage, Some(55.0));
}

#[test]
fn a_limit_hit_in_a_transcript_says_used_up_until_the_vendors_reset() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let hit = now() - 30 * MIN;
    let reset_s = (now() + 2 * HOUR) / 1000;
    std::fs::write(
        setup.profile.join("projects/-w-p/s-1.jsonl"),
        format!(
            r#"{{"type":"assistant","sessionId":"s-1","timestamp":"{}","message":{{"content":[{{"type":"text","text":"PLANTED"}}]}},"error":"rate_limit","isApiErrorMessage":true,"quotaLimits":{{"status":"rejected","rateLimitType":"five_hour","resetsAt":{reset_s}}}}}"#,
            iso(hit)
        ) + "\n",
    )
    .unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let five = display(&setup).five_hour.unwrap();
    assert_eq!(five.state, "exhausted");
    assert_eq!(five.resets_at_ms, Some(reset_s * 1000));
    assert_eq!(five.source.as_deref(), Some("api_retry"));
}

#[test]
fn claude_codes_last_usage_gives_both_windows_and_an_old_one_is_history() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let fetched = now() - 13 * HOUR;
    std::fs::write(
        setup.profile.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"acct-a","organizationUuid":"org-team"}},
            "cachedUsageUtilization":{{"fetchedAtMs":{fetched},"accountUuid":"acct-a","utilization":{{
            "five_hour":{{"utilization":40,"resets_at":"{}"}},
            "seven_day":{{"utilization":61,"resets_at":"{}"}}}}}}}}"#,
            iso(fetched + 2 * HOUR),
            iso(now() + 3 * 24 * HOUR)
        ),
    )
    .unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    let five = info.five_hour.unwrap();
    assert_eq!(five.state, "reset", "13 hours old: history, not now");
    assert_eq!(five.percentage, None);
    assert_eq!(five.last_used_pct, Some(40.0));
    let week = info.weekly.unwrap();
    assert_eq!(week.percentage, Some(61.0), "a week stands until its reset");
    assert_eq!(week.source.as_deref(), Some("usage_cache"));
    assert!(week.resets_at_ms.is_some());
}

#[test]
fn reading_the_records_again_adds_nothing_and_writes_nothing_in_the_users_folders() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    meter(&setup.instance, &[(now() - 5 * MIN, 10.0, None)]);
    let before = |dir: &Path| {
        let mut out = Vec::new();
        for entry in walkdir(dir) {
            out.push((entry.clone(), std::fs::metadata(&entry).unwrap().len()));
        }
        out
    };
    let (profile, instance) = (before(&setup.profile), before(&setup.instance));
    usage_pipeline::ingest_pass(&setup.state, 1);
    usage_pipeline::ingest_pass(&setup.state, 15);
    let storage = setup.state.storage.lock().unwrap();
    let rows = storage
        .usage()
        .samples_for_account(&setup.account, juggler_core::quota::WindowKind::FiveHour)
        .unwrap();
    assert_eq!(rows.len(), 1);
    drop(storage);
    assert_eq!(
        before(&setup.profile),
        profile,
        "the profile folder is only read"
    );
    assert_eq!(
        before(&setup.instance),
        instance,
        "the app's folder is only read"
    );
}

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walkdir(&path));
        } else {
            out.push(path);
        }
    }
    out.sort();
    out
}

#[test]
fn asking_claude_code_is_on_by_default_and_off_everywhere_when_turned_off() {
    use juggler_app::features::quota::probe;
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    // D-39 (SETTLED, option A): on by default for every profile.
    let status = probe::status_impl(&setup.state, &setup.account).unwrap();
    assert!(status.offered, "D-39: offered by default");
    assert_eq!(status.state, "on", "D-39: each profile is on by default");
    // Turned off everywhere: nothing is offered and nothing runs.
    setup
        .state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(probe::ALLOWED_KEY, "off")
        .unwrap();
    let status = probe::status_impl(&setup.state, &setup.account).unwrap();
    assert!(!status.offered, "off everywhere when turned off");
    assert!(probe::turn_on_impl(&setup.state, &setup.account).is_err());
    assert!(probe::run_now_impl(&setup.state, &setup.account).is_err());
}

/// A profile with a stand-in `claude` running `body` (after recording its
/// arguments and config folder), the probe ruled on: the state, the
/// account's id, the profile and the record file.
fn probe_lab(root: &Path, body: &str) -> (Arc<AppState>, String, PathBuf, PathBuf) {
    use juggler_app::features::quota::probe;
    let record = root.join("record.txt");
    let bin = root.join("claude");
    std::fs::write(
        &bin,
        format!(
            "#!/bin/sh\necho \"$* | $CLAUDE_CONFIG_DIR\" >> '{}'\necho SECRET-OUTPUT\n{body}\n",
            record.display()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let profile = root.join("ClaudeCodeProfiles/team-a");
    std::fs::create_dir_all(profile.join("projects")).unwrap();
    let data = root.join("app-data");
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(
        ClaudeCodeAdapter::with_bin(bin.to_str().unwrap())
            .with_overlays_root(data.join("overlays")),
    ));
    let state = Arc::new(AppState::init_with_registry(data, registry).unwrap());
    let account = juggler_app::features::account::import::account_import_mode_impl(
        &state,
        CLAUDE_CODE_ID,
        profile.to_str().unwrap(),
        "Team A",
        juggler_app::features::account::import::ImportRequest {
            in_place: true,
            ..juggler_app::features::account::import::ImportRequest::default()
        },
    )
    .unwrap()
    .account
    .id
    .to_string();
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(probe::ALLOWED_KEY, "on")
        .unwrap();
    (state, account, profile, record)
}

/// What Claude Code's `/usage` leaves in the profile's state file: the
/// sign-in and a reading fetched now (the shell's clock).
const WRITES_A_READING: &str = r#"MS=$(($(date +%s) * 1000 + 999))
printf '{"oauthAccount":{"accountUuid":"a-1","organizationUuid":"o-1"},"cachedUsageUtilization":{"fetchedAtMs":%s,"accountUuid":"a-1","utilization":{"five_hour":{"utilization":12,"resets_at":null},"seven_day":{"utilization":97,"resets_at":null}}}}' "$MS" > "$CLAUDE_CONFIG_DIR/.claude.json""#;

#[test]
fn once_ruled_on_the_probe_runs_claude_codes_usage_in_the_profile_and_keeps_no_output() {
    use juggler_app::features::quota::probe;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let (state, account, profile, record) = probe_lab(root, WRITES_A_READING);
    // A read changes nothing: the probe's own folder isn't made yet.
    let probe_dir = root.join("app-data/overlays/limits-probe");
    assert!(probe::status_impl(&state, &account).unwrap().offered);
    assert!(!probe_dir.exists(), "a read made the probe's folder");
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.state, "on");
    // D-181: it says a newer reading came in, not only that it ran.
    assert_eq!(status.last_outcome.as_deref(), Some("refreshed"));
    assert!(probe_dir.is_dir(), "the run makes its folder");
    let ran = std::fs::read_to_string(&record).unwrap();
    assert!(
        ran.starts_with("-p /usage --output-format json --no-session-persistence"),
        "{ran}"
    );
    assert!(
        ran.trim_end().ends_with(profile.to_str().unwrap()),
        "in the profile: {ran}"
    );
    // The same reading again: it ran, and nothing newer came in.
    std::fs::write(
        root.join("claude"),
        format!(
            "#!/bin/sh\necho \"$* | $CLAUDE_CONFIG_DIR\" >> '{}'\n",
            record.display()
        ),
    )
    .unwrap();
    let again = probe::run_now_impl(&state, &account).unwrap();
    assert_eq!(again.last_outcome.as_deref(), Some("no_change"));
    // Off: nothing more runs.
    probe::turn_off_impl(&state, &account).unwrap();
    assert!(probe::run_now_impl(&state, &account).is_err());
}

#[test]
fn d181_a_run_whose_sign_in_has_ended_says_so_and_one_that_leaves_nothing_says_no_change() {
    use juggler_app::features::quota::probe;
    // Claude Code 2.1.333's own words when the folder's sign-in reached
    // its time limit (the maintainer's app-only profiles: a month after
    // their CLI sign-in, `/usage` measured nothing, every 15 minutes).
    let dir = tempfile::tempdir().unwrap();
    let ended = "echo 'Warning: this sign-in may have ended between 2026-10-26 and 2026-10-29. If requests are refused, run claude auth login, or use claude setup-token for unattended jobs.' >&2\necho 'Failed to authenticate: this login reached its time limit and cannot be renewed.' >&2\nexit 1";
    let (state, account, _, _) = probe_lab(dir.path(), ended);
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.last_outcome.as_deref(), Some("signed_out"));

    // A clean exit that leaves no reading: no change, never "answered".
    let dir = tempfile::tempdir().unwrap();
    let (state, account, _, _) = probe_lab(dir.path(), "exit 0");
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.last_outcome.as_deref(), Some("no_change"));

    // A reading that comes in wins over a warning that the sign-in *will*
    // end (aij-test's, 2026-12-06).
    let dir = tempfile::tempdir().unwrap();
    let soon = format!(
        "echo 'Warning: this sign-in ends between 2026-12-13 and 2026-12-16 (in 6 days at the earliest). Renewing it does not move those dates. Run claude auth login before then, or use claude setup-token for unattended jobs.' >&2\n{WRITES_A_READING}"
    );
    let (state, account, _, _) = probe_lab(dir.path(), &soon);
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.last_outcome.as_deref(), Some("refreshed"));
}

/// 0.5.9 (the never-a-prompt guard): a run whose counters say it reached
/// the model stops that build from being asked again, "Measure now"
/// included; an update (a new program file) is tried again.
#[test]
fn a_usage_run_that_reached_the_model_stops_that_build() {
    use juggler_app::features::quota::probe;
    let dir = tempfile::tempdir().unwrap();
    let spent = r#"echo '{"type":"result","num_turns":1,"total_cost_usd":0.02,"usage":{"input_tokens":900,"output_tokens":40},"modelUsage":{"m":{}}}'"#;
    let (state, account, _, record) = probe_lab(dir.path(), spent);
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.last_outcome.as_deref(), Some("reached_model"));
    let runs = || std::fs::read_to_string(&record).unwrap().lines().count();
    assert_eq!(runs(), 1);
    let again = probe::run_now_impl(&state, &account).unwrap();
    assert_eq!(again.last_outcome.as_deref(), Some("reached_model"));
    assert_eq!(runs(), 1, "a stopped build is never run again");
    // The tool updates: its program file is new, and it runs locally again.
    std::fs::write(
        dir.path().join("claude"),
        format!(
            "#!/bin/sh\necho \"$* | $DISABLE_AUTOUPDATER $CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC\" >> '{}'\n{WRITES_A_READING}\n",
            record.display()
        ),
    )
    .unwrap();
    let updated = probe::run_now_impl(&state, &account).unwrap();
    assert_eq!(updated.last_outcome.as_deref(), Some("refreshed"));
    assert_eq!(runs(), 2);
    assert!(
        std::fs::read_to_string(&record)
            .unwrap()
            .trim_end()
            .ends_with("| 1 1"),
        "updates and other traffic are off for the run"
    );
}

/// 0.5.9 (D-197, the coordinator's speed check): a Bot question waits on
/// no route that hasn't worked this start. A slow tool never asked, and one
/// whose sign-in ended, add no wait and aren't run. The bound is loose
/// (2 s against a 5 s tool and a 6 s budget) so a busy machine can't fail
/// it; that the tool never ran is the proof.
#[test]
fn a_question_with_no_refreshable_account_adds_no_wait() {
    use juggler_app::features::quota::probe;
    let dir = tempfile::tempdir().unwrap();
    let (state, _, _, record) = probe_lab(dir.path(), "sleep 5");
    let started = std::time::Instant::now();
    assert_eq!(
        probe::refresh_before_answer(&state, probe::BEFORE_ANSWER),
        0
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert!(
        !record.exists(),
        "a route never asked isn't run before a question"
    );

    let dir = tempfile::tempdir().unwrap();
    let ended = "echo 'Failed to authenticate: this login reached its time limit and cannot be renewed.' >&2\nexit 1";
    let (state, account, _, record) = probe_lab(dir.path(), ended);
    let status = probe::turn_on_impl(&state, &account).unwrap();
    assert_eq!(status.last_outcome.as_deref(), Some("signed_out"));
    let started = std::time::Instant::now();
    assert_eq!(
        probe::refresh_before_answer(&state, probe::BEFORE_ANSWER),
        0
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(std::fs::read_to_string(&record).unwrap().lines().count(), 1);

    for (outcome, waits) in [
        (Some("refreshed"), true),
        (Some("no_change"), true),
        (Some("signed_out"), false),
        (Some("folder_in_use"), false),
        (Some("reached_model"), false),
        (Some("failed"), false),
        (Some("timed_out"), false),
        (None, false),
    ] {
        assert_eq!(probe::answerable(outcome), waits, "{outcome:?}");
    }
}

/// 0.5.9 (usage freshness): every Account is kept under 15 minutes old,
/// used lately or not; an Account is as fresh as its freshest folder; the
/// stalest goes first; a folder asked in the last 15 minutes waits.
#[test]
fn the_cadence_keeps_every_account_fresh_and_counts_its_folders_together() {
    use juggler_app::features::quota::probe::{EVERY_MS, Weighed, due};
    let now = 10_000_000_000_i64;
    let folder = |id: &str, account: Option<&str>, newest: Option<i64>| Weighed {
        id: id.into(),
        account: account.map(str::to_owned),
        on: true,
        askable: true,
        asked_ms: None,
        newest_ms: newest,
    };
    // No use lately and a reading 16 minutes old: due (the "in use" gate
    // is gone).
    let old = now - EVERY_MS - 60_000;
    assert_eq!(
        due(&[folder("a", None, Some(old))], now).as_deref(),
        Some("a")
    );
    // Fresh: nothing to do.
    assert_eq!(due(&[folder("a", None, Some(now - 60_000))], now), None);
    // Two folders of one Account: the fresh one keeps the other from
    // being asked.
    let shared = [
        folder("app", Some("acct:1"), Some(old)),
        folder("cli", Some("acct:1"), Some(now - 60_000)),
    ];
    assert_eq!(due(&shared, now), None);
    // The stalest Account first; never read is stalest of all.
    let many = [
        folder("b", Some("acct:2"), Some(old)),
        folder("c", Some("acct:3"), Some(old - EVERY_MS)),
        folder("d", Some("acct:4"), None),
    ];
    assert_eq!(due(&many, now).as_deref(), Some("d"));
    // A folder asked in the last 15 minutes waits; one turned off never
    // runs; the Account's other folder is tried instead.
    let mut asked = folder("app", Some("acct:5"), None);
    asked.asked_ms = Some(now - 60_000);
    let mut off = folder("web", Some("acct:5"), None);
    off.on = false;
    let other = folder("cli", Some("acct:5"), None);
    assert_eq!(due(&[asked.clone(), off.clone()], now), None);
    assert_eq!(due(&[asked, off, other], now).as_deref(), Some("cli"));
}

/// 0.5.10 (the maintainer's install after 0.5.9: one probe line in a
/// morning, every Claude reading 4 to 67 hours old, Codex's 17 days): the
/// cadence on their shape. Seven Claude folders (six whose CLI sign-in
/// has ended, so each run says `signed_out` and leaves no reading), Codex,
/// Grok (its runs fail), and Kimi Code, Muse, OpenCode and Z Code, which
/// can't be asked here; none read yet. Replayed a second at a time for
/// three hours, each run 20 s: every folder that can be asked is asked
/// within its first cycle and then once per cadence (none starves), one
/// that can't is never named, and the app-launch route gets its turn in
/// every cadence.
#[test]
fn on_the_maintainers_shape_every_askable_folder_is_asked_and_none_starves() {
    use juggler_app::features::quota::probe::{EVERY_MS, Weighed, due};
    const RUN_MS: i64 = 20_000;
    let start = 10_000_000_000_i64;
    // (folder, can be asked, its run brings a reading)
    let mut shape: Vec<(String, bool, bool)> = (1..=6)
        .map(|n| (format!("claude-lapsed-{n}"), true, false))
        .collect();
    shape.push(("claude-signed-in".into(), true, true));
    shape.push(("codex".into(), true, true));
    shape.push(("grok".into(), true, false));
    for name in ["kimi", "muse", "opencode", "zcode"] {
        shape.push((name.into(), false, false));
    }
    let mut folders: Vec<Weighed> = shape
        .iter()
        .map(|(id, askable, _)| Weighed {
            id: id.clone(),
            account: Some(format!("acct:{id}")),
            on: true,
            askable: *askable,
            asked_ms: None,
            newest_ms: None,
        })
        .collect();
    let mut asks: std::collections::HashMap<String, Vec<i64>> = Default::default();
    let mut launch_turns: Vec<i64> = Vec::new();
    let mut running: Option<(usize, i64)> = None;
    let mut now = start;
    while now < start + 3 * 3_600_000 {
        if let Some((at, ends)) = running {
            if now >= ends {
                // `record` stamps the run when it ends.
                folders[at].asked_ms = Some(now);
                if shape[at].2 {
                    folders[at].newest_ms = Some(now);
                }
                running = None;
            }
        } else if let Some(id) = due(&folders, now) {
            let at = folders.iter().position(|f| f.id == id).unwrap();
            asks.entry(id).or_default().push(now);
            running = Some((at, now + RUN_MS));
        } else {
            launch_turns.push(now);
        }
        now += 1_000;
    }
    let askable = shape.iter().filter(|(_, can, _)| *can).count() as i64;
    let longest_gap = EVERY_MS + askable * (RUN_MS + 1_000);
    for (id, can, _) in &shape {
        let times = asks.get(id).cloned().unwrap_or_default();
        if !can {
            assert!(times.is_empty(), "{id} can't be asked, yet it was named");
            continue;
        }
        assert!(
            times
                .first()
                .is_some_and(|first| first - start <= askable * (RUN_MS + 1_000)),
            "{id} wasn't asked in the first cycle: {times:?}"
        );
        for pair in times.windows(2) {
            assert!(
                pair[1] - pair[0] <= longest_gap,
                "{id} waited {} min between two asks",
                (pair[1] - pair[0]) / 60_000
            );
        }
        assert!(
            times.len() >= 9,
            "{id} asked only {} times in 3 h",
            times.len()
        );
    }
    for cycle in 0..12 {
        let from = start + cycle * EVERY_MS;
        assert!(
            launch_turns
                .iter()
                .any(|at| (from..from + EVERY_MS).contains(at)),
            "the app-launch route had no turn in cadence {cycle}"
        );
    }
}

#[test]
fn d181_command_outcome_from_the_exit_the_readings_and_the_sign_in() {
    use juggler_app::features::quota::probe::command_outcome;
    assert_eq!(command_outcome("ran", Some(1), Some(2), false), "refreshed");
    assert_eq!(command_outcome("ran", None, Some(2), true), "refreshed");
    assert_eq!(command_outcome("ran", Some(2), Some(2), false), "no_change");
    assert_eq!(command_outcome("ran", None, None, false), "no_change");
    assert_eq!(
        command_outcome("failed", Some(2), Some(2), true),
        "signed_out"
    );
    assert_eq!(command_outcome("failed", None, None, false), "failed");
    assert_eq!(command_outcome("timed_out", None, None, false), "timed_out");
    assert_eq!(
        command_outcome("not_started", None, None, false),
        "not_started"
    );
}

// ---------------------------------------------------------------------
// The real setup, read-only (run by hand: `--ignored --nocapture`).

/// Every Claude profile on this Mac and the Claude app instances, read as
/// the pipeline reads them, evaluated as the display evaluates them. It
/// writes nothing anywhere and prints only each profile's states, ages
/// and sources: never an id, a value from a file other than the window
/// percentages, or any text.
#[test]
#[ignore = "reads the real setup; run by hand"]
fn qa_real_readonly_claude_limits_per_profile() {
    use juggler_adapters::claude_limits;
    use juggler_core::quota::{QuotaCap, QuotaSample, UsageSource, WindowKind, evaluate_window};
    let home = dirs::home_dir().unwrap();
    let support = home.join("Library/Application Support");
    let mut profiles: Vec<(String, PathBuf)> = vec![("Default".into(), home.join(".claude"))];
    if let Ok(entries) = std::fs::read_dir(support.join("ClaudeCodeProfiles")) {
        let mut more: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
            .collect();
        more.sort();
        profiles.extend(more);
    }
    // Instances as the pipeline finds them: the app's default folder and
    // the running ones.
    let mut instances = vec![support.join("Claude")];
    let registry = juggler_app::state::default_registry();
    let apps: Vec<_> = registry
        .ids()
        .iter()
        .filter_map(|id| registry.get(id))
        .flat_map(|adapter| adapter.host_apps())
        .collect();
    let hosts = juggler_app::features::conversations::places::HostRegistry::new(apps);
    let table = juggler_app::features::conversations::procs::table();
    for (_, dir) in
        juggler_app::features::conversations::places::running_instances(&table, &hosts, &home)
    {
        if !instances.contains(&dir) {
            instances.push(dir);
        }
    }
    let now = now();
    println!("instances found: {}", instances.len());
    for (label, dir) in profiles {
        let mut five: Vec<(QuotaSample, Option<UsageSource>)> = Vec::new();
        let mut week: Vec<(QuotaSample, Option<UsageSource>)> = Vec::new();
        let mut push = |kind: WindowKind, sample: QuotaSample, source: UsageSource| match kind {
            WindowKind::FiveHour => five.push((sample, Some(source))),
            WindowKind::Weekly { .. } => week.push((sample, Some(source))),
            // Claude names no month.
            WindowKind::Monthly => {}
        };
        let limits = claude_limits::profile_limits(&dir).unwrap_or_default();
        let mut counts = [0usize; 3];
        if let Some(cache) = &limits.cache {
            for (kind, sample) in &cache.samples {
                counts[0] += 1;
                push(*kind, *sample, UsageSource::UsageCache);
            }
        }
        if let Some(sign_in) = &limits.sign_in {
            for instance in &instances {
                for (kind, sample) in claude_limits::app_usage_samples(instance, sign_in, 0) {
                    counts[1] += 1;
                    push(kind, sample, UsageSource::DesktopApp);
                }
            }
        }
        for file in walk_jsonl(&dir.join("projects")) {
            let recent = std::fs::metadata(&file)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.elapsed().ok())
                .is_some_and(|age| age.as_secs() < 7 * 86_400);
            if !recent {
                continue;
            }
            for (kind, sample) in claude_limits::limit_hits_in(&file) {
                counts[2] += 1;
                push(kind, sample, UsageSource::ApiRetry);
            }
        }
        five.sort_by_key(|(s, _)| s.ts);
        week.sort_by_key(|(s, _)| s.ts);
        let describe = |name: &str,
                        rows: &[(QuotaSample, Option<UsageSource>)],
                        kind: WindowKind| {
            let samples: Vec<QuotaSample> = rows.iter().map(|(s, _)| *s).collect();
            let reading = evaluate_window(&[], &samples, "acc", kind, QuotaCap::default(), now);
            let source =
                juggler_app::features::quota::sources::reading_source(rows, reading.measured_at)
                    .map_or("-", UsageSource::as_str);
            let age = reading
                .measured_at
                .map_or("-".to_owned(), |at| format!("{} min", (now - at) / MIN));
            let left = reading.percentage.map_or("-".to_owned(), |pct| {
                format!("{}% left", (100.0 - pct).round())
            });
            let resets = reading.resets_at.map_or("no reset known".to_owned(), |at| {
                format!("resets in {} min", (at - now) / MIN)
            });
            let history = reading.last_used_pct.map_or(String::new(), |pct| {
                format!(", last reading {}% used", pct.round())
            });
            format!(
                "{name}: {:?} {left}, {resets}, from {source}, {age} old{history}",
                reading.state
            )
        };
        let no_week = juggler_app::features::quota::sources::week_not_reported(&five, &week, now);
        println!(
            "{label}: signed in: {}; readings: usage cache {}, app meter {}, limit hits {}",
            limits.sign_in.is_some(),
            counts[0],
            counts[1],
            counts[2]
        );
        println!("    {}", describe("5-hour", &five, WindowKind::FiveHour));
        // Each model's own week, by the name Claude shows (never an id).
        for (model, sample) in limits.cache.iter().flat_map(|cache| &cache.model_weeks) {
            let rows = [(*sample, Some(UsageSource::UsageCache))];
            println!(
                "    {}",
                describe(
                    &format!("week, {model} only"),
                    &rows,
                    WindowKind::Weekly { anchor_ms: None }
                )
            );
        }
        if no_week {
            println!("    week: the plan's own records leave the all-models week out");
        } else {
            println!(
                "    {}",
                describe("week", &week, WindowKind::Weekly { anchor_ms: None })
            );
        }
    }
}

fn walk_jsonl(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk_jsonl(&path));
        } else if path.extension().is_some_and(|ext| ext == "jsonl") {
            out.push(path);
        }
    }
    out
}
