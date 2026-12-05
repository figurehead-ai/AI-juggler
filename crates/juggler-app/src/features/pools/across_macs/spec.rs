//! A spanning pool's rules, as its owner sends them and as the Mac that
//! receives them reads them for its own sessions.
//!
//! - **What the owner sends** ([`spec_of`]): the name, level, Custom set,
//!   rules the user always allows, hop limit, delivery stop and seal; the
//!   scope as project-root digests (a path never travels); the members
//!   that name something on another Mac (that Mac, a session, an App or an
//!   Account there), never its own, an everyone-in-scope or a Tool member
//!   (R2: a paired Mac's sessions join only by being named); every role
//!   pair's talk rule, and the connections that touch a member it sends.
//! - **What the receiver reads** ([`as_local`], [`talk_of`]): the same
//!   rules over its own projects (a digest it doesn't know matches none of
//!   its sessions) and its own sessions. Anything it can't read (a newer
//!   build's word) matches nothing, and a level it can't read is Read:
//!   never wider than the user chose.

use std::collections::{BTreeSet, HashMap, HashSet};

use juggler_core::agent_access::{AccessLevel, AgentAction, PoolAccess};
use juggler_core::model::{ProjectId, SessionId};
use juggler_core::pools::talk::PoolTalk;
use juggler_core::storage::{
    MemberLevel, MemberRef, Pool, PoolKind, PoolMember, PoolRole, Scope, Storage, TalkKey, TalkRule,
};
use juggler_link::proto;

use super::{RemotePool, local_id};
use crate::error::AppResult;

/// The owner's pool, as it sends its rules. A pool that doesn't span
/// Macs (or is gone) sends only that it doesn't: [`withdrawal`].
///
/// # Errors
///
/// Storage failures.
pub fn spec_of(storage: &Storage, pool: &Pool, this_mac: &str) -> AppResult<proto::PoolSpec> {
    if !pool.spans_macs {
        return Ok(withdrawal());
    }
    let access = storage.agent_access().access(&pool.id)?;
    let (scope_every, scope_root_digests, scope_no_project) = match &pool.scope {
        Scope::Every => (true, Vec::new(), false),
        Scope::These(projects) => {
            let mut digests = Vec::new();
            for project in projects.iter().flatten() {
                if let Ok(record) = storage.projects().get(project) {
                    digests.push(crate::crossmachine::root_digest(&record.root));
                }
            }
            digests.sort();
            (false, digests, projects.contains(&None))
        }
    };
    let here = Here::read(storage, this_mac)?;
    let members: Vec<PoolMember> = storage
        .pools()
        .members()?
        .into_iter()
        .filter(|row| row.pool_id == pool.id && travels(&row.member, &here))
        .collect();
    let sent: HashSet<MemberRef> = members.iter().map(|row| row.member.clone()).collect();
    let talk = storage
        .pools()
        .talk()?
        .into_iter()
        .filter(|(pool_id, ..)| *pool_id == pool.id)
        .filter_map(|(_, key, rule)| match key {
            TalkKey::Roles(from, to) => Some(talk_rule(
                format!("role:{}", from.as_str()),
                format!("role:{}", to.as_str()),
                rule,
            )),
            TalkKey::Connection(from, to) => (sent.contains(&from) || sent.contains(&to))
                .then(|| talk_rule(from.to_wire(), to.to_wire(), rule)),
        })
        .collect();
    Ok(proto::PoolSpec {
        spans_macs: true,
        name: crate::features::messages::pool_name(storage, &pool.id)
            .unwrap_or_else(|_| pool.name.clone()),
        level: access
            .level
            .unwrap_or(AccessLevel::Read)
            .as_str()
            .to_owned(),
        custom_actions: words(&access.custom),
        hop_limit: access.hop_limit,
        delivery_stopped: access.delivery_stopped,
        sealed: pool.sealed,
        scope_every,
        scope_root_digests,
        scope_no_project,
        members: members
            .iter()
            .map(|row| proto::PoolMemberRule {
                member_ref: row.member.to_wire(),
                role: row.role.as_str().to_owned(),
                level: row
                    .level
                    .as_ref()
                    .map(|level| level.level.clone())
                    .unwrap_or_default(),
                custom_actions: row
                    .level
                    .as_ref()
                    .map(|level| {
                        level
                            .custom_actions
                            .split(',')
                            .filter(|word| !word.is_empty())
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect(),
        talk,
        always_allowed: words(&access.rules),
    })
}

/// A pool switched off (or gone): it says so and nothing else.
#[must_use]
pub fn withdrawal() -> proto::PoolSpec {
    proto::PoolSpec::default()
}

fn talk_rule(from_ref: String, to_ref: String, rule: TalkRule) -> proto::PoolTalkRule {
    proto::PoolTalkRule {
        from_ref,
        to_ref,
        rule: rule.as_str().to_owned(),
    }
}

fn words(actions: &BTreeSet<AgentAction>) -> Vec<String> {
    actions
        .iter()
        .map(|action| action.as_str().to_owned())
        .collect()
}

/// What lives on this Mac, to tell a member naming it from one naming a
/// paired Mac's.
struct Here {
    mac: String,
    sessions: HashSet<SessionId>,
    works: HashSet<String>,
    apps: HashSet<String>,
    accounts: HashSet<String>,
}

impl Here {
    fn read(storage: &Storage, this_mac: &str) -> AppResult<Self> {
        let works = storage.switch_graph().works_by_session()?;
        Ok(Self {
            mac: this_mac.to_owned(),
            sessions: storage
                .sessions()
                .pool_facts()?
                .into_iter()
                .map(|facts| facts.session)
                .chain(works.keys().cloned())
                .collect(),
            works: works
                .values()
                .map(|work| work.as_str().to_owned())
                .collect(),
            apps: storage
                .apps()
                .list()?
                .into_iter()
                .map(|app| app.id)
                .collect(),
            accounts: storage
                .subscriptions()
                .list()?
                .into_iter()
                .map(|account| account.id)
                .collect(),
        })
    }
}

/// R2: whether a member travels: it names a paired Mac or something on
/// one. Everyone in scope, a Tool, a Watched conversation and anything on
/// this Mac stay here (this Mac's sessions travel in its roster).
fn travels(member: &MemberRef, here: &Here) -> bool {
    match member {
        MemberRef::Mac(id) => *id != here.mac,
        MemberRef::Session(id) => !here.sessions.contains(id),
        MemberRef::Work(id) => !here.works.contains(id.as_str()),
        MemberRef::App(id) => !here.apps.contains(id),
        MemberRef::Account(id) => !here.accounts.contains(id),
        MemberRef::Tool(_) | MemberRef::Everyone | MemberRef::Conversation { .. } => false,
    }
}

/// A peer's pool as this Mac's resolver reads it: its rules over this
/// Mac's projects, under [`local_id`] so it never meets a pool of this
/// Mac's. Members it can't read are left out (they match nothing).
#[must_use]
pub fn as_local<S: std::hash::BuildHasher>(
    pool: &RemotePool,
    digests: &HashMap<String, ProjectId, S>,
) -> (Pool, Vec<PoolMember>) {
    let spec = &pool.spec;
    let id = local_id(&pool.owner, &pool.pool_id);
    let scope = if spec.scope_every {
        Scope::Every
    } else {
        let mut projects: BTreeSet<Option<ProjectId>> = spec
            .scope_root_digests
            .iter()
            .filter_map(|digest| digests.get(digest).cloned().map(Some))
            .collect();
        if spec.scope_no_project {
            projects.insert(None);
        }
        Scope::These(projects)
    };
    let members = spec
        .members
        .iter()
        .filter_map(|rule| {
            let member = MemberRef::parse(&rule.member_ref)?;
            // Never one that would bring in every session here.
            if matches!(
                member,
                MemberRef::Everyone | MemberRef::Tool(_) | MemberRef::Conversation { .. }
            ) {
                return None;
            }
            Some(PoolMember {
                pool_id: id.clone(),
                member,
                role: PoolRole::parse(&rule.role)?,
                joined_at: 0,
                level: (!rule.level.is_empty()).then(|| MemberLevel {
                    level: rule.level.clone(),
                    custom_actions: rule.custom_actions.join(","),
                }),
            })
        })
        .collect();
    (
        Pool {
            id,
            name: spec.name.clone(),
            kind: PoolKind::User,
            project: None,
            created_at: 0,
            spans_macs: true,
            scope,
            sealed: spec.sealed,
            skip_held: false,
        },
        members,
    )
}

/// A peer's pool's talk rules.
#[must_use]
pub fn talk_of(spec: &proto::PoolSpec) -> PoolTalk {
    let keys: Vec<(TalkKey, TalkRule)> = spec
        .talk
        .iter()
        .filter_map(|rule| {
            let decided = TalkRule::parse(&rule.rule)?;
            let key = match (
                rule.from_ref.strip_prefix("role:"),
                rule.to_ref.strip_prefix("role:"),
            ) {
                (Some(from), Some(to)) => {
                    TalkKey::Roles(PoolRole::parse(from)?, PoolRole::parse(to)?)
                }
                (None, None) => TalkKey::Connection(
                    MemberRef::parse(&rule.from_ref)?,
                    MemberRef::parse(&rule.to_ref)?,
                ),
                _ => return None,
            };
            Some((key, decided))
        })
        .collect();
    PoolTalk::new(keys.iter().map(|(key, rule)| (key, *rule)))
}

/// A peer's pool's level, rules, hop limit and delivery stop, as the
/// decision point reads them. A level this build can't read is Read.
#[must_use]
pub fn access_of(spec: &proto::PoolSpec) -> PoolAccess {
    let actions = |words: &[String]| -> BTreeSet<AgentAction> {
        words
            .iter()
            .filter_map(|word| AgentAction::parse(word))
            .collect()
    };
    PoolAccess {
        level: Some(AccessLevel::parse(&spec.level).unwrap_or(AccessLevel::Read)),
        custom: actions(&spec.custom_actions),
        rules: actions(&spec.always_allowed),
        hop_limit: Some(spec.hop_limit)
            .filter(|limit| juggler_core::agent_access::HOP_LIMITS.contains(limit))
            .unwrap_or(*juggler_core::agent_access::HOP_LIMITS.start()),
        delivery_stopped: spec.delivery_stopped,
    }
}
