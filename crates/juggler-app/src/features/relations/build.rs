//! AJ-E3102: the two parts of the relation-count cache, built from their
//! sources by the rules the lists narrow by (`features::sessions::rows`):
//! a session AI Juggler ran is on its launch settings' folder and that
//! folder's CLI App and Account; one another app started is on the
//! folder whose files hold it, the desktop App it was last seen in (else
//! its folder's CLI App), and the project its folder is in. Every session
//! is in the pools the one resolver puts it in (D-62; 0.5.7, D-176:
//! however it started).

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{EntityKind, KINDS, Part, PartKind, Row};
use crate::commands::lock_storage_arc;
use crate::error::AppResult;
use crate::features::conversations::by_relation::ByRelation;
use crate::features::sessions::shown::Standing;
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
fn row(of: [(EntityKind, Option<String>); KINDS - 1], standing: Standing) -> Row {
    let mut out = Row {
        standing,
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
        // Ended at its limit: its status kept, closed all the same.
        let live = juggler_core::model::SessionStatus::parse(&facet.status).is_some_and(|status| {
            crate::features::sessions::read_model::is_active(status)
                && !crate::features::sessions::limits::closed_at_limit(
                    status,
                    facet.rule.as_deref(),
                )
        });
        let archived = lifecycle
            .get(&facet.id)
            .is_some_and(|(event, _)| event == "archived");
        let (pool, more_pools) = pools_of(
            &pools,
            pool_facts.get(&juggler_core::model::SessionId::new(facet.id.clone())),
        );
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
            Standing::of_session(live, archived),
        );
        out.more_pools = more_pools;
        out
    });
    Ok(Part::of(rows, events, stored))
}

/// A session's first pool, as the pools' lists show it, and the rest
/// (D-62: the resolver over its member rules); none without `facts`.
fn pools_of(
    pools: &juggler_core::pools::Memberships,
    facts: Option<&juggler_core::pools::SessionFacts>,
) -> (Option<String>, Vec<String>) {
    let mut placed = facts
        .map(|facts| pools.resolve(facts).placements)
        .unwrap_or_default()
        .into_iter()
        .map(|place| place.pool_id);
    (placed.next(), placed.collect())
}

/// What the pools' resolver reads of a session in the conversation index
/// (its project, App, Account, Tool, this Mac and its conversation), as it
/// reads a stored session's own row. Its id is its key
/// (`sessions::seen::source_key`): no stored session has one.
pub(crate) fn facts_of(
    facet: &crate::features::conversations::by_relation::Facet,
    account: Option<String>,
    machine: &str,
) -> juggler_core::pools::SessionFacts {
    juggler_core::pools::SessionFacts {
        session: juggler_core::model::SessionId::new(crate::features::sessions::seen::source_key(
            &facet.folder,
            &facet.id,
        )),
        work: None,
        project: facet
            .project
            .as_deref()
            .map(juggler_core::model::ProjectId::new),
        app: facet.app.clone(),
        account,
        tool: Some(facet.tool.clone()),
        mac: Some(machine.to_owned()),
        conversation: Some((facet.folder.clone(), facet.id.clone())),
    }
}

/// The sessions in the conversation index (the user's own apps, Desktop
/// and CLI), indexed by project, App and tool. Like the lists, the first
/// ask after a start reads the files itself unless the background pass
/// already is (then it counts what's read so far, and the pass's changes
/// make it stale as it goes).
fn outside(state: &Arc<AppState>) -> AppResult<Part> {
    crate::features::conversations::read_if_cold(state)?;
    let events = state.relations.snapshot();
    let (stored, signed_in, pools) = {
        let storage = lock_storage_arc(state)?;
        (
            storage.relations().stamps()?,
            accounts_of_folders(&storage)?,
            crate::features::pools::members::memberships(&storage)?,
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
        let account = signed_in.get(&facet.folder).cloned();
        // 0.5.7 (D-176): its pools by the one resolver every session's
        // go by (D-62): its project's own pool, a pool naming it, its App,
        // Account or Tool.
        let (pool, more_pools) =
            pools_of(&pools, Some(&facts_of(facet, account.clone(), &machine)));
        let mut out = row(
            [
                (EntityKind::Project, facet.project.clone()),
                (EntityKind::Folder, Some(facet.folder.clone())),
                // 0.4.3: none for one its desktop App's records don't list.
                (EntityKind::App, facet.app.clone()),
                (EntityKind::Subscription, account),
                (EntityKind::Tool, Some(facet.tool.clone())),
                (EntityKind::Machine, Some(machine.clone())),
                (EntityKind::LaunchSettings, None),
                (EntityKind::Pool, pool),
            ],
            // The rc8 walk: "Archived (0)" over a list of one archived here.
            facet.standing,
        );
        out.more_pools = more_pools;
        out
    });
    let mut part = Part::of(rows, events, stored);
    part.conversations = Some(Arc::new(index));
    Ok(part)
}
