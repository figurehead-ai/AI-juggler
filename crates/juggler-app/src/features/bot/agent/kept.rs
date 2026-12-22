//! 0.5.10 (run 9, 227: "what did I ask you to remember?" answered "You
//! asked to remember something, but you haven't specified what" while
//! the context said "You have told Bot nothing to remember yet"): a claim
//! that the user asked or told Bot to keep something. The check holds it
//! to Bot's memory as code read it (`CheckCx::told`), never to the words
//! alone: with something told, the claim stands.

use crate::features::bot::check::words;

/// What the user is said to have done ("you asked", "you told me").
const ASKED: [&str; 7] = [
    "asked",
    "told",
    "wanted",
    "said",
    "requested",
    "mentioned",
    "gave",
];

/// What they are said to have asked Bot to do with it.
const KEEP: [&str; 6] = ["remember", "keep", "note", "save", "memorize", "store"];

/// A clause with one of these says what isn't so, or asks: left alone
/// ("You haven't told me anything to remember yet", "you asked what you
/// told me to remember").
const LEFT: [&str; 10] = [
    "not", "never", "nothing", "no", "none", "what", "which", "whether", "how", "anything",
];

/// Whether `text` says the user asked or told Bot to keep something: in a
/// clause with no negation and no question in it, "you" (or "you've"),
/// at most two helping words, a past form of asking, then a keeping word
/// within four words.
#[must_use]
pub(super) fn claims_told(text: &str) -> bool {
    let (_, own) = crate::features::bot::check::split_quotes(text);
    own.split([',', ';', ':', '.', '\u{2014}'])
        .flat_map(|c| c.split(" but "))
        .any(|clause| {
            let said = words(clause);
            if said
                .iter()
                .any(|w| w.ends_with("n't") || LEFT.contains(&w.as_str()))
            {
                return false;
            }
            said.iter().enumerate().any(|(at, w)| {
                matches!(w.as_str(), "you" | "you've" | "you'd")
                    && said
                        .iter()
                        .skip(at + 1)
                        .take(3)
                        .position(|v| ASKED.contains(&v.as_str()))
                        .is_some_and(|by| {
                            said.iter()
                                .skip(at + 2 + by)
                                .take(4)
                                .any(|k| KEEP.iter().any(|keep| k.starts_with(keep)))
                        })
            })
        })
}

/// 0.5.11 (the reviewers' q1 to q5: "You mentioned you work on “web”"
/// over an empty memory): whether `text` says the user told or mentioned
/// something to Bot, in a clause with no negation and no question in it:
/// "you" (or "you've"), at most two helping words, then "told me" or
/// "mentioned". Held to Bot's memory as code read it, as
/// [`claims_told`] is.
#[must_use]
pub(super) fn claims_said_to_bot(text: &str) -> bool {
    clauses(text).any(|said| {
        said.iter().enumerate().any(|(at, w)| {
            matches!(w.as_str(), "you" | "you've" | "you'd")
                && said
                    .iter()
                    .skip(at + 1)
                    .take(3)
                    .position(|v| matches!(v.as_str(), "told" | "mentioned"))
                    .is_some_and(|by| {
                        let verb = &said[at + 1 + by];
                        verb == "mentioned"
                            || said
                                .get(at + 2 + by)
                                .is_some_and(|o| matches!(o.as_str(), "me" | "bot"))
                    })
        })
    })
}

/// 0.5.11 (the reviewers' q3 and q5: "I've acted on “web” 16 times",
/// "I've worked on 24 projects this week" of the user's own acts): the
/// first act in `text` said as Bot's own ("I", "I've" or "I have", its
/// helping words, then its verb, never a verb after another subject:
/// "I know you worked …" is Bot's own knowing) that `given` says is the
/// user's: "you {verb}" in what the step was given. A turn whose own
/// tool acted is never read so (`acted`). The verb, when there is one.
#[must_use]
pub(in crate::features::bot::agent) fn users_act_as_own(
    text: &str,
    given: &str,
    acted: bool,
) -> Option<String> {
    if acted {
        return None;
    }
    let given = words(given);
    let users = |verb: &str| {
        given
            .windows(2)
            .any(|p| matches!(p[0].as_str(), "you" | "you've") && p[1] == verb)
            || given
                .windows(3)
                .any(|p| p[0] == "you" && p[1] == "have" && p[2] == verb)
    };
    clauses(text).find_map(|said| {
        said.iter().enumerate().find_map(|(at, w)| {
            let rest: &[String] = match w.as_str() {
                "i" | "i've" | "i'd" => &said[at + 1..],
                _ => return None,
            };
            // Its verb is the first word after the helping words: a word
            // after it belongs to another clause ("I know you worked …",
            // "I noticed you dismissed …": Bot's own act, its object the
            // user's).
            rest.iter()
                .find(|v| !HELPING.contains(&v.as_str()))
                .filter(|v| v.len() > 3 && v.ends_with("ed") && users(v))
                .cloned()
        })
    })
}

/// Bot's own words saying it kept or forgot something ("I kept …", "I'll
/// remember …", "I've forgotten …"): first person only, so "a forgotten
/// memory leaves the world model" says nothing was done.
pub(in crate::features::bot::agent) fn claims_memory_change(text: &str) -> bool {
    const SAID: [&str; 20] = [
        "i kept",
        "i've kept",
        "i have kept",
        "i'll keep",
        "i will keep",
        "kept in mind",
        "kept that",
        "i'll remember",
        "i will remember",
        "i've noted",
        "i have noted",
        "i noted",
        "i've saved",
        "i saved",
        "i forgot",
        "i've forgotten",
        "i have forgotten",
        "i'll forget",
        "i will forget",
        "i've removed",
    ];
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    // An offer is no claim (run 26: "Tell me something to keep in mind
    // and I'll remember it." was refused as unkept, then nothing said).
    // "Say “remember …” and I'll keep it." (Bot's own line) offers too.
    let offer = lower.contains("tell me")
        || lower.starts_with("if ")
        || lower.contains(" if you")
        || lower.starts_with("say ")
        || lower.starts_with("when you")
        || lower.contains(" when you ask");
    // "I'll keep an eye on it" promises to watch: an act, judged as one.
    // 0.5.10 (run 9, 275): "I've also noted …" is read by its grammar.
    !offer
        && !crate::features::bot::acting::keeps_watch(&lower)
        && (SAID.iter().any(|said| lower.contains(said))
            || crate::features::bot::acting::claimed_keep(text))
}

/// The words between "I" and its verb.
const HELPING: [&str; 7] = ["have", "had", "also", "just", "already", "then", "really"];

/// The clauses of `text` with no negation and no question in them, each
/// as its words (quotes left out).
fn clauses(text: &str) -> impl Iterator<Item = Vec<String>> {
    let (_, own) = crate::features::bot::check::split_quotes(text);
    own.split([',', ';', ':', '.', '\u{2014}'])
        .flat_map(|c| c.split(" but "))
        .map(words)
        .filter(|said| {
            !said
                .iter()
                .any(|w| w.ends_with("n't") || LEFT.contains(&w.as_str()))
        })
        .collect::<Vec<_>>()
        .into_iter()
}

#[cfg(test)]
mod tests {
    use super::{claims_said_to_bot, claims_told, users_act_as_own};

    /// Run 9's words, and the claim said otherwise, are claims; a denial,
    /// an offer and the question said back are not.
    #[test]
    fn a_claim_that_the_user_asked_to_keep_something() {
        for claim in [
            "You asked to remember something, but you haven't specified what to remember.",
            "You told me to remember that you review PRs in the morning.",
            "Earlier you've asked me to keep a note of it.",
        ] {
            assert!(claims_told(claim), "{claim}");
        }
        for not in [
            "You haven't told me anything to remember yet.",
            "You have told Bot nothing to remember yet; my memory is empty.",
            "You asked what you told me to remember: nothing so far.",
            "Say \u{201c}remember that I review PRs in the morning\u{201d} and I'll keep it.",
            "You can ask me to remember things.",
            "You asked about your sessions; 2 are open.",
        ] {
            assert!(!claims_told(not), "{not}");
        }
    }

    /// 0.5.11 (the reviewers): "you told me" and "you mentioned" are
    /// claims of something told; a denial and the question said back are
    /// not.
    #[test]
    fn a_claim_that_the_user_told_bot_something() {
        for claim in [
            "You mentioned you work on \u{201c}web\u{201d} most.",
            "You told me you review PRs in the morning.",
            "As you've mentioned, billing is your main project.",
        ] {
            assert!(claims_said_to_bot(claim), "{claim}");
        }
        for not in [
            "You haven't told me anything yet.",
            "You told Grok to stop.",
            "Nothing you mentioned is kept.",
        ] {
            assert!(!claims_said_to_bot(not), "{not}");
        }
    }

    /// 0.5.11 (the reviewers): the user's acts said as Bot's own are read
    /// against what the step was given; Bot's own noticing is not.
    #[test]
    fn the_users_acts_said_as_bots_own() {
        let given = "This week you worked in 24 projects. You dismissed \u{201c}usage\u{201d} posts 9 times. You opened project web 16 times.";
        assert_eq!(
            users_act_as_own("I've worked on 24 projects this week.", given, false).as_deref(),
            Some("worked")
        );
        assert_eq!(
            users_act_as_own("I have also dismissed usage posts 9 times.", given, false).as_deref(),
            Some("dismissed")
        );
        for good in [
            "I've noticed you dismiss usage posts.",
            "I know you worked in 24 projects this week.",
            "I noticed you dismissed \u{201c}usage\u{201d} posts 9 times.",
            "I see you opened project web most.",
        ] {
            assert_eq!(users_act_as_own(good, given, false), None, "{good}");
        }
        assert_eq!(
            users_act_as_own("I worked on 24 projects this week.", given, false).as_deref(),
            Some("worked")
        );
        assert_eq!(
            users_act_as_own("You worked on 24 projects.", given, false),
            None
        );
        assert_eq!(
            users_act_as_own("I've dismissed it.", given, true),
            None,
            "a tool acted"
        );
    }
}
