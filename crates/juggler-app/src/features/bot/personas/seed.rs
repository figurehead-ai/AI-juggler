//! The seeding steps the persona fixtures share: each writes one kind of
//! record through the store or command the app writes it with.

use std::path::PathBuf;
use std::sync::Arc;

use juggler_core::model::{InstanceKind, ProjectId, SessionId, SessionStatus, Timestamp};
use juggler_core::quota::{QuotaSample, UsageEvent, WindowKind};

use super::{DAY, Fixture, HOUR, MIN};
use crate::state::AppState;

/// One usage window's reading: used %, and when it resets (ms from now).
pub(crate) type Window = (f64, Option<i64>);

/// An Account as the persona file lists it.
pub(crate) struct AccountSpec<'a> {
    /// Its folder's id (its sign-in folder).
    pub id: &'a str,
    /// The tool it signs in (`claude-code`, `codex`, `zcode`, …).
    pub tool: &'a str,
    /// Its name.
    pub label: &'a str,
    /// Its plan's word.
    pub plan: &'a str,
    /// Its monthly fee (stored in USD: the app keeps no other currency).
    pub fee: Option<f64>,
    /// The 5-hour window.
    pub five_hour: Option<Window>,
    /// The weekly window.
    pub weekly: Option<Window>,
    /// This month's usage estimate at API prices, USD.
    pub estimate: Option<f64>,
}

/// Where a session runs.
#[derive(Clone, Copy)]
pub(crate) enum Runs<'a> {
    /// A CLI App on Account folder `0`.
    Cli(&'a str),
    /// Desktop App `0` (an id [`Seeder::desktop_app`] gave) on folder `1`.
    Desktop(&'a str, &'a str),
}

/// A session as the persona file lists it.
pub(crate) struct SessionSpec<'a> {
    /// Its name (the label the rail shows).
    pub name: &'a str,
    /// Its project's name.
    pub project: &'a str,
    /// Where it runs.
    pub runs: Runs<'a>,
    /// Its state.
    pub status: SessionStatus,
    /// Started, ms before now.
    pub started_ago: i64,
    /// Last activity, ms before now.
    pub last_ago: i64,
    /// What the user asked, then the agent's last turn (its question when
    /// it waits).
    pub turns: (&'a str, &'a str),
}

/// The seeder: builds a [`Fixture`] step by step.
pub(crate) struct Seeder {
    pub fx: Fixture,
    seq: u32,
    /// Conversations open now: (folder, tool, id, state).
    open_now: Vec<(
        String,
        String,
        String,
        crate::features::conversations::scan::State,
    )>,
}

/// The file a signed-in folder of `tool` holds (its name only; a fixture
/// writes a placeholder, the app never opens it).
fn sign_in_file(tool: &str) -> Option<&'static str> {
    match tool {
        juggler_adapters::CLAUDE_CODE_ID => Some(".credentials.json"),
        _ => None,
    }
}

/// For a Claude folder: writes the state file naming a fixture account (as
/// a signed-in folder's names its own) and returns the identity the
/// Accounts read derives from it (`vendor|subject|org`, hashed).
fn signed_in_as(state: &Arc<AppState>, tool: &str, dir: &std::path::Path) -> Option<String> {
    if tool != juggler_adapters::CLAUDE_CODE_ID {
        return None;
    }
    let subject = format!("fixture-{}", dir.file_name()?.to_string_lossy());
    std::fs::write(
        juggler_adapters::claude_code::claude_state_file(dir),
        serde_json::json!({"oauthAccount": {"accountUuid": subject}}).to_string(),
    )
    .ok()?;
    Some(crate::features::subscriptions::app_accounts::identity_hash(
        &vendor_of(state, tool),
        &subject,
        None,
    ))
}

/// The vendor `tool`'s sign-ins are stored under, as the Accounts read
/// names it.
fn vendor_of(state: &Arc<AppState>, tool: &str) -> String {
    state
        .registry
        .get(&juggler_core::model::HarnessId::new(tool.to_owned()))
        .map_or_else(|| tool.to_owned(), |adapter| adapter.sign_in_vendor())
}

/// [`Seeder::when`]'s placing: `ago` ms before the spec's now (`spec` ms
/// after its midnight), in a run at `now` whose day began at `midnight`.
fn placed(now: i64, midnight: i64, spec: i64, ago: i64) -> i64 {
    if ago <= 0 {
        return now - ago;
    }
    let run = now - midnight;
    if ago <= spec {
        return if run >= spec {
            now - ago
        } else {
            midnight + (spec - ago) * run / spec.max(1)
        };
    }
    if ago < DAY {
        return if run >= spec {
            midnight - (ago - spec) * (DAY - run) / (DAY - spec).max(1)
        } else {
            now - ago
        };
    }
    let t = spec - ago;
    let pinned = midnight + t.div_euclid(DAY) * DAY + t.rem_euclid(DAY);
    pinned.min(now - ago)
}

/// The control run, must 11: a time keeps its day and order whatever the
/// hour the bank runs at.
#[cfg(test)]
#[test]
fn a_spec_time_keeps_its_day_at_any_hour() {
    let spec = 13 * HOUR + 5 * MIN;
    let midnight = 100 * DAY;
    for run in [
        30 * MIN,
        9 * HOUR,
        13 * HOUR + 5 * MIN,
        19 * HOUR + 47 * MIN,
        23 * HOUR + 50 * MIN,
    ] {
        let now = midnight + run;
        let today = placed(now, midnight, spec, HOUR + 50 * MIN);
        let earlier_today = placed(now, midnight, spec, 2 * HOUR + 35 * MIN);
        let yesterday = placed(now, midnight, spec, 18 * HOUR + 45 * MIN);
        let older = placed(now, midnight, spec, 5 * DAY + 3 * HOUR);
        assert!((midnight..=now).contains(&today), "{run}");
        assert!(earlier_today <= today && earlier_today >= midnight, "{run}");
        assert!(yesterday < midnight && yesterday > now - DAY, "{run}");
        assert!(older < yesterday, "{run}");
        assert_eq!(placed(now, midnight, spec, -HOUR), now + HOUR);
    }
    assert_eq!(spec_clock("Tuesday 1:05 PM, Europe/Lisbon"), Some(spec));
}

/// The spec's now as ms since its midnight ("Tuesday 1:05 PM, …" →
/// 13:05), `None` when it says no clock.
pub(super) fn spec_clock(spec_now: &str) -> Option<i64> {
    let words: Vec<&str> = spec_now
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .collect();
    let at = words.iter().position(|w| w.contains(':'))?;
    let (h, m) = words[at].split_once(':')?;
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    let pm = words.get(at + 1).map(|w| w.to_ascii_uppercase());
    let h = match pm.as_deref() {
        Some("PM") if h < 12 => h + 12,
        Some("AM") if h == 12 => 0,
        _ => h,
    };
    Some(h * HOUR + m * MIN)
}

impl Seeder {
    /// A fresh data folder, Bot's Beta on, Apple's engine shared, the
    /// window's local hour known, reminders' scheduler installed. Claude
    /// Code's adapter is registered (its binary `true`: nothing runs) so
    /// what it observes, an Account's room among it, can be watched, as
    /// on a real Mac; every Account folder is under the fixture's root.
    pub(crate) fn new(persona: &'static str, spec_now: &'static str) -> Self {
        // 0.5.11 (D-200): the persona's own "Now", before anything reads
        // the clock.
        let (clock, now) = super::pin_clock(spec_now);
        let dir = tempfile::tempdir().unwrap();
        let claude: juggler_adapter::SharedAdapter = Arc::new(
            juggler_adapters::ClaudeCodeAdapter::with_bin("/usr/bin/true"),
        );
        let state = crate::test_support::state_with(dir.path().join("data"), vec![claude]);
        crate::features::bot::real_model_tests::beta_on(&state.storage.lock().unwrap());
        let hour = jiff::Timestamp::from_millisecond(now)
            .unwrap()
            .to_zoned(crate::features::schedule::zone::local())
            .hour();
        state
            .notifier
            .local_hour_seen(u32::try_from(hour).ok(), now);
        let _ = state
            .schedules
            .install(crate::features::schedule::handlers());
        Self {
            fx: Fixture {
                persona,
                spec_now,
                _dir: dir,
                state,
                now,
                anchors: Vec::new(),
                sessions: std::collections::BTreeMap::new(),
                pools: std::collections::BTreeMap::new(),
                notes: Vec::new(),
                _clock: clock,
            },
            seq: 0,
            open_now: Vec::new(),
        }
    }

    pub(crate) fn state(&self) -> Arc<AppState> {
        Arc::clone(&self.fx.state)
    }

    fn root(&self) -> PathBuf {
        self.fx._dir.path().to_path_buf()
    }

    /// The time `ago` ms before the spec's now lands on in this run, on the
    /// same day as in the spec (0.5.7, the control run, must 11: run in the
    /// evening, "yesterday 6:20 PM" landed at 1:02 AM today and "only one
    /// finished today" could not be true). Today's stay today (squeezed
    /// into what of today has passed when the run is earlier in the day
    /// than the spec's now), yesterday's within the last day stay
    /// yesterday and within the last day, older ones keep the spec's clock
    /// on their day; ahead is as far ahead.
    pub(crate) fn when(&self, ago: i64) -> i64 {
        let now = self.fx.now;
        let Some(spec) = spec_clock(self.fx.spec_now) else {
            return now - ago;
        };
        if ago <= 0 {
            return now - ago;
        }
        let midnight = jiff::Timestamp::from_millisecond(now)
            .ok()
            .and_then(|t| {
                t.to_zoned(crate::features::schedule::zone::local())
                    .start_of_day()
                    .ok()
            })
            .map_or(now - now.rem_euclid(DAY), |z| {
                z.timestamp().as_millisecond()
            });
        placed(now, midnight, spec, ago)
    }

    /// The time `spec` (the persona file's words) lands on: `ago` ms
    /// before now (negative: ahead), on its day ([`Self::when`]). Kept
    /// for the review's time map.
    pub(crate) fn at(&mut self, spec: &str, ago: i64) -> i64 {
        let at = self.when(ago);
        if !self.fx.anchors.iter().any(|(label, _)| label == spec) {
            self.fx.anchors.push((spec.to_owned(), at));
        }
        at
    }

    /// A note for the review file.
    pub(crate) fn note(&mut self, text: impl Into<String>) {
        self.fx.notes.push(text.into());
    }

    /// 0.5.7 (must 7): an Account whose folder holds no sign-in any more,
    /// as one the user signed out of reads: its sign-in file and the
    /// account its state file names are gone. Its tool's own adapter then
    /// reads it signed out, as on a real Mac; nothing is marked by hand.
    pub(crate) fn sign_out(&mut self, id: &str, tool: &str) {
        let dir = self.root().join(id);
        if let Some(name) = sign_in_file(tool) {
            let _ = std::fs::remove_file(dir.join(name));
        }
        if tool == juggler_adapters::CLAUDE_CODE_ID {
            let _ = std::fs::remove_file(juggler_adapters::claude_code::claude_state_file(&dir));
        }
    }

    /// An app setting, as its screen saves it.
    pub(crate) fn setting(&mut self, key: &str, value: &str) {
        let storage = self.fx.state.storage.lock().unwrap();
        storage.app_settings().set(key, value).unwrap();
    }

    /// An Account: its folder (plan), its subscription (name and fee),
    /// its usage readings and this month's estimate.
    pub(crate) fn account(&mut self, spec: &AccountSpec<'_>) {
        let now = self.fx.now;
        let root = self.root();
        let storage = self.fx.state.storage.lock().unwrap();
        // The folder holds a sign-in, as a signed-in one does: the Accounts
        // read checks the file is there (never its contents), and a Claude
        // folder a desktop App shares with no sign-in in it reads "not
        // signed in" and leaves its subscription (must 24: "No plan price
        // set" for both Claude plans).
        let dir = root.join(spec.id);
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(name) = sign_in_file(spec.tool) {
            std::fs::write(dir.join(name), "{\"fixture\":true}").unwrap();
        }
        let mut folder = crate::test_support::account(spec.id, spec.tool, spec.label, dir.clone());
        folder.plan = Some(juggler_core::model::PlanTier::new(spec.plan));
        storage.accounts().insert(&folder).unwrap();
        let profile = format!("rec-{}", spec.id);
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings(
                &profile, spec.label, spec.id,
            ))
            .unwrap();
        let subs = storage.subscriptions();
        // An Account's id keeps its identity's first 16 characters: a hash
        // of the folder keeps two folders' ids apart.
        let identity = match signed_in_as(&self.fx.state, spec.tool, &dir) {
            // Must 24: the identity the Accounts read finds in the folder,
            // so the read keeps the folder on this subscription.
            Some(identity) => identity,
            None => {
                use std::hash::{Hash as _, Hasher as _};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                spec.id.hash(&mut hasher);
                format!("{:016x}", hasher.finish())
            }
        };
        // The vendor the Accounts read stores a sign-in under (Claude's is
        // "anthropic", not the tool's id): the read finds this subscription
        // again, never a new one without a price (must 24).
        let vendor = vendor_of(&self.fx.state, spec.tool);
        let sub = subs.upsert(&vendor, &identity, now).unwrap();
        subs.rename(&sub, Some(spec.label)).unwrap();
        subs.set_terms(&sub, Some(spec.plan), None, spec.fee)
            .unwrap();
        subs.set_folder(spec.id, Some(&sub)).unwrap();
        let mut samples = Vec::new();
        for (kind, window) in [
            (WindowKind::FiveHour, spec.five_hour),
            (WindowKind::Weekly { anchor_ms: None }, spec.weekly),
        ] {
            if let Some((used, resets_in)) = window {
                samples.push((
                    spec.id.to_owned(),
                    kind,
                    QuotaSample {
                        ts: now - MIN,
                        used_pct: used,
                        resets_at: resets_in.map(|ahead| now + ahead),
                        confidence: juggler_core::model::Confidence::Measured,
                        held_until: None,
                    },
                ));
            }
        }
        storage.usage().insert_samples(&samples).unwrap();
        // The month's estimate as one priced call, a day ago (the usage
        // pipeline's own rows; the meter's few calls beside it).
        let call = |back: i64, usd: Option<f64>| UsageEvent {
            account: spec.id.into(),
            session: None,
            ts: now - back,
            model: Some("fixture-model".into()),
            tokens: juggler_core::model::TokenCounts {
                input: 2_000,
                ..juggler_core::model::TokenCounts::default()
            },
            credits: None,
            usd_est: usd,
            source: juggler_core::quota::UsageSource::Transcript,
            confidence: juggler_core::model::Confidence::Measured,
            detail: juggler_core::quota::UsageDetail::default(),
            msg_uuid: Some(format!("{}-{back}", spec.id)),
        };
        if spec.five_hour.is_some() || spec.weekly.is_some() {
            let mut events = vec![call(2 * MIN, None), call(3 * MIN, None)];
            if let Some(usd) = spec.estimate {
                events.push(call(DAY, Some(usd)));
            }
            storage.usage().insert_events(&events).unwrap();
        }
    }

    /// A CLI App of `tool` on folder `folder`, as the Apps page makes it.
    pub(crate) fn cli_app(&mut self, tool: &str, folder: &str) -> String {
        let now = self.fx.now;
        let storage = self.fx.state.storage.lock().unwrap();
        storage.apps().upsert_cli(tool, folder, now).unwrap()
    }

    /// A desktop App (`host`: `claude-app`, `codex-app`, `cursor`,
    /// `zcode-app`) running `tool`, its profile `instance` on `folder`,
    /// named `label`, added by the user. Its id.
    pub(crate) fn desktop_app(
        &mut self,
        host: &str,
        tool: &str,
        instance: &str,
        folder: Option<&str>,
        label: &str,
    ) -> String {
        let dir = self.root().join("apps").join(instance);
        std::fs::create_dir_all(&dir).unwrap();
        let now = self.fx.now;
        let storage = self.fx.state.storage.lock().unwrap();
        let apps = storage.apps();
        let id = apps
            .upsert_desktop(tool, host, Some(&dir.to_string_lossy()), now)
            .unwrap();
        apps.set_folder(&id, folder).unwrap();
        apps.rename(&id, Some(label)).unwrap();
        apps.add(&id).unwrap();
        id
    }

    /// Project `name` (a repository folder; the window makes it one).
    pub(crate) fn project(&mut self, name: &str) -> (String, PathBuf) {
        let path = self.root().join("repos").join(name);
        std::fs::create_dir_all(path.join(".git")).unwrap();
        std::fs::write(path.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
        let storage = self.fx.state.storage.lock().unwrap();
        (
            storage.projects().ensure(&path).unwrap().id.to_string(),
            path,
        )
    }

    /// A transcript of one ask and the agent's last turn (Claude Code's
    /// lines), at `at` ms; its path.
    fn transcript(
        &self,
        file: &str,
        cwd: &std::path::Path,
        turns: (&str, &str),
        at: i64,
    ) -> PathBuf {
        let path = self
            .root()
            .join("transcripts")
            .join(format!("{file}.jsonl"));
        let stamp = |ms: i64| jiff::Timestamp::from_millisecond(ms).unwrap().to_string();
        let line = crate::features::feed::turns::tests::line;
        crate::features::feed::turns::tests::write_lines(
            &path,
            &[
                line(
                    "user",
                    &stamp(at - 2 * MIN),
                    &serde_json::json!(turns.0),
                    cwd,
                ),
                line(
                    "assistant",
                    &stamp(at),
                    &serde_json::json!([{"type": "text", "text": turns.1}]),
                    cwd,
                ),
            ],
        );
        path
    }

    /// A session AI Juggler holds (its own record), named, with its last
    /// turn; its id.
    pub(crate) fn session(&mut self, spec: &SessionSpec<'_>) -> String {
        self.seq += 1;
        let id = format!("s-{}-{}", spec.name.replace(' ', "-"), self.seq);
        let (project, cwd) = self.project(spec.project);
        let last = self.when(spec.last_ago);
        let transcript =
            (!spec.turns.1.is_empty()).then(|| self.transcript(&id, &cwd, spec.turns, last));
        let (folder, app) = match spec.runs {
            Runs::Cli(folder) => (folder, None),
            Runs::Desktop(app, folder) => (folder, Some(app)),
        };
        let storage = self.fx.state.storage.lock().unwrap();
        let mut record =
            crate::test_support::instance(&id, &format!("rec-{folder}"), spec.status, cwd);
        record.project = Some(ProjectId::new(project.as_str()));
        record.kind = if app.is_some() {
            InstanceKind::Desktop
        } else {
            InstanceKind::Terminal
        };
        record.started_at = Timestamp::from_millis(self.when(spec.started_ago).min(last));
        record.last_activity = Some(Timestamp::from_millis(last));
        record.transcript_ref = transcript.map(|path| juggler_core::model::TranscriptRef {
            path,
            native_id: None,
        });
        storage.sessions().insert(&record).unwrap();
        let sid = SessionId::new(id.as_str());
        storage.sessions().set_label(&sid, Some(spec.name)).unwrap();
        if let Some(app) = app {
            storage.apps().set_session(&id, app).unwrap();
        }
        drop(storage);
        self.fx
            .sessions
            .entry(spec.name.to_owned())
            .or_insert_with(|| id.clone());
        id
    }

    /// `count` ended sessions in `project` on `folder` (unnamed: the rail
    /// names them by their facts), spread over the last `days` days.
    pub(crate) fn ended(&mut self, project: &str, folder: &str, count: i64, days: i64) {
        for n in 0..count {
            let ago = DAY + (n * days.max(1) * DAY) / count.max(1) + 3 * HOUR;
            self.seq += 1;
            let id = format!("s-ended-{project}-{}", self.seq);
            let (project_id, cwd) = self.project(project);
            let storage = self.fx.state.storage.lock().unwrap();
            let mut record = crate::test_support::instance(
                &id,
                &format!("rec-{folder}"),
                SessionStatus::Finished,
                cwd,
            );
            record.project = Some(ProjectId::new(project_id.as_str()));
            record.started_at = Timestamp::from_millis(self.fx.now - ago - HOUR);
            record.last_activity = Some(Timestamp::from_millis(self.fx.now - ago));
            storage.sessions().insert(&record).unwrap();
        }
    }

    /// A conversation in the user's own app (the conversation index, keyed
    /// `account:conversation`, no AI Juggler session on it), open now in
    /// `open`'s state or closed, with its transcript; its key.
    pub(crate) fn conversation(
        &mut self,
        (name, project): (&str, &str),
        (folder, tool): (&str, &str),
        open: Option<crate::features::conversations::scan::State>,
        last_ago: i64,
        turns: (&str, &str),
    ) -> String {
        self.seq += 1;
        let id = format!("c-{}-{}", name.replace(' ', "-"), self.seq);
        let (_, cwd) = self.project(project);
        let last = self.when(last_ago);
        crate::test_support::outside_conversation(
            &self.fx.state,
            (folder, tool),
            &id,
            name,
            &cwd,
            last,
        );
        // Its transcript where the index says it is.
        let path = cwd.join(".lab-transcripts").join(format!("{id}.jsonl"));
        let written = self.transcript(&id, &cwd, turns, last);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::rename(written, &path).unwrap();
        if let Some(state) = open {
            self.open_now
                .push((folder.to_owned(), tool.to_owned(), id.clone(), state));
        }
        let key = crate::features::sessions::seen::source_key(folder, &id);
        self.fx.sessions.insert(name.to_owned(), key.clone());
        key
    }

    /// The live look: every conversation [`Self::conversation`] left open,
    /// open now (call once, after the last one).
    pub(crate) fn look(&mut self) {
        let open: Vec<(
            &str,
            &str,
            &str,
            crate::features::conversations::scan::State,
        )> = self
            .open_now
            .iter()
            .map(|(a, t, i, s)| (a.as_str(), t.as_str(), i.as_str(), *s))
            .collect();
        crate::test_support::live_look(&self.fx.state, &open);
    }
}
