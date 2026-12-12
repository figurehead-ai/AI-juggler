//! Claude's limits from its own records, for every session (the
//! maintainer's third report: every Claude account read
//! "Not measured yet", because the status line only exists for AI
//! Juggler's own launches). Read-only: no permission, no setting changed,
//! nothing sent.
//!
//! - **The Claude app's meter.** Each instance of the Claude app (one per
//!   `--user-data-dir`) keeps `plan-usage-history.json`:
//!   `{samples: [{org, t, u: {fh, sd}}]}`, the 5-hour (`fh`) and weekly
//!   (`sd`) percent used, for the organisation it is signed in to: one
//!   sample after each of its own usage checks. Those are not timed: the
//!   app (its December 2026 versions; its log says "poll requires tray
//!   open within 86400000ms", a limit Anthropic sets remotely) pauses its
//!   background check unless its menu-bar icon was opened in the last day,
//!   so a running app's newest sample can be days old (D-181, the
//!   maintainer's report on 0.5.6). It has no reset times. Only `org`,
//!   `t`, `fh` and `sd` are read. A sample is an account's only when the
//!   instance's own Code-session folders
//!   (`claude-code-sessions/<account>/<org>/`, names only) give exactly one
//!   account in that organisation.
//! - **Claude Code's last `/usage`.** The profile's state file keeps
//!   `cachedUsageUtilization {fetchedAtMs, accountUuid, utilization:
//!   {five_hour, seven_day: {utilization, resets_at}, limits[]}}` once
//!   `/usage` ran (or an app asked Claude Code for its usage). Only those
//!   fields and `oauthAccount`'s two ids are read, through a shape that
//!   skips everything else unkept; a reading for another account is not
//!   this profile's. `limits[]` rows are `{kind, percent, resets_at,
//!   scope}`: `session` (the 5 hours), `weekly_all` (the week, every
//!   model) and `weekly_scoped` (a week on one model only, `scope.model.
//!   display_name`). A team seat has no `weekly_all`, only a model's week
//!   (the maintainer's report, 0.1.6: "Claude Code reports no weekly
//!   limit" while Claude says "Fable only"), so a model's week is a limit
//!   of its own, read beside the two.
//! - **Limit hits.** When a limit is hit, Claude Code writes an assistant
//!   line with `error: "rate_limit"` and `quotaLimits {status: "rejected",
//!   rateLimitType, resetsAt}` into the session's transcript. Only the
//!   window, the reset and the line's time are kept.
//!
//! All three formats are undocumented (Claude Code's docs: the transcript
//! "entry format is internal to Claude Code and changes between
//! versions"). A file or line of another shape gives nothing, never a
//! guess.

use std::io::Read;
use std::path::{Path, PathBuf};

use juggler_core::model::Confidence;
use juggler_core::quota::{QuotaSample, WindowKind};

/// The Claude app's meter history, in each of its instance folders.
pub const APP_USAGE_FILE: &str = "plan-usage-history.json";
/// The largest meter history read (they are tens of KB).
const APP_USAGE_MAX: u64 = 4 * 1024 * 1024;
/// The most meter samples taken from one history (its newest).
const APP_SAMPLES_MAX: usize = 2_000;
/// The largest Claude Code state file read (most are under 1 MB).
const STATE_FILE_MAX: u64 = 32 * 1024 * 1024;
/// The app's Code-session folders, by account then organisation.
const APP_SESSIONS_DIR: &str = "claude-code-sessions";

/// A Claude sign-in: the account and the organisation it is in. Limits
/// belong to the pair (one person can be in a personal and a team
/// organisation, each with its own limits).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignIn {
    /// `oauthAccount.accountUuid`.
    pub account: String,
    /// `oauthAccount.organizationUuid`.
    pub org: String,
}

/// Claude Code's last `/usage` reading in a profile, when it is the
/// profile's own.
#[derive(Clone, Debug, PartialEq)]
pub struct UsageCacheReading {
    /// When Claude Code fetched it, epoch ms.
    pub fetched_at: i64,
    /// Its all-models windows, as Measured samples taken at `fetched_at`.
    pub samples: Vec<(WindowKind, QuotaSample)>,
    /// Its weekly limits on one model only, by the model's name as Claude
    /// shows it ("Fable"), as Measured samples taken at `fetched_at`.
    pub model_weeks: Vec<(String, QuotaSample)>,
}

/// The longest model name kept (Claude's are a word or two).
const MODEL_NAME_MAX: usize = 48;

/// What a profile's state file says about limits: its sign-in, and its
/// last `/usage` reading.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileLimits {
    /// The profile's sign-in, when it has one.
    pub sign_in: Option<SignIn>,
    /// Claude Code's last `/usage` reading, when it is this sign-in's.
    pub cache: Option<UsageCacheReading>,
}

/// The state file's shape: two ids and the usage cache, nothing else
/// (every other key, the account's email and any key field included, is
/// skipped while parsing and never kept).
#[derive(serde::Deserialize)]
struct StateShape {
    #[serde(rename = "oauthAccount", default)]
    oauth: Option<OauthIds>,
    #[serde(rename = "cachedUsageUtilization", default)]
    cache: Option<CacheShape>,
}

#[derive(serde::Deserialize)]
struct OauthIds {
    #[serde(rename = "accountUuid", default)]
    account: Option<String>,
    #[serde(rename = "organizationUuid", default)]
    org: Option<String>,
}

#[derive(serde::Deserialize)]
struct CacheShape {
    #[serde(rename = "fetchedAtMs", default)]
    fetched_at_ms: Option<serde_json::Number>,
    #[serde(rename = "accountUuid", default)]
    account: Option<String>,
    #[serde(default)]
    utilization: Option<UtilizationShape>,
}

#[derive(serde::Deserialize)]
struct UtilizationShape {
    #[serde(default)]
    five_hour: Option<WindowShape>,
    #[serde(default)]
    seven_day: Option<WindowShape>,
    #[serde(default)]
    limits: Option<Vec<LimitShape>>,
}

#[derive(serde::Deserialize)]
struct WindowShape {
    #[serde(default)]
    utilization: Option<serde_json::Value>,
    #[serde(default)]
    resets_at: Option<serde_json::Value>,
}

/// One row of the newer `limits[]` list: its kind (`session`,
/// `weekly_all`, `weekly_scoped`), percent, reset and, for a model's own
/// limit, its scope. Each field is read leniently: a row of another shape
/// gives nothing, and never spoils the rest of the reading.
#[derive(serde::Deserialize)]
struct LimitShape {
    #[serde(default)]
    kind: Option<serde_json::Value>,
    #[serde(default)]
    percent: Option<serde_json::Value>,
    #[serde(default)]
    resets_at: Option<serde_json::Value>,
    #[serde(default)]
    scope: Option<serde_json::Value>,
}

impl LimitShape {
    fn is(&self, kind: &str) -> bool {
        self.kind.as_ref().and_then(serde_json::Value::as_str) == Some(kind)
    }

    /// The model a `weekly_scoped` row limits, as Claude names it (only
    /// `scope.model.display_name` is read): a short plain name, never a
    /// guess (no name, no row).
    fn model_week(&self) -> Option<String> {
        if !self.is("weekly_scoped") {
            return None;
        }
        let name = self
            .scope
            .as_ref()?
            .get("model")?
            .get("display_name")?
            .as_str()?
            .trim();
        let plain = !name.is_empty()
            && name.chars().count() <= MODEL_NAME_MAX
            && !name.chars().any(char::is_control);
        plain.then(|| name.to_owned())
    }
}

/// A finite percentage, clamped to 0–100.
fn percent(value: Option<&serde_json::Value>) -> Option<f64> {
    value
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0))
}

/// The app's meter history: its samples, each read field by field.
#[derive(serde::Deserialize)]
struct History {
    #[serde(default)]
    samples: Vec<serde_json::Value>,
}

/// The sign-in and last `/usage` reading in a Claude Code state file's
/// bytes. `None` when it isn't a state file of that shape.
#[must_use]
pub fn profile_limits_from(bytes: &[u8]) -> Option<ProfileLimits> {
    let shape: StateShape = serde_json::from_slice(bytes).ok()?;
    let sign_in = shape.oauth.and_then(|ids| {
        Some(SignIn {
            account: ids.account.filter(|id| !id.is_empty())?,
            org: ids.org.filter(|id| !id.is_empty())?,
        })
    });
    let cache = shape.cache.and_then(|cache| {
        // Claude Code itself drops a reading made for another account.
        let own = sign_in.as_ref()?.account.as_str();
        if cache.account.as_deref() != Some(own) {
            return None;
        }
        let fetched_at = cache
            .fetched_at_ms
            .and_then(|n| n.as_f64())
            .filter(|ms| *ms > 0.0)?;
        #[allow(
        clippy::cast_possible_truncation,
        reason = "an epoch-ms time the Claude app wrote as a float: positive, finite, far inside i64"
    )]
        let fetched_at = fetched_at as i64;
        let windows = cache.utilization?;
        let rows = windows.limits.unwrap_or_default();
        let row = |kind: &str| rows.iter().find(|row| row.is(kind));
        let measured = |used: f64, reset: Option<&serde_json::Value>| QuotaSample {
            ts: fetched_at,
            used_pct: used,
            resets_at: reset.and_then(crate::quota_ingest::reset_ms),
            confidence: Confidence::Measured,
            held_until: None,
        };
        let mut samples = Vec::new();
        for (kind, window, fallback) in [
            (
                WindowKind::FiveHour,
                windows.five_hour.as_ref(),
                row("session"),
            ),
            (
                WindowKind::Weekly { anchor_ms: None },
                windows.seven_day.as_ref(),
                row("weekly_all"),
            ),
        ] {
            // The window's own figure, else its `limits[]` row's: a window
            // there with no figure (`utilization: null`) is no reading.
            let reading = window
                .and_then(|w| Some((percent(w.utilization.as_ref())?, w.resets_at.as_ref())))
                .or_else(|| {
                    fallback
                        .and_then(|r| Some((percent(r.percent.as_ref())?, r.resets_at.as_ref())))
                });
            if let Some((used, reset)) = reading {
                samples.push((kind, measured(used, reset)));
            }
        }
        let mut model_weeks: Vec<(String, QuotaSample)> = Vec::new();
        for row in &rows {
            let (Some(model), Some(used)) = (row.model_week(), percent(row.percent.as_ref()))
            else {
                continue;
            };
            if !model_weeks.iter().any(|(seen, _)| *seen == model) {
                model_weeks.push((model, measured(used, row.resets_at.as_ref())));
            }
        }
        Some(UsageCacheReading {
            fetched_at,
            samples,
            model_weeks,
        })
    });
    Some(ProfileLimits { sign_in, cache })
}

/// [`profile_limits_from`] for a profile folder's state file (the vendor's
/// default folder's is `~/.claude.json`). Streamed through the narrow
/// shape, size-capped; `None` when it can't be read.
#[must_use]
pub fn profile_limits(state_dir: &Path) -> Option<ProfileLimits> {
    let path = crate::claude_code::claude_state_file(state_dir);
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > STATE_FILE_MAX {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .ok()?
        .take(STATE_FILE_MAX)
        .read_to_end(&mut bytes)
        .ok()?;
    profile_limits_from(&bytes)
}

/// The profile's state file, for the caller's "has it changed" check.
#[must_use]
pub fn profile_state_file(state_dir: &Path) -> PathBuf {
    crate::claude_code::claude_state_file(state_dir)
}

/// The sign-ins an app instance's Code sessions were made under: the
/// names of its `claude-code-sessions/<account>/<org>/` folders (nothing
/// inside them is opened).
#[must_use]
pub fn instance_sign_ins(instance_dir: &Path) -> Vec<SignIn> {
    let dirs = |dir: &Path| -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                    .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let root = instance_dir.join(APP_SESSIONS_DIR);
    let mut out: Vec<SignIn> = dirs(&root)
        .into_iter()
        .flat_map(|account| {
            dirs(&root.join(&account))
                .into_iter()
                .map(move |org| SignIn {
                    account: account.clone(),
                    org,
                })
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The meter samples in an app instance's history that are `sign_in`'s,
/// newer than `after_ms`, oldest first (at most `APP_SAMPLES_MAX` of
/// the newest), from the history's bytes and the instance's sign-ins.
///
/// They are `sign_in`'s only when the instance's Code sessions name
/// exactly one account in the sample's organisation, and it is
/// `sign_in.account`: an instance two accounts of one organisation used
/// can't say whose a sample is, so none counts.
#[must_use]
pub fn app_usage_samples_from(
    bytes: &[u8],
    instance_sign_ins: &[SignIn],
    sign_in: &SignIn,
    after_ms: i64,
) -> Vec<(WindowKind, QuotaSample)> {
    let accounts_in_org: Vec<&str> = instance_sign_ins
        .iter()
        .filter(|seen| seen.org == sign_in.org)
        .map(|seen| seen.account.as_str())
        .collect();
    if accounts_in_org != [sign_in.account.as_str()] {
        return Vec::new();
    }
    let Ok(history) = serde_json::from_slice::<History>(bytes) else {
        return Vec::new();
    };
    let skip = history.samples.len().saturating_sub(APP_SAMPLES_MAX);
    let mut out = Vec::new();
    for sample in history.samples.iter().skip(skip) {
        if sample.get("org").and_then(serde_json::Value::as_str) != Some(sign_in.org.as_str()) {
            continue;
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "an epoch-ms time the Claude app wrote as a float: positive, finite, far inside i64"
        )]
        let Some(ts) = sample
            .get("t")
            .and_then(serde_json::Value::as_f64)
            .filter(|t| t.is_finite() && *t > 0.0)
            .map(|t| t as i64)
        else {
            continue;
        };
        if ts <= after_ms {
            continue;
        }
        let used = sample.get("u");
        for (key, kind) in [
            ("fh", WindowKind::FiveHour),
            ("sd", WindowKind::Weekly { anchor_ms: None }),
        ] {
            let Some(pct) = used
                .and_then(|u| u.get(key))
                .and_then(serde_json::Value::as_f64)
                .filter(|pct| pct.is_finite())
            else {
                continue;
            };
            out.push((
                kind,
                QuotaSample {
                    ts,
                    used_pct: pct.clamp(0.0, 100.0),
                    resets_at: None,
                    confidence: Confidence::Measured,
                    held_until: None,
                },
            ));
        }
    }
    out.sort_by_key(|(_, sample)| sample.ts);
    out
}

/// [`app_usage_samples_from`] for an instance folder: its history file,
/// size-capped, and its sign-ins. Nothing when either is missing.
#[must_use]
pub fn app_usage_samples(
    instance_dir: &Path,
    sign_in: &SignIn,
    after_ms: i64,
) -> Vec<(WindowKind, QuotaSample)> {
    let path = instance_dir.join(APP_USAGE_FILE);
    let Some(text) = juggler_adapter::live::read_small(&path, APP_USAGE_MAX) else {
        return Vec::new();
    };
    app_usage_samples_from(
        text.as_bytes(),
        &instance_sign_ins(instance_dir),
        sign_in,
        after_ms,
    )
}

/// 0.5.9 (D-197): when the newest reading in an app instance's usage
/// history (`APP_USAGE_FILE`, written by the Claude app when it fetches
/// the plan's usage) was taken, epoch ms, whoever's it is: a hidden launch
/// waits for it to move. Nothing but the samples' times is read.
#[must_use]
pub fn app_usage_newest_at(instance_dir: &Path) -> Option<i64> {
    let text =
        juggler_adapter::live::read_small(&instance_dir.join(APP_USAGE_FILE), APP_USAGE_MAX)?;
    let history = serde_json::from_str::<History>(&text).ok()?;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "an epoch-ms time the Claude app wrote as a float: positive, finite, far inside i64"
    )]
    history
        .samples
        .iter()
        .filter_map(|sample| sample.get("t").and_then(serde_json::Value::as_f64))
        .filter(|t| t.is_finite() && *t > 0.0)
        .map(|t| t as i64)
        .max()
}

/// A limit hit, from one transcript line: the window that ran out, used
/// up from the line's time until the vendor's reset. Only `error`,
/// `timestamp` and `quotaLimits`' (or `apiErrorParams.rate_limit_info`'s)
/// `status`, `rateLimitType` and `resetsAt` are read. A per-model weekly
/// limit (Opus, Sonnet) says nothing about the whole week, so it gives
/// nothing.
#[must_use]
pub fn limit_hit_sample(line: &serde_json::Value) -> Option<(WindowKind, QuotaSample)> {
    if line.get("error").and_then(serde_json::Value::as_str) != Some("rate_limit") {
        return None;
    }
    let info = rate_limit_record(line)?;
    if info.get("status").and_then(serde_json::Value::as_str) != Some("rejected") {
        return None;
    }
    let kind = match info
        .get("rateLimitType")
        .and_then(serde_json::Value::as_str)?
    {
        "five_hour" => WindowKind::FiveHour,
        "seven_day" => WindowKind::Weekly { anchor_ms: None },
        _ => return None,
    };
    let resets_at = info
        .get("resetsAt")
        .and_then(crate::quota_ingest::reset_ms)?;
    let ts = line
        .get("timestamp")
        .and_then(serde_json::Value::as_str)
        .and_then(juggler_core::time::timestamp_ms)?;
    Some((
        kind,
        QuotaSample {
            ts,
            used_pct: 100.0,
            resets_at: Some(resets_at),
            confidence: Confidence::Measured,
            held_until: None,
        },
    ))
}

/// A rate-limit error line's own record of its limit: `quotaLimits`, or
/// (older lines) `apiErrorParams.rate_limit_info`.
fn rate_limit_record(line: &serde_json::Value) -> Option<&serde_json::Value> {
    line.get("quotaLimits")
        .filter(|v| v.is_object())
        .or_else(|| {
            line.get("apiErrorParams")
                .and_then(|params| params.get("rate_limit_info"))
                .filter(|v| v.is_object())
        })
}

/// 0.5.5 J18: a turn stopped by a limit, from one transcript line: the
/// line Claude Code (and the Claude app's Code tab, the same transcripts)
/// writes in place of the model's reply when a limit refuses the request,
/// `type: "assistant"` with `error: "rate_limit"` (its words, "You've hit
/// your weekly limit · resets …", are the tool's, never the agent's). The
/// window from `rateLimitType` (`five_hour` the session's 5 hours, any
/// `seven_day…` the week, a model's week too), the reset from `resetsAt`,
/// in `quotaLimits` or `apiErrorParams.rate_limit_info`; a line naming
/// neither is a stop of no known window. Only those fields, `type`,
/// `error` and `timestamp` are read.
#[must_use]
pub fn limit_stop(line: &serde_json::Value) -> Option<juggler_adapter::live::LimitHit> {
    if line.get("type").and_then(serde_json::Value::as_str) != Some("assistant")
        || line.get("error").and_then(serde_json::Value::as_str) != Some("rate_limit")
    {
        return None;
    }
    let info = rate_limit_record(line);
    let window = info
        .and_then(|info| info.get("rateLimitType"))
        .and_then(serde_json::Value::as_str)
        .and_then(|kind| match kind {
            "five_hour" => Some(WindowKind::FiveHour),
            kind if kind.starts_with("seven_day") => Some(WindowKind::Weekly { anchor_ms: None }),
            _ => None,
        });
    Some(juggler_adapter::live::LimitHit {
        at_ms: line
            .get("timestamp")
            .and_then(serde_json::Value::as_str)
            .and_then(juggler_core::time::timestamp_ms)
            .unwrap_or_default(),
        resets_at_ms: info
            .and_then(|info| info.get("resetsAt"))
            .and_then(crate::quota_ingest::reset_ms),
        window,
    })
}

/// The limit hits in one transcript line's bytes: parsed only when the
/// line names the error.
fn limit_hit_in(line: &[u8]) -> Option<(WindowKind, QuotaSample)> {
    const NEEDLE: &[u8] = b"\"rate_limit\"";
    if !line.windows(NEEDLE.len()).any(|window| window == NEEDLE) {
        return None;
    }
    let value = serde_json::from_slice::<serde_json::Value>(line).ok()?;
    limit_hit_sample(&value)
}

/// One transcript line, only what tells a reply from a limit hit: its
/// type, whether a sub-agent wrote it, its error word and its model (the
/// message's text and everything else are skipped unkept).
#[derive(serde::Deserialize)]
struct TurnLine {
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(rename = "isSidechain", default)]
    sidechain: bool,
    #[serde(default)]
    error: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    message: Option<TurnMessage>,
}

#[derive(serde::Deserialize)]
struct TurnMessage {
    #[serde(default)]
    model: Option<String>,
}

/// The model Claude Code names on a line it wrote itself (an error, an
/// interruption), not the model's own reply.
pub const SYNTHETIC_MODEL: &str = "<synthetic>";

/// A session's limit from its transcript's tail (`tail`: whole lines): the
/// newest assistant line of the session itself (never a sub-agent's) that
/// is a limit hit, when no reply of the model follows it. Read from the
/// end, so only the last few lines are parsed. Claude Code writes the hit
/// as an assistant line of its own (`error: "rate_limit"` with
/// `quotaLimits.status: "rejected"`); a new prompt typed at the limit
/// gets another one, and the next real reply (a line with no error, from
/// a model) means the session carried on. A warning, a limit on one model
/// and any other error are no hit ([`limit_hit_sample`]) and leave the
/// reading to the lines before them.
#[must_use]
pub fn limit_hit_in_tail(tail: &str) -> Option<juggler_adapter::live::LimitHit> {
    for raw in tail.lines().rev() {
        if !raw.contains("\"assistant\"") {
            continue;
        }
        let Ok(line) = serde_json::from_str::<TurnLine>(raw) else {
            continue; // the cut first line, or another shape
        };
        if line.kind.as_deref() != Some("assistant") || line.sidechain {
            continue;
        }
        if line.error.is_some() {
            let hit = limit_hit_in(raw.as_bytes());
            if let Some((window, sample)) = hit {
                return Some(juggler_adapter::live::LimitHit {
                    at_ms: sample.ts,
                    resets_at_ms: sample.resets_at,
                    window: Some(window),
                });
            }
            continue;
        }
        let model = line.message.and_then(|message| message.model);
        if model.as_deref() == Some(SYNTHETIC_MODEL) {
            continue;
        }
        return None; // the model replied: the session carried on
    }
    None
}

/// The limit hits in a whole transcript, one line in memory at a time
/// (the one-time look back for hits written before they were kept).
#[must_use]
pub fn limit_hits_in(path: &Path) -> Vec<(WindowKind, QuotaSample)> {
    let mut out = Vec::new();
    let _ = crate::transcript::for_each_line(path, |_, line| {
        out.extend(limit_hit_in(line));
        true
    });
    out
}

/// The limit hits in the transcript at `path`, or in every transcript
/// under it (a folder a move renamed: a conversation's sub-agents), each
/// with its file.
#[must_use]
pub fn limit_hits_at(path: &Path) -> Vec<(PathBuf, WindowKind, QuotaSample)> {
    let mut files = Vec::new();
    if path.is_dir() {
        crate::claude_code::collect_jsonl(path, &mut files, 0);
    } else if path.is_file() {
        files.push(path.to_path_buf());
    }
    files
        .into_iter()
        .flat_map(|file| {
            limit_hits_in(&file)
                .into_iter()
                .map(move |(kind, hit)| (file.clone(), kind, hit))
        })
        .collect()
}

/// D-39 (needs the maintainer's ruling; off until then): the arguments
/// that run Claude Code's own `/usage` headless. It is a local command (no
/// model call), keeps no transcript, starts no MCP server and runs no
/// hook. Claude Code asks Anthropic with its own sign-in (AI Juggler never
/// sees it) and leaves the answer in the profile's state file, where
/// [`profile_limits`] reads it.
#[must_use]
pub fn usage_probe_args() -> Vec<String> {
    [
        "-p",
        "/usage",
        // 0.5.9 (usage freshness, the never-a-prompt guard): its counters
        // say whether the run stayed local ([`probe_went_to_model`]).
        "--output-format",
        "json",
        "--no-session-persistence",
        "--strict-mcp-config",
        "--settings",
        r#"{"disableAllHooks":true}"#,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// D-181: Claude Code's own words, on its error output, for a sign-in in
/// the folder that has ended or was refused (2.1.333: "Warning: this
/// sign-in may have ended between …", "this login reached its time limit
/// and cannot be renewed", "Login expired · Please run /login", "OAuth
/// token revoked", "Not logged in"). A sign-in has a fixed lifetime that
/// renewing doesn't move, so a profile used only through the Claude app
/// (which signs its own sessions in) keeps a CLI sign-in that ends a month
/// on, and its `/usage` then measures nothing. Its warning that a sign-in
/// *will* end ("ends between …", "can end at any time") isn't one.
const SIGNED_OUT_WORDS: [&str; 6] = [
    "sign-in may have ended",
    "reached its time limit",
    "login expired",
    "token revoked",
    "not logged in",
    "please run /login",
];

/// D-181: whether `/usage`'s error output says its sign-in has ended
/// (`SIGNED_OUT_WORDS`). Read only to tell this; never kept or logged.
#[must_use]
pub fn probe_says_signed_out(stderr: &str) -> bool {
    let said = stderr.to_lowercase();
    SIGNED_OUT_WORDS.iter().any(|words| said.contains(words))
}

/// 0.5.9 (usage freshness, the never-a-prompt guard): whether a `/usage`
/// run's JSON result (`stdout`) says it went to the model, a turn taken or
/// tokens or a cost spent, instead of running Claude Code's own local
/// command (as 2.1.x does: `num_turns` 0, no tokens, no cost, an empty
/// `modelUsage`). Read only these counters; the answer's words are never
/// read, kept or logged. The result is the whole output, or its last line
/// that is one (a line of text before it, a warning, is passed over).
/// Output with no such result says nothing (`false`).
#[must_use]
pub fn probe_went_to_model(stdout: &str) -> bool {
    let parse = |text: &str| serde_json::from_str::<serde_json::Value>(text.trim()).ok();
    let Some(result) = parse(stdout)
        .or_else(|| stdout.lines().rev().find_map(parse))
        .filter(serde_json::Value::is_object)
    else {
        return false;
    };
    let number = |path: &str| {
        result
            .pointer(path)
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0)
    };
    number("/num_turns") > 0.0
        || number("/total_cost_usd") > 0.0
        || number("/usage/input_tokens") > 0.0
        || number("/usage/output_tokens") > 0.0
        || result
            .get("modelUsage")
            .and_then(serde_json::Value::as_object)
            .is_some_and(|models| !models.is_empty())
}

#[cfg(test)]
mod tests;
