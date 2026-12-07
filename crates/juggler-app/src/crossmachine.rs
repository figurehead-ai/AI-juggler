//! AJ-E706: cross-machine switching — the standard switch with a paired
//! machine as the destination (ADR-0013's single transcript-bearing
//! exception).
//!
//! Browsing targets moves no transcript or pack content: a console
//! assesses each paired machine's published catalog (Launch settings,
//! harness versions, project-root digests — never a path) against the
//! source. Only after the user clicks Switch does the machine holding the
//! work push it, and the receiving machine re-checks everything and
//! decides. Both machines record the same Switch Graph edge under the
//! same ids, each keeping a mirror of the other's epoch, so lineage reads
//! whole — and switch-back works — from either one.
//!
//! Every cross-machine pair is labelled `Unvalidated` until a live
//! two-machine dogfood for that Provider pair passes (D-04).

// Tauri command signatures take State/String by value (as in commands.rs).
#![allow(clippy::needless_pass_by_value)]

use crate::events::{AppEvent, EmitEvent as _};
use crate::features::redaction::{redaction_global_of, redaction_override_of};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::model::{
    AccountId, ConversationId, EdgeActor, EdgeState, Epoch, EpochId, FailureStage, HarnessId,
    InstanceRecord, MachineId, ProjectId, SessionId, SessionStatus, SwitchEdge, SwitchEdgeId,
    SwitchMechanism, Timestamp, TranscriptRef, WorkItemId,
};
use juggler_link::node::{HandoverAccepted, HandoverRejection, PeerAccess};
use juggler_link::proto;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Harness versions are probed at most this often (`--version` spawns).
const VERSION_TTL: Duration = Duration::from_secs(60);
/// The domain tag of a project-root digest.
const ROOT_DIGEST_TAG: &str = "aij-project-root-v1";

/// A project root as the link carries it: a digest that matches only the
/// same canonical path, never the path itself.
#[must_use]
pub fn root_digest(root: &Path) -> String {
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    juggler_adapter::handover::sha256_hex(
        format!("{ROOT_DIGEST_TAG}\0{}", canonical.to_string_lossy()).as_bytes(),
    )
}

/// The harness versions installed on this Mac (`provider id → version`,
/// empty when not installed), probed at most once a minute.
pub(crate) fn harness_versions(state: &Arc<AppState>) -> Vec<(String, String)> {
    if let Ok(cache) = state.link.versions.lock()
        && let Some((at, versions)) = cache.as_ref()
        && at.elapsed() < VERSION_TTL
    {
        return versions.clone();
    }
    let probed: Vec<(String, String)> = state
        .registry
        .discover_all()
        .into_iter()
        .map(|report| {
            let version = match report.install {
                juggler_adapter::InstallStatus::Installed { version } => version,
                _ => String::new(),
            };
            (report.adapter.to_string(), version)
        })
        .collect();
    if let Ok(mut cache) = state.link.versions.lock() {
        *cache = Some((Instant::now(), probed.clone()));
    }
    probed
}

/// Test seam: pins this Mac's harness versions for a minute.
#[doc(hidden)]
pub fn set_harness_versions_for_test(state: &Arc<AppState>, versions: &[(&str, &str)]) {
    if let Ok(mut cache) = state.link.versions.lock() {
        *cache = Some((
            Instant::now(),
            versions
                .iter()
                .map(|(id, version)| ((*id).to_owned(), (*version).to_owned()))
                .collect(),
        ));
    }
}

fn version_of(versions: &[(String, String)], provider: &str) -> Option<String> {
    versions
        .iter()
        .find(|(id, _)| id == provider)
        .map(|(_, version)| version.clone())
        .filter(|version| !version.is_empty())
}

/// What this Mac can take work into, for its paired consoles.
pub(crate) fn catalog(state: &Arc<AppState>) -> proto::CatalogDelta {
    let versions = harness_versions(state);
    let Ok(storage) = state.storage.lock() else {
        return proto::CatalogDelta::default();
    };
    let accounts = storage.accounts().list().unwrap_or_default();
    let mut recipes = Vec::new();
    for account in &accounts {
        for recipe in storage
            .profiles()
            .list_by_account(&account.id)
            .unwrap_or_default()
        {
            recipes.push(proto::CatalogRecipe {
                recipe_id: recipe.id.to_string(),
                name: recipe.name.clone(),
                provider_id: account.harness.to_string(),
                account_label: account.label.clone(),
            });
        }
    }
    let projects = storage
        .projects()
        .list()
        .unwrap_or_default()
        .into_iter()
        .map(|project| proto::CatalogProject {
            project_id: project.id.to_string(),
            name: project.name.clone(),
            root_digest: root_digest(&project.root),
        })
        .collect();
    proto::CatalogDelta {
        recipes,
        harnesses: versions
            .into_iter()
            .map(|(provider_id, version)| proto::HarnessVersion {
                provider_id,
                version,
            })
            .collect(),
        projects,
        last_day: Some(crate::features::fleet::last_day(
            &storage,
            crate::commands::now_millis(),
        )),
    }
}

// ------------------------------------------------------------- the console

/// One project on a paired machine, as the path-mapping step offers it.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RemoteProjectOption {
    /// Its id on that machine.
    pub project_id: String,
    /// Its folder name.
    pub name: String,
    /// At exactly the same path as the source's project.
    pub same_path: bool,
    /// Same folder name (a suggestion only — the user confirms).
    pub same_name: bool,
}

/// One Launch setting on a paired machine as a switch destination, with
/// its preconditions checked against the source (cached data only — no
/// transcript or pack moves to compute this).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RemoteSwitchTargetInfo {
    /// The paired machine.
    pub machine_id: String,
    /// Its local label.
    pub machine_label: String,
    /// The Launch setting on that machine.
    pub recipe_id: String,
    /// Its name.
    pub recipe_name: String,
    /// Its Account label.
    pub account_label: String,
    /// Its Provider id.
    pub provider: String,
    /// What Switch would do: `transplant` (T2) | `replay` (T3).
    pub mechanism: String,
    /// `t2_ready` | `needs_mapping` (T2 once the user maps the project) |
    /// `t2_blocked` (T3 offered instead) | `t3_only` (another Provider) |
    /// `unavailable`.
    pub readiness: String,
    /// Plain-words reasons T2 can't run (or nothing can), listed before
    /// anything executes.
    pub blockers: Vec<String>,
    /// The F-label the switch would carry.
    pub fidelity: String,
    /// The badge text (`Same conversation, another account · Beta`) — never
    /// colour alone, never "proven" (D-127).
    pub badge: String,
    /// Validated for this machine pair (D-04: false until a live
    /// two-machine dogfood passes).
    pub validated: bool,
    /// Artifacts that carry.
    pub carried: Vec<String>,
    /// Artifacts the target rebuilds.
    pub regenerated: Vec<String>,
    /// Artifacts that will drop (listed before Switch enables).
    pub dropped: Vec<String>,
    /// The project at the same path on that machine, when there is one.
    pub same_path_project: Option<String>,
    /// Every project that machine knows (the mapping step).
    pub projects: Vec<RemoteProjectOption>,
    /// T3 replay is possible there (its Provider is installed).
    pub replay_available: bool,
    /// The source Provider's version on this Mac.
    pub version_here: Option<String>,
    /// The destination Provider's version on that machine.
    pub version_there: Option<String>,
}

/// The source of a switch, as the assessment needs it.
pub(crate) struct Source<'a> {
    pub provider: &'a str,
    /// A tool's name from its id, for the reasons a person reads (D-25).
    pub tool_name: &'a dyn Fn(&str) -> String,
    pub version: Option<&'a str>,
    pub root_digest: &'a str,
    pub project_name: &'a str,
}

/// One machine's destinations, assessed against `source` (pure).
pub(crate) fn assess(
    source: &Source<'_>,
    machine_id: &str,
    machine_label: &str,
    view: &crate::remote::TargetView,
    connected: bool,
) -> Vec<RemoteSwitchTargetInfo> {
    let Some(catalog) = view.catalog.as_ref() else {
        return Vec::new();
    };
    let mut unavailable = Vec::new();
    if !connected {
        unavailable.push(format!(
            "{machine_label} is offline — switching needs a live connection."
        ));
    }
    if view.permission.as_deref() != Some("control") {
        unavailable.push(format!(
            "{machine_label} lets this computer view only — switching needs View + control (change it on {machine_label})."
        ));
    }
    let versions: Vec<(String, String)> = catalog
        .harnesses
        .iter()
        .map(|row| (row.provider_id.clone(), row.version.clone()))
        .collect();
    let projects: Vec<RemoteProjectOption> = catalog
        .projects
        .iter()
        .map(|project| RemoteProjectOption {
            project_id: project.project_id.clone(),
            name: project.name.clone(),
            same_path: project.root_digest == source.root_digest,
            same_name: project.name == source.project_name,
        })
        .collect();
    let same_path_project = projects
        .iter()
        .find(|project| project.same_path)
        .map(|project| project.project_id.clone());
    catalog
        .recipes
        .iter()
        .map(|recipe| {
            let version_there = version_of(&versions, &recipe.provider_id);
            let same_provider = recipe.provider_id == source.provider;
            let (readiness, blockers) = readiness_of(
                source,
                machine_label,
                &recipe.provider_id,
                version_there.as_deref(),
                &unavailable,
                same_path_project.is_some(),
            );
            let mechanism = if same_provider && readiness != "t2_blocked" {
                "transplant"
            } else {
                "replay"
            };
            let input =
                juggler_handover::fidelity::base_dispositions(source.provider, &recipe.provider_id);
            let carry = crate::features::switch::preflight::carry_lists_of(&input);
            let fidelity = if mechanism == "transplant" {
                juggler_handover::fidelity::score_pair(&input).label
            } else {
                juggler_handover::fidelity::FidelityLabel::F1
            };
            RemoteSwitchTargetInfo {
                machine_id: machine_id.to_owned(),
                machine_label: machine_label.to_owned(),
                recipe_id: recipe.recipe_id.clone(),
                recipe_name: recipe.name.clone(),
                account_label: recipe.account_label.clone(),
                provider: recipe.provider_id.clone(),
                mechanism: mechanism.to_owned(),
                readiness: readiness.to_owned(),
                blockers,
                fidelity: fidelity.as_str().to_owned(),
                badge: format!("{} · Beta", fidelity.user_label()),
                validated: false,
                carried: carry.carried,
                regenerated: carry.regenerated,
                dropped: carry.dropped,
                same_path_project: same_path_project.clone(),
                projects: projects.clone(),
                replay_available: version_there.is_some(),
                version_here: source.version.map(str::to_owned),
                version_there,
            }
        })
        .collect()
}

/// Whether T2 can run for one destination, and every reason it can't.
fn readiness_of(
    source: &Source<'_>,
    machine_label: &str,
    provider: &str,
    version_there: Option<&str>,
    unavailable: &[String],
    same_path: bool,
) -> (&'static str, Vec<String>) {
    let mut blockers = unavailable.to_vec();
    if !unavailable.is_empty() {
        return ("unavailable", blockers);
    }
    let tool = (source.tool_name)(provider);
    if provider != source.provider {
        if version_there.is_none() {
            blockers.push(format!("{tool} isn't installed on {machine_label}."));
        }
        return ("t3_only", blockers);
    }
    match (source.version, version_there) {
        (_, None) => blockers.push(format!("{tool} isn't installed on {machine_label}.")),
        (None, Some(_)) => blockers.push(format!(
            "This computer's {tool} version couldn't be read — moving the same conversation needs both to match."
        )),
        (Some(here), Some(there)) if here != there => blockers.push(format!(
            "{tool} {here} here, {there} on {machine_label} — moving the same conversation needs the same version."
        )),
        _ => {}
    }
    if !blockers.is_empty() {
        return ("t2_blocked", blockers);
    }
    if !same_path {
        blockers.push(format!(
            "{} isn't at the same path on {machine_label} — pick its copy there (you confirm the mapping) or use “Full story, fresh start”.",
            source.project_name
        ));
        return ("needs_mapping", blockers);
    }
    ("t2_ready", blockers)
}

/// The source of a switch: the Instance, its Account, its project's
/// root and name.
fn source_of(
    state: &Arc<AppState>,
    session_id: &str,
) -> AppResult<(
    InstanceRecord,
    juggler_core::model::Account,
    PathBuf,
    String,
)> {
    let (source, account) = crate::features::handover::source::handover_source(state, session_id)?;
    let project = source
        .project
        .clone()
        .ok_or_else(|| CrossFailure::NoProject.error("", ""))?;
    let record = crate::commands::lock_storage_arc(state)?
        .projects()
        .get(&project)?;
    Ok((source, account, record.root, record.name))
}

/// Core: the paired machines' destinations for one source Instance.
///
/// # Errors
///
/// Returns the typed [`AppError`] when the source can't be resolved.
pub fn fleet_switch_targets_impl(
    state: &Arc<AppState>,
    session_id: &str,
) -> AppResult<Vec<RemoteSwitchTargetInfo>> {
    let (_, account, root, project_name) = source_of(state, session_id)?;
    let versions = harness_versions(state);
    let version = version_of(&versions, account.harness.as_str());
    let digest = root_digest(&root);
    let tool_name = |id: &str| crate::features::tools::display_name(&state.registry, id);
    let source = Source {
        provider: account.harness.as_str(),
        tool_name: &tool_name,
        version: version.as_deref(),
        root_digest: &digest,
        project_name: &project_name,
    };
    // D-127: no switch to another Mac is validated yet (D-04), so none is
    // offered unless the user turned on beta switches.
    let beta = crate::commands::lock_storage_arc(state)
        .is_ok_and(|storage| crate::features::validation::beta_switches_on(&storage));
    if !beta {
        return Ok(Vec::new());
    }
    let peers = crate::fleet::fleet_peers_impl(state)?;
    let views: HashMap<String, crate::remote::TargetView> =
        crate::remote::target_views(&state.link.remote)
            .into_iter()
            .collect();
    let mut out = Vec::new();
    for peer in peers {
        let Some(view) = views.get(&peer.machine_id) else {
            continue;
        };
        let connected = matches!(peer.connection.as_str(), "connected") && view.peer.is_some();
        out.extend(assess(
            &source,
            &peer.machine_id,
            &peer.label,
            view,
            connected,
        ));
    }
    Ok(out)
}

/// A cross-machine switch, as the wizard confirms it.
#[derive(Clone, PartialEq, Eq, Debug, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FleetSwitchRequest {
    /// The source Instance on this Mac.
    pub session_id: String,
    /// The destination machine.
    pub machine_id: String,
    /// Its Launch setting.
    pub recipe_id: String,
    /// `transplant` | `replay` (the user's explicit choice).
    pub mechanism: String,
    /// The project on that machine (same path, or the mapping).
    pub project_id: Option<String>,
    /// The user confirmed the mapping shown (required when the project
    /// isn't at the same path).
    pub mapping_confirmed: bool,
    /// `finish-turn` | `stop-now`.
    pub freeze_choice: String,
    /// The per-switch secret choice for T3 (`strip` | `keep`), when the
    /// policy asks each time.
    pub redaction_choice: Option<String>,
}

/// What became of a cross-machine switch.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FleetSwitchOutcomeInfo {
    /// The destination took it.
    pub accepted: bool,
    /// Its reason code when not (`cancelled`, `diverged`, …).
    pub reason_code: Option<String>,
    /// Plain words.
    pub message: String,
    /// The new Instance on that machine.
    pub instance_id: Option<String>,
    /// The Switch Graph edge (on both machines).
    pub edge_id: Option<String>,
    /// What changed on that machine since the work left (switch-back
    /// refused as diverged).
    pub divergence: Option<DivergenceInfo>,
}

/// The conflict sheet's preview: counts and times only.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct DivergenceInfo {
    /// Turns added there since the work left.
    pub turns_since: u32,
    /// The last activity there, epoch ms (that machine's clock).
    #[ts(type = "number | null")]
    pub last_activity_ms: Option<i64>,
    /// Plain words.
    pub summary: String,
}

/// Progress of a push (the wizard's progress bar; > 10 MB shows bytes).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FleetSwitchProgressInfo {
    /// The destination.
    pub machine_id: String,
    /// `preparing` | `receiving` | `installing` | `done` | `rejected`.
    pub phase: String,
    /// Bytes the destination has.
    #[ts(type = "number")]
    pub received_bytes: u64,
    /// Bytes in all.
    #[ts(type = "number")]
    pub total_bytes: u64,
}

/// What a confirmed request resolves to.
struct Planned {
    target: RemoteSwitchTargetInfo,
    project_id: String,
    mechanism: SwitchMechanism,
}

/// Re-checks the confirmed request against fresh preconditions (never a
/// silent downgrade: T2 runs only when T2's conditions hold).
fn plan(state: &Arc<AppState>, request: &FleetSwitchRequest) -> AppResult<Planned> {
    let invalid = |message: String| AppError::Validation {
        subject: "switch",
        message,
    };
    let target = fleet_switch_targets_impl(state, &request.session_id)?
        .into_iter()
        .find(|row| row.machine_id == request.machine_id && row.recipe_id == request.recipe_id)
        .ok_or_else(|| {
            let label = crate::fleet::peer_label(state, &request.machine_id)
                .unwrap_or_else(|| "the other computer".to_owned());
            CrossFailure::DestinationGone.error(&label, "")
        })?;
    if target.readiness == "unavailable" {
        let tool = crate::features::tools::display_name(&state.registry, &target.provider);
        return Err(why_unavailable(state, &target.machine_id).error(&target.machine_label, &tool));
    }
    let mapped = request.project_id.as_ref().filter(|id| {
        target
            .projects
            .iter()
            .any(|project| &project.project_id == *id)
    });
    let project_id = match (&target.same_path_project, mapped) {
        (Some(same), None) => same.clone(),
        (Some(same), Some(chosen)) if same == chosen => same.clone(),
        (_, Some(chosen)) if request.mapping_confirmed => chosen.clone(),
        (_, Some(_)) => {
            return Err(invalid(
                "confirm the project mapping before switching".to_owned(),
            ));
        }
        (None, None) => {
            return Err(invalid(format!(
                "pick the project on {} to continue in",
                target.machine_label
            )));
        }
    };
    let mechanism = match request.mechanism.as_str() {
        "transplant" => {
            if !matches!(target.readiness.as_str(), "t2_ready" | "needs_mapping") {
                return Err(invalid(format!(
                    "The same conversation can't move: {} Use “Full story, fresh start” instead.",
                    target.blockers.join(" ")
                )));
            }
            SwitchMechanism::Transplant
        }
        "replay" => {
            if !target.replay_available {
                let tool = crate::features::tools::display_name(&state.registry, &target.provider);
                return Err(CrossFailure::NotInstalled.error(&target.machine_label, &tool));
            }
            SwitchMechanism::Replay
        }
        other => return Err(invalid(format!("unknown mechanism `{other}`"))),
    };
    Ok(Planned {
        target,
        project_id,
        mechanism,
    })
}

/// The bundle for the push: the native session set (T2) or the
/// distilled, redacted turns (T3).
fn build_bundle(
    state: &Arc<AppState>,
    request: &FleetSwitchRequest,
    planned: &Planned,
) -> AppResult<proto::HandoverBundle> {
    use juggler_handover::redaction::{RedactionPolicy, resolve_policy, strip_segments};

    let (source, account, _, _) = source_of(state, &request.session_id)?;
    let reference = source
        .transcript_ref
        .clone()
        .ok_or_else(|| CrossFailure::Unresolved.error(&planned.target.machine_label, ""))?;
    let io = |message: String| AppError::Io {
        context: "hand over",
        message,
    };
    if request.freeze_choice == "stop-now" {
        let _ = state.supervisor.stop(&source.id, Duration::from_secs(5));
    }
    let version =
        version_of(&harness_versions(state), account.harness.as_str()).unwrap_or_default();
    if planned.mechanism == SwitchMechanism::Transplant {
        let support = state.registry.handover(&account.harness).ok_or_else(|| {
            CrossFailure::CantTransplant.error(
                &planned.target.machine_label,
                &crate::features::tools::display_name(&state.registry, account.harness.as_str()),
            )
        })?;
        let bundle = support.bundle_session(&reference)?;
        Ok(proto::HandoverBundle {
            provider_id: account.harness.to_string(),
            native_id: bundle.manifest.native_id.clone(),
            harness_version: version,
            // A large file is held whole to cross to the other Mac, up to
            // the one-message limit; past it the switch says so.
            files: bundle
                .files
                .iter()
                .map(|file| {
                    Ok(proto::BundleFile {
                        name: file.name.clone(),
                        content: file.load(juggler_adapters::transcript::SESSION_FILE_MAX)?,
                    })
                })
                .collect::<std::io::Result<_>>()
                .map_err(|error| AppError::Io {
                    context: "carry the session to the other computer",
                    message: error.to_string(),
                })?,
            turns: Vec::new(),
            delta_turn: String::new(),
        })
    } else {
        // T3: the turns go to another Provider as data — redacted per
        // the destination's policy (D-14; unset blocks, never a
        // default).
        let storage = crate::commands::lock_storage_arc(state)?;
        let policy = request
            .redaction_choice
            .as_deref()
            .and_then(RedactionPolicy::from_wire)
            .or_else(|| {
                resolve_policy(
                    redaction_global_of(&storage),
                    redaction_override_of(&storage, &planned.target.provider),
                )
            });
        drop(storage);
        let strip = match policy {
            Some(RedactionPolicy::Strip) => true,
            Some(RedactionPolicy::Keep) => false,
            _ => {
                return Err(AppError::Validation {
                    subject: "switch",
                    message: "choose how secrets are handled for this switch first".to_owned(),
                });
            }
        };
        let bytes =
            juggler_adapters::read_session_file(&reference.path).map_err(|e| io(e.to_string()))?;
        let parsed = juggler_adapters::parse_any(&bytes);
        let turns: Vec<(&'static str, String)> = parsed
            .messages
            .iter()
            .filter(|message| !message.sidechain && !message.text.trim().is_empty())
            .map(|message| {
                let role = match message.role {
                    juggler_adapters::claude_transcript::MessageRole::User => "user",
                    _ => "assistant",
                };
                (role, message.text.clone())
            })
            .collect();
        let texts: Vec<String> = turns.iter().map(|(_, text)| text.clone()).collect();
        let (stripped, _) = strip_segments(&texts, strip, &std::collections::BTreeSet::new());
        Ok(proto::HandoverBundle {
            provider_id: account.harness.to_string(),
            native_id: reference.native_id.clone().unwrap_or_default(),
            harness_version: version,
            files: Vec::new(),
            turns: turns
                .iter()
                .zip(stripped)
                .map(|((role, _), text)| proto::ReplayTurn {
                    role: (*role).to_owned(),
                    text,
                })
                .collect(),
            delta_turn: String::new(),
        })
    }
}

/// The lineage ids one push carries (the same on both machines).
struct PushIds {
    work: WorkItemId,
    from_epoch: EpochId,
    edge: SwitchEdgeId,
    to_epoch: EpochId,
}

/// Records the staged edge on THIS Mac before anything moves (S-G1:
/// failures transition it; history is never rewritten).
fn stage_edge(
    state: &Arc<AppState>,
    request: &FleetSwitchRequest,
    planned: &Planned,
    native_id: &str,
) -> AppResult<PushIds> {
    let (source, account, _, _) = source_of(state, &request.session_id)?;
    let project = source
        .project
        .clone()
        .ok_or_else(|| CrossFailure::NoProject.error("", ""))?;
    let storage = crate::commands::lock_storage_arc(state)?;
    let graph = storage.switch_graph();
    let work = graph.work_for_switch(&project, &source.id, "Work")?.id;
    let suffix = crate::ids::unique_suffix();
    let ids = PushIds {
        work,
        from_epoch: EpochId::new(format!("ep-{suffix}-a")),
        edge: SwitchEdgeId::new(format!("edge-{suffix}")),
        to_epoch: EpochId::new(format!("ep-{suffix}-b")),
    };
    graph.insert_epoch(&Epoch {
        id: ids.from_epoch.clone(),
        work: ids.work.clone(),
        session_ref: Some(source.id.clone()),
        native_id: Some(native_id.to_owned()).filter(|id| !id.is_empty()),
        account: account.id.clone(),
        provider: account.harness.clone(),
        resumed_from_epoch: None,
        machine: None,
    })?;
    graph.append_edge(&SwitchEdge {
        id: ids.edge.clone(),
        work: ids.work.clone(),
        from_epoch: ids.from_epoch.clone(),
        to_epoch: None,
        from_account: account.id.clone(),
        to_account: AccountId::new(planned.target.account_label.clone()),
        from_provider: account.harness.clone(),
        to_provider: HarnessId::new(planned.target.provider.clone()),
        mechanism: planned.mechanism,
        pack_id: None,
        fidelity_shown: Some(planned.target.fidelity.clone()),
        manifest_sha256: None,
        state: EdgeState::Staged,
        actor: EdgeActor::User,
        parent_edge_a: None,
        parent_edge_b: None,
        created_at: Timestamp::now(),
        to_machine: Some(MachineId::new(request.machine_id.clone())),
    })?;
    Ok(ids)
}

/// Core: runs one confirmed cross-machine switch — re-check, bundle,
/// stage the edge, push (cancellable), then record the outcome on this
/// Mac. Nothing crosses the link before this runs.
///
/// # Errors
///
/// Returns the typed [`AppError`] when the request no longer holds, the
/// source can't be bundled, or the push can't be delivered.
pub async fn fleet_switch_execute_impl(
    state: Arc<AppState>,
    request: FleetSwitchRequest,
    mut on_progress: impl FnMut(FleetSwitchProgressInfo) + Send,
) -> AppResult<FleetSwitchOutcomeInfo> {
    use prost::Message as _;

    let (planned, bundle) = {
        let state = state.clone();
        let request = request.clone();
        tokio::task::spawn_blocking(move || {
            let planned = plan(&state, &request)?;
            let bundle = build_bundle(&state, &request, &planned)?;
            Ok::<_, AppError>((planned, bundle))
        })
        .await
        .map_err(|e| {
            crate::error_log::record("hand_over", &e.to_string());
            CrossFailure::NotReady.error("", "")
        })??
    };
    let bytes = bundle.encode_to_vec();
    let total = bytes.len() as u64;
    let machine = request.machine_id.clone();
    on_progress(FleetSwitchProgressInfo {
        machine_id: machine.clone(),
        phase: "preparing".to_owned(),
        received_bytes: 0,
        total_bytes: total,
    });
    let ids = stage_edge(&state, &request, &planned, &bundle.native_id)?;
    record_origin(&state, &request, &ids);
    let (_, account, _, _) = source_of(&state, &request.session_id)?;
    // F-rc3g-3: the name the person gave it, and its pin, go with it.
    let (label, pinned) = crate::commands::lock_storage_arc(&state)?
        .sessions()
        .marks()?
        .remove(request.session_id.as_str())
        .unwrap_or_default();
    let take = proto::TakeHandover {
        recipe_id: request.recipe_id.clone(),
        project_id: planned.project_id.clone(),
        mechanism: request.mechanism.clone(),
        bundle_bytes: 0,
        work_id: ids.work.to_string(),
        from_epoch_id: ids.from_epoch.to_string(),
        edge_id: ids.edge.to_string(),
        to_epoch_id: ids.to_epoch.to_string(),
        from_provider_id: account.harness.to_string(),
        from_account_label: account.label,
        from_native_id: bundle.native_id.clone(),
        fidelity_shown: planned.target.fidelity.clone(),
        from_session_label: label.unwrap_or_default(),
        from_session_pinned: pinned.is_some(),
    };
    let build = move |total| {
        proto::control_command::Action::TakeHandover(proto::TakeHandover {
            bundle_bytes: total,
            ..take
        })
    };
    let pushed = push(
        &state,
        &request.machine_id,
        &planned.target.machine_label,
        build,
        bytes,
        &mut on_progress,
    )
    .await;
    let (outcome, sequence) = match pushed {
        Ok(pushed) => pushed,
        Err(error) => {
            mark_failed(&state, &ids, &error.wire().user_message);
            return Err(error);
        }
    };
    conclude(
        &state, &request, &planned, &ids, &bundle, &outcome, sequence, total,
    )
}

/// The original transcript as it was when the work left (name, sha256,
/// length) — what switch-back compares against to tell whether the
/// original moved on here meanwhile (AJ-E708 Req.4: lineage is never
/// auto-merged).
fn record_origin(state: &Arc<AppState>, request: &FleetSwitchRequest, ids: &PushIds) {
    let Ok((source, _, _, _)) = source_of(state, &request.session_id) else {
        return;
    };
    let Some(reference) = source.transcript_ref else {
        return;
    };
    record_transcript_row(state, &ids.edge, &reference.path);
}

/// Appends one transcript row (name, sha256, length) to `edge`'s
/// manifest.
fn record_transcript_row(state: &Arc<AppState>, edge: &SwitchEdgeId, path: &Path) {
    // Hashed as a stream: a transcript can be gigabytes.
    let Ok((sha256, len)) = juggler_adapters::file_sha256(path) else {
        return;
    };
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Ok(storage) = state.storage.lock() {
        let _ = storage.switch_graph().append_manifest(
            edge,
            &[juggler_core::model::ManifestEntry {
                rel_path: name,
                sha256,
                bytes: len,
                kind: "transcript".to_owned(),
                disposition: "copy".to_owned(),
            }],
        );
    }
}

fn mark_failed(state: &Arc<AppState>, ids: &PushIds, reason: &str) {
    if let Ok(storage) = state.storage.lock() {
        let _ = storage
            .switch_graph()
            .mark_failed(&ids.edge, FailureStage::Launch, reason);
    }
}

/// Pushes `bytes` with `action` to `machine_id` (cancellable through
/// [`fleet_switch_cancel_impl`]); returns its final word and the command
/// sequence used.
pub(crate) async fn push(
    state: &Arc<AppState>,
    machine_id: &str,
    machine_label: &str,
    build: impl FnOnce(u64) -> proto::control_command::Action,
    bytes: Vec<u8>,
    on_progress: &mut (impl FnMut(FleetSwitchProgressInfo) + Send),
) -> AppResult<(proto::HandoverProgress, u64)> {
    let total = bytes.len() as u64;
    let peer = crate::remote::target_views(&state.link.remote)
        .into_iter()
        .find(|(id, _)| id == machine_id)
        .and_then(|(_, view)| view.peer)
        .ok_or_else(|| CrossFailure::Offline.error(machine_label, ""))?;
    let sequence = crate::remote::next_command_sequence(state, machine_id)?;
    let own = crate::commands::local_machine_id(state).to_string();
    let (cancel, watch) = tokio::sync::watch::channel(false);
    // Recorded only while Link is on, so `stop` (which closes the gate
    // before it cancels these) cancels it, or it never starts.
    {
        let Some(_open) = crate::link::link_open(state, crate::link::link_run(state)) else {
            return Err(CrossFailure::LinkOff.error(machine_label, ""));
        };
        if let Ok(mut map) = state.link.handover_cancel.lock() {
            map.insert(machine_id.to_owned(), cancel);
        }
    }
    let pushed = juggler_link::client::push_handover(
        &peer,
        &own,
        sequence,
        build(total),
        bytes,
        |update| {
            on_progress(FleetSwitchProgressInfo {
                machine_id: machine_id.to_owned(),
                phase: update.phase.clone(),
                received_bytes: update.received_bytes,
                total_bytes: total,
            });
        },
        watch,
    )
    .await;
    if let Ok(mut map) = state.link.handover_cancel.lock() {
        map.remove(machine_id);
    }
    let outcome = pushed.map_err(|error| {
        crate::error_log::record("hand_over", &error.to_string());
        CrossFailure::Unreachable.error(machine_label, "")
    })?;
    Ok((outcome, sequence))
}

/// Audits the push on this Mac and records its outcome in the graph.
#[allow(clippy::too_many_arguments)]
fn conclude(
    state: &Arc<AppState>,
    request: &FleetSwitchRequest,
    planned: &Planned,
    ids: &PushIds,
    bundle: &proto::HandoverBundle,
    outcome: &proto::HandoverProgress,
    sequence: u64,
    total: u64,
) -> AppResult<FleetSwitchOutcomeInfo> {
    let result = outcome.result.clone().unwrap_or_default();
    let accepted = outcome.phase == "done" && result.outcome == "accepted";
    let reason = if outcome.phase == "cancelled" {
        "cancelled".to_owned()
    } else {
        result.reason_code.clone()
    };
    crate::fleet::append_audit(
        state,
        &juggler_link::node::LinkAuditEvent {
            peer: request.machine_id.clone(),
            kind: "handover_sent".to_owned(),
            reason_code: if accepted {
                "accepted".to_owned()
            } else {
                reason.clone()
            },
            sequence: Some(sequence),
            count: Some(total),
        },
    );
    if accepted {
        record_sent(state, request, planned, ids, &bundle.native_id)?;
        return Ok(FleetSwitchOutcomeInfo {
            accepted: true,
            reason_code: None,
            message: result.message,
            instance_id: Some(outcome.instance_id.clone()).filter(|id| !id.is_empty()),
            edge_id: Some(ids.edge.to_string()),
            divergence: None,
        });
    }
    // The other computer's words speak from its side: its reason picks
    // the words said here (`failure.rs`).
    let message = failure::refusal_words(
        &reason,
        &result.message,
        Direction::To,
        planned.mechanism == SwitchMechanism::Transplant,
        &planned.target.machine_label,
        &crate::features::tools::display_name(&state.registry, &planned.target.provider),
    );
    mark_failed(state, ids, &message);
    Ok(FleetSwitchOutcomeInfo {
        accepted: false,
        reason_code: Some(reason),
        message,
        instance_id: None,
        edge_id: Some(ids.edge.to_string()),
        divergence: outcome.divergence.clone().map(divergence_info),
    })
}

pub(crate) fn divergence_info(divergence: proto::Divergence) -> DivergenceInfo {
    DivergenceInfo {
        turns_since: divergence.turns_since,
        last_activity_ms: Some(divergence.last_activity_ms).filter(|at| *at > 0),
        summary: divergence.summary,
    }
}

/// The destination took it: mirror its epoch here, confirm the edge, and
/// rest the source (it was handed over — the original stays intact).
fn record_sent(
    state: &Arc<AppState>,
    request: &FleetSwitchRequest,
    planned: &Planned,
    ids: &PushIds,
    native_id: &str,
) -> AppResult<()> {
    let storage = crate::commands::lock_storage_arc(state)?;
    let graph = storage.switch_graph();
    graph.mirror_epoch(&Epoch {
        id: ids.to_epoch.clone(),
        work: ids.work.clone(),
        session_ref: None,
        native_id: (planned.mechanism == SwitchMechanism::Transplant)
            .then(|| native_id.to_owned())
            .filter(|id| !id.is_empty()),
        account: AccountId::new(planned.target.account_label.clone()),
        provider: HarnessId::new(planned.target.provider.clone()),
        resumed_from_epoch: Some(ids.from_epoch.clone()),
        machine: Some(MachineId::new(request.machine_id.clone())),
    })?;
    graph.mark_launched(&ids.edge, &ids.to_epoch)?;
    graph.mark_confirmed(&ids.edge)?;
    if let Ok(mut source) = storage
        .sessions()
        .get(&SessionId::new(request.session_id.clone()))
    {
        source.status = SessionStatus::HandedOver;
        storage.sessions().update(&source)?;
    }
    Ok(())
}

/// Core: cancels the push to `machine_id`, if one is running.
#[must_use]
pub fn fleet_switch_cancel_impl(state: &Arc<AppState>, machine_id: &str) -> bool {
    state
        .link
        .handover_cancel
        .lock()
        .ok()
        .and_then(|map| map.get(machine_id).map(|cancel| cancel.send(true).is_ok()))
        .unwrap_or(false)
}

// --------------------------------------------------------------- the node

mod failure;
use failure::{CrossFailure, Direction};
mod node;
pub(crate) use node::{import_here, launch_here, launch_refusal, refuse, take_handover_here};

/// Why a destination that was offered isn't available now: the same
/// order the destinations list says it in (offline first, then the
/// pairing's permission).
fn why_unavailable(state: &Arc<AppState>, machine_id: &str) -> CrossFailure {
    let connection = crate::fleet::fleet_peers_impl(state)
        .ok()
        .and_then(|peers| peers.into_iter().find(|peer| peer.machine_id == machine_id))
        .map(|peer| peer.connection);
    let reachable = crate::remote::target_views(&state.link.remote)
        .into_iter()
        .any(|(id, view)| id == machine_id && view.peer.is_some());
    match connection.as_deref() {
        Some("link_off") => CrossFailure::LinkOff,
        Some("degraded") => CrossFailure::OtherRelease,
        Some("connected") if reachable => CrossFailure::ViewOnly,
        _ => CrossFailure::Offline,
    }
}

// ---------------------------------------------------------- the commands

/// Event carrying [`FleetSwitchProgressInfo`] while a push runs.
pub const EVENT_FLEET_SWITCH_PROGRESS: &str = AppEvent::FleetSwitchProgress.name();

/// AJ-E706: the paired machines' destinations for one source Instance.
///
/// # Errors
///
/// Returns the typed [`AppError`] per [`fleet_switch_targets_impl`].
#[tauri::command]
pub async fn fleet_switch_targets(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
) -> AppResult<Vec<RemoteSwitchTargetInfo>> {
    crate::ipc::blocking(state.inner(), "fleet switch targets", move |state| {
        fleet_switch_targets_impl(state, &session_id)
    })
    .await
}

/// AJ-E706: runs one confirmed cross-machine switch (progress arrives as
/// [`EVENT_FLEET_SWITCH_PROGRESS`] events).
///
/// # Errors
///
/// Returns the typed [`AppError`] per [`fleet_switch_execute_impl`].
#[tauri::command]
pub async fn fleet_switch_execute(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    request: FleetSwitchRequest,
) -> AppResult<FleetSwitchOutcomeInfo> {
    let outcome = fleet_switch_execute_impl(Arc::clone(state.inner()), request, move |progress| {
        app.emit_event(AppEvent::FleetSwitchProgress, progress);
    })
    .await;
    // AJ-E1103: moving work to another Mac is a Fleet `switch` action.
    let counted = match &outcome {
        Ok(info) if info.accepted => "ok",
        Ok(info) if info.reason_code.as_deref() == Some("permission_denied") => "denied",
        _ => "failed",
    };
    crate::usage_stats::count(
        "fleet.remote_action",
        &[("kind", "switch"), ("outcome", counted)],
    );
    outcome
}

/// AJ-E706: cancels the push to `machine_id` (within one chunk).
#[tauri::command]
///
/// # Errors
///
/// The work could not finish off the main thread.
pub async fn fleet_switch_cancel(
    state: tauri::State<'_, Arc<AppState>>,
    machine_id: String,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "fleet switch cancel", move |state| {
        Ok(fleet_switch_cancel_impl(state, &machine_id))
    })
    .await
}

pub mod switch_back;
