//! One place works out a session's state and need, for every session
//! alike: a session in another app, Desktop or CLI, that is stuck, at
//! its limit or past its reset, reads the same in Needs you (and so the
//! bell and the one count), on its row, and in what Bot is given; one
//! closed during a turn says so on its ended row, never in Needs you.
//!
//! Each test drives the real paths: the conversation index's live look,
//! the stuck rule's engine (as `conversations_tick` leaves it), the
//! transcript's limit stop, the seen marks; then reads Needs you
//! (`read_sources` → `work_out`), the row (`working_impl`, as the rail
//! and History are served it) and Bot (`world::outside_row`, and its
//! needs list `count::needing`).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use juggler_adapter::live::HostKind;
use juggler_core::model::SessionId;
use juggler_supervisor::HeuristicInputs;

use crate::features::bot::dto::BotState;
use crate::features::conversations::ConversationIndex;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::conversations::places::Host;
use crate::features::conversations::scan::{LiveEntry, LiveModel, Place, State};
use crate::features::notifications::centre::NeedInput;
use crate::features::notifications::needs::{read_sources, work_out};
use crate::state::AppState;

const ACCOUNT: &str = "acct-work";
const TOOL: &str = "claude-code";
const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

/// Where a session runs: a desktop app or a CLI in a terminal.
#[derive(Clone, Copy, Debug)]
enum App {
    Desktop,
    Cli,
}

const BOTH: [App; 2] = [App::Desktop, App::Cli];

struct Lab {
    dir: tempfile::TempDir,
    state: Arc<AppState>,
    now: i64,
    /// What is open now, as the live look last saw it.
    open: Vec<(String, App, State)>,
    /// The sessions whose state the look works out from their transcript
    /// (`probably`) rather than is told by their app.
    probably: std::collections::HashSet<String>,
}

fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), true);
    // The launch settings a session in AI Juggler's terminal runs on.
    state
        .storage
        .lock()
        .unwrap()
        .profiles()
        .insert(&crate::test_support::launch_settings(
            "rec-work", "Main", ACCOUNT,
        ))
        .unwrap();
    Lab {
        dir,
        state,
        now: crate::commands::now_millis(),
        open: Vec::new(),
        probably: std::collections::HashSet::new(),
    }
}

fn iso(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).unwrap().to_string()
}

fn prompt_line(at: i64) -> String {
    format!(
        r#"{{"type":"user","uuid":"u1","timestamp":"{}","message":{{"role":"user","content":"Carry on with the harbour fees"}}}}"#,
        iso(at)
    )
}

fn reply_line(at: i64) -> String {
    format!(
        r#"{{"parentUuid":"u1","isSidechain":false,"type":"assistant","uuid":"u2","timestamp":"{}","message":{{"id":"m2","model":"claude-model-x","role":"assistant","content":[{{"type":"text","text":"Working through the fee table."}}],"usage":{{"input_tokens":3,"output_tokens":5}}}},"requestId":"r2"}}"#,
        iso(at)
    )
}

/// The limit stop Claude Code writes as a turn's last word: its window
/// used up until `resets_ms`.
fn hit_line(at: i64, resets_ms: i64) -> String {
    format!(
        r#"{{"parentUuid":"u2","isSidechain":false,"type":"assistant","uuid":"u3","timestamp":"{}","message":{{"id":"m3","model":"<synthetic>","role":"assistant","stop_reason":"stop_sequence","type":"message","usage":{{"input_tokens":0,"output_tokens":0}},"content":[{{"type":"text","text":"Out of usage."}}]}},"requestId":"r3","error":"rate_limit","isApiErrorMessage":true,"apiErrorStatus":429,"apiError":"limit","apiErrorParams":{{"rate_limit_info":{{"status":"rejected","rateLimitType":"five_hour","resetsAt":{}}}}},"quotaLimits":{{"status":"rejected","rateLimitType":"five_hour","resetsAt":{}}}}}"#,
        iso(at),
        resets_ms / 1000,
        resets_ms / 1000
    )
}

impl Lab {
    /// A session in another app with its transcript `lines`, its last
    /// activity `last_ago` before now; its id.
    fn session(&mut self, name: &str, last_ago: i64, lines: &[String]) -> String {
        let id = format!("c-{}", name.replace(' ', "-"));
        let cwd = self.dir.path().join("projects").join(&id);
        std::fs::create_dir_all(cwd.join(".lab-transcripts")).unwrap();
        let last = self.now - last_ago;
        crate::test_support::outside_conversation(
            &self.state,
            (ACCOUNT, TOOL),
            &id,
            name,
            &cwd,
            last,
        );
        let path = cwd.join(".lab-transcripts").join(format!("{id}.jsonl"));
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        set_mtime(&path, last);
        id
    }

    /// The live look now, with `open` open (each in its app and state).
    fn look(&mut self, open: &[(&str, App, State)]) {
        self.open = open
            .iter()
            .map(|(id, app, state)| ((*id).to_owned(), *app, *state))
            .collect();
        let entries = self
            .open
            .iter()
            .zip(991_301_u32..)
            .map(|((id, app, state), pid)| LiveEntry {
                tool: TOOL.into(),
                account_id: Some(ACCOUNT.into()),
                session_id: id.clone(),
                places: vec![Place {
                    pid,
                    start: Some(1),
                    host: Some(host(*app, pid)),
                    profile: None,
                    app_session: None,
                }],
                state: Some(*state),
                probably: self.probably.contains(id),
                viewed_ms: None,
                app_title: None,
                background: false,
            })
            .collect();
        ConversationIndex::look_for_test(
            &self.state,
            LiveModel {
                entries,
                ..LiveModel::default()
            },
        )
        .expect("a live look");
    }

    /// The stuck rule's verdict on `id`, as `conversations_tick` leaves
    /// it in the engine: no output for 10 minutes, its turn still running,
    /// seen twice the debounce gap apart.
    fn stuck(&self, id: &str) {
        let key = SessionId::new(crate::features::conversations::switch_source::source_key(
            ACCOUNT, id,
        ));
        let silent = self.now - 10 * MIN;
        let inputs = |now_ms| HeuristicInputs {
            last_output_ms: Some(silent),
            cpu_pct: None,
            transcript_mtime_ms: Some(silent),
            prompt_alive: false,
            turn_ended: false,
            now_ms,
        };
        let gap = i64::try_from(juggler_supervisor::heuristics::DEBOUNCE_GAP_SECS).unwrap() * 1000;
        let engine = &self.state.heuristics;
        assert!(
            engine
                .evaluate_for(&key, &inputs(self.now - gap), None)
                .is_none()
        );
        assert!(
            engine.evaluate_for(&key, &inputs(self.now), None).is_some(),
            "the stuck rule confirms it"
        );
        assert!(crate::features::sessions::attention::conversation_stuck(
            &self.state,
            key.as_str()
        ));
    }

    /// The user looked at `id`'s row at `at` (the rail's seen mark).
    fn looked(&self, id: &str, at: i64) {
        self.seen(&format!("c:{ACCOUNT}/{id}"), at);
    }

    /// The seen mark `key` set at `at`, as the window sets it.
    fn seen(&self, key: &str, at: i64) {
        let storage = self.state.storage.lock().unwrap();
        let settings = storage.app_settings();
        let mut marks: HashMap<String, i64> = settings
            .get("conversation_seen")
            .unwrap()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        marks.insert(key.to_owned(), at);
        settings
            .set("conversation_seen", &serde_json::to_string(&marks).unwrap())
            .unwrap();
    }

    /// Needs you as the tick works it out now.
    fn needs(&self) -> Vec<NeedInput> {
        let sources = read_sources(&self.state, self.now);
        work_out(&sources).0
    }

    /// `id`'s need in Needs you, by its key; `None` when it isn't there.
    fn need_of(&self, id: &str) -> Option<NeedInput> {
        let key = format!("c:{ACCOUNT}/{id}");
        self.needs().into_iter().find(|need| need.key == key)
    }

    /// What the bell and the one count show after a tick now: Needs
    /// you's keys as kept, and the count.
    fn ticked(&self) -> (Vec<String>, u32) {
        self.tick(&read_sources(&self.state, self.now))
    }

    /// [`Self::ticked`], in a tick where the look at other apps' sessions
    /// (`look_fails`) or the stuck verdicts (`verdicts_fail`) couldn't be
    /// read.
    fn ticked_failing(&self, look_fails: bool, verdicts_fail: bool) -> (Vec<String>, u32) {
        self.tick(&self.sources_failing(false, look_fails, verdicts_fail))
    }

    /// The sources read now, with AI Juggler's sessions (`sessions_fail`),
    /// the look at other apps' sessions (`look_fails`) or the stuck
    /// verdicts (`verdicts_fail`) unreadable.
    fn sources_failing(
        &self,
        sessions_fail: bool,
        look_fails: bool,
        verdicts_fail: bool,
    ) -> super::super::NeedSources {
        use super::super::{Reads, read_session_rows, sources_from};
        let reads = Reads {
            sessions: (!sessions_fail)
                .then(|| read_session_rows(&self.state, self.now))
                .flatten(),
            conversations: (!look_fails).then(|| {
                crate::features::conversations::commands::working_impl(&self.state, self.now)
                    .unwrap()
            }),
            stuck: (!verdicts_fail)
                .then(|| crate::features::sessions::attention::stuck_verdicts(&self.state))
                .flatten(),
        };
        sources_from(&self.state, self.now, reads)
    }

    /// As just after the app started: no source read yet.
    fn forget_reads(&self) {
        self.state
            .notifier
            .last_reads(|last| *last = super::super::LastReads::default());
    }

    /// Needs you's keys as kept after a tick from `sources` (sorted), and
    /// the count.
    fn tick(&self, sources: &super::super::NeedSources) -> (Vec<String>, u32) {
        crate::features::notifications::needs::refresh_from(&self.state, sources, self.now);
        // The sessions' lines, and the count without the rest (the lab's
        // Account isn't signed in on every system, so it may need that).
        let (mut keys, rest): (Vec<String>, Vec<String>) = self
            .kept(|_| true)
            .into_iter()
            .partition(|key| a_sessions(key));
        keys.sort();
        let count = crate::features::notifications::views::summary_now(&self.state).count;
        (keys, count - u32::try_from(rest.len()).unwrap())
    }

    /// The keys of Needs you's lines as kept that `pick` takes.
    fn kept(&self, pick: impl Fn(&juggler_core::storage::Notice) -> bool) -> Vec<String> {
        self.state
            .storage
            .lock()
            .unwrap()
            .notices()
            .open_needs()
            .unwrap()
            .into_iter()
            .filter(|need| pick(need))
            .map(|need| crate::features::notifications::centre::subject_of(&need.key).to_owned())
            .collect()
    }

    /// `id`'s transcript, as [`Self::session`] wrote it.
    fn transcript(&self, id: &str) -> std::path::PathBuf {
        self.dir
            .path()
            .join("projects")
            .join(id)
            .join(".lab-transcripts")
            .join(format!("{id}.jsonl"))
    }

    /// `id`'s row as the rail and History are served it.
    fn row(&self, id: &str) -> ConversationInfo {
        crate::features::conversations::commands::working_impl(&self.state, self.now)
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .expect("the session has a row")
    }

    /// A field of `id`'s row as it goes over the wire.
    fn served(&self, id: &str, field: &str) -> serde_json::Value {
        serde_json::to_value(self.row(id)).unwrap()[field].clone()
    }

    /// `id` as Bot is given it: its need and state.
    fn bot(&self, id: &str) -> (Option<&'static str>, Option<BotState>) {
        let row = crate::features::bot::world::outside_row(
            &self.row(id),
            &HashMap::<String, String>::new(),
            self.now,
            &mut Vec::new(),
        );
        (row.need, row.state)
    }

    /// The one need `id` has, the same in Needs you and on its row (what
    /// Bot is given is `bots_needs_list_is_needs_you`'s).
    fn reads_everywhere(&self, id: &str, app: App, kind: &str) {
        let need = self.need_of(id);
        assert!(
            need.is_some(),
            "{app:?}: {kind} not in Needs you: {:?}",
            self.needs()
        );
        let need = need.unwrap();
        assert_eq!(need.kind, kind, "{app:?}: Needs you");
        assert_eq!(
            self.served(id, "need"),
            serde_json::json!(kind),
            "{app:?}: the row's need"
        );
    }

    /// `id` needs nothing: not in Needs you, no need on its row or for
    /// Bot.
    fn needs_nothing(&self, id: &str, app: App) {
        assert!(self.need_of(id).is_none(), "{app:?}: Needs you");
        let need = self.served(id, "need");
        assert!(need.is_null(), "{app:?}: the row's need {need}");
        assert_eq!(self.bot(id).0, None, "{app:?}: Bot");
    }
}

impl Lab {
    /// A turn that stopped at the usage limit 20 minutes ago, its reset at
    /// `resets`: a transcript's lines.
    fn stopped(&self, resets: i64) -> [String; 2] {
        [
            prompt_line(self.now - 25 * MIN),
            hit_line(self.now - 20 * MIN, resets),
        ]
    }

    /// Each of `ids` open in `app`, idle (seen closed first, then open).
    fn open_in(&mut self, ids: &[String], app: App) {
        self.look(&[]);
        let open: Vec<(&str, App, State)> = ids
            .iter()
            .map(|id| (id.as_str(), app, State::Idle))
            .collect();
        self.look(&open);
    }

    /// A session named `name` that stopped at its limit (its reset two
    /// hours ahead) after a reply, open in `app`: its id and its reset.
    fn at_limit(&mut self, name: &str, app: App) -> (String, i64) {
        let resets = self.now + 2 * HOUR;
        let id = self.session(
            name,
            20 * MIN,
            &[
                prompt_line(self.now - 25 * MIN),
                reply_line(self.now - 22 * MIN),
                hit_line(self.now - 20 * MIN, resets),
            ],
        );
        self.open_in(std::slice::from_ref(&id), app);
        (id, resets)
    }

    /// Three sessions at the limit reset at `resets`, named `prefix` and
    /// Desk, Shell, Term: one in a desktop app and one in a terminal, both
    /// seen open, and one in AI Juggler's terminal marked `rule`.
    fn three_kinds(&mut self, prefix: &str, resets: i64, rule: &str) -> (String, String, String) {
        let lines = self.stopped(resets);
        let desk = self.session(&format!("{prefix} Desk"), 20 * MIN, &lines);
        let cli = self.session(&format!("{prefix} Shell"), 20 * MIN, &lines);
        let term = self.in_terminal(
            &format!("{prefix} Term"),
            juggler_core::model::SessionStatus::QuotaBlocked,
            Some(rule),
            20 * MIN,
        );
        self.look(&[]);
        self.look(&[
            (&desk, App::Desktop, State::Idle),
            (&cli, App::Cli, State::Idle),
        ]);
        (desk, cli, term)
    }

    /// A session in AI Juggler's terminal on the same Account, in
    /// `status`, its attention `rule` (since `since_ago` before now) when
    /// it has one; its id.
    fn in_terminal(
        &self,
        name: &str,
        status: juggler_core::model::SessionStatus,
        rule: Option<&str>,
        since_ago: i64,
    ) -> String {
        let id = format!("s-{}", name.replace(' ', "-"));
        let cwd = self.dir.path().join("projects").join(&id);
        std::fs::create_dir_all(&cwd).unwrap();
        let storage = self.state.storage.lock().unwrap();
        let mut record = crate::test_support::instance(&id, "rec-work", status, cwd);
        record.started_at = juggler_core::model::Timestamp::from_millis(self.now - HOUR);
        record.last_activity = Some(juggler_core::model::Timestamp::from_millis(
            self.now - since_ago,
        ));
        record.attention = rule.map(|rule| juggler_core::model::AttentionReason {
            rule: rule.to_owned(),
            inputs: vec![],
            since_ms: self.now - since_ago,
        });
        storage.sessions().insert(&record).unwrap();
        id
    }

    /// The row of `id`, a session in AI Juggler's terminal, as it goes over
    /// the wire.
    fn terminal_row(&self, id: &str) -> serde_json::Value {
        let row = super::super::session_rows(&self.state, self.now)
            .into_iter()
            .find(|row| row.id == id)
            .expect("the session has a row");
        serde_json::to_value(row).unwrap()
    }

    /// Bot's needs list now: each session's Needs you key and need.
    fn bot_list(&self) -> std::collections::BTreeSet<(String, String)> {
        let reads = crate::features::bot::tools::app_reads::AppReads::new(&self.state, self.now);
        crate::features::bot::tools::count::needing(&reads, false)
            .into_iter()
            .filter_map(|row| {
                let key = match crate::features::conversations::switch_source::parse_source_key(
                    &row.id,
                ) {
                    Some((account, id)) => format!("c:{account}/{id}"),
                    None => format!("s:{}", row.id),
                };
                Some((key, row.need?.to_owned()))
            })
            .collect()
    }

    /// Needs you's limit and room-again lines now.
    fn limit_lines(&self) -> Vec<NeedInput> {
        self.needs()
            .into_iter()
            .filter(|need| need.kind == "limit" || need.kind == "resume")
            .collect()
    }
}

/// What a line's click opens: its target as it goes over the wire.
fn target_of(need: &NeedInput) -> serde_json::Value {
    serde_json::to_value(&need.target).unwrap()
}

fn key_of(id: &str) -> String {
    format!("c:{ACCOUNT}/{id}")
}

fn need_static(kind: &str) -> &'static str {
    ["asks", "stuck", "limit", "resume", "failed", "review"]
        .into_iter()
        .find(|k| *k == kind)
        .unwrap()
}

fn host(app: App, pid: u32) -> Host {
    let (name, kind, app_id) = match app {
        App::Desktop => ("Claude", HostKind::Desktop, Some("com.example.desktop-app")),
        App::Cli => ("Terminal", HostKind::Terminal, None),
    };
    Host {
        app_id: app_id.map(str::to_owned),
        name: name.to_owned(),
        shown: name.to_owned(),
        kind: Some(kind),
        pid: pid + 10_000,
        start: Some(1),
        instance_dir: None,
        instance: None,
    }
}

fn set_mtime(path: &Path, at_ms: i64) {
    let at =
        std::time::UNIX_EPOCH + std::time::Duration::from_millis(u64::try_from(at_ms).unwrap());
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(at)
        .unwrap();
}

/// A session whose turn has gone silent past the stuck rule's window is
/// "Probably stuck" in Needs you, on its row and for Bot, in a desktop
/// app and in a terminal alike.
#[test]
fn a_stuck_session_in_another_app_needs_you_everywhere() {
    for app in BOTH {
        let mut lab = lab();
        let id = lab.session(
            "Fee Table",
            10 * MIN,
            &[
                prompt_line(lab.now - 12 * MIN),
                reply_line(lab.now - 10 * MIN),
            ],
        );
        lab.look(&[]);
        lab.look(&[(&id, app, State::Working)]);
        lab.stuck(&id);
        lab.reads_everywhere(&id, app, "stuck");
        assert_eq!(
            lab.need_of(&id).unwrap().facts.probably,
            Some(true),
            "{app:?}: worked out, so said as probably"
        );
    }
}

/// A session stopped at its usage limit, its reset ahead, needs you as a
/// session in AI Juggler's terminal does ("Limit reached"), its reset
/// said, and counts.
#[test]
fn a_session_at_its_limit_needs_you_with_its_reset() {
    for app in BOTH {
        let mut lab = lab();
        let (id, _) = lab.at_limit("Berth Sizes", app);
        lab.reads_everywhere(&id, app, "limit");
        let need = lab.need_of(&id).unwrap();
        assert!(
            need.title.contains("hit its usage limit"),
            "{app:?}: the words a session in AI Juggler's terminal has: {}",
            need.title
        );
        assert!(
            crate::features::notifications::centre::attention_level(
                &need.kind,
                crate::features::notifications::centre::LevelFacts::default()
            ) >= 2,
            "{app:?}: in the one count"
        );
    }
}

/// Past its reset a paused session has room again: it needs you until
/// the user has looked at it, or it goes on; its row still says it.
#[test]
fn room_again_needs_you_until_looked_at_or_gone_on() {
    for app in BOTH {
        let mut lab = lab();
        let reset = lab.now - 30 * MIN;
        let id = lab.session(
            "Harbour Rates",
            3 * HOUR,
            &[
                prompt_line(lab.now - 3 * HOUR - 5 * MIN),
                hit_line(lab.now - 3 * HOUR, reset),
            ],
        );
        lab.look(&[]);
        lab.look(&[(&id, app, State::Idle)]);
        lab.reads_everywhere(&id, app, "resume");
        // Looked at before the reset: still news.
        lab.looked(&id, reset - MIN);
        assert!(
            lab.need_of(&id).is_some(),
            "{app:?}: looked before the reset"
        );
        // Looked at since: no need, while its row still says room again.
        lab.looked(&id, lab.now - MIN);
        assert!(lab.need_of(&id).is_none(), "{app:?}: looked at since");
        assert!(
            lab.row(&id).paused.is_some(),
            "{app:?}: the row still says it"
        );

        // Another session past its reset that went on: no need at all.
        let went_on = lab.session(
            "Harbour Rates Two",
            5 * MIN,
            &[
                prompt_line(lab.now - 3 * HOUR - 5 * MIN),
                hit_line(lab.now - 3 * HOUR, reset),
                prompt_line(lab.now - 6 * MIN),
                reply_line(lab.now - 5 * MIN),
            ],
        );
        lab.look(&[(&id, app, State::Idle), (&went_on, app, State::Idle)]);
        lab.needs_nothing(&went_on, app);
    }
}

/// A session that closed during a turn says so on its ended row (History
/// reads the same row), after a restart too; it is never a need. One
/// that closed between turns says nothing of it.
#[test]
fn a_session_closed_during_a_turn_says_so_on_its_ended_row_only() {
    for app in BOTH {
        let mut lab = lab();
        let lines = [
            prompt_line(lab.now - 3 * MIN),
            reply_line(lab.now - 2 * MIN),
        ];
        let mid = lab.session("Quay Survey", 2 * MIN, &lines);
        let between = lab.session("Quay Survey Two", 2 * MIN, &lines);
        lab.look(&[]);
        lab.look(&[(&mid, app, State::Working), (&between, app, State::Idle)]);
        lab.look(&[]);
        assert!(!lab.row(&mid).live, "{app:?}: it ended");
        assert_eq!(
            lab.served(&mid, "ended_how"),
            serde_json::json!("closed_mid_turn"),
            "{app:?}: its ended row"
        );
        lab.needs_nothing(&mid, app);
        assert!(
            lab.served(&between, "ended_how").is_null(),
            "{app:?}: closed between turns"
        );
        // After a restart: the same.
        drop(std::mem::replace(
            &mut lab.state,
            crate::test_support::claude_state(lab.dir.path(), false),
        ));
        crate::test_support::outside_conversation(
            &lab.state,
            (ACCOUNT, TOOL),
            &mid,
            "Quay Survey",
            &lab.dir.path().join("projects").join(&mid),
            lab.now - 2 * MIN,
        );
        assert_eq!(
            lab.served(&mid, "ended_how"),
            serde_json::json!("closed_mid_turn"),
            "{app:?}: after a restart"
        );
    }
}

/// Two or more sessions out of room on one Account are one line in
/// Needs you and in Bot's needs list: it names each session and how
/// many, and its click opens the Account and those sessions; each row
/// is still marked on its own. One session alone keeps its own line.
#[test]
fn one_accounts_limit_on_two_or_more_sessions_is_one_line() {
    for (app, names) in [
        (App::Desktop, &["Pier One", "Pier Two", "Pier Three"][..]),
        (App::Cli, &["Pier One", "Pier Two", "Pier Three"][..]),
        (App::Desktop, &["Dock One", "Dock Two"][..]),
        (App::Cli, &["Dock One", "Dock Two"][..]),
        (App::Desktop, &["Slip One"][..]),
        (App::Cli, &["Slip One"][..]),
    ] {
        let mut lab = lab();
        let lines = lab.stopped(lab.now + 2 * HOUR);
        let ids: Vec<String> = names
            .iter()
            .map(|name| lab.session(name, 20 * MIN, &lines))
            .collect();
        lab.open_in(&ids, app);
        let limits = lab.limit_lines();
        assert_eq!(limits.len(), 1, "{app:?}, {}: {limits:?}", ids.len());
        let line = &limits[0];
        assert_eq!(line.kind, "limit", "{app:?}");
        let target = target_of(line);
        if ids.len() >= 2 {
            assert!(
                line.title.contains(&ids.len().to_string()),
                "{app:?}: how many: {}",
                line.title
            );
            for name in names {
                assert!(
                    format!("{} {}", line.title, line.detail).contains(name),
                    "{app:?}: names {name}: {line:?}"
                );
            }
            assert_eq!(target["account_id"], serde_json::json!(ACCOUNT), "{app:?}");
            // Every one of them, in whichever order they were read.
            let mut keys: Vec<String> = ids.iter().map(|id| key_of(id)).collect();
            keys.sort();
            let mut held: Vec<String> = serde_json::from_value(target["sessions"].clone()).unwrap();
            held.sort();
            assert_eq!(held, keys, "{app:?}: its sessions");
        } else {
            assert_eq!(line.key, key_of(&ids[0]), "{app:?}: its own line");
        }
        for id in &ids {
            assert_eq!(
                lab.served(id, "need"),
                serde_json::json!("limit"),
                "{app:?}: its own row"
            );
        }
        // Bot holds each session as its own record, and its needs part
        // says their one cause in one sentence naming them.
        let reads = crate::features::bot::tools::app_reads::AppReads::new(&lab.state, lab.now);
        let bot_limits = crate::features::bot::tools::count::needing(&reads, false)
            .into_iter()
            .filter(|row| row.state == Some(BotState::Limit))
            .count();
        assert_eq!(bot_limits, ids.len(), "{app:?}: Bot's records");
        let part = crate::features::bot::tools::count::needs_line(&reads, false).unwrap();
        assert_eq!(
            part.matches("out of usage").count(),
            1,
            "{app:?}: one sentence: {part}"
        );
        for name in names {
            assert!(part.contains(name), "{app:?}: names {name}: {part}");
        }
    }
}

/// The line holds every kind of session on the Account: one in a
/// desktop app, one in a terminal and one in AI Juggler's terminal, all
/// at its limit, are one line naming all three, and each row is marked.
#[test]
fn a_limit_line_holds_every_kind_of_session() {
    let mut lab = lab();
    let (desk, cli, term) = lab.three_kinds(
        "Pier",
        lab.now + 2 * HOUR,
        crate::features::sessions::limits::RULE,
    );
    let limits = lab.limit_lines();
    assert_eq!(limits.len(), 1, "one line: {limits:?}");
    assert!(limits[0].title.contains('3'), "{}", limits[0].title);
    let mut keys: Vec<String> =
        serde_json::from_value(target_of(&limits[0])["sessions"].clone()).unwrap_or_default();
    keys.sort();
    let mut expected = vec![key_of(&desk), key_of(&cli), format!("s:{term}")];
    expected.sort();
    assert_eq!(keys, expected, "all three kinds");
    assert_eq!(lab.served(&desk, "need"), serde_json::json!("limit"));
    assert_eq!(lab.served(&cli, "need"), serde_json::json!("limit"));
    assert_eq!(lab.terminal_row(&term)["need"], serde_json::json!("limit"));
}

/// The line follows its sessions: one goes on and it names one fewer;
/// once the limit resets it is one "Room again" line; looked at, gone.
#[test]
fn a_limit_line_shrinks_turns_to_room_again_and_leaves() {
    for app in BOTH {
        let mut lab = lab();
        let resets = lab.now + 2 * HOUR;
        let lines = lab.stopped(resets);
        let ids: Vec<String> = ["Pier One", "Pier Two", "Pier Three"]
            .iter()
            .map(|name| lab.session(name, 20 * MIN, &lines))
            .collect();
        lab.open_in(&ids, app);
        // One goes on (its model answered after the stop).
        let path = lab
            .dir
            .path()
            .join("projects")
            .join(&ids[2])
            .join(".lab-transcripts")
            .join(format!("{}.jsonl", ids[2]));
        let mut went_on = lines.to_vec();
        went_on.push(prompt_line(lab.now - 3 * MIN));
        went_on.push(reply_line(lab.now - 2 * MIN));
        std::fs::write(&path, went_on.join("\n") + "\n").unwrap();
        set_mtime(&path, lab.now - 2 * MIN);
        let limits = lab.limit_lines();
        assert_eq!(limits.len(), 1, "{app:?}: {limits:?}");
        assert!(
            limits[0].title.contains('2'),
            "{app:?}: one fewer: {}",
            limits[0].title
        );
        lab.needs_nothing(&ids[2], app);
        // Its limit resets: one Room again line.
        lab.now = resets + 10 * MIN;
        let lines_now = lab.limit_lines();
        assert_eq!(lines_now.len(), 1, "{app:?}: {lines_now:?}");
        assert_eq!(lines_now[0].kind, "resume", "{app:?}: room again, once");
        // Looked at since the reset: gone.
        for id in &ids[..2] {
            lab.looked(id, resets + 5 * MIN);
        }
        assert!(lab.limit_lines().is_empty(), "{app:?}: looked at");
    }
}

/// A session that closed at its limit is no need, in a desktop app, a
/// terminal or AI Juggler's terminal alike; its row still says why it
/// stopped.
#[test]
fn a_session_closed_at_its_limit_is_no_need() {
    let mut lab = lab();
    let (desk, cli, term) = lab.three_kinds("Quay", lab.now + 2 * HOUR, "quota_exit");
    lab.look(&[]);
    for (id, app) in [(&desk, App::Desktop), (&cli, App::Cli)] {
        lab.needs_nothing(id, app);
        assert!(lab.row(id).paused.is_some(), "{app:?}: its row says why");
    }
    let needs = lab.needs();
    assert!(
        !needs.iter().any(|need| need.key == format!("s:{term}")),
        "AI Juggler's terminal: {needs:?}"
    );
    assert!(
        lab.limit_lines().is_empty(),
        "no line for sessions that closed: {needs:?}"
    );
    let row = lab.terminal_row(&term);
    assert!(row["need"].is_null(), "its row's need: {}", row["need"]);
    assert_eq!(
        row["attention"]["rule"],
        serde_json::json!("quota_exit"),
        "its row says why"
    );
}

/// Bot's needs list is Needs you: over one install holding every kind of
/// need, finished work included, for sessions in a desktop app, a
/// terminal and AI Juggler's terminal, each session Needs you lists is
/// in Bot's list with the same need, and no other.
#[test]
fn bots_needs_list_is_needs_you() {
    use juggler_core::model::SessionStatus;
    let mut lab = lab();
    let resets = lab.now + 2 * HOUR;
    let reset = lab.now - 30 * MIN;
    let talk = |lab: &Lab, ago: i64| [prompt_line(lab.now - ago - MIN), reply_line(lab.now - ago)];
    let stuck = lab.session("Crane Log", 10 * MIN, &talk(&lab, 10 * MIN));
    let limit = lab.session(
        "Crane Hours",
        20 * MIN,
        &[
            prompt_line(lab.now - 25 * MIN),
            hit_line(lab.now - 20 * MIN, resets),
        ],
    );
    let room = lab.session(
        "Crane Fees",
        3 * HOUR,
        &[
            prompt_line(lab.now - 4 * HOUR),
            hit_line(lab.now - 3 * HOUR, reset),
        ],
    );
    let asks = lab.session("Crane Plan", 2 * MIN, &talk(&lab, 2 * MIN));
    let done = lab.session("Crane Report", 4 * MIN, &talk(&lab, 4 * MIN));
    let calm = lab.session("Crane Notes", 2 * MIN, &talk(&lab, 2 * MIN));
    let term = lab.in_terminal("Crane Term", SessionStatus::WaitingUser, None, 3 * MIN);
    lab.look(&[]);
    lab.look(&[
        (&stuck, App::Desktop, State::Working),
        (&limit, App::Cli, State::Idle),
        (&room, App::Desktop, State::Idle),
        (&asks, App::Cli, State::AsksYou),
        (&done, App::Desktop, State::DoneReview),
        (&calm, App::Desktop, State::Idle),
    ]);
    lab.stuck(&stuck);
    let in_needs_you: std::collections::BTreeSet<(String, String)> = lab
        .needs()
        .into_iter()
        .filter(|need| need.key.starts_with("c:") || need.key.starts_with("s:"))
        .map(|need| (need.key, need.kind))
        .collect();
    let expected: std::collections::BTreeSet<(String, String)> = [
        (key_of(&stuck), "stuck"),
        (key_of(&limit), "limit"),
        (key_of(&room), "resume"),
        (key_of(&asks), "asks"),
        (key_of(&done), "review"),
        (format!("s:{term}"), "asks"),
    ]
    .into_iter()
    .map(|(key, kind)| (key, kind.to_owned()))
    .collect();
    assert_eq!(in_needs_you, expected, "Needs you");
    let in_bot = lab.bot_list();
    let without_review = |list: &std::collections::BTreeSet<(String, String)>| {
        list.iter().filter(|(_, kind)| kind != "review").count()
    };
    assert_eq!(
        without_review(&in_bot),
        without_review(&in_needs_you),
        "the count without review: {in_bot:?}"
    );
    assert_eq!(in_bot, in_needs_you, "Bot's needs list is Needs you");
    for (id, kind, state) in [
        (&stuck, "stuck", BotState::Stuck),
        (&limit, "limit", BotState::Limit),
        (&room, "resume", BotState::Idle),
    ] {
        assert_eq!(
            lab.bot(id),
            (Some(need_static(kind)), Some(state)),
            "Bot on {id}"
        );
    }
}

/// Room again in AI Juggler's terminal: an open session whose limit
/// reset (it runs, marked from its reset, as `sessions::limits` leaves it)
/// needs you until the user has looked at it since the reset, as in
/// another app; its row keeps saying it has room again.
#[test]
fn room_again_in_ai_jugglers_terminal_leaves_once_looked_at() {
    use juggler_core::model::SessionStatus;
    let lab = lab();
    let since = 30 * MIN;
    let reset = lab.now - since;
    let term = lab.in_terminal(
        "Room Term",
        SessionStatus::Running,
        Some(crate::features::sessions::limits::ROOM_RULE),
        since,
    );
    let key = format!("s:{term}");
    let kinds = |lab: &Lab| -> Vec<String> {
        lab.needs()
            .into_iter()
            .filter(|need| need.key == key)
            .map(|need| need.kind)
            .collect()
    };
    assert_eq!(kinds(&lab), ["resume"], "room again needs you");
    assert_eq!(lab.terminal_row(&term)["need"], serde_json::json!("resume"));
    lab.seen(&key, reset - MIN);
    assert_eq!(kinds(&lab), ["resume"], "looked at before the reset");
    lab.seen(&key, reset + MIN);
    assert!(kinds(&lab).is_empty(), "looked at since the reset");
    let row = lab.terminal_row(&term);
    assert!(row["need"].is_null(), "its need: {}", row["need"]);
    assert_eq!(
        row["needs_attention"],
        serde_json::json!("limit_reset"),
        "its row still says room again"
    );
}

/// A session that closed at its limit is never a need, before its reset
/// or after it, in a desktop app, a terminal or AI Juggler's terminal
/// alike: its row says it stopped at its limit, and when it resets.
#[test]
fn a_session_closed_at_its_limit_is_no_need_before_or_after_its_reset() {
    use crate::features::sessions::limits::{EXIT_RULE, RESET_RULE};
    for after in [false, true] {
        let mut lab = lab();
        let resets = if after {
            lab.now - 10 * MIN
        } else {
            lab.now + 2 * HOUR
        };
        let (desk, cli, term) =
            lab.three_kinds("Wharf", resets, if after { RESET_RULE } else { EXIT_RULE });
        lab.look(&[]);
        for (id, app) in [(&desk, App::Desktop), (&cli, App::Cli)] {
            lab.needs_nothing(id, app);
            let paused = lab.row(id).paused;
            assert_eq!(
                paused.and_then(|paused| paused.resets_at_ms),
                // The record says it in whole seconds.
                Some(resets / 1000 * 1000),
                "{app:?}, after the reset {after}: its row says it stopped at its limit"
            );
        }
        let needs = lab.needs();
        assert!(
            !needs.iter().any(|need| need.key == format!("s:{term}")),
            "AI Juggler's terminal, after the reset {after}: {needs:?}"
        );
        assert!(lab.limit_lines().is_empty(), "after the reset {after}");
        let row = lab.terminal_row(&term);
        assert!(row["need"].is_null(), "its need: {}", row["need"]);
        assert_eq!(
            row["needs_attention"],
            serde_json::json!(if after {
                "limit_reset"
            } else {
                "quota_blocked"
            }),
            "its row says why it stopped"
        );
    }
}

/// Opening `ids` in `app` (and closing every other), then reading what
/// the bell holds: the sessions' lines in Needs you not read yet.
fn unread_after(lab: &mut Lab, ids: &[String], app: App) -> Vec<String> {
    lab.open_in(ids, app);
    lab.ticked();
    let mut unread = lab.kept(|need| need.read_at.is_none());
    unread.retain(|key| a_sessions(key));
    unread
}

/// A line of a session's, or of an Account's sessions' (Needs you's
/// other lines, a sign-in's, aren't these tests').
fn a_sessions(key: &str) -> bool {
    ["c:", "s:", "limit:", "resume:"]
        .iter()
        .any(|kind| key.starts_with(kind))
}

/// One open session's transcript that can't be read holds back nothing
/// else: its own line stays as last known, and another session that asks
/// meanwhile shows in Needs you, the bell and the count at once. Once it
/// closes, it needs nothing.
#[test]
fn an_unreadable_transcript_keeps_its_own_line_and_holds_back_no_other() {
    for app in BOTH {
        let mut lab = lab();
        let (berth, _) = lab.at_limit("Berth Sizes", app);
        let quay = lab.session(
            "Quay Fees",
            2 * MIN,
            &[
                prompt_line(lab.now - 3 * MIN),
                reply_line(lab.now - 2 * MIN),
            ],
        );
        lab.look(&[(&berth, app, State::Idle), (&quay, app, State::Idle)]);
        assert_eq!(lab.ticked(), (vec![key_of(&berth)], 1), "{app:?}");
        std::fs::remove_file(lab.transcript(&berth)).unwrap();
        lab.look(&[(&berth, app, State::Idle), (&quay, app, State::AsksYou)]);
        let mut both = vec![key_of(&berth), key_of(&quay)];
        both.sort();
        assert_eq!(
            lab.ticked(),
            (both, 2),
            "{app:?}: the ask shows, the limit stays"
        );
        assert_eq!(lab.served(&berth, "need"), serde_json::json!("limit"));
        lab.look(&[(&quay, app, State::AsksYou)]);
        assert_eq!(lab.ticked(), (vec![key_of(&quay)], 1), "{app:?}: closed");
    }
}

/// The look at the other apps' sessions failing keeps their lines (as
/// last read, or as stored when it hasn't been read once since the start)
/// and holds back none of AI Juggler's own: one of its sessions that asks
/// meanwhile shows in Needs you, the bell and the count.
#[test]
fn a_failed_look_keeps_other_apps_lines_and_updates_ai_jugglers_own() {
    use juggler_core::model::SessionStatus;
    for (app, never_read) in BOTH.into_iter().flat_map(|app| [(app, false), (app, true)]) {
        let mut lab = lab();
        let (berth, _) = lab.at_limit("Berth Sizes", app);
        assert_eq!(lab.ticked(), (vec![key_of(&berth)], 1), "{app:?}");
        if never_read {
            lab.forget_reads();
        }
        let term = lab.in_terminal("Dock Term", SessionStatus::WaitingUser, None, 3 * MIN);
        let mut both = vec![key_of(&berth), format!("s:{term}")];
        both.sort();
        assert_eq!(
            lab.ticked_failing(true, false),
            (both, 2),
            "{app:?}, never read {never_read}: the ask shows, the other app's limit stays"
        );
    }
}

/// The stuck verdicts unreadable keep only the "probably stuck" lines (as
/// last read, or as stored when they haven't been read once since the
/// start): a session that asks meanwhile still shows.
#[test]
fn unreadable_stuck_verdicts_keep_only_the_stuck_lines() {
    for (app, never_read) in BOTH.into_iter().flat_map(|app| [(app, false), (app, true)]) {
        let mut lab = lab();
        let talk =
            |lab: &Lab, ago: i64| [prompt_line(lab.now - ago - MIN), reply_line(lab.now - ago)];
        let crane = lab.session("Crane Log", 10 * MIN, &talk(&lab, 10 * MIN));
        let quay = lab.session("Quay Fees", 2 * MIN, &talk(&lab, 2 * MIN));
        lab.look(&[]);
        lab.look(&[(&crane, app, State::Working), (&quay, app, State::Idle)]);
        lab.stuck(&crane);
        assert_eq!(lab.ticked(), (vec![key_of(&crane)], 1), "{app:?}");
        if never_read {
            lab.forget_reads();
        }
        lab.look(&[(&crane, app, State::Working), (&quay, app, State::AsksYou)]);
        let mut both = vec![key_of(&crane), key_of(&quay)];
        both.sort();
        let ticked = lab.ticked_failing(false, true);
        assert_eq!(ticked, (both, 2), "{app:?}, never read {never_read}");
    }
}

/// A session just opened whose transcript isn't written yet is no failed
/// read: it isn't paused, needs nothing, and another session's ask shows.
#[test]
fn a_transcript_not_written_yet_is_no_failed_read() {
    for app in BOTH {
        let mut lab = lab();
        let fresh = lab.session("Fresh Start", MIN, &[]);
        std::fs::remove_file(lab.transcript(&fresh)).unwrap();
        let quay = lab.session(
            "Quay Fees",
            2 * MIN,
            &[
                prompt_line(lab.now - 3 * MIN),
                reply_line(lab.now - 2 * MIN),
            ],
        );
        lab.look(&[]);
        lab.look(&[(&fresh, app, State::Idle), (&quay, app, State::AsksYou)]);
        assert!(!read_sources(&lab.state, lab.now).unread, "{app:?}");
        assert_eq!(lab.ticked(), (vec![key_of(&quay)], 1), "{app:?}");
        assert!(lab.row(&fresh).paused.is_none(), "{app:?}: not paused");
    }
}

/// A failure looked at stays looked at: the seen marks are capped, but
/// later looks at other sessions never let a mark go that still holds a
/// need back, so the old failure never comes back as new.
#[test]
fn a_looked_at_failure_keeps_its_mark_past_the_cap() {
    use crate::features::sessions::need::{MARKS_KEPT, seen_marks};
    use juggler_core::model::SessionStatus;
    let lab = lab();
    let term = lab.in_terminal("Dock Term", SessionStatus::Failed, None, 30 * MIN);
    let key = format!("s:{term}");
    let failed = |lab: &Lab| lab.needs().iter().any(|need| need.key == key);
    assert!(failed(&lab), "a failure needs you");
    lab.seen(&key, lab.now - 20 * MIN);
    assert!(!failed(&lab), "looked at since");
    later_looks(&lab);
    assert!(!failed(&lab), "after {} later looks", MARKS_KEPT + 1);
    let marks = seen_marks(&lab.state.storage.lock().unwrap());
    assert!(marks.contains_key(&key), "its mark stays");
    assert_eq!(marks.len(), MARKS_KEPT + 1, "the oldest other one went");
    assert!(!failed(&lab), "and stays looked at");
}

/// One session's limit line becoming its Account's when a second session
/// hits the same limit, and back, tells nothing new about the first: the
/// group is news only for the second; back to one, the first's line is
/// read as the group was.
#[test]
fn a_line_turning_into_a_group_and_back_is_no_news_for_the_first() {
    for app in BOTH {
        let mut lab = lab();
        let lines = lab.stopped(lab.now + 2 * HOUR);
        let pier = lab.session("Pier One", 20 * MIN, &lines);
        let wharf = lab.session("Pier Two", 20 * MIN, &lines);
        let read_all = |lab: &Lab| {
            lab.state
                .storage
                .lock()
                .unwrap()
                .notices()
                .mark_all_read(lab.now)
                .unwrap();
        };
        assert_eq!(
            unread_after(&mut lab, std::slice::from_ref(&pier), app),
            [key_of(&pier)]
        );
        read_all(&lab);
        let group = format!("limit:{ACCOUNT}");
        assert_eq!(
            unread_after(&mut lab, &[pier.clone(), wharf.clone()], app),
            std::slice::from_ref(&group),
            "{app:?}: news, for the second session"
        );
        read_all(&lab);
        assert!(
            unread_after(&mut lab, std::slice::from_ref(&pier), app).is_empty(),
            "{app:?}: back to one, the first's line is no news"
        );
        assert_eq!(lab.ticked().0, [key_of(&pier)]);
        assert_eq!(
            unread_after(&mut lab, &[pier.clone(), wharf.clone()], app),
            [group],
            "{app:?}: the second at its limit again is news again"
        );
    }
}

/// The seen marks are trimmed only on a whole read: with AI Juggler's
/// sessions unread, a look that holds one's room again back can't be seen
/// to, so no mark goes; read whole, the oldest other one goes and that
/// look stays.
#[test]
fn seen_marks_are_trimmed_only_on_a_whole_read() {
    use crate::features::sessions::need::{MARKS_KEPT, seen_marks};
    use juggler_core::model::SessionStatus;
    let lab = lab();
    let term = lab.in_terminal(
        "Room Term",
        SessionStatus::Running,
        Some(crate::features::sessions::limits::ROOM_RULE),
        30 * MIN,
    );
    let key = format!("s:{term}");
    lab.seen(&key, lab.now - 20 * MIN);
    later_looks(&lab);
    let marks = |lab: &Lab| seen_marks(&lab.state.storage.lock().unwrap());
    let sources = lab.sources_failing(true, false, false);
    assert!(sources.unread);
    assert_eq!(marks(&lab).len(), MARKS_KEPT + 2, "nothing trimmed");
    assert!(lab.needs().iter().all(|need| need.key != key), "looked at");
    assert_eq!(marks(&lab).len(), MARKS_KEPT + 1, "the oldest other went");
    assert!(
        marks(&lab).contains_key(&key),
        "the look that holds it back stays"
    );
}

/// One more look than the seen marks keep, each at another session and
/// later than any before it.
fn later_looks(lab: &Lab) {
    for n in 0..=crate::features::sessions::need::MARKS_KEPT {
        lab.seen(
            &format!("c:{ACCOUNT}/c-other-{n}"),
            lab.now - 10 * MIN + i64::try_from(n).unwrap(),
        );
    }
}

/// What Bot is given in a request: one install holding every kind of
/// need (asks, probably asks, stuck, at its limit, room again, failed,
/// finished work to review) in a desktop app, a terminal and AI Juggler's
/// terminal. The needs part says each kind in Needs you's words, and each
/// session's record line names it with its need; a calm one has none.
/// Both are printed for reading (`--nocapture`).
#[test]
fn bots_request_says_each_sessions_need() {
    use crate::features::sessions::limits;
    use juggler_core::model::SessionStatus;
    let mut lab = lab();
    let talk = |lab: &Lab, ago: i64| [prompt_line(lab.now - ago - MIN), reply_line(lab.now - ago)];
    let reset = lab.now - 30 * MIN;
    let asks = lab.session("Quay Plan", 2 * MIN, &talk(&lab, 2 * MIN));
    let maybe = lab.session("Quay Hunch", 3 * MIN, &talk(&lab, 3 * MIN));
    let stuck = lab.session("Crane Log", 10 * MIN, &talk(&lab, 10 * MIN));
    let limit = lab.session("Crane Hours", 20 * MIN, &lab.stopped(lab.now + 2 * HOUR));
    let room = lab.session(
        "Crane Fees",
        3 * HOUR,
        &[
            prompt_line(lab.now - 4 * HOUR),
            hit_line(lab.now - 3 * HOUR, reset),
        ],
    );
    let done = lab.session("Crane Report", 4 * MIN, &talk(&lab, 4 * MIN));
    let calm = lab.session("Crane Notes", 2 * MIN, &talk(&lab, 2 * MIN));
    let own = [
        ("Dock Ask", SessionStatus::WaitingUser, None, "asks"),
        ("Dock Stall", SessionStatus::Stuck, None, "stuck"),
        (
            "Dock Quota",
            SessionStatus::QuotaBlocked,
            Some(limits::RULE),
            "limit",
        ),
        (
            "Dock Room",
            SessionStatus::Running,
            Some(limits::ROOM_RULE),
            "resume",
        ),
        ("Dock Crash", SessionStatus::Failed, None, "failed"),
    ]
    .map(|(name, status, rule, kind)| (lab.in_terminal(name, status, rule, 30 * MIN), kind));
    lab.probably.insert(maybe.clone());
    lab.look(&[]);
    lab.look(&[
        (&asks, App::Desktop, State::AsksYou),
        (&maybe, App::Cli, State::AsksYou),
        (&stuck, App::Desktop, State::Working),
        (&limit, App::Cli, State::Idle),
        (&room, App::Desktop, State::Idle),
        (&done, App::Cli, State::DoneReview),
        (&calm, App::Desktop, State::Idle),
    ]);
    lab.stuck(&stuck);
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&lab.state, lab.now);
    let part = crate::features::bot::tools::count::needs_line(&reads, false).unwrap();
    println!("The needs part:\n{part}");
    // Each kind, in its own words, named or counted.
    for words in [
        "waiting on you",
        "probably needs your reply",
        "stuck",
        "out of usage",
        "room again",
        "failed",
        "for your review",
    ] {
        assert!(
            part.contains(words),
            "the needs part says {words:?}: {part}"
        );
    }
    // Each session's record line: its name and its need, in Needs you's
    // words; the calm one with none.
    let world = crate::features::ai::tools::reads::Reads::world(&reads).expect("Bot's records");
    let line_of = |id: &str| {
        let row = world
            .sessions
            .iter()
            .find(|row| row.id.ends_with(id))
            .unwrap_or_else(|| unreachable!("{id} is in Bot's records"));
        let line = crate::features::bot::agent::prompt::row_line("r1", row, lab.now, 0);
        println!("{line}");
        (row.need, line)
    };
    let others = [
        (&asks, "asks", "asks you"),
        (&maybe, "asks", "probably needs your reply"),
        (&stuck, "stuck", "looks stuck"),
        (&limit, "limit", "reached its limit"),
        (&room, "resume", "has room again"),
        (&done, "review", "finished and waits for your review"),
    ];
    let own_words = |kind: &str| match kind {
        "asks" => "asks you",
        "stuck" => "looks stuck",
        "limit" => "reached its limit",
        "resume" => "has room again",
        _ => "failed",
    };
    for (id, kind, words) in others
        .iter()
        .map(|(id, kind, words)| ((*id).clone(), *kind, *words))
        .chain(
            own.iter()
                .map(|(id, kind)| (id.clone(), *kind, own_words(kind))),
        )
    {
        let (need, line) = line_of(&id);
        assert_eq!(need, Some(kind), "{id}: {line}");
        assert!(line.contains(words), "{id} says {words:?}: {line}");
        assert!(line.contains("needs you"), "{id}: {line}");
    }
    let (need, line) = line_of(&calm);
    assert_eq!(need, None, "{line}");
    assert!(!line.contains("needs you"), "{line}");
}
