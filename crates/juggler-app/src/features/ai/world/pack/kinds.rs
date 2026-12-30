//! The node kinds and link kinds (ADR-0038 §2, Bot memory v2 §3–§4), as
//! rows. Each row is a gyrus kind with its sort; [`super::pack`] builds
//! gyrus's pack from them, so a new kind is a row here, never Rust
//! elsewhere.
//!
//! - **Entities** are pointers: a key and links, never a state. Each
//!   names the module that reads it now (`name_from`).
//! - **Today's memory kinds** (`memory`, `fact`, `rule`, `question`,
//!   `preference`, `behaviour`, `turn_summary`) carry the sort v2 gives
//!   what they hold; the consumers move them onto the v2 kinds below.
//! - **v2's memory kinds** (`event`, `pattern`, `state`, `note`,
//!   `commitment`, `procedure`): one gyrus kind per sort; which event,
//!   predicate or note it is sits in the node's props (`kind`) and key.
//!
//! Bot memory v2 §7.6: every entity kind is a gyrus pointer (no outcome,
//! no score of its own, never rated); its importance is only where a
//! walk starts from it.
//!
//! The memory score's rules per kind (0.5.7, ADR-0038's 2026-12-07
//! amendment) are kept as they were: the user 1; what the user prefers,
//! rules and Accounts 0.6; projects and tasks 0.5; memories, facts and
//! behaviour 0.4; the rest 0.3; a turn's summary 0.2.

use super::types::{
    ASKED, ActForms, AliasKind, Family, KEEP, LinkKind, NodeKind, RecordKind, Said, Sort, Walk,
};

/// The run acts an App and a profile share, in this order (each kind adds
/// its own after them).
const RUN_ACTS_EN: [ActForms; 5] = [
    ("start", "started", "starting"),
    ("launch", "launched", "launching"),
    ("stop", "stopped", "stopping"),
    ("restart", "restarted", "restarting"),
    ("close", "closed", "closing"),
];

/// A project's sessions, two steps in.
const SESSIONS_OF: Walk = Walk::inward("part_of", 2, 6).decay(0.6);

/// Every node kind.
pub const KINDS: &[NodeKind] = &[
    NodeKind {
        half_life: 365.0,
        importance: 1.0,
        walk: &[
            Walk::out("prefers", 1, 6),
            Walk::out("works_on", 2, 4),
            Walk::out("behaves", 1, 3),
        ],
        self_named: true,
        // The user's memory as a whole ("a picture of you", "ein Bild von
        // dir"); a narrower phrase ("personal details") names no record.
        whole: &[
            ("en", &["memory", "picture", "information", "data"]),
            ("de", &["erinnerung", "bild", "informationen", "daten"]),
        ],
        // The user as Bot's prompt names them ("what the user is working
        // on"): the you of a denial.
        aliases: &[
            ("en", &["the user"]),
            (
                "de",
                &[
                    "der nutzer",
                    "die nutzerin",
                    "der benutzer",
                    "die benutzerin",
                ],
            ),
        ],
        ..NodeKind::entity("user", "me", "").words("You", "you", "You")
    },
    NodeKind {
        half_life: 180.0,
        importance: 0.6,
        rated: true,
        tiers: KEEP,
        searchable: false,
        embedded: true,
        family: Family::Memory,
        walk: &[Walk::out("about", 1, 3).decay(0.9)],
        questions: &["Does {name} apply to what is asked now?"],
        name_from: "observed",
        ..NodeKind::new("preference", Sort::State).words(
            "Preference",
            "preferences",
            "A preference",
        )
    },
    NodeKind {
        half_life: 90.0,
        importance: 0.4,
        rated: true,
        embedded: true,
        family: Family::Memory,
        walk: &[Walk::out("about", 1, 2)],
        questions: &["Does the habit {name} bear on what is asked now?"],
        name_from: "habits",
        ..NodeKind::new("behaviour", Sort::Pattern).words("Habit", "habits", "A habit")
    },
    NodeKind {
        half_life: 60.0,
        importance: 0.5,
        // §10a: no rating of entity pointers (their memories are rated).
        embedded: true,
        cited_by_turns: true,
        row: Some("project"),
        dormant_after: Some(90.0),
        retire_when: Some(30.0),
        walk: &[SESSIONS_OF, Walk::inward("about", 2, 4)],
        questions: &["Do the sessions of {name} bear on this?"],
        acts: &[
            (
                "en",
                &[
                    ("create", "created", "creating"),
                    ("archive", "archived", "archiving"),
                    ("unarchive", "unarchived", "unarchiving"),
                    ("rename", "renamed", "renaming"),
                    ("move", "moved", "moving"),
                    ("delete", "deleted", "deleting"),
                    ("merge", "merged", "merging"),
                    ("push", "pushed", "pushing"),
                    ("commit", "committed", "committing"),
                    ("deploy", "deployed", "deploying"),
                ],
            ),
            (
                "de",
                &[
                    ("erstellen", "erstellt", ""),
                    ("archivieren", "archiviert", ""),
                    ("umbenennen", "umbenannt", ""),
                    ("verschieben", "verschoben", ""),
                    ("löschen", "gelöscht", ""),
                ],
            ),
        ],
        ..NodeKind::entity("project", "project id", "projects").words(
            "Project",
            "projects",
            "A project",
        )
    },
    NodeKind {
        half_life: 14.0,
        importance: 0.5,
        embedded: true,
        cited_by_turns: true,
        row: Some("task"),
        dormant_after: Some(30.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::out("part_of", 2, 2),
            Walk::inward("about", 1, 3),
            Walk::inward("works_on", 1, 3),
        ],
        questions: &["Is {name} still open, or blocked?", "Who holds {name} now?"],
        acts: &[
            (
                "en",
                &[
                    ("create", "created", "creating"),
                    ("assign", "assigned", "assigning"),
                    ("reassign", "reassigned", "reassigning"),
                    ("move", "moved", "moving"),
                    ("close", "closed", "closing"),
                    ("cancel", "cancelled", "cancelling"),
                    ("cancel", "canceled", "canceling"),
                    ("approve", "approved", "approving"),
                    ("delete", "deleted", "deleting"),
                    ("merge", "merged", "merging"),
                    ("unblock", "unblocked", "unblocking"),
                ],
            ),
            (
                "de",
                &[
                    ("erstellen", "erstellt", ""),
                    ("zuweisen", "zugewiesen", ""),
                    ("verschieben", "verschoben", ""),
                    ("schließen", "geschlossen", ""),
                    ("abbrechen", "abgebrochen", ""),
                    ("löschen", "gelöscht", ""),
                ],
            ),
        ],
        ..NodeKind::entity("task", "task id", "tasks").words("Task", "tasks", "A task")
    },
    NodeKind {
        half_life: 90.0,
        embedded: true,
        cited_by_turns: true,
        row: Some("app"),
        dormant_after: Some(90.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::inward("runs_in", 1, 6).decay(0.6),
            Walk::inward("about", 1, 3),
            Walk::inward("profile_of", 1, 4),
            Walk::out("uses_account", 1, 2),
        ],
        questions: &["Is {name} open now, and which of its sessions bear on this?"],
        acts: &[
            ("en", &RUN_ACTS_EN),
            (
                "en",
                &[
                    ("quit", "quit", "quitting"),
                    ("kill", "killed", "killing"),
                    ("relaunch", "relaunched", "relaunching"),
                ],
            ),
            (
                "de",
                &[
                    ("starten", "gestartet", ""),
                    ("stoppen", "gestoppt", ""),
                    ("beenden", "beendet", ""),
                    ("schließen", "geschlossen", ""),
                    ("neu starten", "neu gestartet", ""),
                ],
            ),
        ],
        ..NodeKind::entity("app", "App id", "apps").words("App", "Apps", "An App")
    },
    NodeKind {
        half_life: 90.0,
        dormant_after: Some(90.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::out("profile_of", 1, 1),
            Walk::out("uses_account", 1, 2),
            Walk::inward("runs_in", 1, 4),
        ],
        questions: &["Is {name} the profile in use now?"],
        acts: &[
            ("en", &RUN_ACTS_EN),
            ("en", &[("relaunch", "relaunched", "relaunching")]),
            (
                "de",
                &[
                    ("starten", "gestartet", ""),
                    ("stoppen", "gestoppt", ""),
                    ("beenden", "beendet", ""),
                    ("neu starten", "neu gestartet", ""),
                ],
            ),
        ],
        ..NodeKind::entity("profile", "profile folder", "").words(
            "Profile",
            "profiles",
            "A profile",
        )
    },
    NodeKind {
        half_life: 90.0,
        importance: 0.6,
        embedded: true,
        cited_by_turns: true,
        row: Some("account"),
        // §5: folder ids and the old `account:<folder>` keys name it too.
        alias_keys: &["folder"],
        dormant_after: Some(90.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::inward("uses_account", 1, 4),
            Walk::inward("about", 1, 3),
        ],
        // 0.5.11 (the gate's 0.5.60 run, rows 51, 46 and 79: "Does Work Max
        // have room for this now?" was answered to questions that asked
        // nothing of room, "Team has no room for this now", and pulled a
        // room question to another account): what its line says of the
        // question asked.
        questions: &[
            "What does {name}'s own line say that bears on this question?",
            "Which sessions run on {name} now?",
        ],
        // The reviewer's ruling (a): what an Account's lines say is its
        // room ("“Work Max” has 60% left"), so a denial of its room, usage
        // or limit resolves to them.
        nouns: &[
            (
                "en",
                &["room", "usage", "use", "left", "limit", "window", "quota"],
            ),
            (
                "de",
                &[
                    "platz",
                    "nutzung",
                    "übrig",
                    "limit",
                    "fenster",
                    "kontingent",
                ],
            ),
        ],
        acts: &[
            (
                "en",
                &[
                    ("switch", "switched", "switching"),
                    ("move", "moved", "moving"),
                    ("rename", "renamed", "renaming"),
                    ("remove", "removed", "removing"),
                    ("sign out", "signed out", "signing out"),
                    ("set up", "set up", "setting up"),
                    ("reset", "reset", "resetting"),
                ],
            ),
            (
                "de",
                &[
                    ("wechseln", "gewechselt", ""),
                    ("umbenennen", "umbenannt", ""),
                    ("entfernen", "entfernt", ""),
                    ("abmelden", "abgemeldet", ""),
                ],
            ),
        ],
        ..NodeKind::entity("account", "Account id", "accounts").words(
            "Account",
            "Accounts",
            "An Account",
        )
    },
    NodeKind {
        half_life: 7.0,
        importance: 0.3,
        embedded: true,
        cited_by_turns: true,
        row: Some("session"),
        dormant_after: Some(30.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::out("part_of", 2, 2).decay(0.8),
            Walk::out("runs_in", 1, 1).decay(0.8),
            Walk::out("member_of", 1, 2),
            Walk::out("uses_account", 1, 1),
            Walk::out("works_on", 1, 2),
            Walk::inward("about", 2, 4),
            Walk::inward("asked_about", 1, 3),
        ],
        questions: &[
            // 0.5.10 (run 8, case 218: the options' "stuck" was said of
            // a session that asks the user): no states offered.
            "What state is {name} in now, by its record?",
            "Which Account does {name} run on, by its record?",
        ],
        name_head: true,
        acts: &[
            (
                "en",
                &[
                    ("stop", "stopped", "stopping"),
                    ("pause", "paused", "pausing"),
                    ("resume", "resumed", "resuming"),
                    ("restart", "restarted", "restarting"),
                    ("archive", "archived", "archiving"),
                    ("unarchive", "unarchived", "unarchiving"),
                    ("close", "closed", "closing"),
                    ("kill", "killed", "killing"),
                    ("terminate", "terminated", "terminating"),
                    ("rename", "renamed", "renaming"),
                    ("move", "moved", "moving"),
                    ("switch", "switched", "switching"),
                    ("fork", "forked", "forking"),
                    ("copy", "copied", "copying"),
                    ("send", "sent", "sending"),
                    ("reply", "replied", "replying"),
                    ("approve", "approved", "approving"),
                    ("interrupt", "interrupted", "interrupting"),
                ],
            ),
            (
                "de",
                &[
                    ("stoppen", "gestoppt", ""),
                    ("anhalten", "angehalten", ""),
                    ("pausieren", "pausiert", ""),
                    ("archivieren", "archiviert", ""),
                    ("beenden", "beendet", ""),
                    ("verschieben", "verschoben", ""),
                    ("senden", "gesendet", ""),
                    ("schicken", "geschickt", ""),
                    ("neu starten", "neu gestartet", ""),
                ],
            ),
        ],
        ..NodeKind::entity("session", "session id", "sessions").words(
            "Session",
            "sessions",
            "A session",
        )
    },
    NodeKind {
        half_life: 30.0,
        embedded: true,
        // ADR-0040 §3.4: a pool an agent's tool read isn't one of the
        // turn's own records (the world links it later).
        cited_by_turns: false,
        row: Some("pool"),
        dormant_after: Some(60.0),
        retire_when: Some(30.0),
        walk: &[
            Walk::inward("member_of", 1, 6),
            Walk::inward("about", 1, 3),
            Walk::out("part_of", 1, 1),
        ],
        questions: &["Which of {name}'s sessions and tasks bear on this?"],
        name_head: true,
        acts: &[
            (
                "en",
                &[
                    ("create", "created", "creating"),
                    ("rename", "renamed", "renaming"),
                    ("delete", "deleted", "deleting"),
                    ("change", "changed", "changing"),
                    ("move", "moved", "moving"),
                    ("update", "updated", "updating"),
                    ("remove", "removed", "removing"),
                    ("add", "added", "adding"),
                ],
            ),
            (
                "de",
                &[
                    ("erstellen", "erstellt", ""),
                    ("umbenennen", "umbenannt", ""),
                    ("löschen", "gelöscht", ""),
                    ("ändern", "geändert", ""),
                ],
            ),
        ],
        ..NodeKind::entity("pool", "pool id", "pools").words("Pool", "pools", "A pool")
    },
    NodeKind {
        half_life: 90.0,
        importance: 0.4,
        rated: true,
        tiers: ASKED,
        mergeable: true,
        embedded: true,
        family: Family::Memory,
        walk: &[
            Walk::out("about", 2, 4).decay(0.8),
            Walk::out("derived_from", 1, 2),
            // 0.5.7: what was learned with an observed record.
            Walk::inward("derived_from", 1, 2),
        ],
        max_links: &[("about", 16)],
        questions: &["Does {name} change your answer?"],
        name_from: "memories",
        said: Said::Record,
        ..NodeKind::new("memory", Sort::Note).words("Memory", "memories", "A memory")
    },
    NodeKind {
        half_life: 30.0,
        importance: 0.4,
        rated: true,
        tiers: ASKED,
        mergeable: true,
        family: Family::Fact,
        walk: &[Walk::out("about", 2, 3), Walk::both("contradicts", 1, 2)],
        questions: &["Does {name} still hold now?"],
        name_from: "labels",
        ..NodeKind::new("fact", Sort::State).words("Fact", "facts", "A fact")
    },
    NodeKind {
        half_life: 365.0,
        importance: 0.6,
        rated: true,
        tiers: KEEP,
        embedded: true,
        family: Family::Fact,
        walk: &[Walk::out("about", 1, 2)],
        questions: &["Does the rule {name} apply to what is asked now?"],
        name_from: "rules",
        ..NodeKind::new("rule", Sort::Procedure).words("Rule", "rules", "A rule")
    },
    NodeKind {
        half_life: 14.0,
        tiers: ASKED,
        family: Family::Asked,
        walk: &[Walk::out("about", 1, 3)],
        name_from: "labels",
        // ADR-0038's open question: nothing writes one today.
        ..NodeKind::new("question", Sort::Note).words("Question", "questions", "A question")
    },
    NodeKind {
        half_life: 30.0,
        family: Family::Asked,
        walk: &[Walk::inward("part_of", 1, 6).decay(0.8)],
        ..NodeKind::entity("topic", "topic id", "").words(
            "Topic",
            "topics",
            "A topic of the conversation",
        )
    },
    NodeKind {
        half_life: 30.0,
        family: Family::Asked,
        walk: &[Walk::inward("part_of", 1, 4)],
        ..NodeKind::entity("conversation", "conversation id", "").words(
            "Conversation",
            "conversations",
            "The conversation",
        )
    },
    NodeKind {
        half_life: 14.0,
        importance: 0.2,
        tiers: ASKED,
        searchable: false,
        family: Family::Asked,
        prefix: "turn",
        walk: &[
            Walk::out("asked_about", 1, 4).decay(0.8),
            Walk::out("part_of", 1, 1),
        ],
        name_from: "turns",
        said: Said::Turn,
        ..NodeKind::new("turn_summary", Sort::Event).words("Question", "questions", "A question")
    },
    // Bot memory v2's sorts (§3): written by the write path (§7). Their
    // sentence is their label, in the keyword index (0.5.10, §13.8:
    // trusted words only; an agent's are never indexed).
    NodeKind {
        half_life: 30.0,
        tiers: ASKED,
        family: Family::Memory,
        questions: &["Does {name} change your answer?"],
        walk: &[
            Walk::out("about", 1, 2),
            Walk::out("involves", 1, 4),
            Walk::out("instance_of", 1, 1),
        ],
        said: Said::Event,
        ..NodeKind::new("event", Sort::Event).words("Event", "events", "An event")
    },
    NodeKind {
        half_life: 90.0,
        importance: 0.4,
        rated: true,
        tiers: ASKED,
        family: Family::Memory,
        questions: &["Does {name} bear on what is asked now?"],
        walk: &[
            Walk::out("about", 1, 3),
            Walk::out("involves", 1, 4),
            Walk::inward("instance_of", 1, 5),
            Walk::inward("derived_from", 1, 2),
        ],
        said: Said::Pattern,
        ..NodeKind::new("pattern", Sort::Pattern).words("Pattern", "patterns", "A pattern")
    },
    NodeKind {
        half_life: 90.0,
        importance: 0.4,
        rated: true,
        tiers: ASKED,
        family: Family::Fact,
        questions: &["Does {name} still hold now?"],
        walk: &[
            Walk::out("about", 1, 3),
            Walk::out("involves", 1, 3),
            Walk::both("supersedes", 1, 1),
            Walk::both("contradicts", 1, 2),
            Walk::out("derived_from", 1, 3),
        ],
        said: Said::State,
        ..NodeKind::new("state", Sort::State).words("Fact", "facts", "A fact")
    },
    NodeKind {
        half_life: 180.0,
        importance: 0.5,
        rated: true,
        tiers: KEEP,
        mergeable: true,
        family: Family::Memory,
        questions: &["Does {name} change your answer?"],
        walk: &[Walk::out("about", 2, 4), Walk::out("supersedes", 1, 1)],
        ..NodeKind::new("note", Sort::Note).words("Note", "notes", "A note")
    },
    NodeKind {
        half_life: 365.0,
        importance: 0.6,
        tiers: KEEP,
        family: Family::Memory,
        questions: &["Is {name} due, or met, now?"],
        walk: &[Walk::out("about", 1, 3), Walk::out("involves", 1, 3)],
        ..NodeKind::new("commitment", Sort::Commitment).words("Watch", "watches", "A watch")
    },
    NodeKind {
        half_life: 365.0,
        importance: 0.6,
        rated: true,
        tiers: KEEP,
        family: Family::Fact,
        questions: &["Does {name} apply to what is asked now?"],
        walk: &[Walk::out("about", 1, 3), Walk::out("derived_from", 1, 3)],
        ..NodeKind::new("procedure", Sort::Procedure).words("Rule", "rules", "A rule")
    },
];

/// 0.5.11: what a told memory goes by in English, the `memory` and `note`
/// rows' word and plural: "your note about the api project" names a
/// memory, not a project (the forget card's check, `judged::card`).
pub const MEMORY_WORDS_EN: &[&str] = &["memory", "memories", "note", "notes"];
/// [`MEMORY_WORDS_EN`] in German.
pub const MEMORY_WORDS_DE: &[&str] = &["erinnerung", "erinnerungen", "notiz", "notizen"];

/// The entity kinds a link between things may join.
const ENTITIES: &[&str] = &[
    "user",
    "session",
    "app",
    "profile",
    "project",
    "account",
    "pool",
    "task",
    "topic",
    "conversation",
];

/// The memory kinds that say something about a subject.
const SAYERS: &[&str] = &[
    "memory",
    "fact",
    "preference",
    "behaviour",
    "question",
    "rule",
    "event",
    "pattern",
    "state",
    "note",
    "commitment",
    "procedure",
];

/// Every link kind, with its allowed ends (empty: any kind).
pub const LINKS: &[LinkKind] = &[
    LinkKind {
        name: "prefers",
        from: &["user"],
        to: &["preference", "rule"],
    },
    LinkKind {
        name: "behaves",
        from: &["user"],
        to: &["behaviour"],
    },
    LinkKind {
        name: "works_on",
        from: &["user", "session"],
        to: &["project", "task"],
    },
    LinkKind {
        name: "about",
        from: SAYERS,
        to: &[],
    },
    LinkKind {
        name: "part_of",
        from: &["session", "task", "pool", "turn_summary", "conversation"],
        to: &["project", "pool", "topic", "conversation"],
    },
    LinkKind {
        name: "runs_in",
        from: &["session"],
        to: &["app", "profile"],
    },
    LinkKind {
        name: "profile_of",
        from: &["profile"],
        to: &["app"],
    },
    LinkKind {
        name: "uses_account",
        from: &["app", "profile", "session"],
        to: &["account"],
    },
    LinkKind {
        name: "member_of",
        from: &["session"],
        to: &["pool"],
    },
    LinkKind {
        name: "asked_about",
        from: &["turn_summary", "question"],
        to: &[
            "session", "app", "profile", "project", "account", "pool", "task", "memory",
        ],
    },
    LinkKind {
        name: "derived_from",
        from: &[
            "fact",
            "memory",
            "preference",
            "behaviour",
            "rule",
            "pattern",
            "state",
            "procedure",
        ],
        to: &[
            "memory",
            "turn_summary",
            "event",
            "pattern",
            "state",
            "note",
        ],
    },
    LinkKind {
        name: "contradicts",
        from: &["fact", "memory", "state", "procedure"],
        to: &["fact", "memory", "state", "pattern", "procedure"],
    },
    LinkKind {
        name: "supersedes",
        from: &["fact", "memory", "state", "note", "procedure"],
        to: &["fact", "memory", "state", "note", "procedure"],
    },
    LinkKind {
        name: "same_as",
        from: &["memory", "fact"],
        to: &["memory", "fact"],
    },
    // v2 (§3, §7): an event's, pattern's or state's other roles (the
    // link's props say which role), an event's pattern, and a name match
    // that is only a candidate (§5: never merged on a name alone).
    LinkKind {
        name: "involves",
        from: &[
            "event",
            "pattern",
            "state",
            "note",
            "commitment",
            "procedure",
        ],
        to: ENTITIES,
    },
    LinkKind {
        name: "instance_of",
        from: &["event"],
        to: &["pattern"],
    },
    LinkKind {
        name: "maybe_same",
        from: ENTITIES,
        to: ENTITIES,
    },
];

/// Bot memory v2 §5: the id spaces that are aliases of an entity's strong
/// key. A sign-in folder's id (and the old `account:<folder>` key built
/// from it) names its Account; the folder itself is a `profile`, linked
/// `uses_account` to it.
pub const ALIASES: &[AliasKind] = &[AliasKind {
    name: "folder",
    of: "account",
    is: Some("profile"),
    link: Some("uses_account"),
}];

/// The ADR-0037 records a `memory` node may point at that are memory
/// screen rows, with their sort (§10a). The rest (a question asked, the
/// answer shown, a digest) are the conversation's and the reports'.
pub const RECORDS: &[RecordKind] = &[
    RecordKind {
        name: "note",
        sort: Sort::Note,
    },
    RecordKind {
        name: "preference",
        sort: Sort::Note,
    },
    RecordKind {
        name: "standing_request",
        sort: Sort::Commitment,
    },
    RecordKind {
        name: "observed",
        sort: Sort::Pattern,
    },
];

/// Each link kind in words, read from its source to its target (the
/// map's lines: "Session “web” runs in App “Claude Code”").
pub const LINK_WORDS: &[(&str, &str)] = &[
    ("prefers", "prefers"),
    ("behaves", "does"),
    ("works_on", "works on"),
    ("about", "about"),
    ("part_of", "part of"),
    ("runs_in", "runs in"),
    ("profile_of", "profile of"),
    ("uses_account", "uses"),
    ("member_of", "in pool"),
    ("asked_about", "asked about"),
    ("derived_from", "comes from"),
    ("contradicts", "contradicts"),
    ("supersedes", "replaces"),
    ("governs", "applies to"),
    ("same_as", "same as"),
    ("involves", "about"),
    ("instance_of", "one of"),
    ("maybe_same", "maybe the same as"),
];
