//! AJ-E3830 (D-149; 0.5.2's ruling): Bot pre-fills the Watches form; the
//! user saves. 0.5.6 (`docs/design/bot-north-star.md` §4: no code route
//! ahead of the loop): a watch or a reminder is the loop's `draft` call
//! ([`of_loop`]); the form opens with what code verified from the user's
//! words, the record the model chose pinned as its target
//! ([`crate::features::watches::draft::prefill`]); a field nothing
//! verified stays empty for the user, and only the user's click adds the
//! watch. With every field verified and the user's Watches Beta on
//! (Settings › AI › Models), Bot shows its confirm card instead.
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::dto::{BotRowInfo, BotRowKind, BotTurnInfo};
use super::world::World;
use crate::features::ai::engine::Stop;
use crate::features::ai::jobs;
use crate::features::schedule::remind_draft;
use crate::features::watches::commands::{watches_catalogue_impl, watches_preview_impl};
use crate::features::watches::draft::prefill::{self, PrefillField, PrefillWhy, WatchPrefill};
use crate::features::watches::draft::{Ask, Candidate, WatchDrafted};
use crate::features::watches::model::WatchTarget;
use crate::features::watches::words::Lang;
use crate::state::AppState;

/// How long the two calls may take, retries included.
const WAIT: Duration = Duration::from_secs(45);
/// The most sessions offered as targets (the newest first).
const SESSIONS_MAX: usize = 24;

fn offered(state: &Arc<AppState>, target: &WatchTarget) -> Vec<String> {
    watches_catalogue_impl(state, target, Lang::En)
        .map(|entries| entries.into_iter().map(|e| e.code).collect())
        .unwrap_or_default()
}

/// The targets the request may be about: the newest sessions, their
/// projects and Apps, and the Accounts.
fn candidates(state: &Arc<AppState>, world: &World) -> Vec<Candidate> {
    let mut sessions: Vec<_> = world
        .sessions
        .iter()
        .filter(|row| row.kind == BotRowKind::Session && !row.gone && !row.name_hidden)
        .collect();
    sessions.sort_by_key(|row| std::cmp::Reverse(row.at_ms.unwrap_or(0)));
    sessions.truncate(SESSIONS_MAX);
    let mut out = Vec::new();
    let mut projects: Vec<(String, String)> = Vec::new();
    let mut apps: Vec<(String, String)> = Vec::new();
    for row in &sessions {
        let target = WatchTarget::Session(row.id.clone());
        out.push(Candidate {
            offered: offered(state, &target),
            target,
            name: row.title.clone(),
            aliases: Vec::new(),
            app: row.app_label.clone(),
            project: row.project.clone(),
        });
        if let (Some(id), Some(name)) = (&row.project_id, &row.project)
            && !projects.iter().any(|(p, _)| p == id)
        {
            projects.push((id.clone(), name.clone()));
        }
        if let (Some(id), Some(name)) = (&row.app_id, &row.app_label)
            && !apps.iter().any(|(a, _)| a == id)
        {
            apps.push((id.clone(), name.clone()));
        }
    }
    for (id, name) in apps {
        let target = WatchTarget::App(id);
        out.push(Candidate {
            offered: offered(state, &target),
            target,
            name,
            app: None,
            project: None,
            aliases: Vec::new(),
        });
    }
    for (id, name) in projects {
        let target = WatchTarget::Project(id);
        out.push(Candidate {
            offered: offered(state, &target),
            target,
            name,
            app: None,
            project: None,
            aliases: Vec::new(),
        });
    }
    for row in world
        .accounts
        .iter()
        .filter(|row| row.kind == BotRowKind::Account)
    {
        // AJ-E3875: a watch on an Account is kept under its folder (the
        // one its room is read from first).
        let target = WatchTarget::Account(watched_folder(row));
        out.push(Candidate {
            offered: offered(state, &target),
            target,
            name: row.title.clone(),
            app: None,
            project: None,
            aliases: Vec::new(),
        });
    }
    out
}

/// AJ-E3875: the folder an Account's watch is kept under (watches read
/// a folder's usage): its first; one with none is its own id.
fn watched_folder(row: &BotRowInfo) -> String {
    row.folders.first().unwrap_or(&row.id).clone()
}

/// The form the loop's draft opens (0.5.6): a watch on the record the model
/// chose, a reminder about it; the rest read by code from the user's
/// `question` (never the model's words). None when the draft is another
/// kind's, or the Watches job (a watch) or the schedules (a reminder)
/// aren't on.
#[must_use]
pub fn of_loop(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    draft: &crate::features::ai::tools::ConfirmDraft,
) -> Option<WatchDrafted> {
    use crate::features::ai::tools::{ConfirmDraft, RefKind};
    let target_of = |kind: RefKind, id: &str| match kind {
        RefKind::Session => Some(WatchTarget::Session(id.to_owned())),
        RefKind::Account => Some(WatchTarget::Account(
            world
                .accounts
                .iter()
                .find(|row| row.id == id)
                .map_or_else(|| id.to_owned(), watched_folder),
        )),
        _ => None,
    };
    match draft {
        ConfirmDraft::Watch { target, .. } => {
            if !crate::features::flags::is_on(&jobs::WATCHES_ON) {
                return None;
            }
            let chip = target_of(target.kind, &target.id);
            drafted_with(
                &NoModel,
                state,
                world,
                question,
                card_on(state),
                chip.as_ref(),
            )
        }
        ConfirmDraft::Reminder { about, .. } => {
            state.schedules.registry()?;
            let chip = about
                .as_ref()
                .and_then(|a| target_of(a.kind, &a.id).map(|target| (target, a.name.clone())));
            Some(reminder_about(state, world, question, chip))
        }
        _ => None,
    }
}

/// No model: every call fails, so code alone fills what it reads.
struct NoModel;

impl crate::features::ai::run::JobModel for NoModel {
    fn generate(
        &self,
        _request: &crate::features::ai::engine::Request,
        _stop: &Stop,
    ) -> Result<crate::features::ai::engine::Draft, crate::features::ai::run::AiFailure> {
        Err(crate::features::ai::run::AiFailure::Refused)
    }
}

/// The Watches switch: Bot's confirm card for a request code fully
/// verified. On by default (D-157); off once the user turns it off in
/// Settings › AI › Models. Nothing is saved either way until the user's
/// click (D-153).
fn card_on(state: &AppState) -> bool {
    state.storage.lock().is_ok_and(|storage| {
        let stored = storage
            .app_settings()
            .get(&jobs::beta_key(jobs::WATCHES.job))
            .ok()
            .flatten();
        jobs::switch_on(&jobs::WATCHES, stored.as_deref())
    })
}

/// The reminder draft for `question`, about `chip`'s record when the loop
/// named one, else the one target the words settle.
fn reminder_about(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    chip: Option<(WatchTarget, String)>,
) -> WatchDrafted {
    let about = chip.or_else(|| {
        let cands = candidates(state, world);
        let found = crate::features::watches::resolve::resolve(question, &cands);
        match found.candidates.as_slice() {
            [one] if found.picker.is_empty() => {
                cands.get(*one).map(|c| (c.target.clone(), c.name.clone()))
            }
            _ => None,
        }
    });
    WatchDrafted::Remind {
        reminder: remind_draft::draft(
            question,
            world.now_ms,
            &crate::features::schedule::zone::local(),
            about,
        ),
    }
}

/// The pre-filled form for `question` through `model` (code alone with
/// no model); `card`: the user's Watches Beta; `chip`: the record it
/// is about, by its key.
pub fn drafted_with(
    model: &dyn crate::features::ai::run::JobModel,
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    card: bool,
    chip: Option<&WatchTarget>,
) -> Option<WatchDrafted> {
    let cands = candidates(state, world);
    let day = 86_400_000;
    let local = world.now_ms + world.offset_hours * 3_600_000;
    let ask = Ask {
        request: question,
        candidates: &cands,
        midnight_ms: world.now_ms - local.rem_euclid(day),
        now_ms: world.now_ms,
    };
    let check = |d: &crate::features::watches::commands::WatchDraftInfo| {
        watches_preview_impl(state, d, Lang::En)
            .ok()
            .and_then(|p| p.problem)
    };
    // 0.5.11 (D-200): patient on a test's pinned clock (the gate's path
    // never depends on how loaded the machine is).
    let stop = Stop::at(Instant::now() + juggler_core::clock::patient(WAIT));
    let (mut prefill, _) = prefill::prefill(model, &ask, &stop, &check)?;
    if let Some(chip) = chip {
        pinned(&mut prefill, chip, &offered(state, chip), &check);
    }
    prefill.card &= card;
    Some(WatchDrafted::Prefilled { prefill })
}

/// 0.5.2 G65: the chip's record (a session or an Account, by its key, so
/// verified) is the target. Words that named another target leave it for
/// the user with both offered (never a guess); a condition the record
/// can't report leaves, offered as the nearest; with every field verified
/// the card may be offered as for any request.
fn pinned(
    p: &mut WatchPrefill,
    chip: &WatchTarget,
    offered: &[String],
    check: &dyn Fn(&crate::features::watches::commands::WatchDraftInfo) -> Option<String>,
) {
    match p.draft.targets.as_slice() {
        [] => {}
        [one] if one == chip => {}
        others => {
            let mut choices = vec![chip.clone()];
            choices.extend(others.iter().filter(|t| *t != chip).cloned());
            p.draft.targets.clear();
            if !p.left.contains(&PrefillField::Target) {
                p.left.insert(0, PrefillField::Target);
            }
            p.choices = choices;
            p.why = PrefillWhy::Several;
            p.card = false;
            return;
        }
    }
    p.draft.targets = vec![chip.clone()];
    p.left.retain(|f| *f != PrefillField::Target);
    p.choices.clear();
    let (kept, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut p.draft.conditions)
        .into_iter()
        .partition(|c| offered.contains(&c.code));
    p.draft.conditions = kept;
    if !gone.is_empty() && p.draft.conditions.is_empty() {
        p.nearest = None;
        if !p.left.contains(&PrefillField::Condition) {
            p.left.push(PrefillField::Condition);
        }
    }
    if p.nearest.as_ref().is_some_and(|n| !offered.contains(n)) {
        p.nearest = None;
    }
    // An unsaid "until it ends" is only for a session.
    if !matches!(chip, WatchTarget::Session(_))
        && p.draft.lifetime == crate::features::watches::model::LifetimeChoice::UntilEnds
    {
        p.draft.lifetime = crate::features::watches::model::LifetimeChoice::Unsaid;
    }
    if p.left.is_empty() {
        p.why = PrefillWhy::Verified;
    } else if p.why == PrefillWhy::Several {
        p.why = PrefillWhy::Unread;
    }
    p.card = p.left.is_empty() && check(&p.draft).is_none();
}

/// The fields left, in words ("how long and quiet hours").
fn left_words(left: &[PrefillField]) -> String {
    let names: Vec<&str> = left
        .iter()
        .map(|f| match f {
            PrefillField::Target => "what to watch",
            PrefillField::Condition => "what to watch for",
            PrefillField::Lifetime => "how long",
            PrefillField::QuietHours => "quiet hours",
        })
        .collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The pre-fill's one line, in code's words (the window says it in the
/// user's language from the same fields).
#[must_use]
pub fn prefill_line(p: &WatchPrefill) -> String {
    let filled = p.left.len() < 4
        && !(p.left.contains(&PrefillField::Target) && p.left.contains(&PrefillField::Condition));
    let left = left_words(&p.left);
    match (p.why, p.asked.as_deref()) {
        (PrefillWhy::Verified, _) if p.card => {
            "Here is the watch. Check it, then click Watch.".to_owned()
        }
        (PrefillWhy::Verified, _) => {
            "I filled in the Watches form. Check it and click Watch.".to_owned()
        }
        (PrefillWhy::Several, _) => {
            let rest: Vec<PrefillField> = p
                .left
                .iter()
                .copied()
                .filter(|f| *f != PrefillField::Target)
                .collect();
            let also = left_words(&rest);
            if also.is_empty() {
                "More than one matches that name, so the Watches form asks which one.".to_owned()
            } else {
                format!("More than one matches that name, so the Watches form asks which one. Also left for you to pick: {also}.")
            }
        }
        (PrefillWhy::CantWatch, Some(asked)) => {
            let near = if p.nearest.is_some() {
                " The nearest it can watch is marked."
            } else {
                ""
            };
            format!("I can't watch for “{asked}”. The Watches form is open with what I could fill in.{near}")
        }
        (PrefillWhy::NoCondition, _) if filled => {
            "Your words don't say what to watch for. The Watches form is open with the rest filled in.".to_owned()
        }
        _ if !filled => {
            "I couldn't fill the form from your words. The Watches form is open.".to_owned()
        }
        (_, Some(asked)) => format!(
            "I couldn't read “{asked}”. Left for you to pick: {left}. The Watches form is open."
        ),
        _ => format!("Left for you to pick: {left}. The Watches form is open."),
    }
}

/// The turn's one line, in code's words (the window says it in the
/// user's language from the same kind).
#[must_use]
pub fn shown(d: &WatchDrafted) -> String {
    match d {
        WatchDrafted::Filled { .. } => {
            "I filled in the Watches form. Check it and click to add the watch.".to_owned()
        }
        WatchDrafted::Pick { .. } => {
            "Two match that name: the Watches form asks which one.".to_owned()
        }
        WatchDrafted::CantWatch { asked, draft } => {
            if draft.is_some() {
                format!(
                    "I can't watch for “{asked}”. The Watches form is open with the nearest I can."
                )
            } else {
                format!("I can't watch for “{asked}”. The Watches form is open.")
            }
        }
        WatchDrafted::Form => {
            "I couldn't fill the form from your words. The Watches form is open.".to_owned()
        }
        WatchDrafted::Prefilled { prefill } => prefill_line(prefill),
        WatchDrafted::Remind { reminder } => {
            if reminder.at_ms.is_some() {
                "I drafted the reminder. Check the time, then set it.".to_owned()
            } else {
                "I drafted the reminder. Pick a time, then set it.".to_owned()
            }
        }
    }
}

/// Sets the turn id on the draft (the watch records which Bot turn it
/// came from once the user adds it) and puts it on the turn.
pub fn attach(info: &mut BotTurnInfo, mut d: WatchDrafted) {
    let turn = info.id.clone();
    match &mut d {
        WatchDrafted::Filled { draft } | WatchDrafted::Pick { draft } => {
            draft.chat_turn = Some(turn);
        }
        WatchDrafted::CantWatch {
            draft: Some(draft), ..
        } => draft.chat_turn = Some(turn),
        WatchDrafted::Remind { reminder } => reminder.chat_turn = Some(turn),
        WatchDrafted::Prefilled { prefill } => prefill.draft.chat_turn = Some(turn),
        WatchDrafted::CantWatch { draft: None, .. } | WatchDrafted::Form => {}
    }
    info.watch_draft = Some(d);
}

#[cfg(test)]
#[path = "watch_draft_tests.rs"]
mod tests;
