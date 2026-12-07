//! AJ-E2328 req 7: the **ownership check** and its **Repair**, beside the
//! move whose path they reuse.
//!
//! A move before 0.5.1 carried a conversation's record but not the app's
//! ownership of its worktree: the old profile kept it, so the new one made
//! a fresh worktree, the old one's cleanup could remove that, and the
//! moved session couldn't write. The check ([`findings`]) asks the tool's
//! adapter for such conversations among the App profiles AI Juggler knows
//! ([`juggler_adapter::moving::InPlaceMove::splits`]) and for worktrees
//! another profile's cleanup has seen (`also_tidied`), and says each in
//! plain words. Repair ([`repair`]) is the move's own path: the folders
//! quiet first, the two profiles quit by their exact process (never by
//! name, never forced), the adapter's plan made again once they closed,
//! the engine's backup, apply and checks, both started again, and the
//! check run again to prove it held. It never writes inside a worktree;
//! a failure before the apps start again is undone at once.
//!
//! The maintainer's ruling (2026-11-23) on one conversation with two
//! worktrees (the app made a fresh one): the stale one's ownership moves
//! too, never dropped (a folder no profile owns is removed by a cleanup,
//! and may hold unpushed work); the row and the result say both are kept.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::adapter::SharedAdapter;
use juggler_adapter::moving::{
    Appended, LeftWatching, MoveCheck, MovePlan, MoveRequest, MoveSide, Moved, NotesChoice, Split,
};
use juggler_core::words::and_list;
use juggler_handover::moving::{Phase, Stopped, Transaction};

#[path = "moving_watch.rs"]
pub mod watch;

use super::{
    KnownPlace, MoveSystem, Writing, engine, hold_still, lock, moves_dir, new_id, pause,
    place_name, quiet, refused, start_again, still_down, stop_places,
};
use crate::error::{AppError, AppResult, MoveStop, StopClass};
use crate::features::ownership::InstanceKey;
use crate::state::AppState;

/// What the ownership check found, for Settings › Desktop apps.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct OwnershipInfo {
    /// Each app whose conversations move: its version and whether moves
    /// were checked on it.
    pub apps: Vec<MovesCheckedInfo>,
    /// Conversations whose worktree another profile owns (or whose branch
    /// the app has wrong): each one Repair puts right.
    pub findings: Vec<OwnershipFindingInfo>,
    /// Worktrees another profile's cleanup may remove, in words.
    pub tidied: Vec<TidiedInfo>,
    /// AJ-E2329 R9: conversations an older move took to another account
    /// that still watch Artifacts there for comments (each nags on every
    /// resume); Repair stops those.
    pub watches: Vec<WatchFindingInfo>,
    /// Why the check couldn't tell, in words (a format AI Juggler doesn't
    /// know yet); `null` when it could.
    pub unreadable: Option<String>,
}

/// "Claude app 5.11492.5 · moves checked".
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct MovesCheckedInfo {
    /// The host registry's id for the app (its icon).
    pub app_id: String,
    /// The app in words (`Claude app`).
    pub app: String,
    /// Its installed version, when it can be read.
    pub version: Option<String>,
    /// D-179: what a move (and Repair) relies on fits in every profile of
    /// the app, checked on disk now, on whatever version runs.
    pub checked: bool,
    /// What didn't fit, in words (no paths): empty when `checked`.
    pub drift: Vec<String>,
    /// When its formats were last checked (ms since the epoch); `None`
    /// before the first check.
    #[ts(type = "number | null")]
    pub checked_at_ms: Option<i64>,
}

/// One conversation Repair puts right.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct OwnershipFindingInfo {
    /// What Repair takes (the finding's key).
    pub key: String,
    /// The conversation's title, or "A conversation".
    pub title: String,
    /// What is wrong, in plain words.
    pub words: String,
    /// The worktree's folder name.
    pub worktree: String,
    /// The App that holds the conversation (owns the worktree after).
    pub holder: String,
    /// The Apps Repair quits and starts again (those running now).
    pub quits: Vec<String>,
    /// 0.5.1 F90: both Apps it involves, by place id, so the sheet reads
    /// which run when it opens and while it is open (the live source the
    /// rail uses), never this check's snapshot.
    pub apps: Vec<RepairAppInfo>,
    /// What else to know (two worktrees, another profile's cleanup).
    pub notes: Vec<String>,
}

/// AJ-E2329 R9: a conversation an older move took to another account
/// whose Artifacts' comment replies still ask to be restarted there.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct WatchFindingInfo {
    /// What Repair takes (the finding's key).
    pub key: String,
    /// The conversation's title, or "A conversation".
    pub title: String,
    /// What Repair does, in plain words ("Stop 17 Artifacts from asking
    /// to be published again: their comments stay with Claude app ·
    /// Work").
    pub words: String,
    /// Why, as the move screen's "Stays" says it.
    pub stays: String,
    /// The App that holds the conversation now.
    pub holder: String,
    /// The Apps Repair quits and starts again (those running now).
    pub quits: Vec<String>,
    /// The Apps it involves, by place id (read live by the sheet).
    pub apps: Vec<RepairAppInfo>,
    /// Its watches are in a form AI Juggler doesn't know: nothing can be
    /// changed (no Repair), and `words` says so.
    pub unknown: bool,
}

/// 0.5.1 F90: an App a repair involves (it quits it first when it runs).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RepairAppInfo {
    /// Its place id (the places list's `id`).
    pub place_id: String,
    /// Its name ("Claude app · work").
    pub name: String,
}

/// A worktree another profile's cleanup has seen.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TidiedInfo {
    /// The worktree's folder name.
    pub worktree: String,
    /// What to do, in words.
    pub words: String,
}

/// What a Repair did.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct OwnershipRepairedInfo {
    /// The outcome, in words.
    pub words: String,
    /// What else to know.
    pub notes: Vec<String>,
}

/// The App profiles of one tool that the check reads: (place id, place),
/// each instance folder once.
struct Hosts {
    adapter: SharedAdapter,
    places: Vec<(String, KnownPlace)>,
}

impl Hosts {
    fn dirs(&self) -> Vec<PathBuf> {
        self.places
            .iter()
            .filter_map(|(_, p)| p.instance_dir.clone())
            .collect()
    }

    fn place_of(&self, dir: &Path) -> Option<&(String, KnownPlace)> {
        let key = InstanceKey::of(dir);
        self.places.iter().find(|(_, p)| {
            p.instance_dir
                .as_deref()
                .is_some_and(|d| InstanceKey::of(d) == key)
        })
    }
}

/// Every tool that moves in place and has desktop apps, with its App
/// profiles AI Juggler knows.
fn hosts_of(state: &Arc<AppState>) -> Vec<Hosts> {
    let registry = &state.registry;
    let book: Vec<(String, KnownPlace)> = crate::features::places::with_book(state, |book| {
        book.places
            .iter()
            .map(|(id, p)| (id.clone(), p.clone()))
            .collect()
    })
    .unwrap_or_default();
    let mut out = Vec::new();
    for id in registry.ids() {
        let Some(adapter) = registry.get(&id) else {
            continue;
        };
        if adapter.in_place_move().is_none() {
            continue;
        }
        let apps: Vec<String> = adapter.host_apps().into_iter().map(|h| h.id).collect();
        let mut seen: Vec<InstanceKey> = Vec::new();
        let mut places = Vec::new();
        for (pid, place) in &book {
            let Some(dir) = place.instance_dir.as_deref() else {
                continue;
            };
            let key = InstanceKey::of(dir);
            if !apps.contains(&place.app_id) || seen.contains(&key) {
                continue;
            }
            seen.push(key);
            places.push((pid.clone(), place.clone()));
        }
        if !places.is_empty() {
            out.push(Hosts { adapter, places });
        }
    }
    out
}

/// The app's word alone (`Claude app`).
fn app_word(state: &Arc<AppState>, place: &KnownPlace) -> String {
    place_name(
        state,
        &KnownPlace {
            instance: None,
            account_id: None,
            ..place.clone()
        },
    )
}

/// The version of the app `place` runs, as the move's gate reads it.
fn version_of(place: &KnownPlace) -> Option<String> {
    juggler_platform::apps::bundle_version(&place.bundle)
}

fn name_of(state: &Arc<AppState>, hosts: &Hosts, dir: &Path) -> String {
    hosts.place_of(dir).map_or_else(
        || "another profile".to_owned(),
        |(_, p)| place_name(state, p),
    )
}

/// "<profile> also tidies this folder; keep <App> running in it or commit
/// your work" (the maintainer's words).
fn tidied_words(state: &Arc<AppState>, hosts: &Hosts, by: &[PathBuf], owner: &Path) -> String {
    let names: Vec<String> = by.iter().map(|d| name_of(state, hosts, d)).collect();
    format!(
        "{} also {} this folder; keep {} running in it or commit your work",
        and_list(&names),
        if names.len() == 1 { "tidies" } else { "tidy" },
        name_of(state, hosts, owner)
    )
}

/// What is wrong with `split`, in plain words.
fn finding_words(state: &Arc<AppState>, hosts: &Hosts, split: &Split) -> String {
    let holder = name_of(state, hosts, &split.holder);
    let name = &split.worktree;
    let mut words = if split.owner == split.holder {
        format!("{holder} has another branch for its worktree {name} than the one it's on")
    } else {
        format!(
            "Its worktree {name} still belongs to {}, so {holder} can't write there and may make a fresh one",
            name_of(state, hosts, &split.owner)
        )
    };
    if let (Some(branch), true) = (&split.branch, split.branch_differs) {
        if split.owner == split.holder {
            words = format!("{words} ({branch})");
        } else {
            words = format!("{words}; it's on {branch} now");
        }
    }
    words
}

/// The profiles `split` involves: (place id, place), the owner first,
/// each once.
fn involved(hosts: &Hosts, split: &Split) -> Vec<(String, KnownPlace)> {
    let mut out: Vec<(String, KnownPlace)> = Vec::new();
    for dir in [&split.owner, &split.holder] {
        if let Some(one) = hosts.place_of(dir)
            && !out.iter().any(|(id, _)| *id == one.0)
        {
            out.push(one.clone());
        }
    }
    out
}

/// AJ-E2328 req 7, req 9 (c): what the ownership check finds now, with
/// each app's version and whether moves were checked on it. Reads only.
#[must_use]
pub fn findings(state: &Arc<AppState>, system: &dyn MoveSystem) -> OwnershipInfo {
    // One row per app: the version its profiles run, and whether what a
    // move relies on fits in all of them, checked now (D-179: the formats
    // on disk, never the version number).
    let mut info = OwnershipInfo {
        apps: watch::check(state, crate::commands::now_millis(), true),
        ..OwnershipInfo::default()
    };
    for hosts in hosts_of(state) {
        let Some(mover) = hosts.adapter.in_place_move() else {
            continue;
        };
        let dirs = hosts.dirs();
        match mover.splits(&dirs) {
            Ok(splits) => {
                for split in splits {
                    let mut notes = Vec::new();
                    if split.other_worktree.is_some() {
                        notes.push(TWO_WORKTREES.to_owned());
                    }
                    if !split.also_swept_by.is_empty() {
                        notes.push(tidied_words(
                            state,
                            &hosts,
                            &split.also_swept_by,
                            &split.holder,
                        ));
                    }
                    let both = involved(&hosts, &split);
                    let quits = both
                        .iter()
                        .filter(|(id, _)| system.running(state, id).is_some())
                        .map(|(_, p)| place_name(state, p))
                        .collect();
                    let apps = both
                        .iter()
                        .map(|(id, p)| RepairAppInfo {
                            place_id: id.clone(),
                            name: place_name(state, p),
                        })
                        .collect();
                    info.findings.push(OwnershipFindingInfo {
                        key: split.key.clone(),
                        title: split
                            .title
                            .clone()
                            .unwrap_or_else(|| "A conversation".to_owned()),
                        words: finding_words(state, &hosts, &split),
                        worktree: split.worktree.clone(),
                        holder: name_of(state, &hosts, &split.holder),
                        quits,
                        apps,
                        notes,
                    });
                }
            }
            Err(why) => info.unreadable = Some(format!("{why}; update AI Juggler to check it")),
        }
        if let Ok(tidied) = mover.also_tidied(&dirs) {
            for one in tidied {
                info.tidied.push(TidiedInfo {
                    words: tidied_words(state, &hosts, &one.by, &one.owner),
                    worktree: one.worktree,
                });
            }
        }
        for found in mover.left_watching(&moved_by(state, &hosts)) {
            info.watches
                .push(watch_finding(state, &hosts, &found, system));
        }
    }
    info
}

/// AJ-E2329 R9: the committed moves of `hosts`' tool that AI Juggler
/// recorded, oldest first, each with its moved histories' bytes then.
fn moved_by(state: &Arc<AppState>, hosts: &Hosts) -> Vec<Moved> {
    moved_of(state, hosts.adapter.id().as_str())
}

/// AJ-E2329 R9/R11: the committed moves and repairs of `tool` that AI
/// Juggler recorded, oldest first, each with its histories' bytes then.
pub(super) fn moved_of(state: &Arc<AppState>, tool: &str) -> Vec<Moved> {
    let mut all: Vec<Transaction> = Transaction::all(&moves_dir(state))
        .into_iter()
        .filter(|txn| txn.manifest.phase == Phase::Committed && txn.manifest.tool == tool)
        .collect();
    all.sort_by_key(|txn| txn.manifest.created_ms);
    all.into_iter()
        .map(|txn| Moved {
            at_move: txn
                .manifest
                .entries
                .iter()
                .filter_map(|entry| match &entry.before {
                    juggler_handover::moving::state::State::File(file) => {
                        Some((entry.path.clone(), file.size))
                    }
                    _ => None,
                })
                .collect(),
            request: txn.manifest.request,
            plan: txn.manifest.plan,
        })
        .collect()
}

/// AJ-E2329: "17 Artifacts it watches for comments stay with <App>, and
/// their comments are no longer answered automatically: …" (the move
/// screen's "Stays" and the repair's row say it the same way).
pub(crate) fn comment_replies_words(pages: usize, called: &str, source: &str) -> String {
    if pages == 1 {
        format!(
            "1 {called} it watches for comments stays with {source}, and its comments are no longer answered automatically: it belongs to the account that published it"
        )
    } else {
        format!(
            "{pages} {called}s it watches for comments stay with {source}, and their comments are no longer answered automatically: they belong to the account that published them"
        )
    }
}

/// AJ-E2329 R9: `found` as Settings shows it.
fn watch_finding(
    state: &Arc<AppState>,
    hosts: &Hosts,
    found: &LeftWatching,
    system: &dyn MoveSystem,
) -> WatchFindingInfo {
    let source = found.left.as_deref().map_or_else(
        || "the account it left".to_owned(),
        |dir| name_of(state, hosts, dir),
    );
    let holder = found.host.as_deref().map_or_else(
        || "its Claude Code folder".to_owned(),
        |dir| name_of(state, hosts, dir),
    );
    let (n, called) = (found.pages, &found.called);
    let them = if n == 1 {
        format!("1 {called}")
    } else {
        format!("{n} {called}s")
    };
    let words = if found.unknown {
        format!(
            "{them} still ask to be published again here, in a form AI Juggler doesn't know yet, so it can't stop them; their comments stay with {source}"
        )
    } else {
        format!("Stop {them} from asking to be published again: their comments stay with {source}")
    };
    let involved: Vec<(String, KnownPlace)> = found
        .host
        .as_deref()
        .and_then(|dir| hosts.place_of(dir))
        .cloned()
        .into_iter()
        .collect();
    WatchFindingInfo {
        key: found.key.clone(),
        title: found
            .title
            .clone()
            .unwrap_or_else(|| "A conversation".to_owned()),
        words,
        stays: comment_replies_words(n, called, &source),
        holder,
        quits: involved
            .iter()
            .filter(|(id, _)| system.running(state, id).is_some())
            .map(|(_, p)| place_name(state, p))
            .collect(),
        apps: involved
            .iter()
            .map(|(id, p)| RepairAppInfo {
                place_id: id.clone(),
                name: place_name(state, p),
            })
            .collect(),
        unknown: found.unknown,
    }
}

/// 0.5.1 F91: the journal's event that makes a move record a repair of
/// a worktree's ownership (with the conversation's title).
pub(crate) const REPAIR: &str = "repair";

/// 0.5.1 F91: `txn` is a repair of a worktree's ownership (not a move).
pub(crate) fn is_repair(txn: &Transaction) -> bool {
    !txn.notes(REPAIR).is_empty()
}

/// 0.5.3: a repair of an older move's Artifact watches: how many pages it
/// stopped (its note's `watches`); `None` for an ownership repair.
pub(crate) fn repair_watches(txn: &Transaction) -> Option<u32> {
    txn.notes(REPAIR)
        .pop()
        .and_then(|line| line["watches"].as_u64())
        .and_then(|pages| u32::try_from(pages).ok())
}

/// 0.5.1 F91: a repair's conversation, as the check titled it.
pub(crate) fn repair_title(txn: &Transaction) -> Option<String> {
    txn.notes(REPAIR)
        .pop()
        .and_then(|line| line["title"].as_str().map(str::to_owned))
}

/// The repair's note when a conversation has two worktrees.
const TWO_WORKTREES: &str = "This conversation has two worktrees; both are kept";

/// A repair, resolved: the split as found now, the profiles it involves,
/// and the request the engine records (the owner as the source, the
/// holder as the target).
pub(super) struct Repairing {
    pub fix: Fix,
    pub adapter: SharedAdapter,
    pub places: Vec<(String, KnownPlace)>,
    pub request: MoveRequest,
    pub accounts: Vec<String>,
    pub version: Option<String>,
}

/// What a repair puts right.
pub(super) enum Fix {
    /// AJ-E2328: a worktree's ownership.
    Ownership(Split),
    /// AJ-E2329 R10: an older move's watched Artifacts (with the moves it
    /// was found among, for the check after).
    Watches(LeftWatching, Vec<Moved>),
}

impl Fix {
    fn conversation(&self) -> &str {
        match self {
            Self::Ownership(split) => &split.conversation,
            Self::Watches(found, _) => &found.conversation,
        }
    }

    /// The App profile that holds the conversation.
    fn holder(&self) -> Option<&Path> {
        match self {
            Self::Ownership(split) => Some(&split.holder),
            Self::Watches(found, _) => found.host.as_deref(),
        }
    }

    /// The journal's note that makes the record a repair.
    fn note(&self) -> serde_json::Value {
        match self {
            Self::Ownership(split) => {
                serde_json::json!({ "title": split.title, "worktree": split.worktree })
            }
            Self::Watches(found, _) => {
                serde_json::json!({ "title": found.title, "watches": found.pages, "called": found.called })
            }
        }
    }
}

/// Finds the finding `key` (a worktree's split, or an older move's
/// watches) among the profiles AI Juggler knows now.
fn resolve(state: &Arc<AppState>, key: &str) -> AppResult<Repairing> {
    if key.starts_with("watches:") {
        return resolve_watches(state, key);
    }
    for hosts in hosts_of(state) {
        let Some(mover) = hosts.adapter.in_place_move() else {
            continue;
        };
        let splits = mover.splits(&hosts.dirs()).map_err(refused)?;
        let Some(split) = splits.into_iter().find(|s| s.key == key) else {
            continue;
        };
        let places = involved(&hosts, &split);
        let side = |dir: &Path| {
            let place = hosts.place_of(dir).map(|(_, p)| p);
            MoveSide {
                tool_dir: place
                    .and_then(|p| crate::features::places::tool_folder(state, p))
                    .unwrap_or_default(),
                host_dir: Some(dir.to_path_buf()),
                version: place.and_then(version_of),
            }
        };
        let request = MoveRequest {
            conversation: split.conversation.clone(),
            source: side(&split.owner),
            target: side(&split.holder),
            notes: NotesChoice::KeepTarget,
        };
        let version = request.target.version.clone();
        let mut accounts: Vec<String> = places
            .iter()
            .filter_map(|(_, p)| p.account_id.clone())
            .collect();
        accounts.dedup();
        return Ok(Repairing {
            fix: Fix::Ownership(split),
            adapter: hosts.adapter.clone(),
            places,
            request,
            accounts,
            version,
        });
    }
    Err(refused(
        "this worktree's ownership is already right; nothing to repair",
    ))
}

/// AJ-E2329 R10: the older move's watches `key` names, found again now.
/// The request names the holder on both sides (nothing moves).
fn resolve_watches(state: &Arc<AppState>, key: &str) -> AppResult<Repairing> {
    for hosts in hosts_of(state) {
        let Some(mover) = hosts.adapter.in_place_move() else {
            continue;
        };
        let recorded = moved_by(state, &hosts);
        let Some(found) = mover
            .left_watching(&recorded)
            .into_iter()
            .find(|f| f.key == key)
        else {
            continue;
        };
        if found.unknown {
            return Err(refused(
                "this conversation keeps its Artifacts' comment replies in a form AI Juggler doesn't know yet, so nothing was changed",
            ));
        }
        let place = found
            .host
            .as_deref()
            .and_then(|dir| hosts.place_of(dir))
            .cloned();
        let side = MoveSide {
            tool_dir: found.tool_dir.clone(),
            host_dir: found.host.clone(),
            version: place.as_ref().and_then(|(_, p)| version_of(p)),
        };
        let request = MoveRequest {
            conversation: found.conversation.clone(),
            source: side.clone(),
            target: side,
            notes: NotesChoice::KeepTarget,
        };
        let version = request.target.version.clone();
        let places: Vec<(String, KnownPlace)> = place.into_iter().collect();
        let accounts = places
            .iter()
            .filter_map(|(_, p)| p.account_id.clone())
            .collect();
        return Ok(Repairing {
            fix: Fix::Watches(found, recorded),
            adapter: hosts.adapter.clone(),
            places,
            request,
            accounts,
            version,
        });
    }
    Err(refused(
        "it no longer watches Artifacts from the account it left; nothing to repair",
    ))
}

/// Repairs the ownership `key` names (the user's click, after the sheet
/// that names the profiles it quits).
///
/// # Errors
///
/// Refused before anything changed (with why), or a failure after which
/// the repair was undone (with why).
pub fn repair(state: &Arc<AppState>, key: &str) -> AppResult<OwnershipRepairedInfo> {
    let repairing = resolve(state, key)?;
    run_repair(state, &repairing, &super::Real::quiet())
}

fn plan_again(repairing: &Repairing) -> AppResult<MovePlan> {
    let mover = repairing
        .adapter
        .in_place_move()
        .ok_or_else(|| refused("this tool has nothing to repair"))?;
    let plan = match &repairing.fix {
        Fix::Ownership(split) => mover.repair(split, repairing.version.as_deref()),
        Fix::Watches(found, _) => mover.stop_watching(found),
    };
    if plan.can_move() {
        Ok(plan)
    } else {
        Err(refused(juggler_handover::moving::words(&plan.refusals)))
    }
}

/// The check, run again: the split (or the older move's watches) gone.
fn held(repairing: &Repairing) -> MoveCheck {
    let mover = repairing.adapter.in_place_move();
    match &repairing.fix {
        Fix::Ownership(split) => {
            let hosts = [split.owner.clone(), split.holder.clone()];
            let found = mover.map(|m| m.splits(&hosts));
            let pass =
                matches!(&found, Some(Ok(splits)) if !splits.iter().any(|s| s.key == split.key));
            MoveCheck {
                what: format!(
                    "the worktree {} belongs to the profile that holds its conversation",
                    split.worktree
                ),
                pass,
            }
        }
        Fix::Watches(found, recorded) => MoveCheck {
            what: format!(
                "{} no longer watches the {}s of the account it left",
                found.title.as_deref().unwrap_or("the conversation"),
                found.called
            ),
            pass: mover
                .is_some_and(|m| !m.left_watching(recorded).iter().any(|f| f.key == found.key)),
        },
    }
}

/// The repair of resolved `repairing` (the move's path).
#[allow(
    clippy::too_many_lines,
    reason = "the repair, step by step, as the move's"
)]
pub(super) fn run_repair(
    state: &Arc<AppState>,
    repairing: &Repairing,
    system: &dyn MoveSystem,
) -> AppResult<OwnershipRepairedInfo> {
    let plan = plan_again(repairing)?;
    let mover = repairing
        .adapter
        .in_place_move()
        .ok_or_else(|| refused("this tool has nothing to repair"))?;
    let writing = Writing {
        mover,
        dirs: [&repairing.request.source, &repairing.request.target]
            .into_iter()
            .map(|s| s.tool_dir.clone())
            .filter(|d| !d.as_os_str().is_empty())
            .collect(),
        conversations: vec![repairing.fix.conversation().to_owned()],
    };
    let folder = moves_dir(state);
    let places = &repairing.places;
    let mut why_not = juggler_handover::moving::preflight(&plan, &folder);
    why_not.extend(quiet(
        state,
        (places, &repairing.request),
        &repairing.accounts,
        system,
        "Repair",
        &writing,
    ));
    if !why_not.is_empty() {
        return Err(refused(juggler_handover::moving::words(&why_not)));
    }
    let _lock = lock(state, &plan.roots)?;
    let ids: Vec<String> = places.iter().map(|(id, _)| id.clone()).collect();
    let now = juggler_core::model::Timestamp::now().millis();
    let move_id = new_id(now);
    // Held in every AI Juggler before anything quits (AJ-E2320).
    let _hold = crate::features::places::MoveHold::take(state, &ids, &move_id).map_err(refused)?;
    let mut txn = Transaction::begin(
        &folder,
        &move_id,
        repairing.adapter.id().as_str(),
        repairing.request.clone(),
        plan,
        None,
        now,
    )
    .map_err(engine)?;
    txn.remember_places(ids, repairing.accounts.clone())
        .map_err(engine)?;
    // 0.5.1 F91: its row in Moves says it was a repair, of which
    // conversation (the check's title for it).
    txn.note(REPAIR, repairing.fix.note()).map_err(engine)?;
    let stopped_places = match stop_places(
        state,
        (places, &repairing.request),
        system,
        ("repaired", Some(&txn)),
        &writing,
    ) {
        Ok(stopping) => stopping.stopped,
        Err(error) => {
            let _ = txn.undo(
                &Stopped::checked(),
                juggler_core::model::Timestamp::now().millis(),
            );
            let _ = txn.drop_backups();
            return Err(error);
        }
    };
    let stopped = Stopped::checked();
    let fail = |txn: &mut Transaction, words: String, detail: String| -> AppError {
        let untouched = txn.manifest.phase == Phase::Planned;
        if !untouched && let Err(started) = still_down(state, &stopped_places, system) {
            let _ = txn.stop_with(&format!("{detail}; {started}"));
            // AJ-E2319: typed, naming the repair for Undo by its id.
            let mut stop = MoveStop::new(
                StopClass::NeedsYou,
                format!(
                    "{words}, and {started}, so AI Juggler left both profiles as they are now. Quit it, then Undo the repair from the switch screen."
                ),
                detail,
            );
            stop.move_id = Some(txn.manifest.id.clone());
            stop.unchanged = false;
            return stop.into();
        }
        match txn.undo(&stopped, juggler_core::model::Timestamp::now().millis()) {
            Ok(_) => {
                let _ = txn.drop_backups();
                start_again(state, &stopped_places, &repairing.request, system);
                let mut stop = MoveStop::new(
                    StopClass::Transient,
                    format!("{words}, so nothing was changed. Try again in a moment."),
                    detail,
                );
                stop.move_id = Some(txn.manifest.id.clone());
                stop.into()
            }
            Err(error) => {
                let _ = txn.stop_with(&format!("{detail}; undo: {error}"));
                pause(state, &stopped_places);
                let mut stop = MoveStop::new(
                    StopClass::Bug,
                    format!(
                        "{words}. Undoing it didn't finish; both profiles stay closed, and Undo from the switch screen finishes it."
                    ),
                    format!("{detail}; undo: {error}"),
                );
                stop.move_id = Some(txn.manifest.id.clone());
                stop.unchanged = false;
                stop.into()
            }
        }
    };
    // Still closed (one started again meanwhile stops the repair).
    let down = |txn: &mut Transaction| -> AppResult<()> {
        still_down(state, &stopped_places, system)
            .map_err(|started| fail(txn, started.clone(), started))
    };
    // The apps write their files when they quit: plan again.
    let again = plan_again(repairing).and_then(|plan| txn.replan(plan).map_err(engine));
    if let Err(error) = again {
        let words = "the conversation's files changed while the apps closed".to_owned();
        return Err(fail(&mut txn, words, error.to_string()));
    }
    down(&mut txn)?;
    let watched: Vec<PathBuf> = txn.touched().into_iter().map(Path::to_path_buf).collect();
    if let Err(moving) = hold_still(&watched, system) {
        let detail = moving
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let words = "the app's files kept changing after it closed".to_owned();
        return Err(fail(&mut txn, words, detail));
    }
    if let Err(error) = txn.back_up(&stopped) {
        let words = "AI Juggler couldn't back up the app's files".to_owned();
        return Err(fail(&mut txn, words, error.to_string()));
    }
    down(&mut txn)?;
    if let Err(error) = txn.apply(&stopped, 0) {
        let words = "the repair couldn't be made".to_owned();
        return Err(fail(&mut txn, words, error.to_string()));
    }
    let cold = match txn.verify_cold(vec![held(repairing)]) {
        Ok(report) => report,
        Err(error) => {
            let words = "AI Juggler couldn't record its checks of the repair".to_owned();
            return Err(fail(&mut txn, words, error.to_string()));
        }
    };
    if !cold.passed() {
        let words = "a check before reopening failed".to_owned();
        return Err(fail(&mut txn, words, cold.failures().join("; ")));
    }
    start_again(state, &stopped_places, &repairing.request, system);
    // Started again: the app may rewrite its files as it starts; the check
    // runs once more.
    let after = txn
        .verify_opened(&|_| Appended::Bookkeeping, vec![held(repairing)])
        .is_ok_and(|report| report.passed());
    let holder = places
        .iter()
        .find(|(_, p)| {
            p.instance_dir.as_deref().is_some_and(|d| {
                repairing
                    .fix
                    .holder()
                    .is_some_and(|h| InstanceKey::of(d) == InstanceKey::of(h))
            })
        })
        .map_or_else(|| "its profile".to_owned(), |(_, p)| place_name(state, p));
    let words = match (&repairing.fix, after) {
        (Fix::Ownership(split), true) => format!(
            "Repaired: the worktree {} belongs to {holder} now. Its files weren't touched.",
            split.worktree
        ),
        (Fix::Watches(found, _), true) => format!(
            "Repaired: {} no longer {} to be published again on {holder}. Their comments stay with the account that published them; Undo puts it back.",
            if found.pages == 1 {
                format!("1 {}", found.called)
            } else {
                format!("{} {}s", found.pages, found.called)
            },
            if found.pages == 1 { "asks" } else { "ask" }
        ),
        (_, false) => format!(
            "Repaired, but the check after {holder} started again didn't hold; open Settings › Desktop apps to look again."
        ),
    };
    Ok(OwnershipRepairedInfo {
        words,
        notes: txn.manifest.plan.notes.clone(),
    })
}

#[cfg(test)]
#[path = "moving_repair_tests.rs"]
mod tests;
