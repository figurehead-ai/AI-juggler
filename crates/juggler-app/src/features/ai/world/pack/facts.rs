//! The predicates, quality dimensions, and Note, Commitment and Procedure
//! kinds (Bot memory v2 §3, §4, §6), as rows.
//!
//! - A **predicate** marked `live` is known to the app's own records (a
//!   session's project, an App's Account): it is never stored as a State,
//!   only its link is written, and its value is read at context time.
//!   The others are what only memory knows (a project's usual Account,
//!   the user's name).
//! - A **quality** is always on a bearer (an event, pattern, state or
//!   entity), on one of these dimensions.

use super::types::{Cardinality, Field, FormKind, Object, Predicate, QualityDim, Scale, Sort};

/// A live predicate between entities, carried by its link of the same
/// name.
const fn live(
    name: &'static str,
    subjects: &'static [&'static str],
    objects: &'static [&'static str],
    cardinality: Cardinality,
    sentence: &'static str,
) -> Predicate {
    Predicate {
        name,
        subjects,
        object: Object::Kinds(objects),
        cardinality,
        live: true,
        link: Some(name),
        sentence,
        importance: 0.3,
        from_records: &[],
    }
}

/// A learned predicate about the user, with a value for its object.
const fn about_you(
    name: &'static str,
    cardinality: Cardinality,
    sentence: &'static str,
) -> Predicate {
    Predicate {
        name,
        subjects: &["user"],
        object: Object::Value,
        cardinality,
        live: false,
        link: None,
        sentence,
        importance: 0.6,
        from_records: &[],
    }
}

/// Every predicate.
pub const PREDICATES: &[Predicate] = &[
    Predicate {
        from_records: &[
            ("session", "project", Field::Project),
            ("task", "project", Field::Project),
            ("task", "pool", Field::Pool),
            ("pool", "project", Field::Project),
        ],
        ..live(
            "part_of",
            &["session", "task", "pool"],
            &["project", "pool"],
            Cardinality::Multi,
            "{subject} is part of {object}",
        )
    },
    Predicate {
        from_records: &[("session", "app", Field::App)],
        ..live(
            "runs_in",
            &["session"],
            &["app", "profile"],
            Cardinality::Functional,
            "{subject} runs in {object}",
        )
    },
    // 0.5.10 (AJ-E3886, Bot memory v2 §13.7): the declared links the sync
    // writes from the records, so the walks that follow them (an
    // Account's sessions, a pool's members, a task's sessions) reach
    // something. A profile's links come with the profile nodes (§5).
    Predicate {
        from_records: &[("session", "account", Field::Account)],
        ..live(
            "uses_account",
            &["app", "profile", "session"],
            &["account"],
            Cardinality::Functional,
            "{subject} uses {object}",
        )
    },
    Predicate {
        from_records: &[("session", "pool", Field::Pools)],
        ..live(
            "member_of",
            &["session"],
            &["pool"],
            Cardinality::Multi,
            "{subject} is in {object}",
        )
    },
    // A session's project is `part_of`'s; `works_on` is the work item it
    // took on (a task), never the same fact twice under two links.
    Predicate {
        from_records: &[("session", "task", Field::Tasks)],
        ..live(
            "works_on",
            &["user", "session"],
            &["project", "task"],
            Cardinality::Multi,
            "{subject} works on {object}",
        )
    },
    live(
        "profile_of",
        &["profile"],
        &["app"],
        Cardinality::Functional,
        "{subject} is a profile of {object}",
    ),
    Predicate {
        live: false,
        importance: 0.6,
        ..live(
            "prefers",
            &["user"],
            &["preference", "rule"],
            Cardinality::Multi,
            "{subject} prefer {object}",
        )
    },
    Predicate {
        name: "usual_account",
        subjects: &["project"],
        object: Object::Kinds(&["account"]),
        cardinality: Cardinality::Functional,
        live: false,
        link: None,
        sentence: "{subject} usually runs on {object}",
        importance: 0.5,
        from_records: &[],
    },
    // Dreaming's reflections (§3, §8.4): one sentence about the subject
    // of the first pattern it cites, its name first ("Account “Work Max”
    // runs out on …"); the model writes what follows the name (`{rest}`:
    // its words as written, never a quoted value), every name
    // and number checked against the patterns it cites; on probation until
    // a later pattern agrees. The row's sort already says "Bot noticed".
    Predicate {
        name: "insight",
        subjects: &[
            "user", "session", "app", "profile", "project", "account", "pool", "task",
        ],
        object: Object::Value,
        cardinality: Cardinality::Multi,
        live: false,
        link: None,
        sentence: "{subject} {rest}",
        importance: 0.5,
        from_records: &[],
    },
    about_you(
        "name_is",
        Cardinality::Functional,
        "{subject} go by {object}",
    ),
    about_you(
        "language_is",
        Cardinality::Functional,
        "{subject} want answers in {object}",
    ),
    about_you(
        "report_pref",
        Cardinality::Multi,
        "{subject} asked for {object} in reports",
    ),
    about_you(
        "feed_leaning",
        Cardinality::Multi,
        "{subject} want {object} in the feed",
    ),
];

/// Every quality dimension.
pub const QUALITIES: &[QualityDim] = &[
    QualityDim {
        name: "outcome",
        scale: Scale::Ordinal(&["bad", "ok", "good"]),
        words: &["went badly", "went as usual", "went well"],
    },
    QualityDim {
        name: "severity",
        scale: Scale::Ordinal(&["low", "high"]),
        words: &["minor", "severe"],
    },
    QualityDim {
        name: "level",
        scale: Scale::Numeric {
            unit: "%",
            min: 0.0,
            max: 100.0,
        },
        words: &["{value}%"],
    },
    QualityDim {
        name: "trend",
        scale: Scale::Ordinal(&["fewer", "same", "more"]),
        words: &[
            "less often than before",
            "as often as before",
            "more often than before",
        ],
    },
];

/// Every Note, Commitment and Procedure kind.
pub const FORMS: &[FormKind] = &[
    FormKind {
        name: "said",
        sort: Sort::Note,
        fields: &["text"],
        sentence: "You said: {text}",
        importance: 0.5,
    },
    FormKind {
        name: "alias",
        sort: Sort::Note,
        fields: &["about", "text"],
        sentence: "You call {about} {text}",
        importance: 0.6,
    },
    FormKind {
        name: "matters",
        sort: Sort::Note,
        fields: &["text"],
        sentence: "What matters most to you: {text}",
        importance: 0.6,
    },
    FormKind {
        name: "watch",
        sort: Sort::Commitment,
        fields: &["text", "trigger", "action"],
        sentence: "You asked to be told: {text}",
        importance: 0.6,
    },
    FormKind {
        name: "timing_rule",
        sort: Sort::Procedure,
        fields: &["text"],
        sentence: "Noticed from what you do: {text}",
        importance: 0.5,
    },
    FormKind {
        name: "learned_rule",
        sort: Sort::Procedure,
        fields: &["condition", "action"],
        sentence: "When {condition}, {action}",
        importance: 0.5,
    },
];
