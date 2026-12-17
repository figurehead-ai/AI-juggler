//! What the records relate beyond a row's own fields (0.5.10, AJ-E3886,
//! Bot memory v2 §13.7): the declared links `uses_account` (a session's
//! folder signs in to an Account), `member_of` (a session's pools) and
//! `works_on` (the tasks a session worked), read once per sync and written
//! by [`super::sync`].

use std::collections::HashMap;

use juggler_core::storage::Storage;

use super::ablation::{Piece, on};
use super::pack::Field;
use crate::features::bot::dto::BotRowInfo;
use crate::features::bot::world::World;

/// The relations a sync reads beside the rows.
#[derive(Clone, Debug, Default)]
pub struct Relations {
    /// Each folder's Account row id.
    accounts: HashMap<String, String>,
    /// Each session's pools now; `None`: the memberships weren't read
    /// (nothing is unlinked then).
    pools: Option<HashMap<String, Vec<String>>>,
    /// The tasks each session worked (the newest links).
    tasks: HashMap<String, Vec<String>>,
}

impl Relations {
    /// The Accounts by folder from `world` alone (no pools, no tasks).
    #[must_use]
    pub fn of(world: &World) -> Self {
        let mut accounts = HashMap::new();
        for account in &world.accounts {
            accounts.insert(account.id.clone(), account.id.clone());
            for folder in &account.folders {
                accounts
                    .entry(folder.clone())
                    .or_insert_with(|| account.id.clone());
            }
        }
        Self {
            accounts,
            ..Self::default()
        }
    }

    /// [`Self::of`], with each session's pools (the pools' membership
    /// rules over every session's facts) and the tasks each worked, read
    /// from `storage`.
    #[must_use]
    pub fn read(storage: &Storage, world: &World) -> Self {
        let mut out = Self::of(world);
        if let (Ok(memberships), Ok(facts)) = (
            crate::features::pools::members::memberships(storage),
            crate::features::pools::members::facts(storage),
        ) {
            out.pools = Some(
                facts
                    .values()
                    .map(|facts| {
                        let pools = memberships
                            .resolve(facts)
                            .placements
                            .into_iter()
                            .map(|place| place.pool_id)
                            .collect();
                        (facts.session.to_string(), pools)
                    })
                    .collect(),
            );
        }
        let sessions: Vec<String> = world.sessions.iter().map(|s| s.id.clone()).collect();
        for (session, task, _, _) in storage.tasks().of_sessions(&sessions).unwrap_or_default() {
            let tasks = out.tasks.entry(session).or_default();
            if !tasks.contains(&task) {
                tasks.push(task);
            }
        }
        out
    }

    /// With each session's pools set (tests).
    #[cfg(test)]
    #[must_use]
    pub fn with_pools(mut self, pools: &[(&str, &[&str])]) -> Self {
        self.pools = Some(
            pools
                .iter()
                .map(|(s, p)| ((*s).to_owned(), p.iter().map(|x| (*x).to_owned()).collect()))
                .collect(),
        );
        self
    }

    /// With the tasks each session worked (tests).
    #[cfg(test)]
    #[must_use]
    pub fn with_tasks(mut self, tasks: &[(&str, &str)]) -> Self {
        for (session, task) in tasks {
            self.tasks
                .entry((*session).to_owned())
                .or_default()
                .push((*task).to_owned());
        }
        self
    }

    /// The ids `row`'s `field` relates it to, each with the name the record
    /// gives it, and whether they are the whole truth: a relation the
    /// records no longer hold is unlinked only then. None of the declared
    /// ones with their piece off (the ablation).
    #[must_use]
    pub fn ids<'r>(
        &self,
        row: &'r BotRowInfo,
        field: Field,
    ) -> (Vec<(String, Option<&'r str>)>, bool) {
        let declared = matches!(field, Field::Account | Field::Pools | Field::Tasks);
        if declared && !on(Piece::Links) {
            return (Vec::new(), false);
        }
        let own = |id: Option<&String>, name: Option<&'r str>| {
            (id.map(|id| (id.clone(), name)).into_iter().collect(), true)
        };
        let bare = |ids: Vec<String>| ids.into_iter().map(|id| (id, None)).collect();
        match field {
            Field::Project => own(row.project_id.as_ref(), row.project.as_deref()),
            Field::App => own(row.app_id.as_ref(), row.app_label.as_deref()),
            Field::Pool => own(row.pool_id.as_ref(), row.pool.as_deref()),
            Field::Account => (
                bare(
                    row.folders
                        .iter()
                        .filter_map(|folder| self.accounts.get(folder).cloned())
                        .take(1)
                        .collect(),
                ),
                !self.accounts.is_empty(),
            ),
            Field::Pools => self.pools.as_ref().map_or((Vec::new(), false), |pools| {
                (bare(pools.get(&row.id).cloned().unwrap_or_default()), true)
            }),
            // The newest links only: what isn't read isn't known gone.
            Field::Tasks => (
                bare(self.tasks.get(&row.id).cloned().unwrap_or_default()),
                false,
            ),
        }
    }
}
