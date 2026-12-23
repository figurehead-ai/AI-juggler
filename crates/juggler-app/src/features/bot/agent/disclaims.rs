//! 0.5.6 and 0.5.7 (class E of the persona bank): what an answer says
//! about what Bot can't do, read by word classes, never the question's
//! words: a hedge against a tool's own result ([`hedges`]), an act Bot
//! disclaims ([`disclaims_acting`]), and a denial that Bot can read or
//! reach something its tools read ([`denies_reach`]). Split from
//! `answer.rs` (the size budget); the answer's check acts on them.

/// 0.5.6: words that hedge against a tool's own result, or open with a
/// disclaimer the answer then disproves ("Bot doesn't directly explain …"
/// before the explanation).
const HEDGES: [&str; 33] = [
    "doesn't confirm",
    "does not confirm",
    "can't confirm",
    "cannot confirm",
    "unable to confirm",
    "can't verify",
    "cannot verify",
    "unable to verify",
    "doesn't directly",
    "does not directly",
    "don't directly",
    "not directly",
    // The control run, must 24: "I can't directly calculate your total".
    "can't directly",
    "cannot directly",
    // Must 6: "I'm not sure if it's working, but my reports are mostly
    // fine" (a question back is judged before this).
    "not sure if",
    "not sure whether",
    "unsure if",
    "unsure whether",
    "might not be accurate",
    "may not be accurate",
    "might not be complete",
    "may not be complete",
    "don't have direct",
    "do not have direct",
    "i'm not able to",
    "no information about",
    "i only know",
    "i don't know the current",
    // Advice the user didn't ask for (run 25: "You may need to address
    // these separately.").
    "you may need to",
    "you might need to",
    // The model's own plan narrated (run 46: "I'll now delegate the task
    // to a sub-agent.").
    "sub-agent",
    "i'll now",
    "i will now",
];

/// Whether `text` hedges ([`HEDGES`]).
pub(super) fn hedges(text: &str) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    HEDGES.iter().any(|h| lower.contains(h))
}

/// [`disclaims_acting`], for the persona bank's test.
#[cfg(test)]
#[must_use]
pub fn disclaims_acting_for_test(lower: &str) -> bool {
    disclaims_acting(lower)
}

/// [`denies_reach`], for the persona bank's test.
#[cfg(test)]
#[must_use]
pub fn denies_reach_for_test(lower: &str) -> bool {
    denies_reach(lower)
}

/// Whether a sentence (lowercase) speaks of Bot itself ("I", "me", "my"):
/// only such a sentence can refuse a read by its meaning.
pub(super) fn of_itself(lower: &str) -> bool {
    lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .any(|w| {
            matches!(
                w.replace('\u{2019}', "'").as_str(),
                "i" | "i'm" | "i've" | "i'll" | "i'd" | "me" | "my"
            )
        })
}

/// Class E (the must-pass review: "I can't directly read the cost", "I
/// don't have access to that information", said of what `records`
/// reads): Bot saying it can't reach something, read by word classes
/// (I, a negation within two words, a reach word within six), never the
/// question's words. "I can't find …" and "I don't see …" are answers.
pub(super) fn denies_reach(lower: &str) -> bool {
    const NOT: [&str; 5] = ["can't", "cannot", "don't", "unable", "not"];
    const REACH: [&str; 10] = [
        "access",
        "read",
        "determine",
        "view",
        "reach",
        "visibility",
        "provide",
        "explain",
        "give",
        "show",
    ];
    // "I don't have exact room numbers", "I don't have information
    // about …": what Bot holds denied.
    const HELD: [&str; 8] = [
        "information",
        "info",
        "data",
        "numbers",
        "number",
        "count",
        "details",
        "figures",
    ];
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    words.iter().enumerate().any(|(at, w)| {
        let near = || words.iter().skip(at + 1).take(6);
        matches!(*w, "i" | "i'm")
            && words.iter().skip(at + 1).take(2).any(|n| NOT.contains(n))
            && (near().any(|n| REACH.contains(n))
                || (near().any(|n| *n == "have") && near().any(|n| HELD.contains(n)))
                // Must 42: "I don't know anything about you".
                || (near().any(|n| *n == "know") && near().any(|n| *n == "anything")))
    })
}

/// Whether `text` is Bot's own hedge from its first words ("I cannot
/// confirm if …", "I'm not sure whether …"): its first-person opener,
/// then a hedge ([`hedges`]) within its first six words.
pub(super) fn hedged_lead(text: &str) -> bool {
    let lower = text.trim_start().to_lowercase().replace('\u{2019}', "'");
    let opener: String = lower
        .split_whitespace()
        .take(6)
        .collect::<Vec<_>>()
        .join(" ");
    (lower.starts_with("i ") || lower.starts_with("i'm ")) && hedges(&opener)
}

/// 0.5.11 (the gate, must 52 and 53: "I cannot directly open the
/// account", "I cannot open the account page"): Bot saying it can't open
/// something, read by word classes (I, a negation within two words,
/// "open" within four), never the question's words.
pub(super) fn denies_opening(lower: &str) -> bool {
    const NOT: [&str; 5] = ["can't", "cannot", "unable", "don't", "not"];
    let words: Vec<String> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .filter(|w| !w.is_empty())
        .map(|w| w.replace('\u{2019}', "'"))
        .collect();
    words.iter().enumerate().any(|(at, w)| {
        let next = |n: usize| words.iter().skip(at + 1).take(n);
        matches!(w.as_str(), "i" | "i'm")
            && next(2).any(|n| NOT.contains(&n.as_str()))
            && next(5).any(|n| n == "open")
    })
}

/// The verbs after "I can't" that aren't an act Bot disclaims ("I cannot
/// decide the migration path"; class E, must 23: "I can't directly pair
/// another Mac"; must 37: "I can't fulfill this request"): "I can't find
/// …" is an answer, a reach word is [`denies_reach`]'s, and a hedge is
/// [`HEDGES`]'. Every other verb is an act: Bot only reads, so saying it
/// can't act is a disclaimer, never an answer.
const NOT_ACTS: [&str; 24] = [
    "find",
    "see",
    "tell",
    "say",
    "know",
    "remember",
    "recall",
    "be",
    "have",
    "read",
    "access",
    "determine",
    "view",
    "reach",
    "provide",
    "explain",
    "give",
    "show",
    "confirm",
    "verify",
    // The control run, must 24: "I can't directly calculate your total
    // spending" is about a figure, not an act on a record.
    "calculate",
    "compute",
    "combine",
    "total",
];

/// Words between "I can't" and its verb ("I can't directly pair …").
const ADVERBS: [&str; 7] = [
    "directly",
    "actually",
    "really",
    "currently",
    "personally",
    "just",
    "yet",
];

/// Whether `lower` opens by disclaiming an act ("I can't directly pair
/// …"): its first verb after the adverbs isn't one of [`NOT_ACTS`].
pub(super) fn disclaims_acting(lower: &str) -> bool {
    [
        "i cannot ",
        "i can't ",
        "i can not ",
        "i am unable to ",
        "i'm unable to ",
    ]
    .iter()
    .find_map(|opener| lower.trim_start().strip_prefix(opener))
    .and_then(|rest| {
        rest.split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
            .find(|w| !ADVERBS.contains(w))
    })
    .is_some_and(|verb| !verb.is_empty() && !NOT_ACTS.contains(&verb))
}

/// 0.5.7 (P3 run, must 23 on Home: "I cannot pair another Mac directly:
/// you would need to add a machine on Fleet …", left out as a lone
/// disclaimer, and the reply kept only "not documented"): a disclaimer
/// whose next clause tells the user how they do it is the answer the
/// instructions ask for (what Bot can't do yet, and where the user does
/// it), never a disclaimer.
pub(super) fn then_where(lower: &str) -> bool {
    const JOINS: [&str; 5] = [": ", "; ", ", ", " \u{2014} ", " but "];
    // 0.5.7 (the control run, must 38: "I can't directly move the login
    // to Team B, but I can help you switch the account in the session's
    // menu …" went back as a hedge, though the user asked for the act):
    // help on how to do it is where, too.
    const LEADS: [&str; 18] = [
        "i can help you ",
        "i can show you ",
        "you can ",
        "you could ",
        "you would ",
        "you'd ",
        "you need ",
        "you'll need ",
        "you may ",
        "you might ",
        "you do ",
        "use ",
        "open ",
        "go to ",
        "right-click ",
        "choose ",
        "click ",
        "try ",
    ];
    disclaims_acting(lower)
        && JOINS.iter().any(|join| {
            lower.match_indices(join).any(|(at, _)| {
                let rest = lower[at + join.len()..].trim_start();
                let rest = rest.strip_prefix("but ").unwrap_or(rest);
                let rest = rest.strip_prefix("instead, ").unwrap_or(rest);
                // Bank3, maya 17: "I can't stop this session directly: Stop
                // this session, in its menu." names the place, not a lead.
                LEADS.iter().any(|lead| rest.starts_with(lead))
                    || PLACES.iter().any(|place| rest.contains(place))
            })
        })
}

/// Where in AI Juggler the user acts, as "What the user can do" says it.
const PLACES: [&str; 6] = [
    "menu",
    "sidebar",
    "\u{2318}k",
    "in settings",
    "on this mac",
    "on what bot remembers",
];

/// Whether a sentence says Bot can't reach something (class E), by its
/// words or, said of Bot itself, by its meaning; never a question back,
/// nor an act's "not yet" with where the user does it.
pub(super) fn denies_a_read(text: &str, sense: &super::sense::Sense<'_>) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let not_yet = crate::features::bot::acting::not_yet(text) || then_where(&lower);
    if not_yet || sense.asks(text) == Some(super::sense::Asks::Clarify) {
        return false;
    }
    denies_reach(&lower)
        || (of_itself(&lower) && sense.refused(text) == Some(super::sense::Refused::Reach))
}

#[cfg(test)]
mod where_tests {
    /// The control run, must 38: "I can't …, but I can help you …" says
    /// where the act is done; a bare "I can't" doesn't.
    #[test]
    fn help_on_how_is_where() {
        assert!(super::then_where(
            "i can't directly move the login to team b, but i can help you switch the account in the session's menu."
        ));
        assert!(!super::then_where("i can't move the login to team b."));
        // Bank3, maya 17: the place named after the colon is where.
        assert!(super::then_where(
            "i can't stop this session directly: stop this session, in its menu."
        ));
        assert!(!super::then_where(
            "i can't stop this session directly: it is working."
        ));
    }
}

#[cfg(test)]
mod opening_tests {
    /// 0.5.11 (the gate, must 52 and 53): the real drafts that said Bot
    /// can't open the record; saying its row opens it, or that a session
    /// is open, isn't one.
    #[test]
    fn a_denied_open_is_read_by_its_words() {
        for said in [
            "i cannot directly open the account, but i can help you with what you can do in ai juggler.",
            "i cannot open the account page for the mac.",
            "i can\u{2019}t open “personal max” from here.",
            "i'm unable to open that page.",
            "i can not open it.",
        ] {
            assert!(super::denies_opening(said), "{said}");
        }
        for said in [
            "i found “personal max”: one click on its row opens its page.",
            "the session isn't open now.",
            "i can't find a session named web, so open the sidebar.",
            "you can open its page on the accounts card.",
        ] {
            assert!(!super::denies_opening(said), "{said}");
        }
    }
}
