//! ADR-0031 (D-93): the transaction engine of a switch by move, the same
//! for every tool. The adapter plans
//! ([`juggler_adapter::moving::InPlaceMove`]); this engine applies the
//! plan so that nothing can be lost:
//!
//! 1. **Baseline, with the writers stopped.** Every path a step touches is
//!    cloned into the move's folder first, its identity, size and time of
//!    last write the same before and after the clone (nothing wrote it
//!    meanwhile), then the clone's bytes are hashed once: the baseline
//!    (AJ-E2324, the review's C3). Nothing changes until every backup is
//!    made.
//! 2. **A journal.** Each step writes its intent before it acts and its
//!    completion after, synced, so a crash leaves a state that
//!    [`Transaction::recover`] reads back exactly: done, not done, or (never
//!    guessed) needing a person.
//! 3. **Steps that can't lose.** Renames stay on one disk and never replace
//!    a file; what a step would replace is put aside in the move's holding
//!    place first; records are written whole and atomically.
//! 4. **Checks before the apps start again** ([`Transaction::verify_cold`]):
//!    every moved file is the same file with the same size and time of
//!    last write (so the same bytes, without reading them again), and the
//!    adapter's own checks of its records pass. **And after**
//!    ([`Transaction::verify_opened`]): a history the app added to still
//!    starts with every byte it had, and what was added is the app's
//!    bookkeeping, never a turn the move wrote.
//! 5. **Undo** ([`Transaction::undo`]): every backup checked first; what is
//!    there now (work done since included) is put aside, never deleted;
//!    then the baseline is restored from the clones and checked.
//!
//! The process side (which apps are busy, quitting the two exact profiles,
//! starting them again, the resume link to the exact process) is the
//! caller's: this engine only touches files, and refuses to start without
//! the caller's word that the writers are stopped ([`Stopped`]).

pub mod state;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use juggler_adapter::moving::{Appended, MoveCheck, MovePlan, MoveRequest, MoveStep, Refusal};
use juggler_platform::transfer;

use state::State;

/// What `manifest.json` calls its layout.
pub const FORMAT: &str = "ai-juggler-move";
/// This layout's version.
pub const VERSION: u32 = 1;
/// Where moves live in AI Juggler's data folder.
pub const FOLDER: &str = "moves";
/// The manifest's name in a move's folder.
const MANIFEST: &str = "manifest.json";
/// The journal's name.
const JOURNAL: &str = "journal.jsonl";
/// The room a move keeps free beyond its own writes.
const ROOM_MARGIN: u64 = 256 * 1024 * 1024;
/// How many times a backup is tried when a file changes while it is read
/// (0.4.9: once more, after the caller's settle).
const BACKUP_TRIES: u32 = 2;

/// A move's error, in words a user can read.
#[derive(Debug, thiserror::Error)]
pub enum MoveError {
    /// The move can't start or go on, and nothing it would touch changed.
    #[error("{0}")]
    Refused(String),
    /// A file changed while it was backed up (a writer still ran as its
    /// app closed): nothing changed, and that try's clones were let go.
    #[error("the backup of {} doesn't match it, so nothing was moved", .0.display())]
    Changed(PathBuf),
    /// A step failed; the journal says how far it got.
    #[error("{what}: {source}")]
    Io {
        /// What was being done.
        what: String,
        /// The system's error.
        source: std::io::Error,
    },
}

fn io(what: impl Into<String>) -> impl FnOnce(std::io::Error) -> MoveError {
    let what = what.into();
    move |source| MoveError::Io { what, source }
}

/// Where a move is.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Planned; nothing read or written yet.
    Planned,
    /// The baseline is read and every backup checked.
    BackedUp,
    /// Steps are being applied (the journal says which).
    Applying,
    /// Every step applied.
    Applied,
    /// The checks before the apps start again passed.
    Verified,
    /// The apps started again and the checks after passed: done.
    Committed,
    /// Being undone (the journal says how far).
    Undoing,
    /// Undone: the baseline is back, what was there kept aside.
    Undone,
}

/// One path the move touches, as it was.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    /// The path.
    pub path: PathBuf,
    /// What was there (read with the writers stopped).
    pub before: State,
    /// Its clone in the move's `backups/`, when something was there.
    pub backup: Option<PathBuf>,
    /// The plan made the folder (nothing was there, nothing of its own is
    /// kept): Undo removes it only when it is empty.
    pub made: bool,
}

/// A journal line, `line` with `detail`'s fields added where it has none
/// of its own (its event and time always stay).
fn with_detail(mut line: serde_json::Value, detail: serde_json::Value) -> serde_json::Value {
    if let (Some(fields), serde_json::Value::Object(detail)) = (line.as_object_mut(), detail) {
        for (key, value) in detail {
            fields.entry(key).or_insert(value);
        }
    }
    line
}

/// AJ-E2329: a line a move adds to a history, as bytes: the line and its
/// line end.
fn line_bytes(line: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(line.len() + 1);
    bytes.extend_from_slice(line.as_bytes());
    bytes.push(b'\n');
    bytes
}

/// AJ-E2329: adds `bytes` to the end of the history at `path`, which is
/// `size` bytes long and ends a line (a history whose last line is cut
/// short is left as it is), then syncs it.
fn append_line(path: &Path, size: u64, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::{Read as _, Seek as _};
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .open(path)?;
    if file.metadata()?.len() != size {
        return Err(std::io::Error::other("it changed since the backup"));
    }
    if size > 0 {
        let mut last = [0_u8; 1];
        file.seek(std::io::SeekFrom::Start(size - 1))?;
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            return Err(std::io::Error::other("its last line is cut short"));
        }
    }
    file.write_all(bytes)?;
    file.sync_all()
}

/// Now, epoch ms (the journal's timeline).
fn wall_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

/// The move's record of itself, rewritten whole at every phase.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    /// [`FORMAT`].
    pub format: String,
    /// [`VERSION`].
    pub version: u32,
    /// The move's id (its folder's name).
    pub id: String,
    /// The tool's id.
    pub tool: String,
    /// When it was planned (epoch ms).
    pub created_ms: i64,
    /// The request the adapter planned.
    pub request: MoveRequest,
    /// The plan (made again after the apps quit).
    pub plan: MovePlan,
    /// Where it is.
    pub phase: Phase,
    /// Every path a step touches, as it was.
    pub entries: Vec<Entry>,
    /// The move this one moves back or on (a switch again), when any.
    pub previous: Option<String>,
    /// Why it stopped, when it did.
    pub problem: Option<String>,
    /// The caller's own names for what it stopped and starts again (app
    /// profiles), so Undo and recovery stop the same ones.
    #[serde(default)]
    pub places: Vec<String>,
    /// The caller's ids of the accounts on both sides (their sessions must
    /// be quiet before the move or its Undo touches their folders).
    #[serde(default)]
    pub accounts: Vec<String>,
    /// Where Undo keeps what was there (its folder in `preserved/`).
    #[serde(default)]
    pub preserved: Option<String>,
}

/// The caller's word that the writers of both sides are stopped and stay
/// stopped while the value lives (the two app profiles quit, checked by
/// process and start time; AI Juggler's own sessions of both accounts
/// stopped). Made only by the caller that stopped them.
pub struct Stopped {
    _private: (),
}

impl Stopped {
    /// The writers are stopped: the caller checked it.
    #[must_use]
    pub fn checked() -> Self {
        Self { _private: () }
    }
}

/// A lock on the folders a move touches, held while the move runs, shared
/// by every AI Juggler on this Mac (the Dev build and the installed one
/// keep different data folders, so the lock is in the user's own temporary
/// folder, named by the folders it guards in their one real spelling:
/// AJ-E2315, a link, `..` or a trailing slash never makes a second lock on
/// one folder).
pub struct Lock {
    _files: Vec<std::fs::File>,
}

impl Lock {
    /// Takes the lock on every one of `roots`, or none.
    ///
    /// # Errors
    ///
    /// Another move holds one of them.
    pub fn take(roots: &[PathBuf]) -> Result<Self, MoveError> {
        Self::take_in(&std::env::temp_dir(), roots)
    }

    /// [`Self::take`] with the lock files in `dir` (AJ-E2320: the move
    /// area every AI Juggler on this Mac shares).
    ///
    /// # Errors
    ///
    /// Another move holds one of them; `dir` can't be made.
    pub fn take_in(dir: &Path, roots: &[PathBuf]) -> Result<Self, MoveError> {
        std::fs::create_dir_all(dir).map_err(io("make the locks' folder"))?;
        let mut files = Vec::new();
        let mut roots: Vec<PathBuf> = roots
            .iter()
            .map(|root| juggler_platform::real_path::canonical(root))
            .collect();
        roots.sort();
        roots.dedup();
        for root in roots {
            let digest =
                juggler_adapter::handover::sha256_reader(root.to_string_lossy().as_bytes(), None)
                    .map_err(io("name the lock"))?
                    .0;
            let path = dir.join(format!("ai-juggler-move-{}.lock", &digest[..16]));
            let file = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)
                .map_err(io("open the lock"))?;
            if file.try_lock().is_err() {
                return Err(MoveError::Refused(
                    "another move of these accounts is running; wait for it to finish".into(),
                ));
            }
            files.push(file);
        }
        Ok(Self { _files: files })
    }
}

/// What the checks found.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// Every check, in words.
    pub checks: Vec<MoveCheck>,
    /// Lines the app added to moved histories after it started, by kind.
    pub added: AddedLines,
}

impl Report {
    /// Whether every check holds.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }

    /// The checks that failed, in words.
    #[must_use]
    pub fn failures(&self) -> Vec<String> {
        self.checks
            .iter()
            .filter(|c| !c.pass)
            .map(|c| c.what.clone())
            .collect()
    }

    fn check(&mut self, what: impl Into<String>, pass: bool) {
        self.checks.push(MoveCheck {
            what: what.into(),
            pass,
        });
    }
}

/// What the app added to moved histories after it started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AddedLines {
    /// Its own bookkeeping.
    pub bookkeeping: usize,
    /// Notices it wrote into a history only (not turns).
    pub notices: usize,
    /// Turns (someone typed, or the model answered).
    pub turns: usize,
    /// Lines of a shape the adapter doesn't know.
    pub unknown: usize,
}

/// What [`Transaction::recover`] found of an interrupted move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recovery {
    /// Nothing to recover: the move is planned, done or undone.
    Settled(Phase),
    /// Interrupted while applying: steps before `next` are done; it can go
    /// on from `next` or be undone.
    Applying {
        /// The first step not done.
        next: usize,
    },
    /// Interrupted while being undone: undo again (it is safe to repeat).
    Undoing,
    /// A step's state can't be told from the disk: a person decides (the
    /// journal and both sides are kept as they are).
    Unclear(String),
}

/// A move.
pub struct Transaction {
    dir: PathBuf,
    /// Its manifest.
    pub manifest: Manifest,
}

/// Checks a plan against the engine's rules before anything starts: every
/// step inside the plan's roots, the move's own folder on the same disk
/// as everything it puts aside or backs up, clones there, and room.
/// Returns the refusals with the plan's own, each saying whether the user
/// can clear it (empty: it may start).
#[must_use]
pub fn preflight(plan: &MovePlan, moves_dir: &Path) -> Vec<Refusal> {
    let mut out = plan.refusals.clone();
    if plan.steps.is_empty() && out.is_empty() {
        out.push(Refusal::setup("there is nothing to move"));
    }
    for step in &plan.steps {
        for path in step.paths() {
            if !juggler_adapter::moving::contained(path, &plan.roots) {
                out.push(Refusal::setup(format!(
                    "a step would touch {}, outside both accounts' folders",
                    path.display()
                )));
            }
        }
    }
    let device = transfer::device_of(moves_dir).ok();
    for step in &plan.steps {
        for path in step.paths() {
            if transfer::device_of(path).ok() != device {
                out.push(Refusal::setup(
                    "AI Juggler's data folder is on another disk than the accounts' folders, so it can't keep clone backups of them",
                ));
                break;
            }
        }
    }
    if !transfer::clones_supported(moves_dir).unwrap_or(false) {
        out.push(Refusal::setup(
            "the disk can't make clone backups (it needs a file system that makes clones)",
        ));
    }
    let existing = moves_dir
        .ancestors()
        .find(|dir| dir.is_dir())
        .unwrap_or(moves_dir);
    let room = juggler_platform::room::free_space(existing).unwrap_or(0);
    if room < room_needed(plan) {
        out.push(Refusal::user_can_clear(
            "the disk is nearly full; Move becomes available once there's more room",
        ));
    }
    out.sort_by(|a, b| a.words.cmp(&b.words));
    out.dedup();
    out
}

/// Room for every folder entry a move or its Undo makes (a clone's
/// metadata, a held name, a preserved folder).
const ENTRY_ROOM: u64 = 64 * 1024;

/// AJ-E2321 (A6.1): the room a move needs on the disk, Undo's included,
/// so a full disk never leaves a move that can't be undone: the records it
/// writes, written once more by Undo's restore of each, an entry's
/// metadata for every path a step touches (twice: the move's and Undo's
/// preserved copy), and `ROOM_MARGIN` for what runs beside it.
#[must_use]
pub fn room_needed(plan: &MovePlan) -> u64 {
    let writes: u64 = plan
        .steps
        .iter()
        .map(|step| match step {
            MoveStep::WriteRecord { value, .. } | MoveStep::WriteAppFile { value, .. } => {
                value.to_string().len() as u64
            }
            MoveStep::AppendLine { line, .. } => line.len() as u64 + 1,
            _ => 0,
        })
        .sum();
    let paths: u64 = plan
        .steps
        .iter()
        .map(|step| step.paths().len() as u64)
        .sum();
    writes
        .saturating_mul(2)
        .saturating_add(paths.saturating_mul(2 * ENTRY_ROOM))
        .saturating_add(ROOM_MARGIN)
}

/// Lets go of the backups of every undone move under `moves_dir` (at
/// start: moves refused or undone before 0.4.9 kept them). A move in any
/// other phase keeps its own. Returns how many moves' backups went.
#[must_use]
pub fn sweep_undone(moves_dir: &Path) -> usize {
    Transaction::all(moves_dir)
        .into_iter()
        .filter(|txn| txn.manifest.phase == Phase::Undone)
        .filter_map(|mut txn| txn.drop_backups().ok())
        .filter(|went| *went)
        .count()
}

/// Refusals as one line of words (an error's).
#[must_use]
pub fn words(refusals: &[Refusal]) -> String {
    refusals
        .iter()
        .map(|refusal| refusal.words.as_str())
        .collect::<Vec<_>>()
        .join("; ")
}

impl Transaction {
    /// Starts a move of `plan` in a new folder under `moves_dir`. Nothing
    /// outside that folder is touched.
    ///
    /// # Errors
    ///
    /// [`preflight`]'s refusals; the folder can't be written.
    pub fn begin(
        moves_dir: &Path,
        id: &str,
        tool: &str,
        request: MoveRequest,
        plan: MovePlan,
        previous: Option<String>,
        now_ms: i64,
    ) -> Result<Self, MoveError> {
        let refusals = preflight(&plan, moves_dir);
        if !refusals.is_empty() {
            return Err(MoveError::Refused(words(&refusals)));
        }
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(MoveError::Refused(
                "a move's id is letters, digits and dashes".into(),
            ));
        }
        std::fs::create_dir_all(moves_dir).map_err(io("make the moves folder"))?;
        let dir = moves_dir.join(id);
        juggler_platform::private_fs::create_private_dir(&dir)
            .map_err(io("make the move's folder"))?;
        for sub in ["backups", "holding", "preserved"] {
            std::fs::create_dir(dir.join(sub)).map_err(io("make the move's folder"))?;
        }
        let manifest = Manifest {
            format: FORMAT.into(),
            version: VERSION,
            id: id.into(),
            tool: tool.into(),
            created_ms: now_ms,
            request,
            plan,
            phase: Phase::Planned,
            entries: Vec::new(),
            previous,
            problem: None,
            places: Vec::new(),
            accounts: Vec::new(),
            preserved: None,
        };
        let txn = Self { dir, manifest };
        txn.save()?;
        txn.log(
            &serde_json::json!({"event": "phase", "phase": Phase::Planned, "at_ms": wall_ms()}),
        )?;
        Ok(txn)
    }

    /// Opens the move in `dir`.
    ///
    /// # Errors
    ///
    /// No manifest there, or one of another format.
    pub fn open(dir: &Path) -> Result<Self, MoveError> {
        let bytes = std::fs::read(dir.join(MANIFEST)).map_err(io("read the move's manifest"))?;
        let manifest: Manifest = serde_json::from_slice(&bytes)
            .map_err(|e| MoveError::Refused(format!("the move's manifest can't be read: {e}")))?;
        if manifest.format != FORMAT || manifest.version > VERSION {
            return Err(MoveError::Refused(
                "the move was made by a newer AI Juggler; open it there".into(),
            ));
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            manifest,
        })
    }

    /// Every move under `moves_dir`, oldest first.
    #[must_use]
    pub fn all(moves_dir: &Path) -> Vec<Self> {
        let mut out: Vec<Self> = std::fs::read_dir(moves_dir)
            .map(|entries| {
                entries
                    .flatten()
                    .filter_map(|entry| Self::open(&entry.path()).ok())
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by_key(|txn| txn.manifest.created_ms);
        out
    }

    /// The move's folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn save(&self) -> Result<(), MoveError> {
        let bytes = serde_json::to_vec_pretty(&self.manifest)
            .map_err(|e| MoveError::Refused(format!("the manifest can't be written: {e}")))?;
        transfer::write_atomic(&self.dir.join(MANIFEST), &bytes).map_err(io("write the manifest"))
    }

    fn log(&self, line: &serde_json::Value) -> Result<(), MoveError> {
        let mut file = juggler_platform::private_fs::append_private(&self.dir.join(JOURNAL))
            .map_err(io("open the journal"))?;
        let mut text = line.to_string();
        text.push('\n');
        file.write_all(text.as_bytes())
            .map_err(io("write the journal"))?;
        file.sync_all().map_err(io("sync the journal"))
    }

    fn set_phase(&mut self, phase: Phase) -> Result<(), MoveError> {
        self.manifest.phase = phase;
        self.save()?;
        self.log(&serde_json::json!({"event": "phase", "phase": phase, "at_ms": wall_ms()}))
    }

    /// AJ-E2322 (the review's B7): one phase of the caller's in the
    /// journal's timeline: when it ended (epoch ms), how long it took (ms),
    /// and `detail` (each wait's set, by program, reason and evidence, and
    /// what remained). Never a path: Copy details carries it.
    ///
    /// # Errors
    ///
    /// The journal can't be written.
    pub fn timeline(
        &self,
        phase: &str,
        took_ms: u64,
        detail: serde_json::Value,
    ) -> Result<(), MoveError> {
        let line = serde_json::json!({
            "event": "timeline",
            "phase": phase,
            "at_ms": wall_ms(),
            "took_ms": took_ms,
        });
        self.log(&with_detail(line, detail))
    }

    /// 0.5.1 F92: a caller's note in the journal: `event` with `detail`'s
    /// fields (which Apps it is about to quit, what a repair was for, what
    /// startup recovery did). Appended and synced like every line, so it
    /// survives the crash it is written for. Never a path.
    ///
    /// # Errors
    ///
    /// The journal can't be written.
    pub fn note(&self, event: &str, detail: serde_json::Value) -> Result<(), MoveError> {
        let line = serde_json::json!({ "event": event, "at_ms": wall_ms() });
        self.log(&with_detail(line, detail))
    }

    /// 0.5.1 F92: the caller's notes named `event`, oldest first.
    #[must_use]
    pub fn notes(&self, event: &str) -> Vec<serde_json::Value> {
        self.journal()
            .into_iter()
            .filter(|line| line["event"] == event)
            .collect()
    }

    /// Remembers the caller's names for what it stops and starts again.
    ///
    /// # Errors
    ///
    /// The manifest can't be written.
    pub fn remember_places(
        &mut self,
        places: Vec<String>,
        accounts: Vec<String>,
    ) -> Result<(), MoveError> {
        self.manifest.places = places;
        self.manifest.accounts = accounts;
        self.save()
    }

    /// Whether this move and `other` touch any path in common (one inside
    /// the other counts).
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        let mine: Vec<&Path> = self.touched();
        other.touched().iter().any(|theirs| {
            mine.iter()
                .any(|path| path.starts_with(theirs) || theirs.starts_with(path))
        })
    }

    /// Every path the plan's steps touch.
    #[must_use]
    pub fn touched(&self) -> Vec<&Path> {
        self.manifest
            .plan
            .steps
            .iter()
            .flat_map(MoveStep::paths)
            .collect()
    }

    /// Records why the move stopped.
    ///
    /// # Errors
    ///
    /// The manifest can't be written.
    pub fn stop_with(&mut self, problem: &str) -> Result<(), MoveError> {
        self.manifest.problem = Some(problem.to_owned());
        self.save()
    }

    /// Puts in a newer plan of the same shape (made again after the apps
    /// quit: they write their records when they quit). A plan of another
    /// shape refuses: the family or its files changed, so the user sees
    /// the move again before it happens.
    ///
    /// # Errors
    ///
    /// The shape changed, or the move is past planning.
    pub fn replan(&mut self, plan: MovePlan) -> Result<(), MoveError> {
        if self.manifest.phase != Phase::Planned {
            return Err(MoveError::Refused("the move is past planning".into()));
        }
        if plan.shape() != self.manifest.plan.shape() || !plan.can_move() {
            return Err(MoveError::Refused(
                "the conversation's family or files changed while the apps quit; nothing was moved, check the move again".into(),
            ));
        }
        self.manifest.plan = plan;
        self.save()
    }

    /// Clones what is at every path the plan touches into `backups/`
    /// (each unchanged by identity, size and time of last write across its
    /// clone) and reads the baseline from the clones. Nothing outside the
    /// move's folder changes.
    ///
    /// # Errors
    ///
    /// A path can't be read, a clone fails, or a file changed while it was
    /// cloned.
    pub fn back_up(&mut self, stopped: &Stopped) -> Result<(), MoveError> {
        self.back_up_with(stopped, &mut |_, _| {}, &mut || {})
    }

    /// [`Self::back_up`] for a move someone waits on (0.4.9): `progress`
    /// is told the bytes read so far of all it reads (each file once: its
    /// clone's bytes, AJ-E2324), and a file that changed while it
    /// was read (a writer finishing as its app closed) lets that try's
    /// clones go, waits on `settle`, and is backed up once more. The
    /// journal says so each time; a second change refuses
    /// ([`MoveError::Changed`]).
    ///
    /// # Errors
    ///
    /// A path can't be read, a clone fails, or a file changed twice.
    pub fn back_up_with(
        &mut self,
        stopped: &Stopped,
        progress: &mut dyn FnMut(u64, u64),
        settle: &mut dyn FnMut(),
    ) -> Result<(), MoveError> {
        self.back_up_retrying(stopped, &mut |_| {}, progress, settle)
    }

    /// [`Self::back_up_with`], calling `between` with each path after its
    /// baseline is read and before it is cloned (the tests' writer).
    fn back_up_retrying(
        &mut self,
        _stopped: &Stopped,
        between: &mut dyn FnMut(&Path),
        progress: &mut dyn FnMut(u64, u64),
        settle: &mut dyn FnMut(),
    ) -> Result<(), MoveError> {
        if self.manifest.phase != Phase::Planned {
            return Err(MoveError::Refused("the move is backed up already".into()));
        }
        let mut tries = 0;
        loop {
            tries += 1;
            let result = self.back_up_once(between, progress);
            if result.is_err() {
                // Nothing of a failed try is a backup: its clones go, so the
                // next try (or the move's undo) starts clean.
                let backups = self.dir.join("backups");
                let _ = std::fs::remove_dir_all(&backups);
                std::fs::create_dir(&backups).map_err(io("empty the move's backups"))?;
            }
            match result {
                Err(MoveError::Changed(path)) => {
                    self.log(
                        &serde_json::json!({"event": "backup_changed", "path": path, "try": tries}),
                    )?;
                    if tries >= BACKUP_TRIES {
                        return Err(MoveError::Changed(path));
                    }
                    settle();
                }
                other => return other,
            }
        }
    }

    fn back_up_once(
        &mut self,
        between: &mut dyn FnMut(&Path),
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<(), MoveError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut paths = Vec::new();
        for step in &self.manifest.plan.steps {
            let made = matches!(step, MoveStep::MakeDir { .. });
            let touched: Vec<&Path> = match step {
                MoveStep::Clone { to, .. } => vec![to],
                other => other.paths(),
            };
            for path in touched {
                if seen.insert(path.to_path_buf()) {
                    paths.push((path.to_path_buf(), made));
                }
            }
        }
        // AJ-E2324 (the review's C3): clone first, then hash the clone
        // once; each file is read once here.
        let all: Vec<PathBuf> = paths.iter().map(|(path, _)| path.clone()).collect();
        let total = state::marks(&all)
            .values()
            .map(|(size, _)| size)
            .sum::<u64>();
        let mut done = 0_u64;
        let mut tick = |read: u64| {
            done += read;
            progress(done.min(total), total);
        };
        let mut entries = Vec::new();
        for (index, (path, made)) in paths.into_iter().enumerate() {
            // What it is on disk (identity, size, time of last write),
            // before and after its clone: equal, nothing wrote it meanwhile.
            let stamped = state::stamps(&path);
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                entries.push(Entry {
                    made,
                    path,
                    before: State::Absent,
                    backup: None,
                });
                continue;
            };
            between(&path);
            let name = PathBuf::from(format!("{index:05}"));
            let to = self.dir.join("backups").join(&name);
            if meta.is_dir() {
                transfer::clone_tree(&path, &to)
            } else {
                transfer::clone_file(&path, &to)
            }
            .map_err(io(format!("back up {}", path.display())))?;
            if state::stamps(&path) != stamped {
                return Err(MoveError::Changed(path));
            }
            let before = state::read_clone_with(&path, &to, &mut tick)
                .map_err(io(format!("read {}", path.display())))?;
            entries.push(Entry {
                made: false,
                path,
                before,
                backup: Some(name),
            });
        }
        self.manifest.entries = entries;
        self.set_phase(Phase::BackedUp)
    }

    /// Lets go of an undone move's backups (0.4.9): nothing is left to
    /// restore from them (the baseline is back, or nothing was moved).
    /// What Undo kept aside (`preserved/`) and the journal stay. Returns
    /// whether anything went (`false`: none were left).
    ///
    /// # Errors
    ///
    /// The move isn't undone (Undo may still need them), or they can't be
    /// removed.
    pub fn drop_backups(&mut self) -> Result<bool, MoveError> {
        if self.manifest.phase != Phase::Undone {
            return Err(MoveError::Refused(
                "only an undone move's backups are let go".into(),
            ));
        }
        let backups = self.dir.join("backups");
        let any = std::fs::read_dir(&backups).is_ok_and(|mut entries| entries.next().is_some());
        if !any {
            return Ok(false);
        }
        let bytes: u64 = state::marks(std::slice::from_ref(&backups))
            .values()
            .map(|(size, _)| size)
            .sum();
        std::fs::remove_dir_all(&backups).map_err(io("let the move's backups go"))?;
        std::fs::create_dir(&backups).map_err(io("let the move's backups go"))?;
        self.log(&serde_json::json!({"event": "backups_dropped", "bytes": bytes}))?;
        Ok(true)
    }

    /// AJ-E2321: lets a move that never changed a file go (left planned
    /// or backed up by a crash): undone without touching a path (a file
    /// an app changed since is the app's, never put aside), its backups
    /// let go.
    ///
    /// # Errors
    ///
    /// The move got further (Undo restores it), or the manifest can't be
    /// written.
    pub fn abandon(&mut self) -> Result<(), MoveError> {
        if self.manifest.phase > Phase::BackedUp {
            return Err(MoveError::Refused(
                "the move changed files already; Undo puts them back".into(),
            ));
        }
        self.log(&serde_json::json!({"event": "abandoned", "phase": self.manifest.phase}))?;
        self.set_phase(Phase::Undone)?;
        self.drop_backups().map(|_| ())
    }

    /// AJ-E2321 (A6.4): lets a committed move's backups go, when the
    /// retention policy (AJ-E2325, the one place that decides) says so:
    /// its Undo goes with them.
    /// Returns whether anything went.
    ///
    /// # Errors
    ///
    /// The move isn't committed, or they can't be removed.
    pub fn retire(&mut self) -> Result<bool, MoveError> {
        if self.manifest.phase != Phase::Committed {
            return Err(MoveError::Refused(
                "only a committed move's backups retire".into(),
            ));
        }
        let backups = self.dir.join("backups");
        if !std::fs::read_dir(&backups).is_ok_and(|mut entries| entries.next().is_some()) {
            return Ok(false);
        }
        std::fs::remove_dir_all(&backups).map_err(io("let the move's backups go"))?;
        std::fs::create_dir(&backups).map_err(io("let the move's backups go"))?;
        self.log(&serde_json::json!({"event": "backups_retired"}))?;
        Ok(true)
    }

    /// Whether Undo still has what it restores from: every backup the
    /// move made is there (a retired move's are gone).
    #[must_use]
    pub fn backups_kept(&self) -> bool {
        let backups = self.dir.join("backups");
        self.manifest
            .entries
            .iter()
            .filter_map(|entry| entry.backup.as_ref())
            .all(|name| std::fs::symlink_metadata(backups.join(name)).is_ok())
    }

    /// AJ-E2325: whether the move ever began changing files (its journal
    /// reached applying). An undone move that never did was a refused
    /// attempt: nothing to undo, nothing kept aside.
    #[must_use]
    pub fn ever_applied(&self) -> bool {
        self.journal()
            .iter()
            .any(|line| line["event"] == "phase" && line["phase"] == "applying")
    }

    /// AJ-E2321: the journal, line by line (a torn last line left out),
    /// for the move's timeline in Copy details.
    #[must_use]
    pub fn journal(&self) -> Vec<serde_json::Value> {
        std::fs::read_to_string(self.dir.join(JOURNAL))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    fn before(&self, path: &Path) -> Option<&State> {
        self.manifest
            .entries
            .iter()
            .find(|e| e.path == path)
            .map(|e| &e.before)
    }

    fn holding(&self, index: usize) -> PathBuf {
        self.dir.join("holding").join(format!("{index:05}"))
    }

    /// AJ-E2329: the file a history at `to` was before the move (the
    /// backup of the rename that put it there).
    fn moved_file(&self, to: &Path) -> Option<&state::FileState> {
        self.manifest.plan.steps.iter().find_map(|step| match step {
            MoveStep::Rename { from, to: at, .. } if at == to => match self.before(from) {
                Some(State::File(file)) => Some(file),
                _ => None,
            },
            _ => None,
        })
    }

    /// AJ-E2329: the bytes the plan adds to the end of the history at
    /// `to` (its line and line end), when it adds any.
    fn added_to(&self, to: &Path) -> Option<Vec<u8>> {
        self.manifest.plan.steps.iter().find_map(|step| match step {
            MoveStep::AppendLine { path, line } if path == to => Some(line_bytes(line)),
            _ => None,
        })
    }

    /// Applies the plan's steps from step `from` on (0 for a new move; a
    /// recovered move goes on where it stopped), journaling each.
    ///
    /// # Errors
    ///
    /// A step's precondition doesn't hold, or the step fails: the move
    /// stops there, and the journal says so.
    pub fn apply(&mut self, _stopped: &Stopped, from: usize) -> Result<(), MoveError> {
        match self.manifest.phase {
            Phase::BackedUp if from == 0 => {}
            Phase::Applying => {}
            _ => {
                return Err(MoveError::Refused(
                    "the move isn't ready to apply (it ran already, or isn't backed up)".into(),
                ));
            }
        }
        self.set_phase(Phase::Applying)?;
        let steps = self.manifest.plan.steps.clone();
        for (index, step) in steps.iter().enumerate().skip(from) {
            self.log(&serde_json::json!({"event": "intent", "step": index}))?;
            self.step(index, step)?;
            self.log(&serde_json::json!({"event": "done", "step": index}))?;
        }
        self.set_phase(Phase::Applied)
    }

    fn step(&self, index: usize, step: &MoveStep) -> Result<(), MoveError> {
        let fail = |what: &str, path: &Path| format!("{what} {}", path.display());
        match step {
            MoveStep::MakeDir { path } => {
                std::fs::create_dir(path).map_err(io(fail("make", path)))?;
                if let Some(parent) = path.parent() {
                    transfer::sync_dir(parent).map_err(io(fail("sync", parent)))?;
                }
            }
            MoveStep::Rename { from, to, .. } => {
                let expected = self.before(from).and_then(State::id);
                if transfer::file_id(from).ok() != expected {
                    return Err(MoveError::Refused(format!(
                        "{} changed since the backup, so the move stopped there",
                        from.display()
                    )));
                }
                transfer::rename_on_device(from, to).map_err(io(fail("move", from)))?;
                for dir in [from.parent(), to.parent()].into_iter().flatten() {
                    transfer::sync_dir(dir).map_err(io(fail("sync", dir)))?;
                }
            }
            MoveStep::Hold { path, .. } => {
                let expected = self.before(path).and_then(State::id);
                if expected.is_none() || transfer::file_id(path).ok() != expected {
                    return Err(MoveError::Refused(format!(
                        "{} changed since the backup, so the move stopped there",
                        path.display()
                    )));
                }
                let held = self.holding(index);
                transfer::rename_on_device(path, &held).map_err(io(fail("put aside", path)))?;
                if let Some(parent) = path.parent() {
                    transfer::sync_dir(parent).map_err(io(fail("sync", parent)))?;
                }
            }
            MoveStep::WriteRecord { path, value } | MoveStep::WriteAppFile { path, value } => {
                // What must be there now: nothing, when an earlier step put
                // it aside; else exactly what the backup has.
                let held_before = self.manifest.plan.steps[..index]
                    .iter()
                    .any(|s| matches!(s, MoveStep::Hold { path: held, .. } if held == path));
                let expected = if held_before {
                    State::Absent
                } else {
                    self.before(path).cloned().unwrap_or(State::Absent)
                };
                if !state::same_bytes(path, &expected) {
                    return Err(MoveError::Refused(format!(
                        "{} changed since the backup, so the move stopped there",
                        path.display()
                    )));
                }
                let bytes = serde_json::to_vec(value)
                    .map_err(|e| MoveError::Refused(format!("a record can't be written: {e}")))?;
                transfer::write_atomic(path, &bytes).map_err(io(fail("write", path)))?;
            }
            MoveStep::Clone { from, to } => {
                let meta = std::fs::symlink_metadata(from).map_err(io(fail("read", from)))?;
                if meta.is_dir() {
                    transfer::clone_tree(from, to)
                } else {
                    transfer::clone_file(from, to)
                }
                .map_err(io(fail("clone", from)))?;
            }
            MoveStep::AppendLine { path, line } => {
                // The moved history, exactly as it was backed up: the same
                // file, its size and its time of last write.
                let Some(was) = self.moved_file(path).cloned() else {
                    return Err(MoveError::Refused(format!(
                        "{} isn't a history this move put there",
                        path.display()
                    )));
                };
                if !state::unchanged(path, &State::File(was.clone())) {
                    return Err(MoveError::Refused(format!(
                        "{} changed since the backup, so the move stopped there",
                        path.display()
                    )));
                }
                append_line(path, was.size, &line_bytes(line)).map_err(io(fail("add to", path)))?;
            }
        }
        Ok(())
    }

    /// The checks before the apps start again: every moved file is the
    /// same file with the same bytes where the plan put it, every put-aside
    /// thing is in the holding place, every record holds what the plan
    /// wrote, and `adapter`'s own checks pass. A passing report moves the
    /// phase to [`Phase::Verified`].
    ///
    /// # Errors
    ///
    /// The manifest can't be written.
    pub fn verify_cold(&mut self, adapter: Vec<MoveCheck>) -> Result<Report, MoveError> {
        let mut report = Report::default();
        for (index, step) in self.manifest.plan.steps.iter().enumerate() {
            match step {
                MoveStep::MakeDir { path } => {
                    report.check(format!("{} is a folder", path.display()), path.is_dir());
                }
                MoveStep::Rename { from, to, .. } => {
                    let before = self.before(from).cloned().unwrap_or(State::Absent);
                    let same_file = transfer::file_id(to).ok() == before.id();
                    report.check(
                        format!("{} arrived as the same file", to.display()),
                        same_file,
                    );
                    // AJ-E2324: by identity, size and time of last write
                    // (a rename keeps all three), not a third read.
                    // AJ-E2329: a history the plan adds a line to has
                    // exactly that line after its bytes (only the line is
                    // read).
                    let kept = match (&before, self.added_to(to)) {
                        (State::File(was), Some(added)) => state::grew_by(to, was, &added),
                        _ => state::unchanged(to, &before),
                    };
                    report.check(format!("{} has every byte it had", to.display()), kept);
                    report.check(
                        format!("{} left its old place", from.display()),
                        std::fs::symlink_metadata(from).is_err(),
                    );
                }
                MoveStep::Hold { path, .. } => {
                    let before = self.before(path).cloned().unwrap_or(State::Absent);
                    report.check(
                        format!("{} is kept aside", path.display()),
                        transfer::file_id(&self.holding(index)).ok() == before.id(),
                    );
                }
                MoveStep::WriteRecord { path, value } | MoveStep::WriteAppFile { path, value } => {
                    let written = std::fs::read(path)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
                    let what = if matches!(step, MoveStep::WriteRecord { .. }) {
                        "the moved record"
                    } else {
                        "what the move wrote"
                    };
                    report.check(
                        format!("{} holds {what}", path.display()),
                        written.as_ref() == Some(value),
                    );
                }
                MoveStep::Clone { from, to } => {
                    let source = state::read(from).unwrap_or(State::Absent);
                    report.check(
                        format!("{} is a whole copy", to.display()),
                        source.present() && state::same_bytes(to, &source),
                    );
                }
                MoveStep::AppendLine { path, line } => {
                    let added = self
                        .moved_file(path)
                        .is_some_and(|was| state::grew_by(path, was, &line_bytes(line)));
                    report.check(
                        format!("{} ends with the one line the move added", path.display()),
                        added,
                    );
                }
            }
        }
        report.checks.extend(adapter);
        if report.passed() {
            self.set_phase(Phase::Verified)?;
        }
        Ok(report)
    }

    /// The checks after the apps started again: every moved history still
    /// starts with every byte it had (the app may add to its end), every
    /// other moved file is unchanged up to its length, and what was added
    /// is sorted by `appended`. A turn added is reported, never taken as
    /// the move's (the move writes none). `adapter`'s checks (its records
    /// again: an app rewrites them when it starts) are added. A passing
    /// report commits the move.
    ///
    /// # Errors
    ///
    /// The manifest can't be written.
    pub fn verify_opened(
        &mut self,
        appended: &dyn Fn(&[u8]) -> Appended,
        adapter: Vec<MoveCheck>,
    ) -> Result<Report, MoveError> {
        let mut report = Report::default();
        for step in &self.manifest.plan.steps {
            let MoveStep::Rename { from, to, history } = step else {
                continue;
            };
            let before = self.before(from).cloned().unwrap_or(State::Absent);
            let files: Vec<(PathBuf, state::FileState)> = match before {
                State::File(file) => vec![(to.clone(), file)],
                State::Dir(dir) => dir
                    .files
                    .into_iter()
                    .map(|(rel, f)| (to.join(rel), f))
                    .collect(),
                State::Absent => Vec::new(),
            };
            let ours = self.added_to(to);
            for (path, file) in files {
                let mut added = state::starts_with(&path, &file);
                report.check(
                    format!("{} still starts with every byte it had", path.display()),
                    added.is_some(),
                );
                // AJ-E2329: the line the move added comes first; what the
                // app added after it is sorted below.
                if let (Some(ours), Some(after)) = (ours.as_deref().filter(|_| path == *to), &added)
                {
                    let kept = after.starts_with(ours);
                    report.check(
                        format!("{} still has the line the move added", path.display()),
                        kept,
                    );
                    added = kept.then(|| after[ours.len()..].to_vec());
                }
                if *history && let Some(added) = added {
                    for line in added.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
                        match appended(line) {
                            Appended::Bookkeeping => report.added.bookkeeping += 1,
                            Appended::SystemNotice => report.added.notices += 1,
                            Appended::Turn => report.added.turns += 1,
                            Appended::Unknown => report.added.unknown += 1,
                        }
                    }
                }
            }
        }
        report.checks.extend(adapter);
        if report.passed() && self.manifest.phase == Phase::Verified {
            self.set_phase(Phase::Committed)?;
        }
        Ok(report)
    }

    /// Reads back a move that stopped part way (AI Juggler quit or the
    /// Mac stopped): what the journal and the disk say together. Reads
    /// only: it changes nothing, so listing moves is always safe.
    ///
    /// # Errors
    ///
    /// The journal can't be read.
    pub fn recover(&self) -> Result<Recovery, MoveError> {
        match self.manifest.phase {
            Phase::Applying => {}
            Phase::Undoing => return Ok(Recovery::Undoing),
            phase => return Ok(Recovery::Settled(phase)),
        }
        let text =
            std::fs::read_to_string(self.dir.join(JOURNAL)).map_err(io("read the journal"))?;
        let mut done = std::collections::BTreeSet::new();
        let mut intent: Option<usize> = None;
        for line in text.lines() {
            // A torn last line is a write that never finished: ignored.
            let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let step = value
                .get("step")
                .and_then(serde_json::Value::as_u64)
                .and_then(|s| usize::try_from(s).ok());
            match (value.get("event").and_then(serde_json::Value::as_str), step) {
                (Some("intent"), Some(step)) => intent = Some(step),
                (Some("done"), Some(step)) => {
                    done.insert(step);
                    intent = None;
                }
                _ => {}
            }
        }
        let next = (0..self.manifest.plan.steps.len())
            .find(|step| !done.contains(step))
            .unwrap_or(self.manifest.plan.steps.len());
        let Some(open) = intent.filter(|step| !done.contains(step)) else {
            return Ok(Recovery::Applying { next });
        };
        // A step that started and may not have finished: the disk says.
        let step = &self.manifest.plan.steps[open];
        let happened = match step {
            MoveStep::MakeDir { path } => Some(path.is_dir()),
            MoveStep::Rename { from, to, .. } => self.renamed(from, to),
            MoveStep::Hold { path, .. } => self.renamed(path, &self.holding(open)),
            MoveStep::WriteRecord { path, value } | MoveStep::WriteAppFile { path, value } => {
                let now = std::fs::read(path)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
                // The write is atomic (a whole new file renamed over it):
                // it happened, or it didn't.
                Some(now.as_ref() == Some(value))
            }
            // A clone that started may be whole or half made: nothing
            // there means it didn't happen; anything there is left as it
            // is for a person or Undo (which keeps it aside), never removed
            // by reading.
            MoveStep::Clone { to, .. } => std::fs::symlink_metadata(to).is_err().then_some(false),
            // The whole line after the backed-up bytes, or nothing after
            // them; a part of it can't be told from a person's edit.
            MoveStep::AppendLine { path, line } => self.moved_file(path).and_then(|was| {
                if state::grew_by(path, was, &line_bytes(line)) {
                    Some(true)
                } else {
                    state::unchanged(path, &State::File(was.clone())).then_some(false)
                }
            }),
        };
        match happened {
            Some(true) => Ok(Recovery::Applying { next: open + 1 }),
            Some(false) => Ok(Recovery::Applying { next: open }),
            None => Ok(Recovery::Unclear(format!(
                "step {} ({}) can't be told from the disk; both sides and the journal are kept as they are",
                open + 1,
                step.paths()
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(" → ")
            ))),
        }
    }

    /// Whether the rename of `from` (as it was backed up) to `to`
    /// happened: the same file at `to` and nothing at `from`, or the
    /// other way round; `None` when the disk shows neither.
    fn renamed(&self, from: &Path, to: &Path) -> Option<bool> {
        let id = self.before(from).and_then(State::id);
        match (transfer::file_id(from).ok(), transfer::file_id(to).ok()) {
            (None, Some(at)) if Some(at) == id => Some(true),
            (Some(at), None) if Some(at) == id => Some(false),
            _ => None,
        }
    }

    /// Undoes the move: every backup checked first (one that doesn't match
    /// stops it before anything changes); what is at each touched path now
    /// (work done since included) put aside in `preserved/<at>/`, never
    /// deleted; the baseline restored from the clones; then checked. Safe
    /// to repeat after an interruption. Returns where the work done since
    /// was kept.
    ///
    /// # Errors
    ///
    /// A backup doesn't match (nothing changed), or a restore fails (the
    /// journal says how far it got; undo again).
    pub fn undo(&mut self, _stopped: &Stopped, now_ms: i64) -> Result<PathBuf, MoveError> {
        if self.manifest.phase < Phase::BackedUp {
            self.set_phase(Phase::Undone)?;
            return Ok(self.dir.join("preserved"));
        }
        if self.manifest.phase == Phase::Undone {
            return Err(MoveError::Refused("the move is undone already".into()));
        }
        for entry in &self.manifest.entries {
            if let Some(backup) = &entry.backup
                && !state::same_bytes(&self.dir.join("backups").join(backup), &entry.before)
            {
                return Err(MoveError::Refused(format!(
                    "the backup of {} doesn't match it any more, so nothing was undone",
                    entry.path.display()
                )));
            }
        }
        self.set_phase(Phase::Undoing)?;
        // One preserved folder per undo, kept across an interrupted one.
        let name = self
            .manifest
            .preserved
            .clone()
            .unwrap_or_else(|| now_ms.to_string());
        if self.manifest.preserved.is_none() {
            self.manifest.preserved = Some(name.clone());
            self.save()?;
        }
        let kept = self.dir.join("preserved").join(name);
        std::fs::create_dir_all(&kept).map_err(io("make the preserved folder"))?;
        // Put aside what is there now, deepest first; a folder the move
        // made stays when anything else is in it (new conversations of
        // the project), and is removed when it's empty.
        let mut order: Vec<(usize, &Entry)> = self.manifest.entries.iter().enumerate().collect();
        order.sort_by_key(|(_, e)| std::cmp::Reverse(e.path.components().count()));
        for (index, entry) in &order {
            if entry.made || std::fs::symlink_metadata(&entry.path).is_err() {
                continue;
            }
            if entry.before.present() && state::same_bytes(&entry.path, &entry.before) {
                continue;
            }
            let to = kept.join(format!("{index:05}"));
            self.log(&serde_json::json!({"event": "preserve", "path": entry.path, "to": to}))?;
            transfer::rename_on_device(&entry.path, &to)
                .map_err(io(format!("keep {} aside", entry.path.display())))?;
        }
        for (_, entry) in &order {
            if entry.made && entry.path.is_dir() {
                // Only an empty folder goes.
                let _ = std::fs::remove_dir(&entry.path);
            }
        }
        // Restore, parents first.
        order.reverse();
        for (_, entry) in &order {
            let Some(backup) = &entry.backup else {
                continue;
            };
            if state::same_bytes(&entry.path, &entry.before) {
                continue;
            }
            let from = self.dir.join("backups").join(backup);
            self.log(&serde_json::json!({"event": "restore", "path": entry.path}))?;
            if let Some(parent) = entry.path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(io(format!("restore {}", parent.display())))?;
            }
            match &entry.before {
                State::File(_) => transfer::clone_file(&from, &entry.path),
                State::Dir(_) => transfer::clone_tree(&from, &entry.path),
                State::Absent => Ok(()),
            }
            .map_err(io(format!("restore {}", entry.path.display())))?;
        }
        let wrong: Vec<String> = self
            .manifest
            .entries
            .iter()
            .filter(|e| !e.made && !state::same_bytes(&e.path, &e.before))
            .map(|e| e.path.display().to_string())
            .collect();
        if !wrong.is_empty() {
            let problem = format!("these weren't restored exactly: {}", wrong.join(", "));
            self.stop_with(&problem)?;
            return Err(MoveError::Refused(problem));
        }
        self.manifest.problem = None;
        self.set_phase(Phase::Undone)?;
        Ok(kept)
    }

    /// What the move left where it was on purpose (cleanup must keep each
    /// while the moved conversation names it), and what it keeps itself
    /// (backups, held branches, work kept aside by Undo).
    #[must_use]
    pub fn dependencies(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = self
            .manifest
            .plan
            .retained
            .iter()
            .map(|r| r.path.clone())
            .collect();
        out.push(self.dir.clone());
        out
    }
}

#[cfg(test)]
mod tests;
