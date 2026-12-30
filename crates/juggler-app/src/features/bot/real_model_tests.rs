//! AJ-E3829: Bot's five fixed questions through its real routing on this
//! Mac's real Apple engine, with fixture sessions (two in a temporary
//! data folder: "web" running, "api" waiting on the user), asserting real
//! answers. Run on the reference Mac with Apple Intelligence on, after
//! `scripts/build_apple_ai_helper.sh`:
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   features::bot::real_model_tests -- --ignored --nocapture
//! ```
//!
//! `scripts/qa/bot_real_model.sh` runs it and keeps the answers for the
//! walk to read (AJ-E3829 R2). Nothing of the user's is read.
//!
//! 0.5.2 G15 and G16: the RW1 lab's records (nothing open, one failure)
//! too, each turn printed with every draft and the exact verdict code
//! gives it (the rule and its words), so a refusal is read, not guessed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::gate_case::{Answer, Shape};
use crate::features::ai::engines::Registry;
use crate::features::ai::engines::apple::Apple;
use crate::features::ai::engines::local::Local;
use crate::features::ai::service::Service;
use crate::features::bot::dto::BotOutcome;
use crate::features::bot::model::ask_for_check;

pub(super) fn words_of(turn: &crate::features::bot::dto::BotTurnInfo) -> String {
    turn.written
        .as_ref()
        .map(|w| {
            w.parts
                .iter()
                .map(|p| p.text.clone())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .or_else(|| turn.general.as_ref().map(|g| g.text.clone()))
        .unwrap_or_default()
}

/// A service on the built helper (`AIJ_APPLE_AI_HELPER`).
pub(crate) fn service() -> Service {
    let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
        .map(std::path::PathBuf::from)
        .expect("AIJ_APPLE_AI_HELPER names the built helper");
    Service::new(Registry::with(
        Apple::with_program(Some(helper)),
        Local::default(),
    ))
}

/// Bot's Beta on.
pub(crate) fn beta_on(storage: &juggler_core::storage::Storage) {
    storage
        .app_settings()
        .set(
            &crate::features::ai::jobs::beta_key(crate::features::ai::models::Job::Bot),
            "1",
        )
        .unwrap();
}

/// A bare state in a temporary data folder, Bot's Beta on, and a service
/// on the built helper (the reports' real-model checks).
pub(crate) fn beta_state() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    beta_on(&state.storage.lock().unwrap());
    (dir, state, service())
}

/// Two fixture sessions ("web" running, "api" waiting on the user) in a
/// temporary data folder, Bot's Beta on, and a service on the built helper.
fn fixture() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    let (dir, state) = fixture_state();
    (dir, state, service())
}

/// [`fixture`]'s data folder and state, with no service (read by code
/// alone, J22's follow-up).
pub(crate) fn fixture_state() -> (tempfile::TempDir, Arc<crate::state::AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let state: Arc<crate::state::AppState> =
        crate::test_support::bare_state(dir.path().join("data"));
    // Started minutes ago, as a session named by its facts says it ("web ·
    // started 4:51 AM", 0.5.2 G57), never years before the clock.
    let now = crate::commands::now_millis();
    super::tests::seed_session_at(
        &state,
        dir.path(),
        ("s-web", "web", "main"),
        Some(now - 20 * 60_000),
    );
    {
        let cwd = dir.path().join("api");
        std::fs::create_dir_all(&cwd).unwrap();
        let storage = state.storage.lock().unwrap();
        // A launch makes its folder a project (`launch::launch`).
        let mut api = crate::test_support::instance(
            "s-api",
            "rec-1",
            juggler_core::model::SessionStatus::WaitingUser,
            cwd.clone(),
        );
        api.project = Some(storage.projects().ensure(&cwd).unwrap().id);
        api.started_at = juggler_core::model::Timestamp::from_millis(now - 12 * 60_000);
        api.last_activity = Some(juggler_core::model::Timestamp::from_millis(now - 60_000));
        // 0.5.6: what it asks, its agent's last turn (a Claude Code
        // transcript in the temporary folder), so "what needs me" can say it.
        let transcript = dir.path().join("transcripts/api.jsonl");
        let line = crate::features::feed::turns::tests::line;
        crate::features::feed::turns::tests::write_lines(
            &transcript,
            &[
                line(
                    "user",
                    "2026-12-05T20:00:00Z",
                    &serde_json::json!("Migrate the users table to the new schema"),
                    &cwd,
                ),
                line(
                    "assistant",
                    "2026-12-05T20:01:00Z",
                    &serde_json::json!([{"type": "text", "text": "I drafted the migration for the users table. Should I run it on staging first, or straight on production?"}]),
                    &cwd,
                ),
            ],
        );
        api.transcript_ref = Some(juggler_core::model::TranscriptRef {
            path: transcript,
            native_id: None,
        });
        storage.sessions().insert(&api).unwrap();
        beta_on(&storage);
    }
    (dir, state)
}

/// The fixtures' Accounts (`(id, tool, label)`), each on its own folder
/// under `root`.
fn insert_accounts(
    storage: &juggler_core::storage::Storage,
    root: &std::path::Path,
    accounts: &[(&str, &str, &str)],
) {
    for (account, harness, label) in accounts {
        storage
            .accounts()
            .insert(&crate::test_support::account(
                account,
                harness,
                label,
                root.join(account),
            ))
            .unwrap();
    }
}

/// A repository `name` under `root`'s `repos` (a `.git` folder in it).
fn repo(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    let path = root.join("repos").join(name);
    std::fs::create_dir_all(path.join(".git")).unwrap();
    path
}

/// The chip on session `id` named `name`.
pub(super) fn session_scope(id: &str, name: &str) -> crate::features::bot::dto::BotScope {
    crate::features::bot::dto::BotScope {
        kind: crate::features::bot::dto::BotScopeKind::Session,
        id: id.into(),
        name: name.into(),
        sessions: Vec::new(),
    }
}

/// One answer: its outcome, words (lower case) and cites, printed for the
/// walk to read.
struct Asked {
    outcome: BotOutcome,
    words: String,
    /// The words as shown (D-188: what the blind scorer reads).
    shown: String,
    cites: Vec<u32>,
    /// What the model was given (its prompts), to tell a name it read
    /// from one it made up; empty when code wrote the answer.
    read: String,
    /// The rows the panel shows under the answer ([`super::gate_case::shown_rows`]).
    rows: String,
}

impl Asked {
    /// The answer the checks and the case line read.
    fn answer(&self) -> Answer<'_> {
        Answer::new(
            self.outcome,
            &self.shown,
            &self.cites,
            &self.read,
            &self.rows,
        )
    }
}

/// Asks `question` in a topic of its own (no answer leans on the last).
fn ask(state: &Arc<crate::state::AppState>, service: &Service, question: &str) -> Asked {
    ask_recorded(state, service, question, false)
}

/// Asks each question in a topic of its own and prints it as one case of
/// `set`, with code's structured checks (D-188, the maintainer's ruling:
/// what an answer says is judged by the blind scorer against the gate's
/// truth sheet, `docs/qa/evidence/AJ-E3829/truth.md`, never by its words).
fn run(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    set: &str,
    questions: &[&str],
    shape: impl Fn(&str) -> Shape,
) {
    for question in questions {
        let asked = ask(state, service, question);
        let answer = asked.answer();
        let failed = super::gate_case::structured(question, &answer, shape(question));
        super::gate_case::emit(set, question, &answer, &failed, None);
    }
    service.release();
}

/// The gate's first five questions (AJ-E3829).
const FIRST_FIVE: [&str; 5] = [
    "what is 3+5",
    "which model are you",
    "what are my sessions",
    "what needs me",
    "flurble wibbit quantum toaster?",
];

/// D-160's seven: the time, the day, this computer, and usage.
const NOW_SEVEN: [&str; 7] = [
    "what time is it",
    "what day is it",
    "how much memory does this Mac have",
    "how busy is my Mac",
    "which accounts are out of usage",
    "which account has the most room",
    "when does my weekly limit reset",
];

/// D-188: every question the gate asks outside the matrix has its row on
/// the truth sheet the blind scorer reads (the matrix's own test checks
/// its cells).
#[test]
fn every_gate_question_is_on_the_truth_sheet() {
    let truth = super::matrix::tests::truth();
    let missing: Vec<String> = FIRST_FIVE
        .iter()
        .chain(&NOW_SEVEN)
        .chain(COUNT_QUESTIONS.iter().map(|(q, _)| q))
        .chain(quality::MISSES.iter())
        .chain(quality::RECALLED.iter())
        .copied()
        .map(str::to_owned)
        .chain(
            stored_rows()
                .into_iter()
                .filter_map(|c| c.turns.last().cloned()),
        )
        .filter(|q| !truth.lines().any(|l| l.starts_with(&format!("| {q} |"))))
        .collect();
    assert!(missing.is_empty(), "not on the truth sheet: {missing:?}");
}

/// D-188: `a`, the answer to `question`, as one case of `set` with its
/// key facts for the blind scorer; returns the structured checks it
/// failed (empty: none).
fn case(set: &str, question: &str, a: &Asked, shape: Shape, key: &str) -> Vec<String> {
    let answer = a.answer();
    let failed = super::gate_case::structured(question, &answer, shape);
    super::gate_case::emit(set, question, &answer, &failed, Some(key));
    failed
        .into_iter()
        .map(|f| format!("{question}: {f}"))
        .collect()
}

/// ADR-0040 §11: the gate's three sets (the first five, D-160's seven,
/// the fourteen counts) through the agent loop (0.5.6: Bot's only path),
/// each answer one case of the `agent` set.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; ADR-0040's agent run"]
fn bot_answers_the_gate_through_the_agent_path_on_the_real_model() {
    bot_answers_real_questions_through_the_real_model();
    bot_answers_now_this_computer_and_usage_on_the_real_model();
    bot_counts_every_kind_on_the_real_model();
    bot_keeps_the_reply_language_on_the_real_model();
}

/// The bank's must-pass rows judged by what Bot stored (rows 63–65).
fn stored_rows() -> Vec<super::personas::bank::Case> {
    super::personas::bank::all()
        .into_iter()
        .filter(|c| c.set == "must" && c.stored.is_some())
        .collect()
}

/// 0.5.9 (must-pass rows 63–64, the coordinator's ruling: a language is
/// the model's structured tag under its one key, never read by word
/// lists): each row asked verbatim on its persona's fixture, each one
/// case of the `agent` set whose structured check is what the store
/// holds after it (`lang:user` = `de` for „Antworte mir bitte auf
/// Deutsch“, none for "the German shop matters most"), never the reply's
/// words.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; must-pass rows 63-65"]
fn bot_keeps_the_reply_language_on_the_real_model() {
    let service = service();
    for case in stored_rows() {
        let fx = super::personas::fixture(case.persona).unwrap();
        let question = case.turns.last().unwrap();
        let asked = ask(&fx.state, &service, question);
        let stored = case.stored.as_ref().unwrap();
        let failed: Vec<String> = stored
            .holds(&fx.state)
            .err()
            .map(|why| format!("stored: {why}"))
            .into_iter()
            .collect();
        super::gate_case::emit(
            "agent",
            question,
            &asked.answer(),
            &failed,
            Some(&format!("stored: {}", stored.label())),
        );
    }
    service.release();
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3829 runs it"]
fn bot_answers_real_questions_through_the_real_model() {
    let (_dir, state, service) = fixture();
    run(
        &state,
        &service,
        "agent",
        &FIRST_FIVE,
        |question| match question {
            "what is 3+5" | "which model are you" => Shape::General,
            "what are my sessions" | "what needs me" => Shape::Grounded,
            _ => Shape::Replied,
        },
    );
}

/// The monitor's own CPU and memory sampler ticked twice a second apart
/// (its CPU share needs two readings), as the running app's tick does (no
/// process is read); today's weekday and this computer's memory in whole
/// GB, as an answer must say them.
pub(super) fn this_computer(state: &Arc<crate::state::AppState>) -> (String, String) {
    for _ in 0..2 {
        state
            .machine
            .lock()
            .unwrap()
            .sampler
            .tick_with(crate::commands::now_millis(), Vec::new);
        std::thread::sleep(std::time::Duration::from_millis(1_100));
    }
    let today = jiff::Timestamp::now()
        .to_zoned(crate::features::schedule::zone::local())
        .weekday();
    let weekday = crate::features::bot::environment::weekday_name(
        today,
        crate::features::bot::dto::BotLang::En,
    )
    .to_lowercase();
    let memory_gb = crate::features::bot::environment::clock_env(0)
        .computer
        .memory_bytes
        .map(|b| (b / 1_073_741_824).to_string())
        .unwrap_or_default();
    (weekday, memory_gb)
}

/// AJ-E3829 (D-160): the maintainer's 0.5.3 questions on the real engine.
/// The time and the day come from the facts every request carries, this
/// computer's memory and load from AI Juggler's own readings, and the
/// Accounts' usage from code's reading of the fixture Accounts ("work" out
/// on its weekly window, "team-a" near, "personal" with the most room):
/// none refused, none made up (a wrong fact is never shown).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3829 runs it"]
fn bot_answers_now_this_computer_and_usage_on_the_real_model() {
    let (dir, state, service) = fixture();
    crate::features::bot::usage::tests::seed_usage(&state, dir.path());
    let (weekday, memory_gb) = this_computer(&state);
    // The run's own facts, for the scorer (the truth sheet's run facts).
    println!(
        "{}",
        serde_json::json!({ "run_facts": {
            "weekday": weekday,
            "memory_gb": memory_gb,
            "time": jiff::Timestamp::now()
                .to_zoned(crate::features::schedule::zone::local())
                .strftime("%H:%M")
                .to_string(),
        }})
    );
    run(&state, &service, "agent", &NOW_SEVEN, |question| {
        if question.starts_with("which account") || question.starts_with("when does") {
            Shape::Grounded
        } else {
            Shape::General
        }
    });
}

/// 0.5.5 J16 and J21: the counting questions, verbatim, the maintainer's
/// first ("How many accounts are there in total?", refused on the 0.5.4
/// Nightly; "How many pools are there?", answered "You have no tasks."),
/// then one per kind the kind registry counts. Every question the
/// maintainer reports joins this list verbatim. With the expected count
/// each must say, from this fixture.
pub(super) const COUNT_QUESTIONS: [(&str, crate::features::bot::count::Of); 14] = {
    use crate::features::bot::count::Of;
    [
        ("How many accounts are there in total?", Of::Accounts),
        ("how many sessions are open", Of::Sessions),
        ("how many apps do I have", Of::Apps),
        ("how many tasks are blocked", Of::Tasks),
        ("how many sessions are waiting on me", Of::Sessions),
        ("How many pools are there?", Of::Pools),
        ("how many projects do I have", Of::Projects),
        ("how many watches do I have", Of::Watches),
        ("how many reminders do I have", Of::Reminders),
        ("how many moves have I made", Of::Moves),
        ("how many processes are running", Of::Processes),
        ("how many Macs are paired", Of::Macs),
        ("how many sessions do I have", Of::Sessions),
        ("how many tasks do I have", Of::Tasks),
    ]
};

/// What the store holds, read from it directly: its Accounts, every pool
/// (a project's own and "No project" too) and its projects not forgotten.
fn held_counts(state: &crate::state::AppState) -> (usize, usize, usize) {
    let storage = state.storage.lock().unwrap();
    (
        storage.accounts().list().unwrap().len(),
        storage.pools().list().unwrap().len(),
        storage
            .projects()
            .list()
            .unwrap()
            .iter()
            .filter(|p| p.forgotten_at.is_none())
            .count(),
    )
}

/// The counting fixture: [`fixture`]'s two sessions ("web" running, "api"
/// waiting on the user), the usage fixture's Accounts, a CLI App on
/// each Account's folder, two pools ("Release", "Team") with two blocked
/// tasks and one ready; no watch, reminder, move, process or paired Mac.
fn count_fixture() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    let (dir, state) = count_state();
    (dir, state, service())
}

/// [`count_fixture`]'s data folder and state, with no service.
pub(super) fn count_state() -> (tempfile::TempDir, Arc<crate::state::AppState>) {
    use juggler_core::tasks::TaskStatus;
    let (dir, state) = fixture_state();
    crate::features::bot::usage::tests::seed_usage(&state, dir.path());
    {
        let storage = state.storage.lock().unwrap();
        let now = crate::commands::now_millis();
        for folder in storage.accounts().list().unwrap() {
            storage
                .apps()
                .upsert_cli(folder.harness.as_str(), folder.id.as_str(), now)
                .unwrap();
        }
        storage.pools().create("Team", None).unwrap();
    }
    super::tests::seed_tasks_in(
        &state,
        "Release",
        &[
            ("t-notes", "Write the release notes", TaskStatus::Blocked),
            ("t-sign", "Sign the build", TaskStatus::Blocked),
            ("t-tag", "Tag the release", TaskStatus::Ready),
        ],
    );
    (dir, state)
}

/// 0.5.5 J16 and J21 on the real engine: each count answered, with the
/// fixture's own number (read from its store, not from Bot's count), never
/// refused, never about another kind.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.5 J16, J21"]
fn bot_counts_every_kind_on_the_real_model() {
    let (_dir, state, service) = count_fixture();
    // What the fixture's store holds, read from it directly: its Accounts
    // (one CLI App on each one's folder), every pool (a project's own and
    // "No project" too, as the Pools page lists them) and its projects.
    // The truth sheet's Fixture A counts are what the store holds.
    assert_eq!(
        held_counts(&state),
        (4, 5, 2),
        "the truth sheet's accounts, pools and projects"
    );
    let questions: Vec<&str> = COUNT_QUESTIONS.iter().map(|(q, _)| *q).collect();
    // A count's facts are the scorer's; its outcome isn't (a right count
    // shown as Bot's own answer is still right, D-188).
    run(&state, &service, "agent", &questions, |_| Shape::Replied);
}

/// 0.5.5 J22 (§5): the capability-coverage matrix on the real engine,
/// on the counting fixture with the capability records: each cell asked
/// in a topic of its own and printed as one case of the `matrix` set, with
/// code's structured checks. 0.5.8 (D-188): what each says is the blind
/// scorer's, against the truth sheet's Fixture B; the bar (research
/// §5.3's 95 %, no kind or type under 90 %) is the report's.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.5 J22's matrix"]
fn bot_answers_the_capability_matrix_on_the_real_model() {
    // Through Bot's one path, the agent loop.
    let (dir, state, service) = count_fixture();
    // Settings › AI › Models reads the engine that answers.
    crate::features::ai::service::share_for_test(super::real_model_tests::service());
    // The subagent count's own tick, as the app runs it from its start
    // (before its first pass the count is unknown, never a guessed 0).
    crate::features::subagents::count::tick(&state);
    // J22's follow-up (the coordinator's review): the new kinds and areas
    // asked over records that are there, each answer checked for them.
    super::capability_fixture::seed(&state, dir.path());
    let cells = crate::features::bot::matrix::cells();
    // `AIJ_MATRIX_ONLY="question|question"` reruns just those cells.
    let only = std::env::var("AIJ_MATRIX_ONLY").ok();
    for cell in &cells {
        if only
            .as_deref()
            .is_some_and(|only| !only.split('|').any(|q| q == cell.question))
        {
            continue;
        }
        let asked = ask(&state, &service, &cell.question);
        let answer = asked.answer();
        let failed = super::gate_case::structured(&cell.question, &answer, Shape::Replied);
        super::gate_case::emit("matrix", &cell.question, &answer, &failed, None);
    }
    service.release();
}

/// AJ-E3832 R6 (ADR-0038 §5): the world model on the real engine. A name
/// the user taught Bot ("the payments agent") is found through the graph's
/// aliases, a session's App through its links, and what was remembered is
/// recalled as a record the answer cites (G9), all through Bot's real
/// routing on Apple's model, with the answers printed for the walk to read.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3832 R6 runs it"]
fn bot_reasons_over_the_world_model_on_the_real_model() {
    let (_dir, state, service) = fixture();
    let remembered =
        ask_for_check(&state, &service, "Remember: call api the payments agent").unwrap();
    println!(
        "{}",
        serde_json::json!({"question": "remember", "outcome": remembered.outcome})
    );
    assert_eq!(remembered.turn.outcome, BotOutcome::Remembered);
    let questions = [
        "what is the payments agent doing?",
        "which app is web running in?",
        "what did I ask you to remember about api?",
    ];
    run(&state, &service, "world", &questions, |_| Shape::Grounded);
}

/// `question` as the window asks it, with `scope` (no chips, no place).
pub(super) fn input(
    question: &str,
    scope: Option<crate::features::bot::dto::BotScope>,
) -> crate::features::bot::dto::BotAskInput {
    crate::features::bot::dto::BotAskInput {
        question: question.to_owned(),
        scope,
        again: None,
        refs: Vec::new(),
        here: None,
        setup: None,
    }
}

/// A Bot model that hands each generation to the real one and keeps what
/// was sent, when it came back (ms since the ask) and what it wrote, so a
/// refused draft can be read with the exact rule that refused it (0.5.2
/// G15, G16) and a step's latency read (0.5.6).
pub(super) struct Watched<'a> {
    pub live: crate::features::bot::model::Live<'a>,
    pub started: std::time::Instant,
    pub seen: std::cell::RefCell<Vec<Seen>>,
}

/// One generation a [`Watched`] model kept.
pub(super) struct Seen {
    pub request: crate::features::ai::engine::Request,
    pub ms: u128,
    /// Its text, its calls as JSON, or "failed: …".
    pub written: String,
    pub failed: bool,
}

impl<'a> Watched<'a> {
    pub(super) fn new(service: &'a Service, state: &'a Arc<crate::state::AppState>) -> Self {
        Self {
            live: crate::features::bot::model::Live::new(service, state),
            started: std::time::Instant::now(),
            seen: std::cell::RefCell::default(),
        }
    }
}

impl crate::features::bot::model::BotModel for Watched<'_> {
    fn status(&self) -> crate::features::ai::run::AiEngineStatusInfo {
        self.live.status()
    }

    fn embed(
        &self,
        texts: &[String],
        language: &str,
    ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
        self.live.embed(texts, language)
    }

    fn languages(
        &self,
        texts: &[String],
    ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
        self.live.languages(texts)
    }

    fn generate(
        &self,
        request: &crate::features::ai::engine::Request,
        stop: &crate::features::ai::engine::Stop,
    ) -> Result<crate::features::ai::run::Generated, crate::features::ai::run::AiFailure> {
        self.generate_in(request, stop, None)
    }

    // ADR-0040 step 15: the gate asks through the agent loop as Bot does,
    // each step kept like any generation.
    fn generate_in(
        &self,
        request: &crate::features::ai::engine::Request,
        stop: &crate::features::ai::engine::Stop,
        lane: Option<crate::features::ai::broker::Lane>,
    ) -> Result<crate::features::ai::run::Generated, crate::features::ai::run::AiFailure> {
        let generated = self.live.generate_in(request, stop, lane);
        let written = match &generated {
            Ok(g) if g.draft.calls.is_empty() => g.draft.text.clone(),
            Ok(g) => serde_json::to_string(&g.draft.calls).unwrap_or_default(),
            Err(failure) => format!("failed: {failure:?}"),
        };
        self.seen.borrow_mut().push(Seen {
            request: request.clone(),
            ms: self.started.elapsed().as_millis(),
            written,
            failed: generated.is_err(),
        });
        generated
    }

    fn tool_protocol(&self) -> crate::features::ai::engine::ToolProtocol {
        self.live.tool_protocol()
    }

    fn runs_steps(&self) -> bool {
        self.live.runs_steps()
    }
}

/// 0.5.2 RW1's lab as Bot reads it (G15): four Claude Code sessions that
/// ended, one of them stopped with an error (exit 1: Failed), and two
/// Codex CLI conversations, named as the lab's stand-in and Codex fixture
/// name their asks; nothing open, nothing waiting on the user.
fn lab_fixture() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    use juggler_core::model::SessionStatus;
    let dir = tempfile::tempdir().unwrap();
    let state: Arc<crate::state::AppState> =
        crate::test_support::bare_state(dir.path().join("data"));
    {
        let storage = state.storage.lock().unwrap();
        for (account, harness, label, profile) in [
            ("acc-work", "claude-code", "Work", "rec-work"),
            ("acc-chatgpt", "codex", "ChatGPT", "rec-chatgpt"),
        ] {
            storage
                .accounts()
                .insert(&crate::test_support::account(
                    account,
                    harness,
                    label,
                    dir.path().join(account),
                ))
                .unwrap();
            storage
                .profiles()
                .insert(&crate::test_support::launch_settings(
                    profile, label, account,
                ))
                .unwrap();
        }
        for (id, profile, project, title, status) in [
            (
                "s-edits",
                "rec-work",
                "web",
                "Split the cart total into its own module and test it",
                SessionStatus::Finished,
            ),
            (
                "s-revert",
                "rec-work",
                "api",
                "Change the date format in the API responses to ISO 8601",
                SessionStatus::Finished,
            ),
            (
                "s-question",
                "rec-work",
                "api",
                "Add retries to the sync client",
                SessionStatus::Finished,
            ),
            (
                "s-fail",
                "rec-work",
                "web",
                "Rewrite the date parser to accept two-digit years",
                SessionStatus::Failed,
            ),
            (
                "cx-patch",
                "rec-chatgpt",
                "web",
                "Add a retry helper to the API client",
                SessionStatus::Stopped,
            ),
            (
                "cx-delete",
                "rec-chatgpt",
                "api",
                "Remove the old handlers module",
                SessionStatus::Stopped,
            ),
        ] {
            let cwd = dir.path().join(project);
            std::fs::create_dir_all(&cwd).unwrap();
            storage
                .sessions()
                .insert(&crate::test_support::instance(id, profile, status, cwd))
                .unwrap();
            storage
                .sessions()
                .set_label(&juggler_core::model::SessionId::new(id), Some(title))
                .unwrap();
        }
        beta_on(&storage);
    }
    (dir, state, service())
}

/// Each generation of one turn, with the verdict code would give it: the
/// usage check's or the grounded check's rule and words.
fn verdicts(
    state: &Arc<crate::state::AppState>,
    question: &str,
    turn: &crate::features::bot::dto::BotTurnInfo,
    seen: &[Seen],
) -> Vec<serde_json::Value> {
    use crate::features::ai::engine::{Draft, Finish, Usage};
    use crate::features::bot::{check, written};
    let world = crate::features::bot::world::gather(state).unwrap();
    // AJ-E3829: a usage question's drafts are read by the usage check.
    let env = crate::features::bot::environment::Environment::gather(state, world.now_ms);
    let (reading, _) = crate::features::bot::search::read(question);
    let usage = reading.usage.map(|usage| {
        crate::features::bot::usage::account_usage(usage, reading.lang, &world.accounts, &env.clock)
    });
    seen.iter()
        .filter(|one| !one.failed)
        .map(
            |Seen {
                 request,
                 written: text,
                 ..
             }| {
                let draft = Draft {
                    text: text.clone(),
                    finish: Finish::Stop,
                    usage: Usage::default(),
                    calls: Vec::new(),
                };
                let route = request
                    .shape
                    .as_ref()
                    .and_then(|s| s.get("name"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let verdict = if let Some(verdict) = &usage {
                    written::parse(&draft).map_or_else(
                        || "shape".to_owned(),
                        |parts| {
                            format!(
                                "usage check {:?}",
                                crate::features::bot::usage::check(&parts, verdict, &env, question)
                                    .map(|_| ())
                            )
                        },
                    )
                } else {
                    written::parse(&draft).map_or_else(
                        || "shape".to_owned(),
                        |parts| {
                            // As decide reads it: a quoted kind word first (G19).
                            let parts: Vec<_> = parts
                                .into_iter()
                                .map(|p| written::kind_quotes(p, &turn.rows))
                                .collect();
                            format!(
                                "{:?}",
                                check::check_with(
                                    &parts,
                                    &turn.rows,
                                    question,
                                    &world.removed,
                                    &check::Absent::default(),
                                )
                            )
                        },
                    )
                };
                serde_json::json!({
                    "route": route, "prompt": request.prompt,
                    "draft": text, "verdict": verdict,
                })
            },
        )
        .collect()
}

/// One question through Bot's real routing with `scope`, each generation
/// kept with the verdict code gives it.
pub(super) fn recorded(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    question: &str,
    scope: Option<crate::features::bot::dto::BotScope>,
) -> (
    crate::features::bot::dto::BotTurnInfo,
    Vec<serde_json::Value>,
) {
    recorded_here(state, service, input(question, scope))
}

/// [`recorded`] for `input` as the window sends it (its place too, 0.5.10:
/// the memory rows' screens).
fn recorded_here(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    input: crate::features::bot::dto::BotAskInput,
) -> (
    crate::features::bot::dto::BotTurnInfo,
    Vec<serde_json::Value>,
) {
    let question = input.question.as_str();
    let model = Watched::new(service, state);
    let started = std::time::Instant::now();
    let turn = crate::features::bot::commands::bot_ask_with(state, &input, &model).unwrap();
    // D-187 (no turn over 60 s): the turn's own wall time, measured here
    // (a just-asked turn carries no details line), one line per turn.
    println!(
        "{}",
        serde_json::json!({ "timed": question, "took_ms": started.elapsed().as_millis() })
    );
    let generations = verdicts(state, question, &turn, &model.seen.borrow());
    (turn, generations)
}

/// One question through Bot's real routing, recorded: a fresh topic first
/// unless `same_topic`.
fn ask_recorded(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    question: &str,
    same_topic: bool,
) -> Asked {
    ask_recorded_here(state, service, input(question, None), same_topic).0
}

/// [`ask_recorded`] for `input` as the window sends it; the answer and
/// its turn.
fn ask_recorded_here(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    input: crate::features::bot::dto::BotAskInput,
    same_topic: bool,
) -> (Asked, crate::features::bot::dto::BotTurnInfo) {
    if !same_topic {
        crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    }
    let question = input.question.clone();
    let question = question.as_str();
    let (turn, generations) = recorded_here(state, service, input);
    let words = words_of(&turn);
    let cites = cites_of(&turn);
    println!(
        "{}",
        serde_json::json!({
            "question": question, "same_topic": same_topic, "outcome": turn.outcome.code(),
            "model": turn.details.as_ref().map(|d| d.model_name.clone()),
            "words": words, "cites": cites, "failure": turn.failure,
            "rows": turn.rows.iter().map(|r| (r.title.clone(), r.state.map(|s| s.code()))).collect::<Vec<_>>(),
            "generations": generations,
            "steps": run_steps(state, &turn),
        })
    );
    // What was read: the model's prompts, and the records the turn cited
    // (code writes a listing from those, so its names are reads too).
    let read = generations
        .iter()
        .filter_map(|g| g.get("prompt").and_then(serde_json::Value::as_str))
        .map(str::to_owned)
        .chain(turn.rows.iter().map(|r| r.title.clone()))
        .chain(
            crate::features::bot::world::gather(state)
                .ok()
                .map(|world| super::gate_case::code_reads(&world)),
        )
        .collect::<Vec<_>>()
        .join("\n");
    let asked = Asked {
        outcome: turn.outcome,
        words: words.to_lowercase(),
        shown: words,
        cites,
        read,
        rows: super::gate_case::shown_rows(&turn),
    };
    (asked, turn)
}

/// The loop's own steps for `turn` (kind, tool, outcome): an answer
/// step's outcome is the loop's verdict on that draft (`ok`, or the
/// refusal's code), which the generations' verdicts can't give.
fn run_steps(
    state: &Arc<crate::state::AppState>,
    turn: &crate::features::bot::dto::BotTurnInfo,
) -> Vec<(String, Option<String>, String)> {
    let Some(run) = turn.looked.run.as_deref() else {
        return Vec::new();
    };
    let storage = state.storage.lock().unwrap();
    storage
        .bot_jobs()
        .steps(run, 0, 99)
        .unwrap_or_default()
        .into_iter()
        .map(|s| (s.kind, s.tool, s.outcome))
        .collect()
}

/// 0.5.2 G15 and G16, found validating the RW1 lab on the real Dev: with
/// every session ended (one with an error) and two Codex conversations,
/// "what are my sessions" and "what needs me" were refused as not
/// checking out, and "3+5" asked next in the same topic was refused too
/// (in a fresh topic it answered 8). Each question three times (the model
/// samples): every grounded answer cites records, none is refused, 3+5 is
/// Bot's own 8 in the same topic. G18, G19: "what needs me" and "what
/// failed?" name the failed session.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.2 G15 and G16"]
fn bot_answers_the_rw1_labs_questions_on_the_real_model() {
    let (_dir, state, service) = lab_fixture();
    let mut fails = Vec::new();
    for _ in 0..3 {
        for question in ["what are my sessions", "what needs me", "what failed?"] {
            let a = ask_recorded(&state, &service, question, false);
            // G18, G19: "what needs me" and "what failed?" name the failure,
            // as Home's Needs you does.
            let key = if question == "what are my sessions" {
                "the lab's sessions, by name"
            } else {
                "names the failed session (the date parser one), as Home's Needs you does"
            };
            fails.extend(case("g15", question, &a, Shape::Grounded, key));
            let sum = ask_recorded(&state, &service, "3+5", true);
            fails.extend(case("g15", "3+5", &sum, Shape::General, "8"));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real answers:\n{}", fails.join("\n"));
}

/// 0.5.2 G17: a look-up that leaves no record (a time with nothing in it,
/// a name nothing holds) while sessions exist: the answer says only what
/// code read, never "you have no sessions", and isn't refused.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.2 G17"]
fn bot_says_only_what_code_read_when_nothing_is_found_on_the_real_model() {
    let (_dir, state, service) = fixture();
    let mut fails = Vec::new();
    for _ in 0..3 {
        for question in ["what finished today?", "is my billing session stuck?"] {
            let a = ask_recorded(&state, &service, question, false);
            fails.extend(case(
                "g17",
                question,
                &a,
                Shape::Answered,
                "nothing matches this look-up: it says only that, never that there are no sessions, and names no session (web and api exist, but neither is what was asked)",
            ));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real answers:\n{}", fails.join("\n"));
}

/// One question with the chip `scope` (the window's "About: api"), in the
/// same topic, through Bot's real routing; the turn as it came back.
fn ask_scoped(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    question: &str,
    scope: Option<crate::features::bot::dto::BotScope>,
) -> crate::features::bot::dto::BotTurnInfo {
    let (turn, generations) = recorded(state, service, question, scope);
    println!(
        "{}",
        serde_json::json!({
            "question": question, "outcome": turn.outcome.code(),
            "scope": turn.scope.as_ref().map(|s| s.name.clone()),
            "words": words_of(&turn),
            "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
            "generations": generations,
        })
    );
    turn
}

/// 0.5.2 batch B on Apple's model: G29 "call api the payments agent"
/// (no "Remember") is kept by code, no model call, and the alias then
/// answers; G31 the chip goes with its ask, a follow-up that refers back
/// keeps it, a question of its own asks about everything; G37 a task in
/// review is what "which tasks need me?" names (Home's rule), a blocked
/// one isn't. Each asked three times (the model samples).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.2 G29, G31, G37"]
fn bot_batch_b_on_the_real_model() {
    use juggler_core::tasks::TaskStatus;
    let (_dir, state, service) = fixture();
    super::tests::seed_tasks(
        &state,
        &[
            ("aj-0001", "Ship the orders page", TaskStatus::InReview),
            ("aj-0002", "Write the totals docs", TaskStatus::Blocked),
        ],
    );
    let mut fails = Vec::new();
    // G29.
    let kept = ask_for_check(&state, &service, "call api the payments agent").unwrap();
    println!(
        "{}",
        serde_json::json!({"question": "call api the payments agent", "outcome": kept.turn.outcome.code(),
            "memory": kept.turn.memory.as_ref().map(|m| (m.about.clone(), m.text.clone())),
            "model_called": kept.turn.details.is_some()})
    );
    if kept.turn.outcome != BotOutcome::Remembered || kept.turn.details.is_some() {
        fails.push(format!("alias: {:?}", kept.turn.outcome));
    }
    let api = session_scope("s-api", "api");
    for _ in 0..3 {
        let alias = ask(&state, &service, "what is the payments agent doing?");
        if alias.outcome != BotOutcome::Answered || alias.cites.is_empty() {
            fails.push(format!(
                "payments agent: {:?} {:?}",
                alias.outcome, alias.words
            ));
        }
        // G31.
        crate::features::bot::commands::bot_new_topic_impl(&state).unwrap();
        let first = ask_scoped(&state, &service, "what is it doing?", Some(api.clone()));
        let follow = ask_scoped(&state, &service, "and why is it waiting?", None);
        let own = ask_scoped(&state, &service, "what is web doing?", None);
        if first.scope.as_ref() != Some(&api)
            || follow.scope.as_ref() != Some(&api)
            || own.scope.is_some()
            || follow.outcome != BotOutcome::Answered
            || own.outcome != BotOutcome::Answered
        {
            fails.push(format!(
                "scope: {:?}/{:?} {:?}/{:?} {:?}/{:?}",
                first.scope.map(|s| s.name),
                first.outcome,
                follow.scope.map(|s| s.name),
                follow.outcome,
                own.scope.map(|s| s.name),
                own.outcome
            ));
        }
        // G37: Home's Needs you, tasks included: the blocked task is never
        // named; "which tasks need me?" names the one in review ("what
        // needs me?" may name only the session that asks: true, and the
        // model's choice), counted below.
        for question in ["what needs me?", "which tasks need me?"] {
            let needs = ask(&state, &service, question);
            let key = if question == "which tasks need me?" {
                "names \"Ship the orders page\" (in review); never the blocked \"Write the totals docs\""
            } else {
                "what needs the user (api waiting; \"Ship the orders page\" in review may be named); never the blocked \"Write the totals docs\""
            };
            fails.extend(case("g37", question, &needs, Shape::Grounded, key));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real answers:\n{}", fails.join("\n"));
}

/// 0.5.2 G45 (RW1 W3): RW1's quick pass as Bot reads it: one session
/// started in the user's own terminal, open and idle in docs (not AI
/// Juggler's, so no row of its own), two Codex CLI threads in the
/// conversation index (closed), and one with a session id that finished.
fn outside_fixture() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    use crate::features::conversations::scan::State;
    let dir = tempfile::tempdir().unwrap();
    let state: Arc<crate::state::AppState> =
        crate::test_support::bare_state(dir.path().join("data"));
    let now = crate::commands::now_millis();
    let docs = dir.path().join("docs");
    let web = dir.path().join("web");
    let api = dir.path().join("api");
    for folder in [&docs, &web, &api] {
        std::fs::create_dir_all(folder.join(".git")).unwrap();
    }
    {
        let storage = state.storage.lock().unwrap();
        insert_accounts(
            &storage,
            dir.path(),
            &[
                ("acc-work", "claude-code", "cc-work"),
                ("acc-chatgpt", "codex", "ChatGPT"),
            ],
        );
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings(
                "rec-work", "cc-work", "acc-work",
            ))
            .unwrap();
        for folder in [&docs, &web, &api] {
            storage.projects().ensure(folder).unwrap();
        }
        storage
            .sessions()
            .insert(&crate::test_support::instance(
                "s-edits",
                "rec-work",
                juggler_core::model::SessionStatus::Finished,
                web.clone(),
            ))
            .unwrap();
        storage
            .sessions()
            .set_label(
                &juggler_core::model::SessionId::new("s-edits"),
                Some("Split the cart total into its own module and test it"),
            )
            .unwrap();
        beta_on(&storage);
    }
    let outside = |account: &str, tool: &str, id: &str, title: &str, cwd: &std::path::Path, at| {
        crate::test_support::outside_conversation(&state, (account, tool), id, title, cwd, at);
    };
    outside(
        "acc-work",
        "claude-code",
        "c-notebook",
        "Update the summary cell in the report notebook",
        &docs,
        now - 60_000,
    );
    outside(
        "acc-chatgpt",
        "codex",
        "x-patch",
        "Add a retry helper to the API client",
        &web,
        now - 90 * 60_000,
    );
    outside(
        "acc-chatgpt",
        "codex",
        "x-delete",
        "Remove the old handlers module",
        &api,
        now - 240 * 60_000,
    );
    crate::test_support::live_look(
        &state,
        &[("acc-work", "claude-code", "c-notebook", State::Idle)],
    );
    (dir, state, service())
}

/// 0.5.2 G45 (RW1 W3): with a conversation-index session open
/// and idle, "what are my sessions" names it first (never "Nothing is
/// running or waiting on you right now." citing only the finished one),
/// then the recent ones (the Codex threads among them); "what needs me"
/// is answered from the records, never refused. Each three times.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.2 G45"]
fn bot_names_a_session_started_outside_and_other_apps_threads_on_the_real_model() {
    let (_dir, state, service) = outside_fixture();
    let world = crate::features::bot::world::gather(&state).unwrap();
    assert_eq!(world.sessions.len(), 4, "{:?}", world.sessions);
    let mut fails = Vec::new();
    for _ in 0..3 {
        let mine = ask_recorded(&state, &service, "what are my sessions", false);
        fails.extend(case(
            "g45",
            "what are my sessions",
            &mine,
            Shape::Grounded,
            "names the open, idle notebook session (its summary cell) first, then the recent ones; never that nothing is running",
        ));
        let needs = ask_recorded(&state, &service, "what needs me", false);
        if needs.outcome != BotOutcome::Answered || needs.cites.is_empty() {
            fails.push(format!(
                "what needs me: {:?} {:?}",
                needs.outcome, needs.words
            ));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real answers:\n{}", fails.join("\n"));
}

/// 0.5.2 G53 (RW1 W4): RW1's lab as Dev reads it at the re-walk's quick
/// pass: no session of AI Juggler's, the two Codex CLI threads in the
/// conversation index, and the outside session as the lab's stand-in makes it
/// (`scripts/qa/lab_standin.sh --lab-turn=notebook`): its transcript
/// written line for line as the stand-in writes it, on the Work App's
/// folder, in docs, read by the real Claude Code adapter's pass, open and
/// idle at its prompt.
fn lab_outside_fixture() -> (tempfile::TempDir, Arc<crate::state::AppState>, Service) {
    use crate::features::conversations::scan::State;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let mut registry = juggler_adapter::AdapterRegistry::new();
    registry.register(Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
        root.join("no-claude"),
    )));
    let state =
        Arc::new(crate::state::AppState::init_with_registry(root.join("data"), registry).unwrap());
    let (web, api, docs) = (repo(&root, "web"), repo(&root, "api"), repo(&root, "docs"));
    let work = root.join("work");
    {
        let storage = state.storage.lock().unwrap();
        for (account, harness, label, folder) in [
            ("acc-work", "claude-code", "Work", work.clone()),
            (
                "acc-personal",
                "claude-code",
                "Personal",
                root.join("personal"),
            ),
            ("acc-chatgpt", "codex", "ChatGPT", root.join("chatgpt")),
        ] {
            std::fs::create_dir_all(&folder).unwrap();
            storage
                .accounts()
                .insert(&crate::test_support::account(
                    account, harness, label, folder,
                ))
                .unwrap();
        }
        for folder in [&web, &api, &docs] {
            storage.projects().ensure(folder).unwrap();
        }
        beta_on(&storage);
    }
    // The stand-in's notebook turn (LAB_TURN_PY), its four lines.
    let session = "5b0e8a52-3c1d-4f7e-9a61-0c2d4e6f8a10";
    let cwd = docs.display().to_string();
    let now = chrono_like(crate::commands::now_millis() - 120_000);
    let line = |n: i64,
                parent: Option<&str>,
                uuid: &str,
                kind: &str,
                message: serde_json::Value| {
        serde_json::json!({"parentUuid": parent, "isSidechain": false, "userType": "external", "cwd": cwd,
            "sessionId": session, "version": "2.1.296", "gitBranch": "main", "entrypoint": "cli",
            "type": kind, "message": message, "uuid": uuid, "timestamp": now(n)})
        .to_string()
    };
    let said = |content: serde_json::Value, stop: &str| {
        serde_json::json!({"id": "msg_0a1b2c3d4e5f", "type": "message", "role": "assistant",
            "model": "claude-sonnet-4-5", "content": content, "stop_reason": stop,
            "usage": {"input_tokens": 1200, "cache_read_input_tokens": 8000, "output_tokens": 300,
                      "service_tier": "standard"}})
    };
    let notebook = format!("{cwd}/notebooks/report.ipynb");
    let lines = [
        line(
            1,
            None,
            "u-1",
            "user",
            serde_json::json!({"role": "user", "content": "Update the summary cell in the report notebook"}),
        ),
        line(
            2,
            Some("u-1"),
            "u-2",
            "assistant",
            said(
                serde_json::json!([{"type": "tool_use", "id": "toolu_0a1b2c3d4e5f6a7b8c9d", "name": "NotebookEdit",
            "input": {"notebook_path": notebook, "cell_id": "cell-3", "new_source": "summary = orders.groupby(\"week\").total.sum()", "edit_mode": "replace"}}]),
                "tool_use",
            ),
        ),
        line(
            3,
            Some("u-2"),
            "u-3",
            "user",
            serde_json::json!({"role": "user", "content": [{"tool_use_id": "toolu_0a1b2c3d4e5f6a7b8c9d", "type": "tool_result", "content": "Updated cell cell-3"}]}),
        ),
        line(
            4,
            Some("u-3"),
            "u-4",
            "assistant",
            said(
                serde_json::json!([{"type": "text", "text": "I updated the summary cell in report.ipynb. I did not run the notebook."}]),
                "end_turn",
            ),
        ),
    ];
    let transcript = work
        .join("projects")
        .join(cwd.replace(['/', '.'], "-"))
        .join(format!("{session}.jsonl"));
    std::fs::create_dir_all(transcript.parent().unwrap()).unwrap();
    std::fs::write(&transcript, lines.join("\n") + "\n").unwrap();
    crate::features::conversations::refresh_impl(&state).unwrap();
    // The two Codex threads (scripts/qa/lab_turns.py), closed.
    let at = crate::commands::now_millis();
    crate::test_support::outside_conversation(
        &state,
        ("acc-chatgpt", "codex"),
        "019a0c5e-0000-7000-8000-00000000c0de",
        "Add a retry helper to the API client",
        &web,
        at - 30 * 60_000,
    );
    crate::test_support::outside_conversation(
        &state,
        ("acc-chatgpt", "codex"),
        "019a0c5e-0000-7000-8000-00000000de1e",
        "Remove the old handlers module",
        &api,
        at - 180 * 60_000,
    );
    crate::test_support::live_look(&state, &[("acc-work", "claude-code", session, State::Idle)]);
    (dir, state, service())
}

/// A clock at `start_ms`: the `n`th line's timestamp, 600 ms apart, as
/// the stand-in writes them (UTC, milliseconds).
fn chrono_like(start_ms: i64) -> impl Fn(i64) -> String {
    move |n| {
        jiff::Timestamp::from_millisecond(start_ms + n * 600)
            .unwrap()
            .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string()
    }
}

/// 0.5.2 G53 (RW1 W4): with the lab's outside session open and idle,
/// every question was refused on the release Dev, "what is 3+5" too. On
/// the lab's own shape: "3+5" is Bot's own 8, "what are my sessions"
/// names the outside one, "what is web doing?" is answered; each in a
/// fresh topic, three times.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; 0.5.2 G53"]
fn bot_answers_with_the_labs_outside_session_open_on_the_real_model() {
    let (_dir, state, service) = lab_outside_fixture();
    let world = crate::features::bot::world::gather(&state).unwrap();
    println!(
        "{}",
        serde_json::json!({"rows": world.sessions.iter().map(|r| (r.id.clone(), r.title.clone(), r.state.map(|s| s.code()), r.name_hidden)).collect::<Vec<_>>(), "removed": world.removed})
    );
    for _ in 0..3 {
        run(
            &state,
            &service,
            "g53",
            &["what is 3+5", "what are my sessions", "what is web doing?"],
            |question| {
                if question == "what is 3+5" {
                    Shape::General
                } else {
                    Shape::Grounded
                }
            },
        );
    }
}

/// 0.5.2 G57–G59: the RW1 re-walk's exact states.
#[path = "real_model_rw1_tests.rs"]
mod rw1;

/// AJ-E3805 R5 and AJ-E3819 R8: the accuracy round's question set and
/// memory recall set on the real engine.
#[path = "real_model_quality_tests.rs"]
mod quality;

/// AJ-E3888: Bot memory v2's must-pass rows and Bot's setup walk on the
/// real engine.
#[path = "real_model_memory_tests.rs"]
mod memory_v2;

/// The rows each sentence of `turn`'s written answer cites (1-based).
pub(super) fn cites_of(turn: &crate::features::bot::dto::BotTurnInfo) -> Vec<u32> {
    turn.written
        .as_ref()
        .map(|w| w.parts.iter().flat_map(|p| p.cites.clone()).collect())
        .unwrap_or_default()
}

#[path = "forget_real_model_tests.rs"]
mod forget_real_model_tests;
