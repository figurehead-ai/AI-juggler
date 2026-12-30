//! The AJ-E607 ingest pipeline owner (deep/09 §Q8: one pipeline task,
//! single writer per account, passive): a background pass that tails
//! every sanctioned local source into the AJ-E606 store and records
//! per-source health. Sources:
//!
//! - Claude: the managed statusline spool (Measured quota samples;
//!   wrapper re-ensured idempotently each pass) + transcript `usage`
//!   lines (Measured tokens), offset-tracked per file.
//! - Codex: rollout `token_usage_record` lines (Measured tokens).
//! - A tool that keeps its usage in a store read by time (OpenCode's
//!   `opencode.db`, `ZCode`'s `model_usage` as Computed credits): through
//!   its adapter's `usage_since`, read-only.
//! - Gemini: NO source exists at any grade (AJ-E605) — nothing to
//!   tail; the absence is a typed decision, not an omission.
//!
//! No HTTP, no Provider process control, no writes outside AI
//! Juggler's own managed dirs (test-pinned in the adapters crate).
//! Offsets + health persist in the settings KV as one JSON blob, so a
//! restart resumes exactly where the spool was consumed.
//!
//! 0.4.5 (AJ-E805): a pass runs when what it reads changed, or on its
//! slower cadences (`gate`), and writes the blob only when it changed.
//!
//! 0.5.3 (AJ-E805 R3): the blob holds an offset for every transcript on
//! the Mac (about 800 KB at 5,400 transcripts), and every pass read it
//! from storage, parsed it, wrote it out again and stored it: once a
//! second while any session worked, the pipeline's whole cost at rest. The
//! running pipeline now keeps its state in memory between passes
//! ([`Kept`]) and stores it when it changed, at most every [`SAVE_EVERY`],
//! at once after a whole re-read or a forgotten account, and on quit. What
//! a crash loses is at most that much reading, read again at the next
//! start from the offsets stored: the store keeps each response once by
//! its key, so nothing is counted twice.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::state::AppState;

mod gate;

use gate::soon as pass_soon;

/// Spool cadence: every pass (event→engine ≤2 s budget).
const PASS_EVERY_MS: u64 = 1_000;
/// Transcript/rollout scan cadence: every 4th pass (~4 s).
const FILE_SCAN_EVERY: u32 = 4;
/// The persisted offsets+health blob's settings key.
const INGEST_STATE_KEY: &str = "usage_ingest_state";
/// The longest the running pipeline keeps a changed state unstored
/// (0.5.3, AJ-E805 R3; see the module's doc).
pub const SAVE_EVERY: std::time::Duration = std::time::Duration::from_secs(30);
/// Per account: the newest credits snapshot (JSON) its tool reported (Codex,
/// from its own rollouts) — what the account's card shows as its balance.
/// Keyed by account, whatever the tool.
pub const CREDITS_KEY_PREFIX: &str = "credits:";
/// Raised when stored transcript/rollout rows were counted wrongly and
/// must be read again: the next pass re-reads every file still on disk
/// from the start, replacing its sessions' rows. 1 = 0.0.13 (Claude
/// content blocks counted per line; Codex's nested token classes and
/// missing model). 2 = Codex compactions' own usage (P17), and a message a
/// resumed copy shares credited to the session that came first. 3 = every
/// session that offered a message recorded, so a shared message's keeper
/// no longer depends on the reading order (a copy of a copy, a fork); a
/// compaction counted once wherever a pass ends. Then two branches each
/// took 4, and met at 6 (a cross-branch number, like a migration's; the
/// check is `stored < REREAD_VERSION`, so every install re-reads once with
/// all three):
/// - the history a same-tool switch carried into the target's copy,
///   counted again on the target (P19, ×1.41–1.48 on the lab's
///   conversations; release/0.1's 4);
/// - Codex's compressed rollouts read (`.jsonl.zst`): their history comes
///   in as a re-read, not as new use (main's 4);
/// - a Codex compaction that names its own model call opens no row of its
///   own (P21: one counted another thread's call again; main's 5).
///
/// 7 = 0.3.7 (the usage audit): each call's detail beyond its classes
/// (Claude's 1-hour cache writes, the prompt's size, speed and inference
/// place; a Codex thread's kind and conversation) and its list price,
/// made per call with its own tier.
///
/// 8 = 0.3.8: a call is counted once across a tool's accounts. A
/// conversation copied into another account by other means (no switch
/// recorded, so P19 can't tell) counted under both; now the original keeps
/// the shared history and the copy its own new messages. The standings are
/// counted afresh and, once the files are read, the copies whose files are
/// gone are settled too (`UsageRepo::settle_copies`).
const REREAD_VERSION: u32 = 8;

/// The first read of the tools' history (the 0.2 walk, F6: for about ten
/// minutes after the first start every screen said "0 tokens" while it
/// ran). While it runs, the screens say so, with how many conversations
/// it has read, instead of a zero; after it, they show what it found.
///
/// Also whether this start's first walk of the tools' files has been
/// stored (F-rc3c-1): until then, a reading kept from an earlier run may
/// be about to be replaced, and the screens say "refreshing…" beside an
/// old one.
#[derive(Debug, Default)]
pub struct Reading {
    /// The first read is under way.
    active: std::sync::atomic::AtomicBool,
    /// Conversation files read so far in it.
    files: std::sync::atomic::AtomicU64,
    /// A pass that walked every file has stored since this start.
    caught_up: std::sync::atomic::AtomicBool,
}

impl Reading {
    /// A pass of the first read starts (again, after one that failed:
    /// its count starts over with it).
    fn begin(&self) {
        use std::sync::atomic::Ordering;
        self.files.store(0, Ordering::Relaxed);
        self.active.store(true, Ordering::Relaxed);
    }

    fn end(&self) {
        self.active
            .store(false, std::sync::atomic::Ordering::Relaxed);
    }

    fn file_read(&self) {
        self.files
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// While the first read runs: the conversations it has read so far.
    #[must_use]
    pub fn so_far(&self) -> Option<u64> {
        use std::sync::atomic::Ordering;
        self.active
            .load(Ordering::Relaxed)
            .then(|| self.files.load(Ordering::Relaxed))
    }

    /// A pass that walked every file stored what it read.
    fn caught_up(&self) {
        self.caught_up
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// True from the start until a pass that walked every file has stored
    /// what it read (F-rc3c-1): a reading from before may still be
    /// replaced by a newer one in the tools' files.
    #[must_use]
    pub fn refreshing(&self) -> bool {
        !self.caught_up.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// Quota samples gathered in one pass, with where each came from (the
/// all-models windows', and the weeks on one model only).
type SampleBatch = crate::features::quota::records::SourcedBatch;

/// Per-account persisted tail state (offsets by file path).
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct AccountOffsets {
    spool: u64,
    /// A copy an earlier version wired to a spool of its own (left as it
    /// is): read too, while it's there.
    #[serde(default)]
    legacy_spool: u64,
    #[serde(default)]
    files: BTreeMap<String, u64>,
    /// Claude: how far its own limit records were read (the app's meter,
    /// Claude Code's last `/usage`, the look back for limit hits).
    #[serde(default)]
    records: crate::features::quota::records::RecordsState,
}

/// The whole persisted pipeline state.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct IngestState {
    #[serde(default)]
    offsets: BTreeMap<String, AccountOffsets>,
    #[serde(default)]
    health: BTreeMap<String, juggler_adapters::SourceHealth>,
    /// The [`REREAD_VERSION`] the stored rows were last read under.
    #[serde(default)]
    reread: u32,
    /// Codex accounts whose P21 leftovers were looked for (once each; see
    /// `forget_duplicated_compactions`).
    #[serde(default)]
    compactions_checked: std::collections::BTreeSet<String>,
    /// The tools' own app instance folders seen (their limit records are
    /// read there while the folder is).
    #[serde(default)]
    app_instances: std::collections::BTreeSet<String>,
    /// During the first read: where each file read is counted (never
    /// saved).
    #[serde(skip)]
    progress: Option<Arc<Reading>>,
    /// The files whose usage this pass took from their readers (never
    /// saved).
    #[serde(skip)]
    taken: Vec<(String, PathBuf)>,
}

/// 0.5.3 (AJ-E805 R3): what the running pipeline keeps between passes, in
/// [`AppState`]: its state as the last pass left it, the blob as it was
/// last stored, since when a change is unstored, and the accounts forgotten
/// while a pass held the state (see the module's doc).
#[derive(Default)]
pub struct Kept {
    state: Option<IngestState>,
    stored: Option<String>,
    unsaved_since: Option<std::time::Instant>,
    forgotten: Vec<String>,
}

impl std::fmt::Debug for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kept")
            .field("held", &self.state.is_some())
            .field("unsaved_since", &self.unsaved_since)
            .finish_non_exhaustive()
    }
}

/// Where a pass takes its state from and when it stores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keep {
    /// The running pipeline: kept in memory, stored as [`Kept`] says.
    Kept,
    /// One pass on its own (`ingest_pass`): read from storage and stored
    /// at once, as every pass was before 0.5.3.
    Stored,
}

/// A Codex account's P21 check to make, with the threads whose rollouts
/// are still there.
type CompactionCheck = (String, std::collections::BTreeSet<String>);

/// Each account's newest credits snapshot, as a pass reads them.
type Credits = Vec<(String, juggler_adapters::CreditsSnapshot)>;

/// The files a pass's file events named (AJ-E805, [`gate`]).
type Named = std::collections::BTreeSet<PathBuf>;

/// Spawns the pipeline thread (called once from app setup).
pub fn spawn(state: Arc<AppState>) {
    std::thread::spawn(move || {
        let mut tick = 0u32;
        let mut gate = gate::Gate::new();
        loop {
            tick = tick.wrapping_add(1);
            let pass_started = std::time::Instant::now();
            // 0.4.5: only when what it reads changed, or on its cadences.
            if let Some(due) = gate.due(tick) {
                ingest_pass_due(&state, tick, due, gate.named().as_ref(), Keep::Kept);
                // Stored costs made with older prices are priced again.
                reprice_stored(&state);
                gate.watch(&state);
            }
            std::thread::sleep(pause_after(pass_started.elapsed()));
        }
    });
}

/// How long the pipeline sleeps after a pass that took `elapsed`: the
/// rest of the cadence, and the whole cadence after a pass that overran
/// it (0.3.5: it slept 1 ms then, so a slow pass ran back to back and
/// kept a core busy).
fn pause_after(elapsed: std::time::Duration) -> std::time::Duration {
    let cadence = std::time::Duration::from_millis(PASS_EVERY_MS);
    if elapsed >= cadence {
        cadence
    } else {
        cadence.saturating_sub(elapsed)
    }
}

/// P19: while a switch runs, its copy may be installed before the launch
/// records the copy's own id, and a pass then would key the copy by the
/// source's id; offsets are saved, so that would be for good. The next
/// pass after the switch reads it.
fn switch_in_progress(state: &Arc<AppState>) -> bool {
    state
        .switching
        .lock()
        .is_ok_and(|running| !running.is_empty())
}

/// The accounts to read, and whether everything must be read again. Also
/// records which accounts' usage keys name their own session.
fn accounts_to_read(state: &Arc<AppState>) -> Option<(Vec<juggler_core::model::Account>, bool)> {
    let storage = state.storage.lock().ok()?;
    let list = storage.accounts().list().ok()?;
    // A build without the holders wrote usage rows here (gone back to,
    // then forward again): read everything again so they're whole.
    let dirty = storage.usage().derived_dirty().unwrap_or(false);
    // Accounts whose tool's usage keys name their own session: the
    // store keeps no holders for them.
    let unshared: std::collections::BTreeSet<String> = list
        .iter()
        .filter(|account| {
            crate::features::quota::adapter_has(
                account.harness.as_str(),
                juggler_adapter::Capabilities::USAGE_KEYS_PER_SESSION,
            )
        })
        .map(|account| account.id.as_str().to_owned())
        .collect();
    let _ = storage.usage().set_unshared_accounts(&unshared);
    Some((list, dirty))
}

impl IngestState {
    /// Every file is read again from its start.
    fn read_again(&mut self) {
        for offsets in self.offsets.values_mut() {
            offsets.files.values_mut().for_each(|offset| *offset = 0);
        }
    }
}

/// Nothing was ever read: this pass is the first read, which the screens
/// wait on (the 0.2 walk, F6). It says so, and counts each file it reads.
fn start_first_read(state: &Arc<AppState>, ingest: &mut IngestState) -> bool {
    let first = ingest.reread == 0;
    if first {
        state.usage_reading.begin();
        ingest.progress = Some(Arc::clone(&state.usage_reading));
    }
    first
}

/// One ingest pass (public for tests): accounts → sources → store, each
/// source on the cadence it had before the gate.
pub fn ingest_pass(state: &Arc<AppState>, tick: u32) {
    ingest_pass_due(state, tick, gate::Due::every(tick), None, Keep::Stored);
}

/// One ingest pass reading what `due` says (and everything on a re-read):
/// of the transcripts and rollouts, only the files `named` names when it
/// names any (the gate's file events), else every one.
fn ingest_pass_due(
    state: &Arc<AppState>,
    tick: u32,
    due: gate::Due,
    named: Option<&Named>,
    keep: Keep,
) {
    let _span = tracing::info_span!("usage ingest", tick).entered();
    if switch_in_progress(state) {
        return;
    }
    let Some((accounts, dirty)) = accounts_to_read(state) else {
        return;
    };
    let (mut ingest, saved) = take_state(state, keep);
    let rereading = ingest.reread < REREAD_VERSION || dirty;
    let named = named.filter(|_| !rereading);
    let first = start_first_read(state, &mut ingest);
    if rereading {
        // Their readers too: every line is read again (AJ-E805). On the
        // first read nothing was taken from them yet: what they read is
        // all still there.
        if !first {
            state.transcripts.retain(|_, _| false);
        }
        ingest.read_again();
    }
    let mut store_batch: Vec<juggler_core::quota::UsageEvent> = Vec::new();
    let mut sample_batch = SampleBatch::default();
    let mut credits_batch: Vec<(String, juggler_adapters::CreditsSnapshot)> = Vec::new();
    let mut checks: Vec<CompactionCheck> = Vec::new();
    // Claude's own limit records, on their slower cadence.
    let instances =
        crate::features::quota::records::due_instances(state, &mut ingest.app_instances, tick);
    // F-rc3c-1: at start, before the long first walk of every transcript,
    // so the apps' own readings land in seconds, not when the walk ends.
    if state.usage_reading.refreshing()
        && let Some(instances) = instances.as_deref()
    {
        records_first(state, &accounts, instances, &mut ingest);
    }
    // 0.4.4: a limit hit in a moved conversation is the folder's it was
    // written in (the move journal), not the one it sits in now.
    let spent = crate::features::handover::moved_lines::SpentOn::new(state, &accounts);
    // AJ-E3210: each folder's Apps' Accounts, read once if a reading needs
    // them (a shared folder's readings carry the Account they were read
    // under).
    let sign_ins = crate::features::quota::records::SignInsByFolder::new(state);

    for account in &accounts {
        let account_id = account.id.as_str().to_owned();
        let harness = account.harness.as_str().to_owned();
        let dir = account.state_dir.clone();
        if dir.as_os_str().is_empty() {
            continue;
        }
        let adapter = state.registry.get(&account.harness);
        let source = adapter.as_deref().map(|adapter| Source {
            readers: &state.transcripts,
            adapter,
        });
        match harness.as_str() {
            "claude-code" if rereading || due.claude => {
                // ADR-0018: an account's capture lives in AI Juggler's own
                // folder, a copy's as an in-place one's; its folder is
                // never written.
                let spool =
                    juggler_adapters::overlay_spool_path(&state.overlays_dir(), &account_id);
                ingest_claude(
                    (&account_id, source),
                    &dir,
                    &spool,
                    &mut ingest,
                    &mut store_batch,
                    &mut sample_batch,
                    (instances.as_deref(), &spent, &sign_ins, named),
                );
            }
            "codex" if rereading || due.codex => {
                ingest_codex(
                    (&account_id, source),
                    &dir,
                    &mut ingest,
                    &mut store_batch,
                    &mut sample_batch,
                    (&mut credits_batch, &mut checks, named),
                );
            }
            // ADR-0019 §2: a tool whose usage sits in a store read by time
            // (a database) reads it through its adapter.
            _ if rereading || due.stores => {
                if let Some(adapter) = state.registry.get(&account.harness) {
                    ingest_store(adapter.as_ref(), account, &mut ingest, &mut store_batch);
                }
            }
            _ => {}
        }
    }

    // What the pass took from the transcripts' readers is theirs no more:
    // a pass that stores less than all of it reads it again from the
    // offsets saved, through new readers (AJ-E805).
    let taken = std::mem::take(&mut ingest.taken);
    let stored_all = store_pass(
        state,
        &mut ingest,
        (rereading, first),
        &accounts,
        (&mut store_batch, &sample_batch),
        (&credits_batch, &checks),
    );
    if !stored_all {
        state
            .transcripts
            .retain(|account, path| !taken.iter().any(|(a, p)| a == account && p == path));
        // The offsets stay as they were stored: this pass's state is
        // dropped, and the next one starts from storage again.
        drop_state(state);
        return;
    }
    put_state(state, ingest, saved, keep, rereading || first);
    if named.is_none() {
        state.usage_reading.caught_up();
    }
    // D-39 (off until ruled): ask the tool itself for profiles whose own
    // records are old.
    if instances.is_some() {
        crate::features::quota::probe::tick(state, &accounts);
    }
}

/// F-rc3c-1 (the 0.4.6 rc3c walk: two days away, the Claude apps'
/// readings came in minutes after the start): the Claude profiles' own
/// limit records (the app's meter, Claude Code's last `/usage`), read and
/// stored on their own before a pass walks the transcripts. At start that
/// walk is the long first read, and what it carries is stored when it
/// ends. A record's mark moves on only once its readings are stored, so
/// the pass's own read takes up whatever didn't go in (storing a reading
/// again changes nothing).
fn records_first(
    state: &Arc<AppState>,
    accounts: &[juggler_core::model::Account],
    instances: &[PathBuf],
    ingest: &mut IngestState,
) {
    let mut batch = SampleBatch::default();
    let mut marks = Vec::new();
    // The profiles of a tool whose app keeps a limits meter (its ToolSpec's
    // `app_meter`: Claude's), whose records `quota::records` reads, as the
    // pass's own read of them does (`ingest_claude`).
    let claude = accounts
        .iter()
        .filter(|account| {
            state
                .registry
                .get(&account.harness)
                .is_some_and(|adapter| adapter.spec().app_meter)
        })
        .filter(|account| !account.state_dir.as_os_str().is_empty());
    // AJ-E3210: each reading tagged with the Account it was read under, as
    // the pass's own read tags it.
    let sign_ins = crate::features::quota::records::SignInsByFolder::new(state);
    for account in claude {
        let id = account.id.as_str();
        let mut records = ingest
            .offsets
            .get(id)
            .map(|offsets| offsets.records.clone())
            .unwrap_or_default();
        crate::features::quota::records::read_claude_records(
            id,
            &account.state_dir,
            instances,
            sign_ins.of(id),
            &mut records,
            &mut batch,
        );
        marks.push((id.to_owned(), records));
    }
    if batch.windows.is_empty()
        && batch.model_weeks.is_empty()
        && batch.signed.windows.is_empty()
        && batch.signed.model_weeks.is_empty()
    {
        return;
    }
    // As the pass stores them (`store_pass`): the signed readings too
    // (AJ-E3210), which is where a Claude app's meter lands.
    let stored = state.storage.lock().is_ok_and(|storage| {
        let usage = storage.usage();
        usage.insert_sourced_samples(&batch.windows).is_ok()
            && usage.insert_model_week_samples(&batch.model_weeks).is_ok()
            && usage.insert_signed_samples(&batch.signed).is_ok()
    });
    if stored {
        for (id, records) in marks {
            ingest.offsets.entry(id).or_default().records = records;
        }
    }
}

/// Stores what a pass read, then its offsets; `false` when any of it
/// wasn't stored (the offsets then stay as they were).
fn store_pass(
    state: &Arc<AppState>,
    ingest: &mut IngestState,
    (rereading, first): (bool, bool),
    accounts: &[juggler_core::model::Account],
    (store_batch, sample_batch): (&mut Vec<juggler_core::quota::UsageEvent>, &SampleBatch),
    (credits_batch, checks): (&Credits, &[CompactionCheck]),
) -> bool {
    if !before_store(state, rereading, store_batch) {
        return false;
    }
    // Single writer, in chunks (QA batch 9: a first pass on a heavy
    // setup held storage for over a minute in one write, and every
    // screen and the conversation index waited behind it). Offsets are
    // saved only once every chunk is in: when a write fails, the next
    // pass reads the same lines again (the store dedupes what an
    // earlier chunk kept).
    let Some(stored) = store_in_chunks(state, rereading, store_batch) else {
        return false;
    };
    let Ok(storage) = state.storage.lock() else {
        return false;
    };
    let usage = storage.usage();
    if rereading {
        // 0.3.8: copies two accounts hold that no file read reached.
        if usage.settle_copies().is_err() {
            return false;
        }
        ingest.reread = REREAD_VERSION;
        if usage.clear_derived_dirty().is_err() {
            return false;
        }
        if first {
            state.usage_reading.end();
        }
    } else {
        // AJ-E1103: Measured tokens this pass added (D-06): a new
        // response, or the rest of one an earlier pass began. A re-read
        // is not new use.
        crate::usage_stats::tokens_ingested(accounts, store_batch, &stored);
    }
    // 0.5.5 J26: the transcripts' limit hits, each once, its writer's.
    let Ok((hits, signed_hits, relink)) =
        crate::features::quota::records::settle_hits(&usage, &sample_batch.hits)
    else {
        return false;
    };
    if usage.insert_sourced_samples(&sample_batch.windows).is_err()
        || usage
            .insert_model_week_samples(&sample_batch.model_weeks)
            .is_err()
        || usage.insert_signed_samples(&sample_batch.signed).is_err()
        || usage.insert_sourced_samples(&hits).is_err()
        || usage.insert_signed_samples(&signed_hits).is_err()
        || usage.relink_limit_hits(&relink).is_err()
    {
        return false;
    }
    save_credits(&storage, credits_batch);
    forget_duplicated_compactions(&storage, ingest, checks);
    true
}

/// Stored calls priced again per batch: a pass holds storage for one
/// batch at a time.
const REPRICE_BATCH: usize = 20_000;

/// Prices every stored call again when the prices changed since its cost
/// was made (a new bundled table, or the user's overrides): in batches,
/// storage let go between them. A pass cut short goes on at the next.
fn reprice_stored(state: &Arc<AppState>) {
    let current = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.usage().prices_current().ok());
    if current != Some(false) {
        return;
    }
    let mut cursor = None;
    loop {
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        let Ok(next) = storage.usage().reprice(cursor, REPRICE_BATCH) else {
            return;
        };
        drop(storage);
        let Some(next) = next else {
            return;
        };
        cursor = Some(next);
        std::thread::sleep(CHUNK_PAUSE);
    }
}

/// How long a staged switch's copy is recognised by the source's id,
/// before its launch is recorded with the copy's own (P19).
const CARRY_STAGED_MS: i64 = 10 * 60 * 1000;

/// What a pass does before it stores `batch`; `false` stops the pass.
/// - P19: the history a same-tool switch carried belongs to the account it
///   was spent on, never to the one it was copied into.
/// - 0.3.8, on a re-read: the standings an older build kept saw only their
///   own account, so they're counted afresh.
fn before_store(
    state: &Arc<AppState>,
    rereading: bool,
    batch: &mut Vec<juggler_core::quota::UsageEvent>,
) -> bool {
    let emptied = drop_carried(state, batch);
    if !rereading {
        return true;
    }
    let Ok(storage) = state.storage.lock() else {
        return true;
    };
    let usage = storage.usage();
    (emptied.is_empty() || usage.delete_session_events(&emptied).is_ok())
        && usage.forget_standings().is_ok()
}

/// Removes from `batch` the lines a same-tool switch carried into an
/// account: in the target's copy of a switched conversation, every line
/// older than the switch. Returns the sessions it emptied, so a re-read
/// can clear the rows they stored before.
fn drop_carried(
    state: &Arc<AppState>,
    batch: &mut Vec<juggler_core::quota::UsageEvent>,
) -> Vec<(String, juggler_core::quota::UsageSource, String)> {
    let carried: std::collections::HashMap<(String, String), i64> = {
        let Ok(storage) = state.storage.lock() else {
            return Vec::new();
        };
        storage
            .switch_graph()
            .carried_into(
                juggler_core::model::Timestamp::now().millis(),
                CARRY_STAGED_MS,
            )
            .unwrap_or_default()
            .into_iter()
            .map(|(account, session, at)| ((account, session), at))
            .collect()
    };
    if carried.is_empty() {
        return Vec::new();
    }
    let cutoff = |event: &juggler_core::quota::UsageEvent| {
        event
            .session
            .as_ref()
            .and_then(|session| carried.get(&(event.account.clone(), session.clone())))
            .copied()
    };
    let mut dropped = BTreeMap::new();
    let mut kept = std::collections::BTreeSet::new();
    batch.retain(|event| {
        let key = event
            .session
            .clone()
            .map(|session| (event.account.clone(), session));
        if cutoff(event).is_some_and(|at| event.ts < at) {
            if let Some(key) = key {
                dropped.insert(key, event.source);
            }
            false
        } else {
            kept.extend(key);
            true
        }
    });
    dropped
        .into_iter()
        .filter(|(key, _)| !kept.contains(key))
        .map(|((account, session), source)| (account, source, session))
        .collect()
}

/// P21's leftovers, once per Codex account: an older build stored a
/// compaction row for another thread's model call, and when its rollout
/// is gone no re-read replaces it. Only such a row goes (its tokens equal a
/// stored record's); every other row of a gone file stays.
fn forget_duplicated_compactions(
    storage: &juggler_core::storage::Storage,
    ingest: &mut IngestState,
    checks: &[CompactionCheck],
) {
    for (account, present) in checks {
        if storage
            .usage()
            .forget_duplicated_compactions(account, present)
            .is_ok()
        {
            ingest.compactions_checked.insert(account.clone());
        }
    }
}

/// Stores each account's newest credits snapshot, only ever forward: a
/// compressed old rollout, read whole, can carry a snapshot weeks older
/// than the one already stored.
fn save_credits(
    storage: &juggler_core::storage::Storage,
    batch: &[(String, juggler_adapters::CreditsSnapshot)],
) {
    for (account, credits) in batch {
        let key = format!("{CREDITS_KEY_PREFIX}{account}");
        let stored = storage
            .app_settings()
            .get(&key)
            .ok()
            .flatten()
            .and_then(|blob| serde_json::from_str::<juggler_adapters::CreditsSnapshot>(&blob).ok());
        if stored.is_some_and(|stored| stored.ts >= credits.ts) {
            continue;
        }
        if let Ok(blob) = serde_json::to_string(credits) {
            let _ = storage.app_settings().set(&key, &blob);
        }
    }
}

/// Events per storage write: one chunk holds the lock for a moment, and
/// whatever waits on storage gets it between chunks.
const STORE_CHUNK: usize = 2_000;

/// Stores the pass's events a chunk at a time, each in its own lock and
/// transaction; `None` when a write fails. A re-read replaces each
/// session's rows in the chunk that holds all of them, so a session is
/// never left half-replaced. The results come back in `batch`'s order
/// (a re-read's order isn't used).
fn store_in_chunks(
    state: &Arc<AppState>,
    rereading: bool,
    batch: &[juggler_core::quota::UsageEvent],
) -> Option<Vec<juggler_core::storage::Stored>> {
    let chunks: Vec<Vec<juggler_core::quota::UsageEvent>> = if rereading {
        session_chunks(batch, STORE_CHUNK)
    } else {
        batch.chunks(STORE_CHUNK).map(<[_]>::to_vec).collect()
    };
    let mut stored = Vec::with_capacity(batch.len());
    for chunk in &chunks {
        let storage = state.storage.lock().ok()?;
        let usage = storage.usage();
        // Every file still on disk was read from its start: its sessions'
        // old rows go and the rows just read replace them. A session whose
        // files are gone keeps the rows it had.
        let done = if rereading {
            usage.replace_session_events(&reread_sessions(chunk), chunk)
        } else {
            usage.store_events(chunk)
        };
        stored.extend(done.ok()?);
        drop(storage);
        std::thread::sleep(CHUNK_PAUSE);
    }
    Some(stored)
}

/// The pause between two chunks' writes, so a reader waiting on storage
/// gets it in between. Storage is a `std::sync::Mutex`, which isn't fair:
/// unlocked and locked again at once, it goes back to this loop before a
/// woken waiter runs, and a screen could wait out the whole re-read (2.2 s on
/// the replica at the maintainer's size; `yield_now` still left 1.1 s). A
/// fair hand-off (`parking_lot`'s `unlock_fair`) would need every one of
/// storage's lock sites changed; until then, this pause.
const CHUNK_PAUSE: std::time::Duration = std::time::Duration::from_millis(1);

/// The events grouped so that all of one session's are in the same chunk,
/// chunks filled up to about `size` (a session bigger than that is a chunk
/// of its own).
fn session_chunks(
    batch: &[juggler_core::quota::UsageEvent],
    size: usize,
) -> Vec<Vec<juggler_core::quota::UsageEvent>> {
    let mut by_session: BTreeMap<(String, Option<String>), Vec<juggler_core::quota::UsageEvent>> =
        BTreeMap::new();
    for event in batch {
        by_session
            .entry((event.account.clone(), event.session.clone()))
            .or_default()
            .push(event.clone());
    }
    let mut chunks: Vec<Vec<juggler_core::quota::UsageEvent>> = Vec::new();
    for events in by_session.into_values() {
        match chunks.last_mut() {
            Some(last) if last.len() + events.len() <= size => last.extend(events),
            _ => chunks.push(events),
        }
    }
    chunks
}

/// Claude: spool tail every pass; transcript scan every file-scan cadence;
/// its own limit records (`records`) when `instances` is given. A limit
/// hit in a transcript is the folder's it was spent on (`spent`: a moved
/// conversation's, the one it left).
fn ingest_claude(
    (account, source): (&str, Option<Source<'_>>),
    dir: &Path,
    spool: &Path,
    ingest: &mut IngestState,
    store: &mut Vec<juggler_core::quota::UsageEvent>,
    samples: &mut SampleBatch,
    (instances, spent, sign_ins, named): (
        Option<&[PathBuf]>,
        &crate::features::handover::moved_lines::SpentOn<'_>,
        &crate::features::quota::records::SignInsByFolder<'_>,
        Option<&Named>,
    ),
) {
    use juggler_core::quota::UsageSource;
    // The status line spool in AI Juggler's own folder: AI Juggler's
    // launches pass it with `--settings` (ADR-0018 §3); nothing is
    // installed into the account's folder, a copy's included.
    juggler_adapters::rotate_spool_if_needed(spool);
    let offsets = ingest.offsets.entry(account.to_owned()).or_default();
    let mut outcome = juggler_adapters::tail_spool(spool, offsets.spool);
    offsets.spool = outcome.offset;
    // A copy an earlier version wired to its own spool keeps it (its
    // files are left as they are): read it too while it's there.
    let legacy = juggler_adapters::spool_path(dir);
    if juggler_adapters::claude_code::is_managed_dir(dir) && legacy.exists() {
        let older = juggler_adapters::tail_spool(&legacy, offsets.legacy_spool);
        offsets.legacy_spool = older.offset;
        outcome.samples.extend(older.samples);
        outcome.parse_errors += older.parse_errors;
    }
    for (kind, sample) in outcome.samples {
        samples
            .windows
            .push((account.to_owned(), kind, sample, UsageSource::Statusline));
        record_health(ingest, account, "statusline", Some(sample.ts), 0, "");
    }
    if outcome.parse_errors > 0 {
        record_health(
            ingest,
            account,
            "statusline",
            None,
            outcome.parse_errors,
            "spool line",
        );
    }
    // Transcripts: <dir>/projects/**/*.jsonl, offset-tracked.
    let projects = dir.join("projects");
    let files = if let Some(named) = named {
        named_files(named, &projects, is_jsonl)
    } else {
        let mut files = Vec::new();
        let _ = collect_files(&projects, &mut files, is_jsonl);
        forget_missing((ingest, source), account, &projects, &files);
        files
    };
    // Limit hits ride in the transcripts: Claude Code's own record of a
    // window running out, with the vendor's reset.
    for path in &files {
        let outcome = tail_one(source, account, "transcript", path, ingest, store);
        for (kind, sample) in outcome.samples {
            if let Some(on) = spent.folder_by(account, path, sample.ts) {
                crate::features::quota::records::push_hit(
                    samples,
                    (on, kind, sample),
                    path,
                    sign_ins,
                );
            }
        }
    }
    if let Some(instances) = instances {
        // The look back is made from a walk (it needs every transcript);
        // a pass of named files only leaves it for the next one.
        let walked = named.is_none();
        let records = &mut ingest
            .offsets
            .entry(account.to_owned())
            .or_default()
            .records;
        let now_ms = juggler_core::model::Timestamp::now().millis();
        if walked {
            crate::features::quota::records::look_back_for_hits(
                (account, spent, sign_ins),
                &files,
                now_ms,
                records,
                samples,
            );
        }
        crate::features::quota::records::read_claude_records(
            account,
            dir,
            instances,
            sign_ins.of(account),
            records,
            samples,
        );
    }
}

/// Codex: rollout files under <dir>/sessions/**, offset-tracked. Their
/// `token_count` lines also carry Codex's own limit readings: Measured
/// samples, and the latest credits snapshot.
fn ingest_codex(
    (account, source): (&str, Option<Source<'_>>),
    dir: &Path,
    ingest: &mut IngestState,
    store: &mut Vec<juggler_core::quota::UsageEvent>,
    samples: &mut SampleBatch,
    (credits, checks, named): (&mut Credits, &mut Vec<CompactionCheck>, Option<&Named>),
) {
    let sessions = dir.join("sessions");
    let rollout = juggler_adapters::codex::is_rollout_file;
    let mut files = Vec::new();
    // A pass on file events reads the rollouts they named, and checks no
    // compaction (that needs every rollout listed).
    let complete = if let Some(named) = named {
        files = named_files(named, &sessions, rollout);
        false
    } else {
        let complete = collect_files(&sessions, &mut files, rollout);
        forget_missing((ingest, source), account, &sessions, &files);
        complete
    };
    // Only from a whole listing with rollouts in it: an empty, missing or
    // unreadable folder would make every thread look gone, and the check
    // is made once. Left for a pass that reads them.
    if !ingest.compactions_checked.contains(account) && complete && !files.is_empty() {
        // Every rollout still here, by thread; a name that doesn't give
        // its thread skips the check (its session can't be told present).
        let present: Option<std::collections::BTreeSet<String>> = files
            .iter()
            .map(|path| {
                path.file_name().and_then(|name| {
                    juggler_adapters::codex_transcript::thread_id_from_name(&name.to_string_lossy())
                })
            })
            .collect();
        if let Some(present) = present {
            checks.push((account.to_owned(), present));
        }
    }
    let mut latest: Option<juggler_adapters::CreditsSnapshot> = None;
    for path in files {
        let outcome = tail_one(source, account, "rollout", &path, ingest, store);
        for (kind, sample) in outcome.samples {
            samples.windows.push((
                account.to_owned(),
                kind,
                sample,
                juggler_core::quota::UsageSource::Rollout,
            ));
        }
        if let Some(seen) = outcome.credits
            && latest.as_ref().is_none_or(|kept| kept.ts <= seen.ts)
        {
            latest = Some(seen);
        }
    }
    if let Some(latest) = latest {
        credits.push((account.to_owned(), latest));
    }
}

/// Where a pass reads an account's transcripts: their readers, shared with
/// the conversation list (AJ-E805), made by the account's tool.
#[derive(Clone, Copy)]
struct Source<'a> {
    readers: &'a crate::transcript_readers::Readers,
    adapter: &'a dyn juggler_adapter::HarnessAdapter,
}

/// Forgets the offsets (and readers) of an account's files that are no
/// longer on disk (deleted, or moved away), so the state doesn't grow with
/// every file there ever was. Only when `root` could be listed: a folder
/// that is gone or unreadable for a moment forgets nothing (else the next
/// pass would read every file again from its start).
fn forget_missing(
    (ingest, source): (&mut IngestState, Option<Source<'_>>),
    account: &str,
    root: &Path,
    files: &[PathBuf],
) {
    if std::fs::read_dir(root).is_err() {
        return;
    }
    let Some(offsets) = ingest.offsets.get_mut(account) else {
        return;
    };
    let present: std::collections::BTreeSet<String> = files
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    offsets.files.retain(|path, _| present.contains(path));
    if let Some(source) = source {
        source.readers.retain(|of, path| {
            of != account
                || !path.starts_with(root)
                || present.contains(path.to_string_lossy().as_ref())
        });
    }
}

/// The high-water key, in an account's offsets, of a store read by time.
const STORE_SEEN: &str = "store:updated_ms";

/// How far behind the high-water mark each store read starts: a message
/// written in the same millisecond as the last read is read again (its
/// key absorbs the repeat).
const STORE_OVERLAP_MS: u64 = 60_000;

/// A store read by time (AJ-E1602: OpenCode's `opencode.db`): what changed
/// since the last pass, through the account's adapter, read-only.
fn ingest_store(
    adapter: &dyn juggler_adapter::HarnessAdapter,
    account: &juggler_core::model::Account,
    ingest: &mut IngestState,
    store: &mut Vec<juggler_core::quota::UsageEvent>,
) {
    let id = account.id.as_str();
    let seen = ingest
        .offsets
        .get(id)
        .and_then(|offsets| offsets.files.get(STORE_SEEN).copied())
        .unwrap_or(0);
    let since = i64::try_from(seen.saturating_sub(STORE_OVERLAP_MS)).unwrap_or(0);
    let Some(read) = adapter.usage_since(account, since) else {
        return;
    };
    gate::saw_a_store();
    match read {
        Ok(events) => {
            let latest = events.iter().map(|event| event.ts).max();
            if let Some(latest) = latest.and_then(|ts| u64::try_from(ts).ok()) {
                ingest
                    .offsets
                    .entry(id.to_owned())
                    .or_default()
                    .files
                    .insert(STORE_SEEN.to_owned(), seen.max(latest));
            }
            store.extend(events);
            if let Some(latest) = latest {
                record_health(ingest, id, "store", Some(latest), 0, "");
            }
        }
        Err(error) => record_health(ingest, id, "store", None, 0, &error),
    }
}

/// Reads one file on from its stored offset, through its reader (shared
/// with the conversation list: AJ-E805): its events go to the store, the
/// offset and health are recorded; the rest (samples, credits) is returned
/// for the caller.
/// Transcripts and rollouts the reading opened and parsed since the start,
/// in every app this process runs (a test seam, as [`files_parsed`] says).
static FILES_PARSED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many transcripts and rollouts the usage reading has opened and
/// parsed since this process started: one read to its end, unchanged
/// since, is skipped by its size alone, so a pass over unchanged files
/// parses none (the tests hold it to that).
#[must_use]
pub fn files_parsed() -> u64 {
    FILES_PARSED.load(std::sync::atomic::Ordering::Relaxed)
}

fn tail_one(
    source: Option<Source<'_>>,
    account: &str,
    kind: &str,
    path: &Path,
    ingest: &mut IngestState,
    store: &mut Vec<juggler_core::quota::UsageEvent>,
) -> juggler_adapter::transcript_read::UsageRead {
    if let Some(progress) = &ingest.progress {
        progress.file_read();
    }
    let key = path.to_string_lossy().to_string();
    let offsets = ingest.offsets.entry(account.to_owned()).or_default();
    let offset = offsets.files.get(&key).copied().unwrap_or(0);
    // 0.3.5: a file read to its end is skipped by its size alone, never
    // opened (each pass opened every transcript of every account).
    if offset > 0 && std::fs::metadata(path).is_ok_and(|meta| meta.len() == offset) {
        return juggler_adapter::transcript_read::UsageRead::default();
    }
    let Some((read_to, mut outcome)) = source.and_then(|source| {
        FILES_PARSED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        source
            .readers
            .take_usage(source.adapter, account, path, offset)
    }) else {
        return juggler_adapter::transcript_read::UsageRead::default();
    };
    offsets.files.insert(key, read_to);
    ingest.taken.push((account.to_owned(), path.to_path_buf()));
    let latest = outcome
        .events
        .iter()
        .map(|event| event.ts)
        .chain(outcome.samples.iter().map(|(_, sample)| sample.ts))
        .max();
    let errors = outcome.parse_errors;
    store.append(&mut outcome.events);
    if latest.is_some() || errors > 0 {
        record_health(ingest, account, kind, latest, errors, "");
    }
    if let Some(reason) = outcome.unread {
        record_health(ingest, account, kind, None, 1, reason);
    }
    if outcome.dropped > 0 {
        // Damage, counted like a bad line: usage that won't be counted.
        record_health(
            ingest,
            account,
            kind,
            None,
            outcome.dropped,
            "compactions dropped before their thread was known",
        );
    }
    outcome
}

/// The sessions a re-read pass read again: every transcript/rollout
/// session in its batch, once.
fn reread_sessions(
    batch: &[juggler_core::quota::UsageEvent],
) -> Vec<(String, juggler_core::quota::UsageSource, String)> {
    use juggler_core::quota::UsageSource;
    let mut sessions = BTreeMap::new();
    for event in batch {
        if matches!(event.source, UsageSource::Transcript | UsageSource::Rollout)
            && let Some(session) = &event.session
        {
            sessions
                .entry((
                    event.account.clone(),
                    event.source.as_str(),
                    session.clone(),
                ))
                .or_insert(event.source);
        }
    }
    sessions
        .into_iter()
        .map(|((account, _, session), source)| (account, source, session))
        .collect()
}

/// Merges one observation into the health map.
fn record_health(
    ingest: &mut IngestState,
    account: &str,
    source: &str,
    last_event_at: Option<i64>,
    parse_errors: u64,
    note: &str,
) {
    let key = format!("{account}:{source}");
    let health = ingest.health.entry(key).or_default();
    if let Some(ts) = last_event_at {
        health.last_event_at = health.last_event_at.max(Some(ts));
    }
    health.parse_errors += parse_errors;
    if parse_errors > 0 {
        // AJ-E1103: one degraded read of this source (never its text).
        let (provider, area) = match source {
            "statusline" => ("claude-code", "quota_feed"),
            "transcript" => ("claude-code", "transcript"),
            "rollout" => ("codex", "transcript"),
            _ => ("other", "transcript"),
        };
        crate::usage_stats::count(
            "usage.parse_degraded",
            &[("provider", provider), ("area", area)],
        );
    }
    if !note.is_empty() {
        // The note is diagnostic only (eprintln): health stays the
        // typed observable, never a stringly blob.
        tracing::warn!("ingest {account}/{source}: {note}");
    }
}

/// One source's health, flattened for IPC (the AJ-E610 `Feed stale`
/// banner binds to this; `last_event_at: None` + zero errors = the
/// source has simply never fired).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SourceHealthInfo {
    /// Account id (storage string form).
    pub account: String,
    /// Source name (`statusline` | `transcript` | `rollout` | `store`).
    pub source: String,
    /// Last ingested event time, epoch ms, when any.
    #[ts(type = "number | null")]
    pub last_event_at: Option<i64>,
    /// Dropped malformed lines/rows since first sight (never resets).
    #[ts(type = "number")]
    pub parse_errors: u64,
}

/// The health snapshot for every observed source (Req.5).
#[must_use]
pub fn source_health(state: &Arc<AppState>) -> Vec<SourceHealthInfo> {
    let kept = state
        .usage_kept
        .lock()
        .ok()
        .and_then(|kept| kept.state.as_ref().map(|ingest| ingest.health.clone()));
    kept.unwrap_or_else(|| load_state(state).health)
        .into_iter()
        .map(|(key, health)| {
            let (account, source) = key.split_once(':').unwrap_or((key.as_str(), ""));
            SourceHealthInfo {
                account: account.to_owned(),
                source: source.to_owned(),
                last_event_at: health.last_event_at,
                parse_errors: health.parse_errors,
            }
        })
        .collect()
}

/// ADR-0018: an account's folder changed (a copy switched to its
/// original): drop its read offsets so the next pass reads the new place
/// from the start; the store's `(account, msg_uuid)` dedupe absorbs repeats.
pub fn forget_account_offsets(state: &Arc<AppState>, account: &str) {
    state.transcripts.retain(|of, _| of != account);
    let Ok(mut kept) = state.usage_kept.lock() else {
        return;
    };
    // A pass holding the state forgets it as it puts the state back.
    kept.forgotten.push(account.to_owned());
    // What is stored forgets it now, the kept state with it.
    let (mut ingest, stored) = match kept.state.take() {
        Some(ingest) => (ingest, kept.stored.clone()),
        None => load_state_as_saved(state),
    };
    let had = ingest.offsets.remove(account).is_some();
    kept.stored = save_if_changed(state, &ingest, stored);
    kept.unsaved_since = None;
    kept.state = Some(ingest);
    drop(kept);
    if had {
        pass_soon();
    }
}

/// On quit: stores what the running pipeline kept ([`save_kept`]), and
/// quits an app opened for a usage reading first
/// ([`crate::features::quota::app_launch::before_exit`]).
pub fn before_exit(state: &Arc<AppState>) {
    save_kept(state);
    crate::features::quota::app_launch::before_exit(state);
}

/// 0.5.3: stores what the running pipeline kept, if it changed (on quit).
pub fn save_kept(state: &Arc<AppState>) {
    let Ok(mut kept) = state.usage_kept.lock() else {
        return;
    };
    if kept.unsaved_since.is_none() {
        return;
    }
    if let Some(ingest) = kept.state.take() {
        let stored = kept.stored.take();
        kept.stored = save_if_changed(state, &ingest, stored);
        kept.state = Some(ingest);
        kept.unsaved_since = None;
    }
}

/// The state a pass starts from: the running pipeline's kept one (read
/// from storage the first time), or one read from storage.
fn take_state(state: &Arc<AppState>, keep: Keep) -> (IngestState, Option<String>) {
    if keep == Keep::Kept
        && let Ok(mut kept) = state.usage_kept.lock()
        && let Some(ingest) = kept.state.take()
    {
        kept.forgotten.clear();
        return (ingest, kept.stored.clone());
    }
    if let Ok(mut kept) = state.usage_kept.lock() {
        kept.forgotten.clear();
    }
    load_state_as_saved(state)
}

/// After a pass that stored what it read: the accounts forgotten while it
/// ran are forgotten in its state too, and the state is stored when that
/// is due (`now`: a whole re-read, or a pass on its own) and kept.
fn put_state(
    state: &Arc<AppState>,
    mut ingest: IngestState,
    stored: Option<String>,
    keep: Keep,
    now: bool,
) {
    let Ok(mut kept) = state.usage_kept.lock() else {
        return;
    };
    let forgotten = std::mem::take(&mut kept.forgotten);
    for account in &forgotten {
        ingest.offsets.remove(account);
    }
    let since = *kept
        .unsaved_since
        .get_or_insert_with(std::time::Instant::now);
    if keep == Keep::Stored || now || !forgotten.is_empty() || since.elapsed() >= SAVE_EVERY {
        kept.stored = save_if_changed(state, &ingest, stored);
        kept.unsaved_since = None;
    } else {
        kept.stored = stored;
    }
    // A pass on its own leaves the running pipeline's memory to storage.
    kept.state = (keep == Keep::Kept).then_some(ingest);
}

/// A pass that couldn't store what it read: nothing is kept, so the next
/// pass starts from the offsets stored.
fn drop_state(state: &Arc<AppState>) {
    if let Ok(mut kept) = state.usage_kept.lock() {
        kept.state = None;
        kept.stored = None;
        kept.unsaved_since = None;
    }
}

/// Writes the pipeline state when it differs from what is stored (0.4.5:
/// every pass wrote it, changed or not); what is stored after.
fn save_if_changed(
    state: &Arc<AppState>,
    ingest: &IngestState,
    stored: Option<String>,
) -> Option<String> {
    let Ok(blob) = serde_json::to_string(ingest) else {
        return stored;
    };
    if stored.as_deref() == Some(blob.as_str()) {
        return stored;
    }
    let Ok(storage) = state.storage.lock() else {
        return stored;
    };
    match storage.app_settings().set(INGEST_STATE_KEY, &blob) {
        Ok(()) => Some(blob),
        Err(_) => stored,
    }
}

/// Reads the persisted state (missing/corrupt ⇒ fresh — worst case a
/// one-time full re-tail whose duplicates the store dedupes).
fn load_state(state: &Arc<AppState>) -> IngestState {
    load_state_as_saved(state).0
}

/// [`load_state`], with the blob as it was saved (a pass writes it back
/// only when it changed).
fn load_state_as_saved(state: &Arc<AppState>) -> (IngestState, Option<String>) {
    let Ok(storage) = state.storage.lock() else {
        return (IngestState::default(), None);
    };
    let saved = storage.app_settings().get(INGEST_STATE_KEY).ok().flatten();
    let ingest = saved
        .as_deref()
        .and_then(|blob| serde_json::from_str(blob).ok())
        .unwrap_or_default();
    (ingest, saved)
}

/// Of the files the gate's events `named`, those under `root` that `keep`
/// picks out and are still there (AJ-E805: a pass on file events reads
/// only them, not every file under `root`).
fn named_files(named: &Named, root: &Path, keep: fn(&Path) -> bool) -> Vec<PathBuf> {
    named
        .iter()
        .filter(|path| path.starts_with(root) && keep(path) && path.is_file())
        .cloned()
        .collect()
}

/// The files under `root` (at most [`MAX_WALK_DEPTH`] folders down) that
/// `keep` accepts: the one walk for every source the pipeline tails. What a
/// source's files look like is its adapter's to say.
fn collect_files(root: &Path, out: &mut Vec<PathBuf>, keep: fn(&Path) -> bool) -> bool {
    walk(root, out, keep, 0)
}

/// `false` when the listing may be missing files: a folder that couldn't
/// be read (the root included), an entry that couldn't, or one deeper
/// than [`MAX_WALK_DEPTH`].
fn walk(root: &Path, out: &mut Vec<PathBuf>, keep: fn(&Path) -> bool, depth: u32) -> bool {
    if depth > MAX_WALK_DEPTH {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return false;
    };
    let mut complete = true;
    for entry in entries {
        let Ok(entry) = entry else {
            complete = false;
            continue;
        };
        let path = entry.path();
        // The listing's own kind: no extra look per entry (a link to a
        // folder is followed, as `is_dir` did).
        let folder = entry
            .file_type()
            .is_ok_and(|kind| kind.is_dir() || (kind.is_symlink() && path.is_dir()));
        if folder {
            complete &= walk(&path, out, keep, depth + 1);
        } else if keep(&path) {
            out.push(path);
        }
    }
    complete
}

/// A Claude transcript (`.jsonl`).
fn is_jsonl(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "jsonl")
}

const MAX_WALK_DEPTH: u32 = 5;

#[cfg(test)]
mod reading_tests {
    use super::Reading;

    /// The 0.2 walk (F6): the first read says it runs, and how far, until
    /// it's done; a pass that starts it again counts from zero.
    #[test]
    fn the_first_read_says_how_far_it_has_got_until_done() {
        let reading = Reading::default();
        assert_eq!(reading.so_far(), None, "nothing runs yet");
        reading.begin();
        assert_eq!(reading.so_far(), Some(0));
        reading.file_read();
        reading.file_read();
        assert_eq!(reading.so_far(), Some(2));
        reading.begin();
        assert_eq!(reading.so_far(), Some(0), "a pass again counts again");
        reading.end();
        assert_eq!(reading.so_far(), None);
    }

    /// F-rc3c-1: from the start until a pass that walked every file is
    /// stored, a reading kept from before may still be replaced.
    #[test]
    fn it_refreshes_from_the_start_until_a_walk_is_stored() {
        let reading = Reading::default();
        assert!(reading.refreshing());
        reading.begin();
        reading.end();
        assert!(
            reading.refreshing(),
            "the first read's end is not a walk stored"
        );
        reading.caught_up();
        assert!(!reading.refreshing());
    }
}

#[cfg(test)]
mod chunk_tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
    use super::session_chunks;
    use juggler_core::quota::{UsageEvent, UsageSource};

    fn event(session: &str, n: usize) -> UsageEvent {
        UsageEvent {
            account: "a".into(),
            session: Some(session.into()),
            ts: i64::try_from(n).unwrap(),
            model: None,
            tokens: juggler_core::model::TokenCounts::default(),
            credits: None,
            usd_est: None,
            source: UsageSource::Transcript,
            confidence: juggler_core::model::Confidence::Measured,
            detail: juggler_core::quota::UsageDetail::default(),
            msg_uuid: Some(format!("{session}-{n}")),
        }
    }

    /// #126: a screen waiting on storage gets it between two chunks, not
    /// after the whole pass (the lock isn't fair; without the pause it went
    /// straight back to the writer).
    #[test]
    fn a_reader_gets_storage_between_chunks() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        let batch: Vec<UsageEvent> = (0..super::STORE_CHUNK * 20)
            .map(|n| event("s", n))
            .collect();
        let reader = {
            let state = std::sync::Arc::clone(&state);
            std::thread::spawn(move || {
                // Once the first chunk is in, wait for storage like a screen.
                loop {
                    let stored = state
                        .storage
                        .lock()
                        .unwrap()
                        .usage()
                        .events_for_account("a", 0)
                        .unwrap()
                        .len();
                    if stored > 0 {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                state
                    .storage
                    .lock()
                    .unwrap()
                    .usage()
                    .events_for_account("a", 0)
                    .unwrap()
                    .len()
            })
        };
        super::store_in_chunks(&state, false, &batch).unwrap();
        let seen = reader.join().unwrap();
        assert!(seen < batch.len(), "the reader waited for all {seen} rows");
    }

    /// QA batch 9: a re-read is written a chunk at a time, and a session's
    /// rows are replaced in one chunk, never split across two.
    #[test]
    fn a_reread_is_chunked_without_splitting_a_session() {
        let mut batch = Vec::new();
        for (session, rows) in [("s1", 3), ("s2", 4), ("s3", 9), ("s4", 2)] {
            batch.extend((0..rows).map(|n| event(session, n)));
        }
        let chunks = session_chunks(&batch, 5);
        let sessions: Vec<Vec<&str>> = chunks
            .iter()
            .map(|chunk| {
                let mut ids: Vec<&str> = chunk
                    .iter()
                    .map(|e| e.session.as_deref().unwrap())
                    .collect();
                ids.dedup();
                ids
            })
            .collect();
        assert_eq!(sessions, [vec!["s1"], vec!["s2"], vec!["s3"], vec!["s4"]]);
        assert_eq!(chunks.iter().map(Vec::len).sum::<usize>(), batch.len());
        // Small sessions share a chunk up to its size.
        let small: Vec<UsageEvent> = ["x", "y", "z"]
            .iter()
            .flat_map(|s| (0..2).map(|n| event(s, n)))
            .collect();
        assert_eq!(
            session_chunks(&small, 4)
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            [4, 2]
        );
    }
}

#[cfg(test)]
mod cadence_tests {
    use super::*;

    /// 0.3.5: a pass that overran its second waits a whole second before
    /// the next, never 1 ms (it kept a core busy on a large setup).
    #[test]
    fn a_pass_that_overran_waits_a_whole_cadence() {
        let cadence = std::time::Duration::from_millis(PASS_EVERY_MS);
        assert_eq!(pause_after(std::time::Duration::from_secs(5)), cadence);
        assert_eq!(pause_after(cadence), cadence);
        assert_eq!(
            pause_after(std::time::Duration::from_millis(300)),
            cadence - std::time::Duration::from_millis(300)
        );
    }

    /// 0.3.5: a file already read to its end isn't handed to the reader
    /// (opened) again; one that grew is, and only what was written since is
    /// read (AJ-E805).
    #[test]
    fn a_file_read_to_its_end_is_skipped_by_its_size() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.jsonl");
        std::fs::write(&path, "{}\n").unwrap();
        let mut ingest = IngestState::default();
        let mut store = Vec::new();
        let readers = crate::transcript_readers::Readers::default();
        let adapter = juggler_adapters::ClaudeCodeAdapter::with_bin("/bin/true");
        let source = Some(Source {
            readers: &readers,
            adapter: &adapter,
        });
        let read = juggler_adapters::transcript_follow::followed_here;
        let start = read();
        let mut tail = || tail_one(source, "a", "transcript", &path, &mut ingest, &mut store);
        tail();
        assert_eq!(read() - start, 3, "a new file is read");
        tail();
        assert_eq!(read() - start, 3, "read to its end: skipped");
        std::fs::write(&path, "{}\n{}\n").unwrap();
        tail();
        assert_eq!(read() - start, 6, "it grew: what was written since");
    }
}

#[cfg(test)]
mod kept_tests {
    //! 0.5.3 (AJ-E805 R3): the running pipeline keeps its state between
    //! passes and stores it at most every `SAVE_EVERY`; a pass on its own
    //! reads and stores storage as before.
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
    use super::*;

    fn stored(state: &Arc<AppState>) -> String {
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .get(INGEST_STATE_KEY)
            .unwrap()
            .unwrap_or_default()
    }

    fn at(offset: u64) -> IngestState {
        let mut ingest = IngestState::default();
        ingest
            .offsets
            .entry("acc".into())
            .or_default()
            .files
            .insert("/t.jsonl".into(), offset);
        ingest
    }

    /// One pass of the running pipeline that moved the offset to `offset`.
    fn pass_to(state: &Arc<AppState>, offset: u64) {
        let (mut ingest, saved) = take_state(state, Keep::Kept);
        ingest
            .offsets
            .entry("acc".into())
            .or_default()
            .files
            .insert("/t.jsonl".into(), offset);
        put_state(state, ingest, saved, Keep::Kept, false);
    }

    #[test]
    fn the_running_pipeline_stores_its_state_at_most_every_save_every() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        // A whole read is stored at once.
        put_state(&state, at(1), None, Keep::Kept, true);
        let first = stored(&state);
        assert!(first.contains("\"/t.jsonl\":1"), "{first}");
        // The passes after it keep their state in memory: nothing is read
        // from storage or written to it (it was every second).
        for offset in 2..=5 {
            pass_to(&state, offset);
        }
        assert_eq!(stored(&state), first, "stored before SAVE_EVERY");
        let in_memory = state
            .usage_kept
            .lock()
            .unwrap()
            .state
            .as_ref()
            .map(|i| i.offsets["acc"].files["/t.jsonl"]);
        assert_eq!(in_memory, Some(5));
        // Once SAVE_EVERY has passed since the first change not stored, the
        // next pass stores it.
        state.usage_kept.lock().unwrap().unsaved_since =
            Some(std::time::Instant::now().checked_sub(SAVE_EVERY).unwrap());
        pass_to(&state, 6);
        assert!(stored(&state).contains("\"/t.jsonl\":6"));
        // A change since is stored on quit.
        pass_to(&state, 7);
        assert!(stored(&state).contains("\"/t.jsonl\":6"));
        save_kept(&state);
        assert!(stored(&state).contains("\"/t.jsonl\":7"));
    }

    #[test]
    fn an_account_forgotten_while_a_pass_runs_is_forgotten_at_once_and_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        put_state(&state, at(1), None, Keep::Kept, true);
        // A pass holds the state when the account's folder changes.
        let (ingest, saved) = take_state(&state, Keep::Kept);
        forget_account_offsets(&state, "acc");
        assert!(!stored(&state).contains("/t.jsonl"));
        put_state(&state, ingest, saved, Keep::Kept, false);
        assert!(!stored(&state).contains("/t.jsonl"));
        let kept = state.usage_kept.lock().unwrap();
        assert!(!kept.state.as_ref().unwrap().offsets.contains_key("acc"));
    }

    #[test]
    fn a_pass_on_its_own_reads_storage_and_stores_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        put_state(&state, at(1), None, Keep::Kept, true);
        // What a test (or anything) wrote to storage is what it reads.
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set(INGEST_STATE_KEY, &serde_json::to_string(&at(9)).unwrap())
            .unwrap();
        let (mut ingest, saved) = take_state(&state, Keep::Stored);
        assert_eq!(ingest.offsets["acc"].files["/t.jsonl"], 9);
        ingest
            .offsets
            .get_mut("acc")
            .unwrap()
            .files
            .insert("/t.jsonl".into(), 10);
        put_state(&state, ingest, saved, Keep::Stored, false);
        assert!(stored(&state).contains("\"/t.jsonl\":10"));
        // It leaves the running pipeline's memory to storage.
        assert!(state.usage_kept.lock().unwrap().state.is_none());
    }
}
