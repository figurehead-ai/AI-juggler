//! AJ-E3102: the two parts of the relation-count cache, built from their
//! sources by the rules the lists narrow by (`features::sessions::rows`):
//! a session AI Juggler ran is on its launch settings' folder and that
//! folder's CLI App and Account; one another app started is on the
//! folder whose files hold it, the desktop App it was last seen in (else
//! its folder's CLI App), and the project its folder is in. Only AI
//! Juggler's sessions are in a pool (AJ-E3104).

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{EntityKind, KINDS, Part, PartKind, Row};
use crate::commands::lock_storage_arc;
use crate::error::AppResult;
use crate::features::conversations::by_relation::ByRelation;
use crate::state::AppState;

/// The part `kind`, read now.
///
/// # Errors
///
/// Storage errors; a poisoned lock.
pub fn part(state: &Arc<AppState>, kind: PartKind) -> AppResult<Part> {
    match kind {
        PartKind::Own => own(state),
        PartKind::Outside => outside(state),
    }
}

/// Each folder's Account, where its sign-in was read (as an Account's
/// list narrows: folders not removed).
fn accounts_of_folders(
    storage: &juggler_core::storage::Storage,
) -> AppResult<BTreeMap<String, String>> {
    Ok(storage
        .subscriptions()
        .folders()?
        .into_iter()
        .filter_map(|(folder, account)| Some((folder, account?)))
        .collect())
}

/// A row from what each kind's entity is.
fn row(of: [(EntityKind, Option<String>); KINDS - 1], live: bool, archived: bool) -> Row {
    let mut out = Row {
        live,
        archived,
        ..Row::default()
    };
    out.of[EntityKind::All.index()] = Some(String::new());
    for (kind, value) in of {
        out.of[kind.index()] = value;
    }
    out
}

/// AI Juggler's sessions: one narrow pass over `instances` (no JSON
/// read), joined in memory to their folders, as History joins them.
fn own(state: &Arc<AppState>) -> AppResult<Part> {
    // The stamps first: whatever changes while this reads makes the part
    // stale at once, never silently included or missed.
    let events = state.relations.snapshot();
    let (stored, facets, accounts, recipes, lifecycle, signed_in, pools, pool_facts) = {
        let storage = lock_storage_arc(state)?;
        let relations = storage.relations();
        let (accounts, recipes) =
            crate::features::sessions::read_model::session_join_indexes(&storage)?;
        (
            relations.stamps()?,
            relations.session_facets()?,
            accounts,
            recipes,
            storage.sessions().lifecycle_latest().unwrap_or_default(),
            accounts_of_folders(&storage)?,
            crate::features::pools::members::memberships(&storage)?,
            crate::features::pools::members::facts(&storage)?,
        )
    };
    // rc22 (A3): a desktop profile's own sessions are its App's; D-159:
    // so is an ended one its records name.
    let desktop = crate::features::places::desktop_apps(state);
    let rows = facets.into_iter().map(|facet| {
        let (folder, _, tool, _) = crate::features::sessions::read_model::resolved_join(
            &recipes,
            &accounts,
            &facet.launch_settings,
        );
        let live = juggler_core::model::SessionStatus::parse(&facet.status)
            .is_some_and(crate::features::sessions::read_model::is_active);
        let archived = lifecycle
            .get(&facet.id)
            .is_some_and(|(event, _)| event == "archived");
        // Its first pool, as the pools' lists show it (D-62: the
        // resolver over its member rules).
        let mut placed = pool_facts
            .get(&juggler_core::model::SessionId::new(facet.id.clone()))
            .map(|facts| pools.resolve(facts).placements)
            .unwrap_or_default()
            .into_iter()
            .map(|place| place.pool_id);
        let pool = placed.next();
        let more_pools: Vec<String> = placed.collect();
        let mut out = row(
            [
                (EntityKind::Project, facet.project),
                (
                    EntityKind::App,
                    // D-159: running, where it runs; ended, the desktop App
                    // whose own records name its conversation.
                    Some(crate::features::places::session_app(
                        &desktop,
                        &crate::features::places::OwnSession {
                            launched_in: facet.app.as_deref(),
                            folder: folder.as_deref(),
                            tool: &tool,
                            conversation: facet.conversation.as_deref(),
                            in_terminal: !facet.desktop,
                            ended: !live,
                        },
                    )),
                ),
                (
                    EntityKind::Subscription,
                    folder.as_ref().and_then(|id| signed_in.get(id).cloned()),
                ),
                (EntityKind::Folder, folder),
                (EntityKind::Tool, Some(tool)),
                (EntityKind::Machine, Some(facet.machine)),
                (EntityKind::LaunchSettings, Some(facet.launch_settings)),
                (EntityKind::Pool, pool),
            ],
            live,
            archived,
        );
        out.more_pools = more_pools;
        out
    });
    Ok(Part::of(rows, events, stored))
}

/// The conversations other apps started, from the conversation index as
/// it stands, indexed by project, App and tool. Like the lists, the first
/// ask after a start reads the files itself unless the background pass
/// already is (then it counts what's read so far, and the pass's changes
/// make it stale as it goes).
fn outside(state: &Arc<AppState>) -> AppResult<Part> {
    crate::features::conversations::read_if_cold(state)?;
    let events = state.relations.snapshot();
    let (stored, signed_in) = {
        let storage = lock_storage_arc(state)?;
        (
            storage.relations().stamps()?,
            accounts_of_folders(&storage)?,
        )
    };
    // They're files on this Mac.
    let machine = crate::commands::local_machine_id(state).to_string();
    let desktop = crate::features::places::desktop_apps(state);
    let index = ByRelation::of(
        crate::features::conversations::commands::list_indexed(state)?,
        &desktop,
    );
    let rows = index.facets().iter().map(|facet| {
        row(
            [
                (EntityKind::Project, facet.project.clone()),
                (EntityKind::Folder, Some(facet.folder.clone())),
                // 0.4.3: none for one its desktop App's records don't list.
                (EntityKind::App, facet.app.clone()),
                (
                    EntityKind::Subscription,
                    signed_in.get(&facet.folder).cloned(),
                ),
                (EntityKind::Tool, Some(facet.tool.clone())),
                (EntityKind::Machine, Some(machine.clone())),
                (EntityKind::LaunchSettings, None),
                (EntityKind::Pool, None),
            ],
            facet.live,
            // The rc8 walk: "Archived (0)" over a list of one archived here.
            facet.archived,
        )
    });
    let mut part = Part::of(rows, events, stored);
    part.conversations = Some(Arc::new(index));
    Ok(part)
}
