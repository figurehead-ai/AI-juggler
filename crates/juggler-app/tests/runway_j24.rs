//! 0.5.5 J24 (the maintainer's 0.5.4 Nightly, honest usage): a Claude app
//! session's Account read "This week 0% left · Hit its limit at 7:41 PM ·
//! resets at 7:00 AM tomorrow" while the Claude app's own panel said 30%
//! used. Proven on the real setup (read-only): the Account hit its weekly
//! limit on Saturday (rateLimitType `seven_day`, the whole week, reset
//! Friday 7 AM), the vendor gave the week back (the app's meter read 0%
//! the next morning, the reset unchanged), and Claude Code's `/usage`
//! read 15% to 30% since, with the same reset, under the same Account.
//! The week's reading took the highest of that window, the five-day-old
//! hit. One fixture per hypothesis, through the real ingest pass:
//! - (b) a hit taken back by newer readings of its week: the newer
//!   reading stands (the cause);
//! - (a) another Account's `/usage` in the folder: never this Account's;
//! - (c) a limit on one model hit: never the whole week.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test (QUALITY.md §2): its fixtures unwrap and panic on a broken setup"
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
const DAY: i64 = 24 * HOUR;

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
}

/// A Claude profile used where it is, signed in to `acct-a` in `org-team`.
fn setup(root: &Path) -> Setup {
    let profile = root.join("ClaudeCodeProfiles/work");
    std::fs::create_dir_all(profile.join("projects/-w-p")).unwrap();
    std::fs::write(
        profile.join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"acct-a","organizationUuid":"org-team"}}"#,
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
        "Work",
        juggler_app::features::account::import::ImportRequest {
            in_place: true,
            ..juggler_app::features::account::import::ImportRequest::default()
        },
    )
    .unwrap()
    .account
    .id
    .to_string();
    Setup {
        state,
        account,
        profile,
    }
}

/// Claude Code's last `/usage` in the profile's state file, read under
/// `reader` while `signed_in` is signed in.
fn usage_cache(
    setup: &Setup,
    (signed_in, reader): (&str, &str),
    fetched: i64,
    (five, week): (f64, f64),
    week_reset: i64,
) {
    std::fs::write(
        setup.profile.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"{signed_in}","organizationUuid":"org-team"}},
            "cachedUsageUtilization":{{"fetchedAtMs":{fetched},"accountUuid":"{reader}","utilization":{{
            "five_hour":{{"utilization":{five},"resets_at":"{}"}},
            "seven_day":{{"utilization":{week},"resets_at":"{}"}},
            "limits":[{{"kind":"weekly_scoped","percent":0,"resets_at":"{}","scope":{{"model":{{"display_name":"Fable"}}}}}}]}}}}}}"#,
            iso(fetched + 2 * HOUR),
            iso(week_reset),
            iso(week_reset),
        ),
    )
    .unwrap();
}

/// A limit hit, as Claude Code writes it into the session's transcript.
fn hit_line(at: i64, kind: &str, reset_s: i64) -> String {
    format!(
        r#"{{"type":"assistant","sessionId":"s-1","timestamp":"{}","message":{{"content":[{{"type":"text","text":"PLANTED"}}]}},"error":"rate_limit","isApiErrorMessage":true,"quotaLimits":{{"status":"rejected","rateLimitType":"{kind}","resetsAt":{reset_s}}}}}"#,
        iso(at)
    ) + "\n"
}

fn display(setup: &Setup) -> juggler_app::features::quota::QuotaDisplayInfo {
    juggler_app::features::subscriptions::list_impl(&setup.state).unwrap();
    let storage = setup.state.storage.lock().unwrap();
    let account = storage
        .accounts()
        .get(&juggler_core::model::AccountId::new(setup.account.as_str()))
        .unwrap();
    juggler_app::features::quota::quota_display_inner(&storage, &account, now())
}

/// (b), the cause: the week hit five days ago, the vendor gave it back,
/// and Claude Code's last `/usage`, 7 minutes old, reads 30% of the same
/// week: 70% left from that check, never "Hit its limit".
#[test]
fn a_weekly_hit_taken_back_by_newer_readings_of_its_week_is_history() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let reset_s = (now() + DAY) / 1000;
    std::fs::write(
        setup.profile.join("projects/-w-p/s-1.jsonl"),
        hit_line(now() - 5 * DAY, "seven_day", reset_s),
    )
    .unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let before = display(&setup).weekly.unwrap();
    assert_eq!(before.state, "exhausted", "the hit alone: used up");
    assert_eq!(before.source.as_deref(), Some("api_retry"));

    // Claude Code's `/usage` since: the same week (its reset a second
    // off, as the vendor writes it), 30% used.
    usage_cache(
        &setup,
        ("acct-a", "acct-a"),
        now() - 7 * MIN,
        (3.0, 30.0),
        reset_s * 1000 - 1_000,
    );
    usage_pipeline::ingest_pass(&setup.state, 15);
    let info = display(&setup);
    let week = info.weekly.unwrap();
    assert_eq!(week.state, "tracking");
    assert_eq!(week.percentage, Some(30.0), "the newer reading stands");
    assert_eq!(week.source.as_deref(), Some("usage_cache"), "and is named");
    assert_eq!(week.resets_at_ms, Some(reset_s * 1000 - 1_000));
    assert!(info.room_back.is_none(), "not out of room");
    assert_eq!(info.five_hour.unwrap().percentage, Some(3.0));
    let fable = &info.model_weeks[0];
    assert_eq!(
        (fable.model.as_str(), fable.window.percentage),
        ("Fable", Some(0.0))
    );
}

/// (a): a `/usage` reading Claude Code made for another Account (the
/// folder signed in again since) is never this Account's.
#[test]
fn another_accounts_usage_check_in_the_folder_never_shows_on_this_account() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    usage_cache(
        &setup,
        ("acct-a", "acct-b"),
        now() - 7 * MIN,
        (97.0, 100.0),
        now() + DAY,
    );
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    for window in [info.five_hour.as_ref(), info.weekly.as_ref()]
        .into_iter()
        .flatten()
    {
        assert_ne!(window.state, "exhausted");
        assert_eq!(window.percentage, None, "no reading of acct-b's here");
    }
}

/// (c): a limit on one model (`seven_day_opus` and the like) says nothing
/// about the whole week: the week isn't read as used up.
#[test]
fn a_limit_hit_on_one_model_is_never_the_whole_week() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let reset_s = (now() + DAY) / 1000;
    std::fs::write(
        setup.profile.join("projects/-w-p/s-1.jsonl"),
        hit_line(now() - HOUR, "seven_day_opus", reset_s),
    )
    .unwrap();
    usage_pipeline::ingest_pass(&setup.state, 1);
    let info = display(&setup);
    assert!(
        info.weekly
            .as_ref()
            .is_none_or(|week| week.state != "exhausted" && week.percentage.is_none()),
        "{:?}",
        info.weekly
    );
    assert!(info.room_back.is_none());
}
