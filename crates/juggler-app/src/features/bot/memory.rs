//! "Remember …" and "What Bot remembers" (AJ-E3819's UI part, ADR-0037
//! §2.4 and §9): only what the user said, handled by code, no model.
//!
//! - **`call X Y`** keeps Y as the user's name for the record X (an
//!   `alias` preference naming it by id); **`X matters most`** keeps X as
//!   what matters (a `focus` preference); anything else is a `note`, the
//!   user's own words.
//! - **Used in later questions:** a question that says a name the user
//!   gave is read as the record's own name, and the answer's "Looked at"
//!   names the memory (its receipt), with Forget.
//! - **Forget** goes through the app's one forget path
//!   ([`crate::features::ai::memory::forget`]): every version, the
//!   message it came from cleared, the staged backup dropped, and the
//!   sheet shows `FORGET_AND_BACKUPS` word for word.

use std::sync::Arc;

use juggler_core::storage::memory::{
    Actor, Authority, EntityKind, EntityRef, Kind, MemoryError, NewRecord, Priority, Record,
    RecordText, Refusal, Scope, SecretScan, SettingLabel, SourceKind, Tier,
};
use serde::Serialize;

use super::dto::{BotMemoryInfo, BotRowInfo, BotRowKind};
use super::world::World;
use crate::error::{AppError, AppResult};
use crate::features::ai::memory::{FORGET_AND_BACKUPS, RedactionSecrets, memory_error};
use crate::state::AppState;

/// What "What Bot remembers" shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoriesInfo {
    /// The user's names, focus and notes, newest change first.
    pub items: Vec<BotMemoryInfo>,
    /// The forget sheet's backup words, word for word.
    pub forget_and_backups: String,
    /// Watches kept (they are listed in Watches).
    pub watches: u32,
    /// Questions in the conversation.
    pub questions: u32,
}

/// The most memories listed at once (the page is never loaded all).
const LISTED: u32 = 200;

/// The record a memory's `about` names (an alias's or a focus's).
struct Named {
    kind: EntityKind,
    id: String,
    name: String,
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// A stable short key for a note's words.
fn note_key(words: &str) -> String {
    let normal: String = words
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normal.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("note:{hash:016x}")
}

/// The asking words a fact comes wrapped in ("keep in mind that …").
const ASKING: [&str; 19] = [
    "please ",
    "can you ",
    "could you ",
    "bot, ",
    "remember that ",
    "remember: ",
    "remember ",
    "keep in mind that ",
    "keep in mind ",
    "note that ",
    "note: ",
    "don't forget that ",
    "don't forget ",
    "do not forget that ",
    "do not forget ",
    "never forget ",
    "just so you know, ",
    "fyi ",
    "know that ",
];

/// First person turned to Bot's "you" ("I like" → "you like").
fn to_you(word: &str) -> Option<&'static str> {
    Some(match word {
        "i" | "me" => "you",
        "i'm" | "i\u{2019}m" => "you're",
        "i've" | "i\u{2019}ve" => "you've",
        "i'll" | "i\u{2019}ll" => "you'll",
        "i'd" | "i\u{2019}d" => "you'd",
        "my" => "your",
        "mine" => "yours",
        "myself" => "yourself",
        "am" => "are",
        _ => return None,
    })
}

/// 0.5.6 (the coordinator's bar): what "keep in mind that I like short
/// answers" keeps: the fact, in Bot's words to the user ("You like short
/// answers"), the asking words dropped. Idempotent: a fact gives itself
/// back. 0.5.11 (no keyword routing): an alias is kept as said by the
/// model's own `kind` (the `remember` tool), never read from cue words.
#[must_use]
pub fn fact_of(words: &str) -> String {
    let mut said = words.trim();
    while let Some(rest) = ASKING.iter().find_map(|ask| strip_prefix_ci(said, ask)) {
        said = rest.trim_start_matches([' ', ',', ':', '-']).trim_start();
    }
    let said = said.trim_end_matches(['.', '!', ' ']);
    let mut out: Vec<String> = Vec::new();
    let mut after_i = false;
    for word in said.split(' ') {
        let lower = word.to_lowercase();
        let bare = lower.trim_end_matches([',', ';', ':']);
        let tail = &lower[bare.len()..];
        let turned = match (bare, after_i) {
            ("was", true) => Some("were"),
            (bare, _) => to_you(bare),
        };
        after_i = bare == "i";
        out.push(turned.map_or_else(|| word.to_owned(), |t| format!("{t}{tail}")));
    }
    let fact = out.join(" ");
    let mut chars = fact.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// 0.5.9 (AJ-E3873): the one key the user's name is kept under, so a new
/// name replaces the old (its versions kept) and forgetting it forgets it.
pub const NAME_KEY: &str = "name:user";

/// The fact a name is kept as, in Bot's words to the user.
#[must_use]
pub fn name_fact(name: &str) -> String {
    format!("Your name is {}.", name.trim().trim_end_matches('.'))
}

/// 0.5.9 (the coordinator's ruling: no word lists for a language): the
/// one key the language the user wants Bot's answers and reports in is
/// kept under, its value a BCP-47 tag (`de`, `en`, `de-AT`) the model
/// filled in `remember`'s structured `reply_language`. A new one replaces
/// the old (its versions kept), as [`NAME_KEY`].
pub const LANG_KEY: &str = "lang:user";

/// `raw` as a BCP-47-shaped language tag (`de`, `en-US`, `de-AT`,
/// `zh-Hant-TW`): a primary subtag of 2–3 letters, lower case, then
/// subtags of 1–8 letters or digits; none for anything else (a language's
/// name, a sentence, a locale with `_`).
#[must_use]
pub fn lang_tag(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let mut parts = raw.split('-');
    let primary = parts.next()?;
    if !(2..=3).contains(&primary.len()) || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut tag = primary.to_ascii_lowercase();
    for (i, part) in parts.enumerate() {
        if part.is_empty() || part.len() > 8 || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        tag.push('-');
        // A region (`at`, `us`) reads upper case, a script (`hant`) title
        // case, as BCP-47 writes them; the rest as given.
        if i == 0 && part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()) {
            tag.push_str(&part.to_ascii_uppercase());
        } else {
            tag.push_str(part);
        }
    }
    Some(tag)
}

/// The language a tag names, for the user's card ("German"); the tag
/// itself for one without a name here.
#[must_use]
pub fn lang_name(tag: &str) -> String {
    let primary = tag.split('-').next().unwrap_or(tag).to_ascii_lowercase();
    let name = match primary.as_str() {
        "de" => "German",
        "en" => "English",
        "fr" => "French",
        "es" => "Spanish",
        "it" => "Italian",
        "nl" => "Dutch",
        "pt" => "Portuguese",
        _ => return tag.to_owned(),
    };
    name.to_owned()
}

/// The fact a language is kept as, in Bot's words to the user.
#[must_use]
pub fn lang_fact(tag: &str) -> String {
    format!("You want my answers and reports in {}.", lang_name(tag))
}

/// What "Remember …" keeps, before it is written.
/// The key `words` would be kept under (an alias's, the focus, or a
/// note's), before anything is written: a turn names its memory when it is
/// kept, never by rewriting it after (a rewritten row's old bytes would
/// outlive a forget in the file's free space).
#[must_use]
pub fn key_for(world: &World, words: &str) -> String {
    key_for_told(world, words, Told::default())
}

/// [`key_for`] for what the model's `remember` call said the memory is.
#[must_use]
pub fn key_for_told(world: &World, words: &str, told: Told<'_>) -> String {
    record_for(words, told, "", world.now_ms).subject_key
}

/// What the user told Bot in the chat turn `turn`: permanent (long tier,
/// global), the user's own authority.
fn told(
    (kind, key): (Kind, String),
    text: RecordText,
    entities: Vec<EntityRef>,
    payload: serde_json::Value,
    (turn, now_ms): (&str, i64),
) -> NewRecord {
    NewRecord {
        subject_key: key,
        kind,
        scope: Scope::Global,
        tier: Tier::Long,
        priority: Priority::Normal,
        authority: Authority::User,
        source: SourceKind::ChatTurn,
        source_id: Some(turn.to_owned()),
        engine: None,
        confidence: 1.0,
        as_of_ms: now_ms,
        source_rev: None,
        text,
        payload,
        expires_ms: None,
        entities,
    }
}

/// The kind of memory the model's `remember` call keeps (0.5.11: its
/// typed field, never a cue word). Bot memory v2 §4: typed once here, so
/// no code matches the words; [`Slot::word`] is what is stored and what
/// the tool offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// The user's own name for the record it is about.
    Alias,
    /// The record it is about matters most.
    Focus,
    /// Anything else the user said.
    Note,
}

impl Slot {
    /// Every kind, the tool's order.
    pub const ALL: [Self; 3] = [Self::Alias, Self::Focus, Self::Note];

    /// Its word, as stored (the record's `slot`) and as the tool offers it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Alias => "alias",
            Self::Focus => "focus",
            Self::Note => "note",
        }
    }

    /// The kind `word` says (any case), none for any other word.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|slot| slot.word().eq_ignore_ascii_case(word.trim()))
    }

    /// Whether it needs the record it is about (an alias or a focus).
    #[must_use]
    pub const fn needs_about(self) -> bool {
        !matches!(self, Self::Note)
    }
}

/// 0.5.11 (no keyword routing): what the model's `remember` call said a
/// memory is, its `kind` (`alias`, `focus` or `note`) and the record its
/// `about` names. Without them the memory is a note: no cue word ("call
/// X Y", "X matters most") makes it an alias or a focus.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told<'a> {
    /// The model's kind of memory; none: a note.
    pub slot: Option<Slot>,
    /// The record it is about (an alias's or a focus's).
    pub about: Option<&'a crate::features::ai::tools::Issued>,
}

impl Told<'_> {
    /// The record `about` names, as a name may be kept for it (a session,
    /// a project or a pool).
    fn named(&self) -> Option<Named> {
        use crate::features::ai::tools::RefKind;
        let about = self.about?;
        let kind = match about.kind {
            RefKind::Session => EntityKind::Session,
            RefKind::Project => EntityKind::Project,
            RefKind::Pool => EntityKind::Pool,
            _ => return None,
        };
        Some(Named {
            kind,
            id: about.id.clone(),
            name: about.name.clone(),
        })
    }
}

fn record_for(words: &str, by: Told<'_>, turn: &str, now_ms: i64) -> NewRecord {
    // A name kept for a record (`alias`) or what matters most (`focus`):
    // a preference naming the record by id.
    let preference = |slot: &str, key: String, named: &Named, label: SettingLabel| {
        told(
            (Kind::Preference, key),
            RecordText::Setting(label),
            vec![EntityRef {
                kind: named.kind,
                id: named.id.clone(),
            }],
            serde_json::json!({ "slot": slot, "about": named.name }),
            (turn, now_ms),
        )
    };
    let alias = |named: &Named, label| {
        let key = format!("alias:{}:{}", named.kind.as_str(), named.id);
        preference("alias", key, named, label)
    };
    let focus = |named: &Named| {
        SettingLabel::new(&named.name)
            .map(|label| preference("focus", "focus:global".to_owned(), named, label))
    };
    let note = || {
        told(
            (Kind::Note, note_key(words)),
            RecordText::Trusted(words.to_owned()),
            Vec::new(),
            serde_json::json!({ "slot": "note" }),
            (turn, now_ms),
        )
    };
    // The model's own kind, when it gave what that kind needs.
    let label = SettingLabel::new(
        words
            .trim()
            .trim_matches(['"', '\u{201c}', '\u{201d}', '.'])
            .trim(),
    );
    match (by.slot, by.named()) {
        (Some(Slot::Alias), Some(named)) => {
            if let Some(label) = label {
                return alias(&named, label);
            }
        }
        (Some(Slot::Focus), Some(named)) => {
            if let Some(record) = focus(&named) {
                return record;
            }
        }
        _ => {}
    }
    note()
}

/// A stored record as the window shows it.
#[must_use]
pub fn info_of(record: &Record, versions: u32) -> BotMemoryInfo {
    let slot = record
        .payload
        .get("slot")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("note")
        .to_owned();
    let about = record
        .payload
        .get("about")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let about_kind = record
        .subject_key
        .split(':')
        .nth(1)
        .filter(|_| slot == "alias")
        .map(str::to_owned);
    BotMemoryInfo {
        key: record.subject_key.clone(),
        slot,
        text: record.text.clone(),
        about,
        about_kind,
        at_ms: record.as_of_ms,
        used: u32::try_from(record.use_count).unwrap_or(0),
        versions,
    }
}

/// Keeps what the user said after "Remember", from the turn `turn`.
/// `Ok(None)`: the gate refused it (a key or password, too long).
///
/// # Errors
///
/// Storage failures; the store's writer isn't this process's.
pub fn remember(
    state: &Arc<AppState>,
    world: &World,
    words: &str,
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    remember_told(state, world, words, Told::default(), turn)
}

/// [`remember`] for what the model's `remember` call said the memory is
/// ([`Told`]): its kind and the record it is about.
///
/// # Errors
///
/// As [`remember`].
pub fn remember_told(
    state: &Arc<AppState>,
    world: &World,
    words: &str,
    told: Told<'_>,
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    in_store(state, |storage, writer, graph| {
        told_linked_in(storage, writer, world, (words, told), turn, graph)
    })
}

/// Runs `write` with the store, this process's memory writer and Bot's
/// world graph in hand.
fn in_store(
    state: &Arc<AppState>,
    write: impl FnOnce(
        &juggler_core::storage::Storage,
        &juggler_core::storage::memory::KindWriter,
        Option<&gyrus::Graph>,
    ) -> AppResult<Option<BotMemoryInfo>>,
) -> AppResult<Option<BotMemoryInfo>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let graph = state.world.graph();
    state
        .memory_writers
        .with_memory(|writer| write(&storage, writer, graph))
        .ok_or_else(|| AppError::Validation {
            subject: "memory",
            message: "unavailable".to_owned(),
        })?
}

/// 0.5.9 (AJ-E3873): keeps `name`, what the user asks to be called (the
/// `remember` tool's structured `name`), from the turn `turn`: one note
/// under [`NAME_KEY`], its value the name itself, so a new name replaces
/// the old (its versions kept). `Ok(None)`: the gate refused it.
///
/// # Errors
///
/// As [`remember`].
pub fn remember_name(
    state: &Arc<AppState>,
    world: &World,
    name: &str,
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    told_and_kept(
        state,
        world,
        &name_record(name, turn, world.now_ms),
        NAME_KEY,
    )
}

/// Keeps `record`, what the user told about themselves under `key`, and
/// its State on the user's node once the gate took it.
fn told_and_kept(
    state: &Arc<AppState>,
    world: &World,
    record: &NewRecord,
    key: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    let kept = in_store(state, |storage, writer, graph| {
        write_record(storage, writer, world, record, graph)
    })?;
    if kept.is_some() {
        told_as_state(state, key);
    }
    Ok(kept)
}

/// The record a name is kept as: a note under [`NAME_KEY`], in Bot's
/// words to the user, the name itself in its payload.
#[must_use]
pub fn name_record(name: &str, turn: &str, now_ms: i64) -> NewRecord {
    let name = name.trim();
    told(
        (Kind::Note, NAME_KEY.to_owned()),
        RecordText::Trusted(name_fact(name)),
        Vec::new(),
        serde_json::json!({ "slot": "name", "value": name }),
        (turn, now_ms),
    )
}

/// 0.5.9: keeps `tag`, the language the user wants Bot's answers and
/// reports in (the `remember` tool's structured `reply_language`, already
/// a checked tag), from the turn `turn`: one note under [`LANG_KEY`], its
/// value the tag, so a new one replaces the old (its versions kept).
/// `Ok(None)`: the gate refused it.
///
/// # Errors
///
/// As [`remember`].
pub fn remember_lang(
    state: &Arc<AppState>,
    world: &World,
    tag: &str,
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    told_and_kept(
        state,
        world,
        &lang_record(tag, turn, world.now_ms),
        LANG_KEY,
    )
}

/// 0.5.11: what each kind the user tells about themselves is called, in
/// each language Bot answers in (a label and its forms, lower case): its
/// record's words are Bot's English sentence ("Your name is Rosa."), so a
/// German ask ("vergiss meinen Namen") finds it only by these.
pub const TOLD_LABELS: [(&str, &[(&str, &str)]); 2] = [
    (NAME_KEY, &[("en", "name"), ("de", "name"), ("de", "namen")]),
    (LANG_KEY, &[("en", "language"), ("de", "sprache")]),
];

/// The labels of the kind `key` is kept as (none for most).
pub fn labels_of(key: &str) -> impl Iterator<Item = &'static str> {
    TOLD_LABELS
        .iter()
        .filter(move |(told, _)| *told == key)
        .flat_map(|(_, labels)| labels.iter().map(|(_, label)| *label))
}

/// 0.5.10 (Bot memory v2 §10a): the predicates the user's name and
/// language are States of, on their own node (functional: a new one
/// closes the old).
const TOLD_STATES: [(&str, &str); 2] = [(NAME_KEY, NAME_IS), (LANG_KEY, LANGUAGE_IS)];
/// The registry's predicate for the user's name.
pub const NAME_IS: &str = "name_is";
/// The registry's predicate for the language the user wants.
pub const LANGUAGE_IS: &str = "language_is";

/// The words a told record's State holds: the name itself, or the
/// language's name with its tag ("German (de)", read back by
/// [`lang_of_state`]).
fn state_words(record: &Record) -> Option<String> {
    let value = record
        .payload
        .get("value")
        .and_then(serde_json::Value::as_str)?
        .trim();
    if value.is_empty() {
        return None;
    }
    Some(if record.subject_key == LANG_KEY {
        format!("{} ({})", lang_name(value), lang_tag(value)?)
    } else {
        value.to_owned()
    })
}

/// The tag a `language_is` State's words hold ("German (de)" → `de`).
#[must_use]
pub fn lang_of_state(words: &str) -> Option<String> {
    let inner = words.trim().strip_suffix(')')?.rsplit_once('(')?.1;
    lang_tag(inner)
}

/// The told record under `subject_key` (the user's name or language) as
/// its State on the user's own node, `derived_from` the record's node so
/// forgetting the record forgets it (every version), in one short hold.
fn told_as_state(state: &Arc<AppState>, subject_key: &str) {
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let _ = told_state_in(state, &storage, subject_key);
}

/// [`told_as_state`] with the store in hand; whether a State was written.
fn told_state_in(
    state: &Arc<AppState>,
    storage: &juggler_core::storage::Storage,
    subject_key: &str,
) -> bool {
    use crate::features::ai::world::gate::{Candidate, Named, Provenance, What, Words, Written};
    use crate::features::ai::world::{link::USER_KEY, memories};
    let Some((_, predicate)) = TOLD_STATES.iter().find(|(key, _)| *key == subject_key) else {
        return false;
    };
    let Some(record) = storage.memory().current(subject_key).ok().flatten() else {
        return false;
    };
    let Some(words) = state_words(&record) else {
        return false;
    };
    let Some(snap) = state.world.ready(state, storage) else {
        return false;
    };
    let candidate = Candidate {
        what: What::State {
            predicate: (*predicate).to_owned(),
            subject: Named::key(USER_KEY),
            object: None,
            value: Some(Words::trusted(&words)),
        },
        at_ms: record.as_of_ms,
        provenance: Provenance::User {
            turn: record
                .source_id
                .clone()
                .unwrap_or_else(|| record.id.clone()),
        },
    };
    let zone = crate::features::schedule::zone::local();
    let (mut batch, written) = memories::batch_for(
        &snap,
        storage.world(),
        &crate::features::ai::world::pack::NoAliases,
        &zone,
        &[candidate],
    );
    drop(snap);
    let key = match written.first() {
        Some(
            Written::Added(key)
            | Written::Counted(key)
            | Written::Superseded(key)
            | Written::Known(key),
        ) => key.clone(),
        _ => return false,
    };
    batch.link(gyrus::NewLink::new(
        &key,
        DERIVED_FROM,
        &juggler_core::storage::memory::world::memory_key(&record.subject_id),
        "said",
    ));
    state
        .world
        .write_counted(state, storage, &batch, record.as_of_ms)
        .0
        > 0
}

/// The link a told State keeps to its record's node.
const DERIVED_FROM: &str = "derived_from";

/// The user's name and language kept before 0.5.10, as their States (the
/// settings' one-time pass, [`crate::features::ai::world::stated::migrate`]);
/// how many were written.
pub fn told_states_all(state: &Arc<AppState>, storage: &juggler_core::storage::Storage) -> usize {
    TOLD_STATES
        .iter()
        .filter(|(key, _)| told_state_in(state, storage, key))
        .count()
}

/// The record a language is kept as: a note under [`LANG_KEY`], in Bot's
/// words to the user, the tag itself in its payload.
#[must_use]
pub fn lang_record(tag: &str, turn: &str, now_ms: i64) -> NewRecord {
    let tag = tag.trim();
    told(
        (Kind::Note, LANG_KEY.to_owned()),
        RecordText::Trusted(lang_fact(tag)),
        Vec::new(),
        serde_json::json!({ "slot": "lang", "value": tag }),
        (turn, now_ms),
    )
}

/// AJ-E3871: keeps a note under `key` the user's own click or words set
/// (setting AI Juggler up with Bot), in Bot's words to them, `payload`
/// its state; from the chat turn `turn` when a turn's draft set it.
/// `Ok(None)`: the gate refused it.
///
/// # Errors
///
/// As [`remember`].
pub fn keep_note(
    state: &Arc<AppState>,
    (key, text): (&str, String),
    payload: serde_json::Value,
    turn: Option<&str>,
    now_ms: i64,
) -> AppResult<Option<BotMemoryInfo>> {
    let mut record = told(
        (Kind::Note, key.to_owned()),
        RecordText::Trusted(text),
        Vec::new(),
        payload,
        (turn.unwrap_or_default(), now_ms),
    );
    record.source_id = turn.map(str::to_owned);
    let world = World {
        now_ms,
        ..World::default()
    };
    in_store(state, |storage, writer, graph| {
        write_record(storage, writer, &world, &record, graph)
    })
}

/// The language tag the user asked Bot to answer and report in (the
/// [`LANG_KEY`] note's value), when they did.
#[must_use]
pub fn kept_lang(storage: &juggler_core::storage::Storage) -> Option<String> {
    storage
        .memory()
        .current(LANG_KEY)
        .ok()
        .flatten()
        .and_then(|record| {
            record
                .payload
                .get("value")
                .and_then(serde_json::Value::as_str)
                .and_then(lang_tag)
        })
}

/// Tests: the record `name` names in `world`, as the model's `remember`
/// call passes it in `about`: a session called that, else a project, else
/// a pool, else a session whose label starts with it.
#[cfg(test)]
#[allow(clippy::panic, reason = "a test helper: no such record fails the test")]
pub(crate) fn about_record(world: &World, name: &str) -> crate::features::ai::tools::Issued {
    use crate::features::ai::tools::{Issued, RefKind};
    let issued = |kind: RefKind, id: &str, title: &str| Issued {
        kind,
        id: id.to_owned(),
        name: title.to_owned(),
    };
    if let Some(row) = world.sessions.iter().find(|r| r.title == name) {
        return issued(RefKind::Session, &row.id, &row.title);
    }
    if let Some(project) = world.projects.iter().find(|p| p.name == name) {
        return issued(RefKind::Project, &project.id, &project.name);
    }
    for row in world.sessions.iter().chain(&world.tasks) {
        if let (Some(id), Some(project)) = (&row.project_id, &row.project)
            && project == name
        {
            return issued(RefKind::Project, id, project);
        }
    }
    if let Some(row) = world.pools.iter().find(|r| r.title == name) {
        return issued(RefKind::Pool, &row.id, &row.title);
    }
    let row = world
        .sessions
        .iter()
        .find(|r| r.title.split(" \u{b7} ").next() == Some(name))
        .unwrap_or_else(|| panic!("no record is called {name}"));
    issued(RefKind::Session, &row.id, &row.title)
}

/// Tests: what the model's `remember` call with `kind` (`alias` or
/// `focus`) keeps about the record `name` names.
///
/// # Errors
///
/// As [`remember`].
#[cfg(test)]
pub(crate) fn remember_about(
    state: &Arc<AppState>,
    world: &World,
    (kind, name, words): (&str, &str, &str),
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    let about = about_record(world, name);
    let told = Told {
        slot: Slot::of(kind),
        about: Some(&about),
    };
    remember_told(state, world, words, told, turn)
}

/// Tests: what the model's `remember` call with `kind: alias` keeps, the
/// user's `alias` for the record `name` names.
///
/// # Errors
///
/// As [`remember`].
#[cfg(test)]
pub(crate) fn remember_alias(
    state: &Arc<AppState>,
    world: &World,
    (name, alias): (&str, &str),
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    remember_about(state, world, ("alias", name, alias), turn)
}

/// Tests: [`remember_alias`] with the store and the writer in hand.
///
/// # Errors
///
/// As [`remember`].
#[cfg(test)]
pub(crate) fn remember_alias_in(
    storage: &juggler_core::storage::Storage,
    writer: &juggler_core::storage::memory::KindWriter,
    world: &World,
    (name, alias): (&str, &str),
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    let about = about_record(world, name);
    let told = Told {
        slot: Some(Slot::Alias),
        about: Some(&about),
    };
    told_linked_in(storage, writer, world, (alias, told), turn, None)
}

/// [`remember`] with the store and the writer in hand.
///
/// # Errors
///
/// As [`remember`].
pub fn remember_in(
    storage: &juggler_core::storage::Storage,
    writer: &juggler_core::storage::memory::KindWriter,
    world: &World,
    words: &str,
    turn: &str,
) -> AppResult<Option<BotMemoryInfo>> {
    remember_linked_in(storage, writer, world, words, turn, None)
}

/// [`remember_in`], the record's node and links in Bot's world model
/// written in the same transaction (ADR-0038 §1) when `graph` is given and
/// its tables are there: a `memory` node, its alias the user's own name for
/// the record, `about` each entity it names.
///
/// # Errors
///
/// As [`remember`].
pub fn remember_linked_in(
    storage: &juggler_core::storage::Storage,
    writer: &juggler_core::storage::memory::KindWriter,
    world: &World,
    words: &str,
    turn: &str,
    graph: Option<&gyrus::Graph>,
) -> AppResult<Option<BotMemoryInfo>> {
    told_linked_in(
        storage,
        writer,
        world,
        (words, Told::default()),
        turn,
        graph,
    )
}

/// [`remember_linked_in`] for what the model's `remember` call said the
/// memory is ([`Told`]).
fn told_linked_in(
    storage: &juggler_core::storage::Storage,
    writer: &juggler_core::storage::memory::KindWriter,
    world: &World,
    (words, told): (&str, Told<'_>),
    turn: &str,
    graph: Option<&gyrus::Graph>,
) -> AppResult<Option<BotMemoryInfo>> {
    if RedactionSecrets.finds_secret(words) {
        return Ok(None);
    }
    let record = record_for(words, told, turn, world.now_ms);
    write_record(storage, writer, world, &record, graph)
}

/// Writes `record` through the gate, its node and links in Bot's world
/// model in the same transaction when `graph` is given; the memory kept.
fn write_record(
    storage: &juggler_core::storage::Storage,
    writer: &juggler_core::storage::memory::KindWriter,
    world: &World,
    record: &NewRecord,
    graph: Option<&gyrus::Graph>,
) -> AppResult<Option<BotMemoryInfo>> {
    let store = storage.memory();
    let linked = graph.filter(|_| storage.world().installed());
    let written = match linked {
        Some(graph) => {
            let alias = (record.kind == Kind::Preference
                && record.subject_key.starts_with("alias:"))
            .then(|| record.text.as_str().to_owned());
            let link = |w: &juggler_core::storage::memory::Remembered| {
                crate::features::ai::world::link::record_batch(
                    &crate::features::ai::world::link::MemoryFacts {
                        subject_id: &w.subject_id,
                        kind: record.kind,
                        tier: record.tier,
                        priority: record.priority.as_i64(),
                        authority: record.authority,
                        untrusted: record.text.is_untrusted(),
                        as_of_ms: record.as_of_ms,
                        alias: alias.as_deref(),
                        text: record.text.as_str(),
                        entities: &record.entities,
                    },
                )
                .unwrap_or_default()
            };
            store.remember_linked(
                writer,
                &RedactionSecrets,
                record,
                graph,
                &link,
                world.now_ms,
            )
        }
        None => store.remember(writer, &RedactionSecrets, record, world.now_ms),
    };
    match written {
        Ok(_) => {}
        Err(MemoryError::Refused(
            Refusal::Secret | Refusal::TextBounds | Refusal::PreferenceShape,
        )) => return Ok(None),
        Err(other) => return Err(memory_error(other)),
    }
    let current = store.current(&record.subject_key).map_err(memory_error)?;
    let versions = store
        .history(&record.subject_key)
        .map_or(0, |h| u32::try_from(h.len().saturating_sub(1)).unwrap_or(0));
    Ok(current.map(|r| info_of(&r, versions)))
}

/// The user's names in a question, read as the records' own names, and
/// the memories that did it (the receipt).
#[must_use]
pub fn with_aliases(
    state: &AppState,
    world: &World,
    question: &str,
) -> (String, Vec<(BotMemoryInfo, String)>) {
    let Ok(storage) = state.storage.lock() else {
        return (question.to_owned(), Vec::new());
    };
    let store = storage.memory();
    let Ok(prefs) = store.current_of_kind(Kind::Preference, None, LISTED) else {
        return (question.to_owned(), Vec::new());
    };
    let mut text = question.to_owned();
    let mut used = Vec::new();
    for record in prefs.iter().filter(|r| r.subject_key.starts_with("alias:")) {
        let alias = record.text.to_lowercase();
        let lower = text.to_lowercase();
        if lower.len() != text.len() {
            continue;
        }
        let Some(at) = lower.find(&alias) else {
            continue;
        };
        let mut parts = record.subject_key.splitn(3, ':').skip(1);
        let (Some(kind), Some(id)) = (parts.next(), parts.next()) else {
            continue;
        };
        let name = match kind {
            "session" => world
                .sessions
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.title.clone()),
            "project" => world.project_name(id),
            "pool" => world.pool_name(id),
            _ => None,
        };
        let Some(name) = name else {
            continue;
        };
        // "the api agent" → "web": the alias's own words are replaced,
        // a leading "the" with them.
        let mut start = at;
        if text[..at].to_lowercase().ends_with("the ") {
            start = at - 4;
        }
        text = format!("{}{}{}", &text[..start], name, &text[at + alias.len()..]);
        used.push((info_of(record, 0), record.subject_id.clone()));
        let _ = store.touch(&[record.id.as_str()], world.now_ms);
    }
    (text, used)
}

/// A memory as a citable record (AJ-E3832 G9): its id the subject's
/// random id, its words the user's own.
#[must_use]
pub fn row_of(record: &Record) -> BotRowInfo {
    let info = info_of(record, 0);
    BotRowInfo {
        at_ms: Some(record.as_of_ms),
        about: info.about,
        memory_key: Some(record.subject_key.clone()),
        ..super::world::empty_row(BotRowKind::Memory, record.subject_id.clone(), info.text)
    }
}

/// A memory as it stands now, by its subject key, or by its random subject
/// id written `subject:<id>` (a kept turn's memory row); `None`: forgotten.
#[must_use]
pub fn current(storage: &juggler_core::storage::Storage, key: &str) -> Option<BotMemoryInfo> {
    let store = storage.memory();
    match key.strip_prefix("subject:") {
        Some(subject) => store.current_by_subject(subject),
        None => store.current(key),
    }
    .ok()
    .flatten()
    .map(|record| info_of(&record, 0))
}

/// Every memory the user stated, for "What Bot remembers".
///
/// # Errors
///
/// Storage failures.
pub fn list(state: &Arc<AppState>) -> AppResult<BotMemoriesInfo> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let store = storage.memory();
    let mut items: Vec<(i64, BotMemoryInfo)> = Vec::new();
    for kind in [Kind::Preference, Kind::Note] {
        for record in store
            .current_of_kind(kind, None, LISTED)
            .map_err(memory_error)?
        {
            let versions = store
                .history(&record.subject_key)
                .map_or(0, |h| u32::try_from(h.len().saturating_sub(1)).unwrap_or(0));
            items.push((record.created_ms, info_of(&record, versions)));
        }
    }
    items.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let watches = super::commands::kept_watches(&storage);
    let questions = storage.chat().count().map_or(0, |c| c.turns);
    Ok(BotMemoriesInfo {
        items: items.into_iter().map(|(_, info)| info).collect(),
        forget_and_backups: FORGET_AND_BACKUPS.to_owned(),
        watches,
        questions,
    })
}

/// The keys "What Bot remembers" may forget: what the user stated to Bot
/// (an alias, a focus, a note) and the feed's More or Less like this
/// (`feed:`, AJ-E3713: the user's own preference, kept from Home's feed).
// 0.5.9 (AJ-E3873, AJ-E3878): the name and the reply language are the
// user's own words about themselves: shown as told, and forgotten like any
// other (the card then drops them).
// AJ-E3871: setting AI Juggler up with Bot (`setup:user`) is the user's
// own too: forgetting it makes the walk offerable again.
const FORGETTABLE: &[&str] = &[
    "alias:", "focus:", "note:", "feed:", "name:", "lang:", "setup:",
];

/// Whether `key` is a memory the user stated (Forget's own rule).
#[must_use]
pub fn forgettable(key: &str) -> bool {
    FORGETTABLE.iter().any(|prefix| key.starts_with(prefix))
}

/// Forgets one memory, every version of it (ADR-0037 §1.5), through the
/// store's one forget.
///
/// # Errors
///
/// Not a memory the user stated; the store's refusal; storage.
pub fn forget(state: &Arc<AppState>, key: &str) -> AppResult<()> {
    if !forgettable(key) {
        return Err(AppError::Validation {
            subject: "memory",
            message: "not_a_memory".to_owned(),
        });
    }
    crate::features::ai::memory::forget(state, key, &Actor::User)?;
    Ok(())
}
