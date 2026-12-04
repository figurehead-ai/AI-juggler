//! 0.5.5 J22's follow-up: **Bot says plainly that it doesn't act yet.**
//! A request to start, stop, clean up, delete, move, switch, sign in or
//! change something is an act, and acts come in a later version, after the
//! user confirms each one (D-123, D-164, D-165). Until then such a request
//! is answered by code, in one calm sentence that says so and where in
//! AI Juggler to do it, rather than with a count or a list that reads as
//! if Bot had done something. Watches, reminders and report choices are
//! drafted for the user's confirm as before (they are read first).

use super::check::words;

/// The words a request to act starts with (after "please", "can you"…).
const ACT_VERBS: &[&str] = &[
    "stop",
    "kill",
    "quit",
    "close",
    "end",
    "terminate",
    "pause",
    "resume",
    "unpause",
    "restart",
    "start",
    "launch",
    "run",
    "rerun",
    "retry",
    "clean",
    "cleanup",
    "tidy",
    "delete",
    "remove",
    "archive",
    "move",
    "switch",
    "transfer",
    "sign",
    "log",
    "login",
    "logout",
    "signin",
    "approve",
    "accept",
    "reject",
    "deny",
    "reply",
    "send",
    "merge",
    "install",
    "update",
    "upgrade",
    "enable",
    "disable",
    "mute",
    "unmute",
    "snooze",
    "dismiss",
    "turn",
    "change",
    "create",
    "make",
    "add",
    "rename",
    "free",
    "stoppe",
    "stopp",
    "beende",
    "schließe",
    "starte",
    "lösche",
    "entferne",
    "räume",
    "verschiebe",
    "wechsle",
    "melde",
    "pausiere",
    "erstelle",
];

/// The German verbs among them.
const GERMAN: &[&str] = &[
    "stoppe",
    "stopp",
    "beende",
    "schließe",
    "starte",
    "lösche",
    "entferne",
    "räume",
    "verschiebe",
    "wechsle",
    "melde",
    "pausiere",
    "erstelle",
];

/// What a request may start with before its verb.
const POLITE: &[&str] = &[
    "please",
    "pls",
    "bot",
    "hey",
    "hi",
    "can",
    "could",
    "would",
    "will",
    "you",
    "u",
    "kannst",
    "könntest",
    "du",
    "bitte",
    "go",
    "ahead",
    "and",
    "now",
    "just",
];

/// A request to act, read by code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    /// What it asks, in Bot's words ("stop anything").
    pub what: &'static str,
    /// Where in AI Juggler the user does it, when code knows.
    pub place: Option<&'static str>,
    /// The question is in German.
    pub german: bool,
}

/// `question` read as a request to act; `None` when it asks something.
#[must_use]
pub fn asked(question: &str) -> Option<Act> {
    let said = crate::features::ai::kinds::joined(&words(question));
    let verb_at = said.iter().position(|w| !POLITE.contains(&w.as_str()))?;
    let verb = said[verb_at].as_str();
    if !ACT_VERBS.contains(&verb) {
        return None;
    }
    // "Can you tell me…" never reaches here; "is", "are"… aren't verbs
    // above. A two-word verb's second word decides "sign in" and "log out".
    let rest: Vec<&str> = said[verb_at..].iter().map(String::as_str).collect();
    let has = |any: &[&str]| rest.iter().any(|w| any.contains(w));
    let german =
        super::question::read(question).lang == super::dto::BotLang::De || GERMAN.contains(&verb);
    let what = match verb {
        "stop" | "kill" | "quit" | "close" | "end" | "terminate" | "free" | "stoppe" | "stopp"
        | "beende" | "schließe" => "stop anything",
        "pause" | "resume" | "unpause" | "pausiere" => "pause or resume anything",
        "restart" | "start" | "launch" | "run" | "rerun" | "retry" | "starte" => "start anything",
        "clean" | "cleanup" | "tidy" | "räume" => "clean anything up",
        "delete" | "remove" | "archive" | "lösche" | "entferne" => "delete or archive anything",
        "move" | "switch" | "transfer" | "verschiebe" | "wechsle" => "move or switch anything",
        "sign" | "log" | "login" | "logout" | "signin" | "melde" => "sign in or out",
        "approve" | "accept" | "reject" | "deny" | "reply" | "send" => "answer or send anything",
        "merge" => "merge anything",
        "install" | "update" | "upgrade" => "install or update anything",
        "create" | "make" | "add" | "erstelle" => "create anything",
        _ => "change anything",
    };
    let place = if has(&[
        "process",
        "processes",
        "port",
        "ports",
        "clean",
        "cleanup",
        "behind",
    ]) {
        Some("on the Processes page")
    } else if what == "sign in or out" || has(&["signin", "login", "app", "apps"]) {
        Some("in Accounts and apps")
    } else if what == "move or switch anything" || has(&["account", "accounts"]) {
        Some("with Switch account\u{2026} on the session's page")
    } else if has(&["cap", "caps", "budget", "budgets"]) {
        Some("on the Usage page")
    } else if has(&["pool", "pools"]) {
        Some("on the pool's page")
    } else if has(&[
        "session",
        "sessions",
        "agent",
        "agents",
        "subagent",
        "subagents",
    ]) {
        Some("on the session's page")
    } else if has(&["setting", "settings", "notification", "notifications"])
        || what == "change anything"
    {
        Some("in Settings")
    } else {
        None
    };
    Some(Act {
        what,
        place,
        german,
    })
}

/// Code's sentence for `act`.
#[must_use]
pub fn said(act: &Act) -> String {
    if act.german {
        let place = act
            .place
            .map(|p| format!(" Selbst geht es in AI Juggler ({p})."))
            .unwrap_or_default();
        return format!(
            "Das kann Bot noch nicht für dich tun: In dieser Version liest und antwortet Bot nur. Handeln, nachdem du bestätigst, kommt in einer späteren Version.{place}"
        );
    }
    let place = act
        .place
        .map(|p| format!(" You can do it yourself {p}."))
        .unwrap_or_default();
    format!(
        "Bot can't {} for you yet: in this version it only reads and answers. Acting for you, after you confirm, comes in a later version.{place}",
        act.what
    )
}

/// A turn whose reply is code's sentence for `act` (no model step: it
/// says what Bot can't do).
#[must_use]
pub fn answered(act: &Act, model: &dyn super::model::BotModel) -> super::answer::Answer {
    super::answer::Answer {
        outcome: Some(super::dto::BotOutcome::General),
        general: Some(super::dto::BotGeneral {
            text: said(act),
            model_name: model.status().model_name.unwrap_or_default(),
            off_topic: false,
        }),
        ..super::answer::Answer::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A request to act is told apart from a question, and answered with
    /// what Bot can't do yet and where to do it.
    #[test]
    fn a_request_to_act_is_answered_with_what_bot_cant_do_yet() {
        for (request, place) in [
            ("Stop the api session", Some("on the session's page")),
            (
                "Clean up the processes left behind",
                Some("on the Processes page"),
            ),
            ("Can you kill port 3000?", Some("on the Processes page")),
            ("Please sign in to Codex", Some("in Accounts and apps")),
            (
                "Switch api to my Work account",
                Some("with Switch account\u{2026} on the session's page"),
            ),
            ("Turn off notifications", Some("in Settings")),
        ] {
            assert!(asked(request).is_some(), "{request}");
            let act = asked(request).unwrap();
            assert_eq!(act.place, place, "{request}");
            assert!(said(&act).contains("later version"), "{request}");
        }
        for question in [
            "How do I stop a process?",
            "What needs me?",
            "Which apps need a sign-in?",
            "Is any process stuck right now?",
            "List my monthly caps.",
            "Remind me at 4 to check the tests",
            "Remember: call web the api agent",
            "Tell me when api finishes",
            "Open sessions?",
        ] {
            assert_eq!(asked(question), None, "{question}");
        }
        let de = asked("Bitte stoppe die Sitzung api").unwrap();
        assert!(said(&de).contains("späteren Version"));
    }
}
