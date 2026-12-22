//! Deriving preferences from observations (ADR-0042 §7.2): code, not a
//! model. Deterministic: the same observations at the same time give the
//! same preferences.
//!
//! - **Engagement per (subject, group):** each signal's compiled weight
//!   ([`weight`]), decayed with a 21-day half-life.
//! - **A preference, sooner, then firmed up** (D-173): evidence of weight
//!   3 about the same thing on one day makes it (three opens, or one pin;
//!   0.5.7 counts the acts' weights, not the acts), **short** tier and low
//!   confidence (at most Early sign); evidence on 3 different days makes
//!   it **long**. One not reinforced is lowered and then archived by
//!   dreaming, under its node kind's tier rules (ADR-0038 §4); nothing
//!   here times it out. Its |score| is at least 2.5 (three acts of weight
//!   1). Its stance: **likes** or **dislikes** a feed group (its sign),
//!   **cares about** a project (0.5.7: a positive score from any of its
//!   acts: pins, opens and questions all say the user follows it), or a
//!   timing **rule** (70 % of `opened` in one part of the day over at
//!   least 10 days).
//! - **Confidence** from the weighted evidence and the consistency, at most 0.9: Clear
//!   pattern from 0.75, Early sign from 0.6; below 0.6 nothing is written;
//!   one that falls below 0.45 is forgotten.
//! - **Unlearned:** a subject and group the user forgot isn't learned
//!   again for 90 days.

use std::collections::{BTreeMap, BTreeSet};

use juggler_core::storage::memory::reports::Observation;
use serde::{Deserialize, Serialize};

/// The decay's half-life.
pub const HALF_LIFE_DAYS: f64 = 21.0;
/// The least |score| for a preference: three acts of weight 1, a few
/// days' decay allowed.
pub const SCORE_MIN: f64 = 2.5;
/// D-173, by weight since 0.5.7: the least evidence (the acts' weights,
/// undecayed: three opens or questions, or one pin) about one thing on one
/// day for a short-tier preference, and in all for any.
pub const EVIDENCE_MIN: f64 = 3.0;
/// D-173: the different days that make it long (promoted from short).
pub const DAYS_MIN: usize = 3;
/// D-173: the most confidence a short-tier preference has (Early sign).
pub const RECENT_CONFIDENCE_MAX: f64 = 0.65;
/// The most confidence an observed preference has (a stated one is 1).
pub const CONFIDENCE_MAX: f64 = 0.9;
/// Clear pattern from here.
pub const CLEAR: f64 = 0.75;
/// Early sign from here; nothing is written below.
pub const EARLY: f64 = 0.6;
/// A written preference whose confidence falls below this is forgotten.
pub const FORGET_BELOW: f64 = 0.45;
/// How long an `unlearn` holds.
pub const UNLEARN_MS: i64 = 90 * DAY_MS;
/// The fewest days for a timing rule.
pub const RULE_DAYS_MIN: usize = 10;
/// The share of opens in one part of the day for a timing rule.
pub const RULE_SHARE: f64 = 0.7;

const DAY_MS: i64 = 24 * 3_600_000;

/// A signal's compiled weight (§7.2); a signal that isn't engagement
/// (`pref_saved`, `pref_removed`, `unlearn`) weighs nothing. 0.5.7:
/// `unpinned` takes its pin back (−3), so a pin that alone makes an Early
/// sign also undoes it.
#[must_use]
pub fn weight(signal: &str) -> f64 {
    match signal {
        "pinned" | "more_like" => 3.0,
        "useful" => 2.0,
        "opened" | "asked" | "wrong" => 1.0,
        "dismissed" => -1.0,
        "ignored" => -0.5,
        "not_useful" => -2.0,
        "less_like" | "unpinned" => -3.0,
        _ => 0.0,
    }
}

/// 0.5.7: the entity kinds a preference is learned about. A session is
/// short-lived (its acts count for its project too), and an App, a pool or
/// an Account would be shown by its id until its label names it.
pub const LEARNED_ABOUT: &[&str] = &["project"];

/// What a preference says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    /// The user reads this group closely.
    Likes,
    /// The user skips this group.
    Dislikes,
    /// The user follows this entity.
    CaresAbout,
    /// The user reads reports at one part of the day.
    Rule,
}

/// A derived preference: ids, codes and numbers only, its label code's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Derived {
    /// Its stance.
    pub stance: Stance,
    /// `group`, `project`, `app`, `account`, `pool`, `session`, `task`.
    pub subject_kind: String,
    /// The id or the group's code.
    pub subject_id: String,
    /// The feed group, when one.
    pub grp: Option<String>,
    /// The decayed score.
    pub score: f64,
    /// 0.6 to 0.9.
    pub confidence: f64,
    /// Signals by kind.
    pub counts: BTreeMap<String, u32>,
    /// Different days seen.
    pub days: u32,
    /// The first and last signal, epoch ms.
    pub first_ms: i64,
    /// The last.
    pub last_ms: i64,
    /// The part of the day, for a rule (`morning`, `afternoon`, `evening`).
    pub part: Option<String>,
}

impl Derived {
    /// The record's subject key: one per subject and group.
    #[must_use]
    pub fn key(&self) -> String {
        format!(
            "observed:{}:{}:{}",
            self.subject_kind,
            self.subject_id,
            self.grp.as_deref().unwrap_or("-")
        )
    }

    /// The confidence words (§7.2).
    #[must_use]
    pub fn band(&self) -> &'static str {
        if self.confidence >= CLEAR {
            "clear"
        } else {
            "early"
        }
    }

    /// D-173: firmed up, the long tier: seen on [`DAYS_MIN`] different
    /// days (a timing rule always is). Short until then.
    #[must_use]
    pub fn long(&self) -> bool {
        self.days as usize >= DAYS_MIN
    }
}

#[derive(Default)]
struct Aggregate {
    score: f64,
    counts: BTreeMap<String, u32>,
    /// Evidence (the acts' weights, undecayed) per local day.
    days: BTreeMap<i64, f64>,
    first: i64,
    last: i64,
    /// The acts' signed weights, undecayed.
    agreeing: f64,
    /// The acts' weights, undecayed: the evidence.
    evidence: f64,
    signals: u32,
}

impl Aggregate {
    /// How much its acts agree with its sign, 0..=1.
    fn consistency(&self) -> f64 {
        if self.evidence <= 0.0 {
            return 0.0;
        }
        (self.agreeing * self.score.signum()).max(0.0) / self.evidence
    }
}

/// The local day number of `at_ms` with `offset_ms` added.
const fn day_of(at_ms: i64, offset_ms: i64) -> i64 {
    (at_ms + offset_ms).div_euclid(DAY_MS)
}

/// The confidence of an aggregate: its evidence (weighted, at most 10)
/// and how consistent its signs are, at most [`CONFIDENCE_MAX`].
fn confidence(evidence: f64, consistency: f64) -> f64 {
    let n = evidence.clamp(0.0, 10.0);
    (consistency * (0.5 + 0.04 * n)).min(CONFIDENCE_MAX)
}

/// Every aggregate's confidence and score, unfiltered (the decay pass
/// reads it for what is already written).
fn aggregates(
    observations: &[Observation],
    now_ms: i64,
    offset_ms: i64,
) -> BTreeMap<(String, String, Option<String>), Aggregate> {
    let mut out: BTreeMap<(String, String, Option<String>), Aggregate> = BTreeMap::new();
    for obs in observations {
        let w = weight(&obs.signal);
        if w == 0.0 {
            continue;
        }
        let age_min = i32::try_from((now_ms - obs.at_ms).max(0) / 60_000).unwrap_or(i32::MAX);
        let age_days = f64::from(age_min) / 1_440.0;
        let decayed = w * 0.5_f64.powf(age_days / HALF_LIFE_DAYS);
        let key = (
            obs.subject_kind.clone(),
            obs.subject_id.clone(),
            grp_key(obs),
        );
        let agg = out.entry(key).or_default();
        if agg.signals == 0 {
            agg.first = obs.at_ms;
        }
        agg.score += decayed;
        agg.signals += 1;
        agg.agreeing += w;
        agg.evidence += w.abs();
        *agg.counts.entry(obs.signal.clone()).or_default() += 1;
        *agg.days.entry(day_of(obs.at_ms, offset_ms)).or_default() += w.abs();
        agg.first = agg.first.min(obs.at_ms);
        agg.last = agg.last.max(obs.at_ms);
    }
    out
}

/// The group an observation is aggregated in: a feed group's own, but an
/// entity's acts together whatever post or surface they came through.
/// 0.5.6 (the coordinator's proof): a question is recorded with no group
/// and a pin, an open or a dismissal with its post's, so keyed by group
/// they never met, and "cares about" (a positive score with `asked`
/// among its signals) was never learned from them together.
fn grp_key(obs: &Observation) -> Option<String> {
    (obs.subject_kind == "group")
        .then(|| obs.grp.clone())
        .flatten()
}

fn unlearned(
    observations: &[Observation],
    now_ms: i64,
) -> BTreeSet<(String, String, Option<String>)> {
    observations
        .iter()
        .filter(|obs| obs.signal == "unlearn" && now_ms - obs.at_ms < UNLEARN_MS)
        .map(|obs| {
            (
                obs.subject_kind.clone(),
                obs.subject_id.clone(),
                grp_key(obs),
            )
        })
        .collect()
}

/// The preferences the observations support at `now_ms` (`offset_ms`:
/// local time minus UTC, for days and parts of the day).
#[must_use]
pub fn derive(observations: &[Observation], now_ms: i64, offset_ms: i64) -> Vec<Derived> {
    let forgotten = unlearned(observations, now_ms);
    let mut out = Vec::new();
    for ((kind, id, grp), agg) in aggregates(observations, now_ms, offset_ms) {
        if forgotten.contains(&(kind.clone(), id.clone(), grp.clone())) {
            continue;
        }
        // D-173: a busy day makes it (short); evidence on enough days,
        // however little a day, makes it too (long). 0.5.7: by weight.
        let busiest = agg.days.values().copied().fold(0.0, f64::max);
        let enough =
            agg.evidence >= EVIDENCE_MIN && (busiest >= EVIDENCE_MIN || agg.days.len() >= DAYS_MIN);
        if agg.score.abs() < SCORE_MIN || !enough {
            continue;
        }
        let long = agg.days.len() >= DAYS_MIN;
        let stance = if kind == "group" {
            if agg.score > 0.0 {
                Stance::Likes
            } else {
                Stance::Dislikes
            }
        } else if agg.score > 0.0 && LEARNED_ABOUT.contains(&kind.as_str()) {
            Stance::CaresAbout
        } else {
            continue;
        };
        let mut confidence = confidence(agg.evidence, agg.consistency());
        if confidence < EARLY {
            continue;
        }
        if !long {
            confidence = confidence.min(RECENT_CONFIDENCE_MAX);
        }
        out.push(Derived {
            stance,
            subject_kind: kind,
            subject_id: id,
            grp,
            score: (agg.score * 100.0).round() / 100.0,
            confidence: (confidence * 100.0).round() / 100.0,
            counts: agg.counts,
            days: u32::try_from(agg.days.len()).unwrap_or(u32::MAX),
            first_ms: agg.first,
            last_ms: agg.last,
            part: None,
        });
    }
    if let Some(rule) = timing_rule(observations, &forgotten, offset_ms) {
        out.push(rule);
    }
    out
}

/// The part of the day of a local hour.
const fn part_of(hour: i64) -> &'static str {
    match hour {
        5..=11 => "morning",
        12..=16 => "afternoon",
        17..=21 => "evening",
        _ => "night",
    }
}

/// §7.2's timing rule: at least 70 % of the report opens in one part of
/// the day, over at least 10 days.
fn timing_rule(
    observations: &[Observation],
    forgotten: &BTreeSet<(String, String, Option<String>)>,
    offset_ms: i64,
) -> Option<Derived> {
    let key = (
        "group".to_owned(),
        "report".to_owned(),
        Some("time".to_owned()),
    );
    if forgotten.contains(&key) {
        return None;
    }
    let opens: Vec<&Observation> = observations
        .iter()
        .filter(|obs| obs.signal == "opened" && obs.surface == "report")
        .collect();
    let days: BTreeSet<i64> = opens.iter().map(|o| day_of(o.at_ms, offset_ms)).collect();
    if days.len() < RULE_DAYS_MIN {
        return None;
    }
    let mut parts: BTreeMap<&str, u32> = BTreeMap::new();
    for open in &opens {
        let hour = (open.at_ms + offset_ms).rem_euclid(DAY_MS) / 3_600_000;
        *parts.entry(part_of(hour)).or_default() += 1;
    }
    let total = u32::try_from(opens.len()).unwrap_or(u32::MAX);
    let (part, n) = parts.into_iter().max_by_key(|(_, n)| *n)?;
    let share = f64::from(n) / f64::from(total);
    if share < RULE_SHARE {
        return None;
    }
    Some(Derived {
        stance: Stance::Rule,
        subject_kind: key.0,
        subject_id: key.1,
        grp: key.2,
        score: f64::from(n),
        confidence: (confidence(f64::from(total), share) * 100.0).round() / 100.0,
        counts: BTreeMap::from([("opened".to_owned(), total)]),
        days: u32::try_from(days.len()).unwrap_or(u32::MAX),
        first_ms: opens.iter().map(|o| o.at_ms).min().unwrap_or(0),
        last_ms: opens.iter().map(|o| o.at_ms).max().unwrap_or(0),
        part: Some(part.to_owned()),
    })
    .filter(|rule| rule.confidence >= EARLY)
}

/// The current confidence of an already-written preference's subject
/// (the decay pass): `None` when nothing supports it any more.
#[must_use]
pub fn confidence_now(
    observations: &[Observation],
    key: &(String, String, Option<String>),
    now_ms: i64,
    offset_ms: i64,
) -> Option<f64> {
    let aggs = aggregates(observations, now_ms, offset_ms);
    let agg = aggs.get(key)?;
    Some(confidence(agg.evidence, agg.consistency()))
}

/// The code-written label (§7.2's examples), at most 280 characters, no
/// user or agent words: a group's own name, an entity's by `name`.
#[must_use]
pub fn label(derived: &Derived, name: &str) -> String {
    let group = derived.grp.as_deref().unwrap_or("these");
    let words = match derived.stance {
        Stance::Likes => format!("You read {group} posts closely"),
        Stance::Dislikes => format!("You skip {group} posts"),
        Stance::CaresAbout => format!("You follow {name}"),
        Stance::Rule => format!(
            "You read reports in the {}",
            derived.part.as_deref().unwrap_or("morning")
        ),
    };
    words.chars().take(280).collect()
}

/// Each act's signal and its verb, as said to the user ("dismissed",
/// "asked about").
const VERBS: [(&str, &str); 10] = [
    ("pinned", "pinned"),
    ("unpinned", "unpinned"),
    ("opened", "opened"),
    ("useful", "marked useful"),
    ("asked", "asked about"),
    ("more_like", "asked for more like"),
    ("dismissed", "dismissed"),
    ("ignored", "left unread"),
    ("not_useful", "marked not useful"),
    ("less_like", "asked for less like"),
];

/// The verb of an act's `signal` ("dismissed"), `None` for one that is no
/// act said to the user.
#[must_use]
pub fn verb(signal: &str) -> Option<&'static str> {
    VERBS.iter().find(|(s, _)| *s == signal).map(|(_, v)| *v)
}

/// Why, in plain numbers (§7.4): "You pinned 4 and opened 11 … over 3
/// weeks".
#[must_use]
pub fn why(derived: &Derived) -> String {
    let said: Vec<String> = VERBS
        .iter()
        .filter_map(|(signal, verb)| derived.counts.get(*signal).map(|n| format!("{verb} {n}")))
        .collect();
    format!("You {} {}", said.join(" and "), span_words(derived))
}

/// 0.5.11 (the reviewers: "dismissed 9 in the last 1 week" for acts over
/// 14 days, the whole weeks rounded down): the acts' true span, first to
/// last, in days counted whole ("over 14 days"), in weeks from three
/// ("over 4 weeks"), "on one day" for acts of one day.
fn span_words(derived: &Derived) -> String {
    let span = derived.last_ms.saturating_sub(derived.first_ms).max(0);
    let days = (span + DAY_MS / 2) / DAY_MS + 1;
    match days {
        ..=1 => "on one day".to_owned(),
        2..=20 => format!("over {days} days"),
        _ => format!("over {} weeks", (days + 3) / 7),
    }
}

#[cfg(test)]
#[path = "derive_tests.rs"]
mod tests;
