//! ADR-0042 §6.2 and §7.4: **the report-preferences card.** A run's
//! `draft_report_prefs`, or What Bot noticed's Make it a rule and Edit,
//! fill it; code checks every change (`reports::prefs::check`) and words
//! each one as its setting's name; only the user's Save writes them
//! (`reports_prefs_save`). Bot never changes a preference by itself
//! (D-123, D-136).

use std::sync::Arc;

use super::dto::BotCard;
use crate::error::{AppError, AppResult};
use crate::features::reports::prefs::{EMPHASIS, ReportPrefChange, ReportSubject, check};
use crate::state::AppState;

/// The card for `changes`, every one checked by code (none when a change
/// doesn't fit).
#[must_use]
pub fn card(changes: Vec<ReportPrefChange>) -> Option<BotCard> {
    let labels = changes
        .iter()
        .map(|change| check(change).ok().map(|c| c.label.as_str().to_owned()))
        .collect::<Option<Vec<_>>>()?;
    (!changes.is_empty()).then_some(BotCard::ReportPrefs { changes, labels })
}

/// Bot's words with the card, to the user: "Here's the change, “Short
/// reports”, so you can check it. Nothing changes until you save it."
#[must_use]
pub fn said(labels: &[String]) -> String {
    let named = labels
        .iter()
        .map(|l| format!("\u{201c}{l}\u{201d}"))
        .collect::<Vec<_>>()
        .join(" and ");
    let change = if labels.len() == 1 {
        "change"
    } else {
        "changes"
    };
    format!("Here's the {change}, {named}, so you can check it. Nothing changes until you save it.")
}

/// A turn whose reply is the card's sentence, written by code (no model
/// step: the card says what it changes).
#[must_use]
pub fn answered(labels: &[String], model: &dyn super::model::BotModel) -> super::answer::Answer {
    super::answer::Answer {
        outcome: Some(super::dto::BotOutcome::General),
        general: Some(super::dto::BotGeneral {
            text: said(labels),
            model_name: model.status().model_name.unwrap_or_default(),
            off_topic: false,
        }),
        ..super::answer::Answer::default()
    }
}

/// What an observed preference (`observed:<kind>:<id>:<group>`) says, as a
/// stated one would: a group read closely or skipped as more or less of
/// it; a project, App, Account or pool followed as reports only about it;
/// a part of the day read as a report at that time.
#[must_use]
pub fn rule_of(
    key: &str,
    stance: &str,
    part: Option<&str>,
    name: &dyn Fn(&str, &str) -> Option<String>,
) -> Option<ReportPrefChange> {
    let mut parts = key.strip_prefix("observed:")?.splitn(3, ':');
    let (kind, id, group) = (parts.next()?, parts.next()?, parts.next()?);
    let group = (group != "-")
        .then_some(group)
        .or((kind == "group").then_some(id));
    let emphasis = |way: &str| {
        group
            .filter(|g| EMPHASIS.contains(g))
            .map(|g| ReportPrefChange {
                slot: "emphasis".to_owned(),
                subject: None,
                value: serde_json::json!({ way: [g] }),
            })
    };
    match stance {
        "likes" => emphasis("more"),
        "dislikes" => emphasis("less"),
        "cares_about" if matches!(kind, "project" | "app" | "account" | "pool") => {
            Some(ReportPrefChange {
                slot: "scope_only".to_owned(),
                subject: Some(ReportSubject {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                    name: name(kind, id)?,
                }),
                value: serde_json::Value::Null,
            })
        }
        "rule" => {
            let at = match part? {
                "morning" => "09:00",
                "afternoon" => "13:00",
                "evening" => "18:00",
                _ => return None,
            };
            Some(ReportPrefChange {
                slot: "times".to_owned(),
                subject: None,
                value: serde_json::json!({ "at": [at], "days": "daily" }),
            })
        }
        _ => None,
    }
    .filter(|change| check(change).is_ok())
}

/// A project's, App's, Account's or pool's name, as AI Juggler shows it.
fn name_in(
    world: &super::world::World,
    apps: &[(String, String)],
    kind: &str,
    id: &str,
) -> Option<String> {
    match kind {
        "project" => world
            .projects
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone()),
        "app" => apps.iter().find(|(a, _)| a == id).map(|(_, n)| n.clone()),
        "account" => world
            .accounts
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.title.clone()),
        "pool" => world
            .pools
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.title.clone()),
        _ => None,
    }
}

/// Make it a rule on What Bot noticed's item `key`: its card, filled from
/// it (none when it says nothing a report preference can hold).
///
/// # Errors
///
/// A key that isn't an observed preference's; storage.
pub fn bot_report_rule_impl(state: &Arc<AppState>, key: &str) -> AppResult<Option<BotCard>> {
    if !key.starts_with("observed:") || !juggler_core::storage::memory::code_like(key, 200) {
        return Err(AppError::Validation {
            subject: "memory",
            message: "That isn't something Bot noticed.".to_owned(),
        });
    }
    let record = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage
            .memory()
            .current(key)
            .map_err(super::commands::memory_error)?
    };
    let Some(record) = record else {
        return Ok(None);
    };
    let field = |name: &str| {
        record
            .payload
            .get(name)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let world = super::world::gather(state)?;
    let apps = super::world::app_rows(state);
    let change = rule_of(
        key,
        field("stance").as_deref().unwrap_or_default(),
        field("part").as_deref(),
        &|kind, id| name_in(&world, &apps, kind, id),
    );
    Ok(change.and_then(|c| card(vec![c])))
}

/// Make it a rule (see [`bot_report_rule_impl`]).
///
/// # Errors
///
/// As [`bot_report_rule_impl`].
#[tauri::command]
pub async fn bot_report_rule(
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<Option<BotCard>> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_report_rule_impl(state, &key)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(_: &str, id: &str) -> Option<String> {
        (id == "p-web").then(|| "web-app".to_owned())
    }

    /// §7.4: each stance fills the card a stated preference would, checked
    /// by code, and one a preference can't hold fills none.
    #[test]
    fn an_observed_preference_fills_the_card_it_would_be_as_a_rule() {
        let less = rule_of("observed:group:usage:usage", "dislikes", None, &named).unwrap();
        assert_eq!(less.slot, "emphasis");
        assert_eq!(less.value, serde_json::json!({ "less": ["usage"] }));
        let only = rule_of("observed:project:p-web:-", "cares_about", None, &named).unwrap();
        assert_eq!(only.slot, "scope_only");
        assert_eq!(
            only.subject.as_ref().map(|s| s.name.as_str()),
            Some("web-app")
        );
        let morning = rule_of(
            "observed:group:report:report",
            "rule",
            Some("morning"),
            &named,
        )
        .unwrap();
        assert_eq!(
            morning.value,
            serde_json::json!({ "at": ["09:00"], "days": "daily" })
        );
        // A project that is gone, a group no report setting holds: none.
        assert!(rule_of("observed:project:p-gone:-", "cares_about", None, &named).is_none());
        assert!(rule_of("observed:session:s1:-", "likes", None, &named).is_none());
        let card = card(vec![only]).unwrap();
        assert!(
            matches!(card, BotCard::ReportPrefs { ref labels, .. } if labels == &["Reports only about web-app"])
        );
    }
}
