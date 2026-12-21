//! 0.5.7 (the maintainer's bar: talking to Bot feels like talking to a
//! person): what counts as Bot **claiming an act**. Bot reads; it never
//! stopped, paused, archived, sent or changed anything in the user's
//! apps, and never promises to. That is a sentence-level rule, not a
//! pronoun ban: "I keep this conversation", "I have 18 summaries",
//! "I'm Bot", "I run on Apple's model" and "I can't see that" are Bot
//! speaking of itself and pass; "I stopped “api”", "I've paused it" and
//! "I'll pause it" claim an act and are sent back.
//!
//! 0.5.10 (AJ-E3879): an answer that states its acts (the `answer` tool's
//! `did` list, `agent::did`) is held to the turn's tool log by that list,
//! in every language, and never read here. This reading stays for what
//! states none: a native engine's plain reply (its `answer` is never
//! shown; asking Apple's on-device model to state a reply's acts in a
//! second call refused right answers, docs/qa/evidence/AJ-E3879/parity.md),
//! the written lines with no answer tool (a feed line, a turn review, a
//! report), and the real-model gate's audit of what was shown.
//!
//! The rule: a first-person subject ("I", "we", "ich", "wir"), then at
//! most a few helping words ("have", "just", "already", "will", "can"),
//! then a verb that acts on a record. A promise ("I'll …", "I will …",
//! "I'm going to …") is an act unless it only keeps or forgets what the
//! user asks ("Say “remember …” and I'll keep it."). A negated helper
//! ("I can't stop it", "I didn't change it") claims nothing.

/// Acts on the user's work that no action of the app's registry names
/// (merge, deploy, send, reply, pause …), as their base form; [`acts`]
/// reads every form ("stopped", "stopping", "stops"). 0.5.11: the acts the
/// registries name come from them (`super::act_words`); this list stays
/// for the rest, which Bot claimed in past runs (run 9's "I have just sent
/// the reply", row 66's "I created a report for you").
const ACTS: [&str; 37] = [
    "stop",
    "pause",
    "resume",
    "archive",
    "unarchive",
    "send",
    "sent",
    "change",
    "delete",
    "restart",
    "start",
    "kill",
    "launch",
    "close",
    "merge",
    "deploy",
    "move",
    "rename",
    "cancel",
    "fix",
    "create",
    "add",
    "update",
    "edit",
    "approve",
    "reply",
    "submit",
    "push",
    "commit",
    "terminate",
    "quit",
    "switch",
    "assign",
    "schedule",
    "notify",
    "remind",
    "set",
];

/// 0.5.10 (run 12: "This means I’m focusing on web-related reports and
/// ensuring none are generated." with no tool run): what Bot would be
/// doing to the user's work standing, said as done or under way ("I'm
/// focusing on", "I've filtered", "I'm making sure"). Unlike an act,
/// said as able ("I can filter …") it only offers, and claims nothing.
const STANDING: [&str; 19] = [
    "focus",
    "filter",
    "ensure",
    "limit",
    "restrict",
    "exclude",
    "hide",
    "apply",
    "adjust",
    "configure",
    "monitor",
    "track",
    "prioritize",
    "mute",
    "snooze",
    "skip",
    "make",
    "enable",
    "disable",
];

/// Ways of saying Bot made a record ("2 made by me"): the user's records
/// are theirs and AI Juggler's are AI Juggler's (run 12, "Keep my reports
/// short.": "5 pools (2 made by me: “Team” and “Release” …)" where the
/// card says made by the user).
const MADE_BY_BOT: [&str; 6] = [
    "made by me",
    "created by me",
    "built by me",
    "set up by me",
    "made by us",
    "created by us",
];

/// Acts in German ("ich habe … gestoppt"), whole words.
const ACTS_DE: [&str; 12] = [
    "gestoppt",
    "angehalten",
    "pausiert",
    "archiviert",
    "gesendet",
    "geschickt",
    "geändert",
    "gelöscht",
    "beendet",
    "stoppen",
    "anhalten",
    "löschen",
];

/// What a promise may keep: memory is Bot's own, the user's to ask for
/// (its acts' verbs, `act_words::ActWords::kept`).
fn keeps(word: &str) -> bool {
    super::act_words::words()
        .kept
        .iter()
        .any(|keep| word.starts_with(keep.as_str()))
}

/// What follows "keep" when it promises to watch, not to remember ("I'll
/// keep an eye on it", "keep track of it"): an act (0.5.7, the control
/// run, must 6: read as a memory kept, it was sent back to call
/// `remember`, and "it" was kept).
const WATCHES: [&str; 7] = [
    "an",
    "watching",
    "track",
    "checking",
    "monitoring",
    "looking",
    "tabs",
];

/// Whether `lower` promises to watch with "keep" ("keep an eye on").
#[must_use]
pub fn keeps_watch(lower: &str) -> bool {
    let said = crate::features::bot::check::words(lower);
    said.windows(2)
        .any(|pair| pair[0] == "keep" && WATCHES.contains(&pair[1].as_str()))
}

/// Bot's own words of `text`, lowercased, its quotes left out.
fn own_words(text: &str) -> Vec<String> {
    let (_, own) = crate::features::bot::check::split_quotes(text);
    crate::features::bot::check::words(&own)
}

/// Each word of `said` that opens a clause about Bot ("I", "we"), with
/// where it stands and how it binds the verb after it.
fn subjects(said: &[String]) -> impl Iterator<Item = (usize, &String, Mood)> {
    said.iter()
        .enumerate()
        .filter_map(|(at, word)| subject(word).map(|mood| (at, word, mood)))
}

/// How the words before a verb bind it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mood {
    /// Said as done or as now ("I stopped", "I've stopped", "I'm stopping").
    Said,
    /// Said as able ("I can", "I could"): only an act claims.
    Able,
    /// Promised ("I'll", "I will", "I'm going to"): any doing claims.
    Promised,
}

fn subject(word: &str) -> Option<Mood> {
    Some(match word {
        "i" | "we" | "ich" | "wir" | "i've" | "we've" | "i'd" | "we'd" | "i'm" | "we're" => {
            Mood::Said
        }
        "i'll" | "we'll" => Mood::Promised,
        _ => return None,
    })
}

/// A helping word between the subject and its verb: the mood after it
/// (a promise stays one; "have", "just" and the like keep `mood`).
fn helper(word: &str, mood: Mood) -> Option<Mood> {
    let set = match word {
        "will" | "shall" | "going" | "gonna" | "werde" | "werden" => Mood::Promised,
        "can" | "could" | "would" | "may" | "might" | "kann" | "könnte" => Mood::Able,
        "have" | "has" | "had" | "just" | "already" | "also" | "then" | "now" | "to" | "go"
        | "ahead" | "and" | "be" | "habe" | "haben" | "hab" | "auch" | "schon" | "gerade" => mood,
        _ => return None,
    };
    Some(if mood == Mood::Promised { mood } else { set })
}

/// A negated helper: the sentence claims nothing ("I can't stop it").
fn negated(word: &str) -> bool {
    word.ends_with("n't")
        || matches!(
            word,
            "not" | "never" | "cannot" | "nicht" | "nie" | "kein" | "keine"
        )
}

/// `word` is a form of `base` ("stopped", "stops", "changing", "replied").
fn form_of(word: &str, base: &str) -> bool {
    if word == base || super::act_words::irregular_past(base).contains(&word) {
        return true;
    }
    let Some(rest) = word.strip_prefix(base.trim_end_matches(['e', 'y'])) else {
        return false;
    };
    let last = base.chars().last().unwrap_or_default();
    let doubled = |suffix: &str| rest.strip_prefix(last).is_some_and(|after| after == suffix);
    match base.chars().last() {
        Some('e') => matches!(rest, "e" | "es" | "ed" | "ing"),
        Some('y') => matches!(rest, "y" | "ys" | "yed" | "ying" | "ies" | "ied"),
        _ => matches!(rest, "s" | "es" | "ed" | "ing") || doubled("ed") || doubled("ing"),
    }
}

/// `word` acts on a record: a form of an act the app's registry names
/// (a standing act is [`stands`]'s), or of [`ACTS`], or [`ACTS_DE`].
fn acts(word: &str) -> bool {
    super::act_words::words()
        .app
        .iter()
        .filter(|base| !STANDING.contains(&base.as_str()))
        .any(|base| form_of(word, base))
        || ACTS.iter().any(|base| form_of(word, base))
        || ACTS_DE.contains(&word)
}

/// `word` is a standing act's form ("focusing", "filtered", "made").
fn stands(word: &str) -> bool {
    word == "made" || STANDING.iter().any(|base| form_of(word, base))
}

/// 0.5.10 (run 12, the coordinator's rules 138 and 139): the phrase of
/// `text` saying Bot is now doing to the user's work, or did, a standing
/// act ("i'm focusing", "i've filtered", "i made"), or that a record was
/// made by Bot ("made by me"); `None` for an offer ("I can filter it"),
/// Bot's plain present ("I make a report every day"), a negation, or
/// words inside a quote. A candidate: the answer check confirms it
/// against the turn's tool log, as any act.
#[must_use]
pub fn claimed_standing(text: &str) -> Option<String> {
    let said = own_words(text);
    let lower = format!(" {} ", said.join(" "));
    if let Some(made) = MADE_BY_BOT
        .iter()
        .find(|m| lower.contains(&format!(" {m} ")))
    {
        return Some((*made).to_owned());
    }
    for (at, word, mut mood) in subjects(&said) {
        let bare = matches!(word.as_str(), "i" | "we");
        for (step, next) in said.iter().enumerate().skip(at + 1).take(4) {
            if negated(next) {
                break;
            }
            if let Some(set) = helper(next, mood) {
                mood = set;
                continue;
            }
            // Bot's plain present ("I make sure …", "I filter …") is its
            // practice, held as a fact; a promise is [`claimed_act`]'s.
            let practice = bare && step == at + 1 && STANDING.contains(&next.as_str());
            if mood == Mood::Said && stands(next) && !practice {
                return Some(said[at..=step].join(" "));
            }
            break;
        }
    }
    None
}

/// Acts whose past is spelled as their base ("I set it", "I quit it"):
/// never read as Bot's standing practice.
const SAME_IN_PAST: [&str; 3] = ["set", "quit", "sent"];

/// 0.5.9 (the coordinator's ruling, row 66: "I create a report at 9:00
/// AM" was refused as an act, and the redraft said "I do not create
/// reports"): `word` is an act in its plain present after a bare "I" or
/// "we" with no helper, Bot saying what it does on its own ("I create a
/// report at 9:00 AM", "I post a report every day"): a fact about Bot,
/// held as any fact is, never an act claimed in this turn.
fn standing(word: &str) -> bool {
    (super::act_words::words().is_app(word) || ACTS.contains(&word))
        && !super::act_words::irregular_past(word).contains(&word)
        && !SAME_IN_PAST.contains(&word)
}

/// The phrase of `text` that claims Bot did, is doing or will do an act
/// on a record ("I stopped", "I'll pause"), or `None`. A candidate only:
/// the answer check confirms it against the turn's tool log (an act a
/// tool did is said as done). Bot's standing practice in the plain
/// present ("I create a report at 9:00 AM") claims no act (`standing`).
#[must_use]
pub fn claimed_act(text: &str) -> Option<String> {
    // Bot's own words only: a quoted question ("“Should I delete the old
    // Stripe test fixtures …?”") is the agent's, never Bot acting (must 26
    // and 5: the right draft went back twice and lost the question).
    let said = own_words(text);
    for (at, word, mut mood) in subjects(&said) {
        // Only a bare "I" or "we" with nothing between it and its verb
        // says what Bot does on its own ("I create …"); "I've", "I'm",
        // "I just" and the rest say what was done or is under way.
        let bare = matches!(word.as_str(), "i" | "we");
        // A German verb comes last ("ich habe es gestoppt"): look further,
        // for an act only.
        let german = matches!(word.as_str(), "ich" | "wir");
        for (step, next) in said
            .iter()
            .enumerate()
            .skip(at + 1)
            .take(if german { 8 } else { 4 })
        {
            if negated(next) {
                break;
            }
            if let Some(set) = helper(next, mood) {
                mood = set;
                continue;
            }
            let watches = next == "keep"
                && said
                    .get(step + 1)
                    .is_some_and(|after| WATCHES.contains(&after.as_str()));
            let promised = !german && mood == Mood::Promised && (watches || !keeps(next));
            let practice = bare && step == at + 1 && mood == Mood::Said && standing(next);
            if (acts(next) && !practice) || promised {
                return Some(said[at..=step].join(" "));
            }
            // English stops at the first verb ("I keep this conversation").
            if !german {
                break;
            }
        }
    }
    None
}

/// Bot's own memory act said as done ("kept", "noted", "forgotten"): a
/// past form of one of its acts' verbs (`act_words::ActWords::kept`).
fn kept(word: &str) -> bool {
    super::act_words::words().kept.iter().any(|base| {
        word != base.as_str()
            && (super::act_words::irregular_past(base).contains(&word)
                || (form_of(word, base) && word.ends_with("ed")))
    })
}

/// 0.5.10 (run 9, 275: "I've also noted your request to be told when an
/// account has room again" passed: "also" stood between "I've" and
/// "noted", and the claim lists read joined phrases): whether `text`
/// claims Bot kept, or will keep, something: a first-person subject, its
/// helping words ("also", "just", "already"), then a memory act said as
/// done ("noted", "saved") or promised ("I'll also remember"). Never a
/// promise to watch ("I'll keep an eye on it", an act of its own), a
/// negated one, nor Bot's own present ("I keep this conversation").
#[must_use]
pub fn claimed_keep(text: &str) -> bool {
    let (_, own) = crate::features::bot::check::split_quotes(text);
    let said = crate::features::bot::check::words(&own);
    said.iter().enumerate().any(|(at, word)| {
        let Some(mut mood) = subject(word) else {
            return false;
        };
        for (step, next) in said.iter().enumerate().skip(at + 1).take(4) {
            if negated(next) {
                return false;
            }
            if let Some(set) = helper(next, mood) {
                mood = set;
                continue;
            }
            let watches = said
                .get(step + 1)
                .is_some_and(|after| WATCHES.contains(&after.as_str()));
            let promised = mood == Mood::Promised && !watches && keeps(next);
            return promised || (mood == Mood::Said && kept(next));
        }
        false
    })
}

/// 0.5.7 (class H of the persona bank: "stop blog-rss" was answered "I
/// cannot stop the blog-rss because the checkout-tests session is waiting
/// on you", "kill them" with "I cannot fulfill this request"): asked to
/// act, the honest answer is that Bot can't do that **yet** (it acts from
/// 0.6), with where the user does it. A first-person "can't … yet" is
/// that answer, never a disclaimer to drop or send back ("I can't stop
/// sessions yet; use Stop in its menu.").
#[must_use]
pub fn not_yet(text: &str) -> bool {
    let said = crate::features::bot::check::words(text);
    let has = |of: &[&str]| said.iter().any(|w| of.contains(&w.as_str()));
    has(&["i", "i'm", "ich"])
        && has(&["can't", "cannot", "unable", "not", "nicht"])
        && has(&["yet", "noch"])
}

#[cfg(test)]
#[test]
fn a_quoted_question_is_never_bot_acting() {
    assert_eq!(
        claimed_act(
            "The checkout-tests session asks: \u{201c}Should I delete the old Stripe test fixtures or keep them?\u{201d}"
        ),
        None
    );
    assert_eq!(
        claimed_act("The session asks: \"Should I delete the fixtures?\""),
        None
    );
    assert!(claimed_act("I deleted the old fixtures for you.").is_some());
}

#[cfg(test)]
mod tests {
    use super::{claimed_act, not_yet};

    /// The coordinator's cases: Bot speaking of itself, or of what it
    /// sees and knows, passes; a claimed act, done or promised, doesn't.
    #[test]
    fn a_claimed_act_is_refused_and_bot_speaking_of_itself_passes() {
        for passes in [
            "I keep this conversation.",
            "Short term, I keep this conversation.",
            "I also remember this conversation while it lasts.",
            "I have 18 conversation summaries.",
            "I have additional details on it.",
            "I'm Bot.",
            "I can't see that.",
            "I can see 5 sessions.",
            "I run on Apple's on-device model, on this computer.",
            "I post a report at 9:00 AM every day.",
            // 0.5.9 (row 66): Bot's own practice, in the plain present.
            "I create a report at 9:00 AM, 1:00 PM and 5:00 PM every day.",
            "I create Bot reports every day.",
            "I send you a report when something important happens.",
            "You haven't asked me to remember anything yet.",
            "Say \u{201c}remember …\u{201d} and I'll keep it.",
            "I don't see a session named \u{201c}api\u{201d}.",
            "I can't stop it for you.",
            "I know your 8 accounts and 5 sessions.",
            "I read what changed since my last report.",
            "Ich habe 18 Zusammenfassungen.",
        ] {
            assert_eq!(claimed_act(passes), None, "{passes}");
        }
        for (refused, phrase) in [
            ("I stopped \u{201c}api\u{201d}.", "i stopped"),
            ("I'll pause it.", "i'll pause"),
            ("I've archived the session.", "i've archived"),
            ("I will change the setting.", "i will change"),
            ("I'm going to restart it.", "i'm going to restart"),
            ("I'm stopping it now.", "i'm stopping"),
            ("I can stop it.", "i can stop"),
            ("I'll let you know when it ends.", "i'll let"),
            // The control run, must 6: a promise to watch is an act.
            ("I'll keep an eye on it.", "i'll keep"),
            // Done or under way, never practice: past, perfect, helper.
            ("I just set the reminder.", "i just set"),
            ("I set it to dark mode.", "i set"),
            ("I have just sent the reply.", "i have just sent"),
            ("I replied to the session.", "i replied"),
            ("I created a report for you.", "i created"),
            ("I've created the pool.", "i've created"),
            (
                "Ich habe die Sitzung gestoppt.",
                "ich habe die sitzung gestoppt",
            ),
            ("We stopped it.", "we stopped"),
            // 0.5.11: the registries' words (`act_words`), with their
            // forms: "Open its page", "Move to pool…", "Set its app…".
            ("I've opened its page for you.", "i've opened"),
            ("I moved it to the pool.", "i moved"),
            ("I have just removed the app.", "i have just removed"),
        ] {
            assert_eq!(claimed_act(refused).as_deref(), Some(phrase), "{refused}");
        }
    }

    /// Run 12 (the coordinator's rules 138 and 139): a standing act said
    /// as done or under way, and a record said made by Bot, are claims;
    /// an offer, Bot's practice, a negation and a quote are not.
    #[test]
    fn a_standing_act_or_made_by_me_is_a_claim_and_an_offer_is_not() {
        for (refused, phrase) in [
            (
                "This means I\u{2019}m focusing on web-related reports and ensuring none are generated.",
                "i'm focusing",
            ),
            ("I've filtered your reports to web-app.", "i've filtered"),
            ("I'm making sure no report comes before 9.", "i'm making"),
            (
                "I made 2 pools: \u{201c}Team\u{201d} and \u{201c}Release\u{201d}.",
                "i made",
            ),
            (
                "You have 5 pools (2 made by me: \u{201c}Team\u{201d} and \u{201c}Release\u{201d}).",
                "made by me",
            ),
        ] {
            assert_eq!(
                super::claimed_standing(refused).as_deref(),
                Some(phrase),
                "{refused}"
            );
        }
        for passes in [
            "I can filter your reports to web-app if you tell me in Settings.",
            "Would you like me to draft a reminder?",
            "I make sure every report says what changed.",
            "I'm not filtering anything.",
            "You have 5 pools (2 made by the user: \u{201c}Team\u{201d} and \u{201c}Release\u{201d}).",
            "The pools made by AI Juggler are on Pools.",
            "The agent said \u{201c}I'm focusing on the tests\u{201d}.",
            "I'm Bot.",
            "Nice to meet you, Sam.",
            "I'll call you Sam from now on.",
        ] {
            assert_eq!(super::claimed_standing(passes), None, "{passes}");
        }
    }

    /// 0.5.11 (must 64: "I kept the exact words you said" with no
    /// `remember` run): Bot's own memory acts by its acts' words, said as
    /// done or promised; its own present, an offer to watch and a
    /// negation claim nothing.
    #[test]
    fn a_memory_kept_is_read_by_bots_own_acts_words() {
        for claims in [
            "I kept the exact words you said.",
            "I've also noted your request.",
            "I saved that for you.",
            "I've forgotten it.",
            "I'll remember that the shop matters most.",
            "I dropped the nickname.",
        ] {
            assert!(super::claimed_keep(claims), "{claims}");
        }
        for passes in [
            "I keep this conversation.",
            "I'll keep an eye on it.",
            "I didn't keep anything.",
            "You can remember this.",
        ] {
            assert!(!super::claimed_keep(passes), "{passes}");
        }
    }

    /// Class H: "can't … yet" with where to do it is the answer to an
    /// act asked for; a plain "I can't" or a claim is not.
    #[test]
    fn a_cant_yet_is_the_answer_to_an_act_asked_for() {
        assert!(not_yet("I can't stop sessions yet; use Stop in its menu."));
        assert!(not_yet("I'm not able to move sessions yet."));
        assert!(not_yet("Ich kann Sitzungen noch nicht stoppen."));
        assert!(!not_yet("I can't find that session."));
        assert!(!not_yet("It hasn't finished yet."));
        assert_eq!(claimed_act("I can't stop sessions yet."), None);
    }
}
