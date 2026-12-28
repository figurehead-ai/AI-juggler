//! Bot v3 §3.6: the grammar the one reader reads with, held as data per
//! language. No check holds words of its own: what negates, what a number
//! word is worth, which words set a figure's time frame, which forms deny
//! and which verbs hold are all here, one table per language. English is
//! always read beside the answer's language (a German draft may say "5
//! times"), as the prototype that set these rules did.

use crate::features::bot::dto::BotLang;

/// One slot of a time frame's pattern, over a text's lowered words.
#[derive(Clone, Copy, Debug)]
pub enum Slot {
    /// One of these words.
    W(&'static [&'static str]),
    /// One of these words, or none.
    Opt(&'static [&'static str]),
    /// A number, said in digits.
    N,
    /// A number, then a full stop ("28." in "seit 28. Nov").
    NDot,
    /// A word of three letters or more, read as its first three (a
    /// month: "Nov", "November", "Dez").
    Mon,
}

/// A time frame: the words that set the window a figure is counted in,
/// and the frame's name. `{}` in the name takes the slots' numbers and
/// months in order; a name ending in "w" counts weeks, said in days.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Its pattern.
    pub pat: &'static [Slot],
    /// Not when this word comes right before it ("the last week" is
    /// another frame than "last week").
    pub not_after: Option<&'static str>,
    /// Its name, the same in every language.
    pub name: &'static str,
}

/// A form that says Bot, its records or "there" lack a thing.
#[derive(Clone, Copy, Debug)]
pub enum DenyForm {
    /// Subject, a negated aux, then the verb ("I don't know …").
    Aux {
        /// Who lacks it.
        subjects: &'static [&'static str],
        /// The negated aux.
        negs: &'static [&'static str],
    },
    /// Subject, "can't", then the verb (an act, or a read).
    Cannot {
        /// Who can't.
        subjects: &'static [&'static str],
        /// "Can't" forms (said right after the subject, or after a space).
        cans: &'static [&'static str],
    },
    /// Subject, a verb of holding, then "no" ("I have no …").
    HaveNo {
        /// Who has none.
        subjects: &'static [&'static str],
        /// The verbs.
        verbs: &'static [&'static str],
        /// "No".
        negs: &'static [&'static str],
    },
    /// Subject, a verb of holding, maybe one word, then the negation
    /// ("ich habe keine …").
    VerbThenNeg {
        /// Who.
        subjects: &'static [&'static str],
        /// The verbs.
        verbs: &'static [&'static str],
        /// The negations.
        negs: &'static [&'static str],
    },
    /// Subject, "can", up to two words, a negation, then the verb ("ich
    /// kann das leider nicht sehen").
    CanThenNeg {
        /// Who.
        subjects: &'static [&'static str],
        /// "Can".
        cans: &'static [&'static str],
        /// The negations.
        negs: &'static [&'static str],
    },
    /// "There is no …", whole ("there" is the subject).
    There {
        /// The forms, the negation last.
        forms: &'static [(&'static str, &'static str)],
    },
}

/// A language's grammar.
#[derive(Debug)]
pub struct Grammar {
    /// Forms that negate.
    pub negation: &'static [&'static str],
    /// 0.5.11: a real yes to what Bot just asked; a two-word entry counts
    /// only as the pair ("go ahead").
    pub agrees: &'static [&'static str],
    /// 0.5.11: the clear yes among `agrees` (never "ok" or "fine", which
    /// beside "forget it" commonly mean "never mind").
    pub affirms: &'static [&'static str],
    /// 0.5.11: "forget it": a forget that commonly means "never mind",
    /// so only a clear yes beside it agrees (two-word entries, read as
    /// the pair).
    pub dismissals: &'static [&'static str],
    /// 0.5.11: thanks: set aside beside a yes, never consent.
    pub thanks: &'static [&'static str],
    /// 0.5.11: words set aside beside a yes, never a yes themselves
    /// ("please", "that one").
    pub asides: &'static [&'static str],
    /// 0.5.11: words that decline it, beside `negation` (read with it;
    /// nothing in both); a two-word entry counts only as the pair ("never
    /// mind").
    pub declines: &'static [&'static str],
    /// 0.5.11: the words that make a question (a question never agrees).
    pub asks: &'static [&'static str],
    /// "Can't" forms.
    pub can_not: &'static [&'static str],
    /// The first person.
    pub i: &'static [&'static str],
    /// Bot's own forms.
    pub self_forms: &'static [&'static str],
    /// "Of you": the owner is the user.
    pub of_you: &'static [&'static str],
    /// The user, as an object ("you", "you've").
    pub you: &'static [&'static str],
    /// Words that say the user told something.
    pub told_words: &'static [&'static str],
    /// Words that say the user did something (noticed records).
    pub noticed_words: &'static [&'static str],
    /// Verbs of noticing: Bot's noticed records.
    pub noticing: &'static [&'static str],
    /// Words that put a thing in the past.
    pub past: &'static [&'static str],
    /// Words that carry no fact of their own.
    pub function: &'static [&'static str],
    /// "Other" ("and 13 other things").
    pub other: &'static [&'static str],
    /// Words that count one ("on one day"): a figure's unit ends before.
    pub counted: &'static [&'static str],
    /// "Of them": a figure counted out of the one before.
    pub partitive: &'static [&'static str],
    /// Conjunctions that end a clause.
    pub conj: &'static [&'static str],
    /// Conjunctions that end a figure's unit, but not before these words
    /// ("or more": still the unit).
    pub conj_keep: &'static [(&'static str, &'static [&'static str])],
    /// Forms that say a given line holds nothing.
    pub empty: &'static [&'static str],
    /// A quantity of none said before a noun ("no PRs", "0 PRs").
    pub zero_of: &'static [&'static str],
    /// "Any", a none after a negation ("don't have any PRs").
    pub any_of: &'static [&'static str],
    /// A none said after a noun ("PRs: none").
    pub none_after: &'static [&'static str],
    /// Verbs saying a reading itself hasn't happened when negated ("not
    /// read yet"), apart from `reading` (what can't be seen or given).
    pub not_read: &'static [&'static str],
    /// Quantity and pointing words before a noun ("some PRs", "your
    /// PRs"): a count or a choice of the kind, never a word describing
    /// it, so a list's none never reaches past one (the reviewer,
    /// 2026-12-23: "You have no tasks but some PRs.").
    pub quantity: &'static [&'static str],
    /// The future, said of oneself.
    pub will: &'static [&'static str],
    /// Words that start a clause after a denial's object.
    pub clause_end: &'static [&'static str],
    /// Words whose stem isn't their suffix's ("spent": spend).
    pub lemmas: &'static [(&'static str, &'static str)],
    /// Suffixes a word loses for its stem, longest first.
    pub suffixes: &'static [&'static str],
    /// The user's telling, in the past ("you told me").
    pub said: &'static [&'static str],
    /// Verbs of holding, a plain denial's ("I don't have …").
    pub holding: &'static [&'static str],
    /// Verbs of reading or giving what Bot holds ("I can't see …").
    pub reading: &'static [&'static str],
    /// A source said to say something ("the guide says").
    pub attribution: &'static [&'static str],
    /// "According to".
    pub according: &'static [&'static str],
    /// Articles before a source's name or a claim's subject.
    pub articles: &'static [&'static str],
    /// "To" before an instruction ("says to set one").
    pub to: &'static [&'static str],
    /// Pronouns: never carried over to a subject of their own.
    pub pronouns: &'static [&'static str],
    /// Prepositions before an owner ("of", "for", "about").
    pub owner_of: &'static [&'static str],
    /// Number words.
    pub numbers: &'static [(&'static str, u32)],
    /// A suffix that says "times" after a number ("3-mal").
    pub times_suffix: &'static [&'static str],
    /// Time frames.
    pub frames: &'static [Frame],
    /// Month abbreviations a date's day is said before ("27 Nov").
    pub months: &'static [&'static str],
    /// The app's own state labels, in groups that exclude each other, in
    /// the same order in every language.
    pub states: &'static [&'static [&'static str]],
    /// Denial forms.
    pub deny: &'static [DenyForm],
    /// Words a denial's object may hold that name nothing it lacks.
    pub filler: &'static [&'static str],
    /// The nouns of a span of time a figure counts ("3 days", "2 hours").
    pub spans: &'static [&'static str],
    /// Day words that are also nouns, counted as a frame only as written
    /// in lower case ("morgen", never "Morgen").
    pub frame_as_written: &'static [&'static str],
    /// A frame left out when the other word is in the same clause
    /// ("tomorrow" beaten by "heute": "heute Morgen" is this morning).
    pub frame_beaten_by: &'static [(&'static str, &'static str)],
    /// A wait's units, each in minutes ("in 13 hours", "in 40 minutes").
    pub waits: &'static [(&'static str, i64)],
    /// The days of the week, lower case: a clock after one is on that day.
    pub day_names: &'static [&'static str],
    /// The articles that say one of a wait's unit after a wait's lead
    /// ("in an hour", "in einer Stunde"): read as 1.
    pub wait_ones: &'static [&'static str],
    /// The words right after a count's unit that put it in the past ("2
    /// hours ago"): never a wait.
    pub ago: &'static [&'static str],
    /// How often, said right before a wait's lead: the lead then counts
    /// a span ("3 times in 10 minutes", "9 mal in 9 Tagen"), not a wait.
    pub how_often: &'static [&'static str],
    /// The words that lead a wait ("in").
    pub wait_lead: &'static [&'static str],
    /// The words saying a wait is rough ("about").
    pub rough: &'static [&'static str],
    /// Words of a denial, not of the thing denied ("exact room numbers",
    /// "memory details"), left out of its object except of the user,
    /// where they narrow it ("personal details about you").
    pub vague: &'static [&'static str],
    /// Adverbs that may stand between an "I" and a done word.
    pub done_between: &'static [&'static str],
    /// Words that make one verb with a done word ("kept track of"): part
    /// of the act's words, never of what it holds.
    pub done_with: &'static [&'static str],
    /// "I have" forms before a done word.
    pub done_lead: &'static [&'static str],
    /// Verbs asking Bot to word something for the user ("draft", "write").
    pub drafting: &'static [&'static str],
    /// The user naming themself in their own words ("me", "my").
    pub user_self: &'static [&'static str],
    /// Bot saying what it can do ("I can …").
    pub able: &'static [&'static str],
    /// Bot saying who it is ("I am …", "my name is …").
    pub self_is: &'static [&'static str],
    /// Bot saying a thing is under way ("I'm stopping …").
    pub under_way: &'static [&'static str],
    /// Bot saying it holds a thing ("I have 4 accounts").
    pub self_have: &'static [&'static str],
    /// Bot's possessive ("my sessions").
    pub self_my: &'static [&'static str],
    /// Talk of how Bot works inside, as a reply says it (the reviewer's
    /// internals ruling: "There was an error in the arguments").
    pub workings: &'static [&'static str],
    /// The same, said as a sentence's lead ("The question is about …").
    pub workings_lead: &'static [&'static str],
    /// Bot saying it answers from its training, not from what it was given.
    pub training: &'static [&'static str],
    /// A question back asking the user what they meant.
    pub clarify: &'static [&'static str],
    /// 0.5.11: forget's own verb, as Bot says it of itself ("I will
    /// forget"); never "remove" or "delete" ([`super::card`]).
    pub forget_verb: &'static [&'static str],
    /// 0.5.11: the card, as a whole word ("cards", never "cardinal" or
    /// "card-sorting").
    pub card: &'static [&'static str],
    /// 0.5.11: confirming, as whole words.
    pub confirm: &'static [&'static str],
    /// 0.5.11: the future said of anything ("the app will show"), apart
    /// from [`Self::will`], said of oneself.
    pub future: &'static [&'static str],
    /// 0.5.11: words pointing on to what comes next ("I can forget the
    /// following:").
    pub pointer: &'static [&'static str],
    /// 0.5.11: what the user told Bot to keep, by its own names ("your
    /// note about the api project" is a memory, not a project).
    pub memory_word: &'static [&'static str],
    /// 0.5.11 (the coordinator's ruling on p9): the words of a request to
    /// forget that names nothing of its own ("forget that", "forget what I
    /// just told you"); `forget` takes what was said before for it. Very
    /// common words (i, you, me, what, das, ich): read only by `forget`'s
    /// order of finding and its ranking, never for general matching.
    pub points_back: &'static [&'static str],
    /// 0.5.11 (the coordinator's reading: "forget me" is all pointing
    /// words but points at nothing): the words of [`Self::points_back`]
    /// that stand for the thing; a request points back only with one.
    pub points_at: &'static [&'static str],
    /// 0.5.11 (the coordinator's ruling on the p9k replay): removing, read
    /// only by the kept-memory rule ([`super::card::quotes_kept`]) in a
    /// sentence where Bot says "I" and quotes a memory it keeps; never as
    /// forget's verb ("This will remove the app from your list" answers
    /// another question).
    pub removal: &'static [&'static str],
}

use Slot::{Mon, N, NDot, Opt, W};

/// English number words from two to twelve: the grammar's and the
/// reports' check's ([`crate::features::reports`]) one list.
pub const EN_TWO_TO_TWELVE: [(&str, u32); 11] = [
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
    ("ten", 10),
    ("eleven", 11),
    ("twelve", 12),
];

/// `a` then `b`, as one array of `N`.
///
/// # Panics
///
/// When `N` isn't `A` + `B`; in a `const`, that fails the build.
#[must_use]
pub const fn joined<const A: usize, const B: usize, const N: usize>(
    a: [(&'static str, u32); A],
    b: [(&'static str, u32); B],
) -> [(&'static str, u32); N] {
    assert!(A + B == N, "joined: N is A + B");
    let mut out = [("", 0); N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    while i < N {
        out[i] = b[i - A];
        i += 1;
    }
    out
}

/// English's number words: "one" is left out, as an article's word.
const EN_NUMBERS: [(&str, u32); 13] = joined::<12, 1, 13>(
    joined::<1, 11, 12>([("zero", 0)], EN_TWO_TO_TWELVE),
    [("twice", 2)],
);

const EN_FRAMES: &[Frame] = &[
    Frame {
        pat: &[W(&["today"])],
        not_after: None,
        name: "today",
    },
    Frame {
        pat: &[W(&["yesterday"])],
        not_after: None,
        name: "yesterday",
    },
    Frame {
        pat: &[W(&["tonight"])],
        not_after: None,
        name: "today",
    },
    // The coordinator's usage claims (2026-12-23): "resets tomorrow at
    // 8:30 AM" of a window resetting today is a day said wrong.
    Frame {
        pat: &[W(&["tomorrow"])],
        not_after: None,
        name: "tomorrow",
    },
    Frame {
        pat: &[W(&["this"]), W(&["week"])],
        not_after: None,
        name: "last 7 days",
    },
    Frame {
        pat: &[
            Opt(&["in"]),
            W(&["the"]),
            W(&["last", "past"]),
            W(&["week"]),
        ],
        not_after: None,
        name: "last 7 days",
    },
    Frame {
        pat: &[W(&["last"]), W(&["week"])],
        not_after: Some("the"),
        name: "last week",
    },
    Frame {
        pat: &[
            Opt(&["in"]),
            W(&["the"]),
            W(&["last", "past"]),
            N,
            W(&["week", "weeks"]),
        ],
        not_after: None,
        name: "last {}w",
    },
    Frame {
        pat: &[W(&["this"]), W(&["month"])],
        not_after: None,
        name: "this month",
    },
    Frame {
        pat: &[W(&["last"]), W(&["month"])],
        not_after: None,
        name: "last month",
    },
    Frame {
        pat: &[
            Opt(&["in"]),
            W(&["the"]),
            W(&["last"]),
            N,
            W(&["day", "days"]),
        ],
        not_after: None,
        name: "last {} days",
    },
    Frame {
        pat: &[Opt(&["in"]), W(&["the"]), W(&["last"]), W(&["day"])],
        not_after: None,
        name: "last 1 days",
    },
    Frame {
        pat: &[W(&["since"]), N, Mon],
        not_after: None,
        name: "since {} {}",
    },
    Frame {
        pat: &[W(&["a", "per", "each", "every"]), W(&["day"])],
        not_after: None,
        name: "per day",
    },
    Frame {
        pat: &[W(&["a", "per", "each", "every"]), W(&["week"])],
        not_after: None,
        name: "per week",
    },
    Frame {
        pat: &[W(&["weekdays"])],
        not_after: None,
        name: "weekdays",
    },
    Frame {
        pat: &[W(&["weekend", "weekends"])],
        not_after: None,
        name: "weekends",
    },
];

const DE_FRAMES: &[Frame] = &[
    Frame {
        pat: &[W(&["heute"])],
        not_after: None,
        name: "today",
    },
    Frame {
        pat: &[W(&["gestern"])],
        not_after: None,
        name: "yesterday",
    },
    // "heute Morgen" is this morning: the clause's "heute" wins
    // (`frame_beaten_by`), and "Morgen" as written is the noun.
    Frame {
        pat: &[W(&["morgen"])],
        not_after: None,
        name: "tomorrow",
    },
    Frame {
        pat: &[W(&["diese"]), W(&["woche"])],
        not_after: None,
        name: "last 7 days",
    },
    Frame {
        pat: &[W(&["in"]), W(&["der"]), W(&["letzten"]), W(&["woche"])],
        not_after: None,
        name: "last 7 days",
    },
    Frame {
        pat: &[W(&["letzte"]), W(&["woche"])],
        not_after: None,
        name: "last week",
    },
    Frame {
        pat: &[W(&["diesen"]), W(&["monat"])],
        not_after: None,
        name: "this month",
    },
    Frame {
        pat: &[W(&["letzten"]), W(&["monat"])],
        not_after: None,
        name: "last month",
    },
    Frame {
        pat: &[W(&["in"]), W(&["den"]), W(&["letzten"]), N, W(&["tagen"])],
        not_after: None,
        name: "last {} days",
    },
    Frame {
        pat: &[W(&["seit"]), NDot, Mon],
        not_after: None,
        name: "since {} {}",
    },
    Frame {
        pat: &[W(&["pro"]), W(&["tag"])],
        not_after: None,
        name: "per day",
    },
    Frame {
        pat: &[W(&["pro"]), W(&["woche"])],
        not_after: None,
        name: "per week",
    },
    Frame {
        pat: &[W(&["an"]), W(&["wochentagen"])],
        not_after: None,
        name: "weekdays",
    },
    Frame {
        pat: &[W(&["wochentags"])],
        not_after: None,
        name: "weekdays",
    },
    Frame {
        pat: &[W(&["am"]), W(&["wochenende"])],
        not_after: None,
        name: "weekends",
    },
];

/// English.
pub static EN: Grammar = Grammar {
    negation: &[
        "not", "n't", "no", "never", "none", "cannot", "nothing", "without", "nobody", "neither",
        "nor",
    ],
    agrees: &[
        "yes", "yeah", "yep", "yup", "ok", "okay", "sure", "fine", "go ahead", "do it",
    ],
    affirms: &["yes", "yeah", "yep", "yup", "sure"],
    thanks: &["thanks", "thank", "thx", "cheers"],
    dismissals: &["forget it"],
    asides: &["please", "one", "ones", "do", "go", "ahead"],
    declines: &[
        "keep",
        "don't",
        "dont",
        "stop",
        "cancel",
        "wait",
        "nope",
        "nah",
        "never mind",
    ],
    asks: &["what", "which", "who", "how", "why", "when", "where"],
    can_not: &["cannot", "can't", "couldn't", "unable", "not able"],
    i: &["i", "i've", "i'm", "i'd", "i'll"],
    self_forms: &[
        "i",
        "i'm",
        "i've",
        "i'd",
        "i'll",
        "me",
        "my",
        "bot",
        "ai juggler",
    ],
    of_you: &["of you", "about you", "on you", "for you"],
    you: &["you", "you've", "you'd"],
    told_words: &["told", "said", "say", "tell", "mentioned", "shared"],
    noticed_words: &[
        "done", "did", "do", "acted", "acts", "opened", "used", "working", "worked",
    ],
    noticing: &["noticed", "notice", "learned", "learnt", "learn"],
    past: &["was", "were", "last", "ago", "yesterday", "came", "posted"],
    function: &[
        "a", "an", "the", "of", "in", "on", "at", "to", "for", "from", "with", "by", "and", "or",
        "its", "it", "it's", "is", "are", "was", "were", "be", "been", "has", "have", "had",
        "this", "that", "these", "those", "your", "my", "their", "his", "her", "our", "about",
        "after", "before", "over", "under", "since", "until", "than", "then", "as", "so", "now",
        "only", "just", "all", "each", "every", "per", "also", "still", "which", "who", "what",
        "there", "here", "into", "out", "up", "down", "you", "i", "we", "they", "he", "she",
        "them", "me", "us",
        // A verb ("what I am"), never the clock's "AM" (the round-5
        // draft "I don't know what I am" was held to the time line).
        "am",
    ],
    other: &["other", "more", "else"],
    counted: &["one", "a", "an"],
    partitive: &["of them", "of which"],
    conj: &["and", "or", "but", "while"],
    conj_keep: &[("or", &["more", "less", "fewer", "so"])],
    zero_of: &["no", "0", "zero"],
    any_of: &["any"],
    none_after: &["none", "0", "zero"],
    not_read: &["read", "check", "load", "fetch", "look"],
    quantity: &[
        "some", "several", "many", "few", "more", "most", "all", "both", "lots", "plenty", "your",
        "my", "our", "their", "these", "those", "this", "that", "a", "an", "one",
    ],
    empty: &[
        "none",
        "nothing",
        "not recorded",
        "not measured",
        "no reading",
        "haven't",
        "hasn't",
        "never",
        "doesn't",
        "don't",
        "does not",
        "do not",
        "not started",
        "no usage",
        "isn't",
        "aren't",
        "is empty",
        "not yet",
    ],
    will: &["i'll", "i will", "i'm going to", "let me"],
    clause_end: &[
        "because", "as", "but", "since", "so", "beyond", "except", "which", "while", "though",
        "although", "until",
    ],
    lemmas: &[
        ("spent", "spend"),
        ("spending", "spend"),
        ("paid", "pay"),
        ("kept", "keep"),
        ("told", "tell"),
        ("knew", "know"),
        ("known", "know"),
        ("saw", "see"),
        ("seen", "see"),
        ("made", "make"),
        ("ran", "run"),
        ("learnt", "learn"),
        ("gave", "give"),
        ("given", "give"),
        ("forgot", "forget"),
        ("forgotten", "forget"),
        ("noticed", "notice"),
        ("memories", "memory"),
        ("remembers", "remember"),
        ("remembered", "remember"),
    ],
    suffixes: &["ing", "ed", "es", "s"],
    said: &["told", "mentioned", "said", "shared"],
    holding: &[
        "have", "has", "hold", "keep", "know", "remember", "see", "find", "store", "record",
        "track", "learn", "notice", "contain", "include", "tell", "told",
    ],
    reading: &[
        "see",
        "read",
        "access",
        "provide",
        "show",
        "give",
        "find",
        "know",
        "tell",
        "display",
        "share",
        "retrieve",
        "get",
        "pull",
        "look",
        "determine",
        "check",
        "calculate",
        "confirm",
    ],
    attribution: &[
        "says", "said", "states", "notes", "mentions", "shows", "lists",
    ],
    according: &["according to"],
    articles: &["the", "a", "an"],
    to: &["to"],
    pronouns: &["it", "them", "this", "that", "these", "those", "him", "her"],
    owner_of: &["of", "for", "about", "on"],
    numbers: &EN_NUMBERS,
    times_suffix: &[],
    frames: EN_FRAMES,
    months: &[
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ],
    states: &[
        &["stuck", "blocked"],
        &["failed"],
        &["finished", "done"],
        &["working", "running", "in use"],
        &[
            "waiting",
            "waited",
            "asks",
            "asking",
            "needs you",
            "reached its limit",
            "out of usage",
        ],
        &["paused", "idle"],
    ],
    deny: &[
        DenyForm::Aux {
            subjects: &[
                "i",
                "bot",
                "ai juggler",
                "my records",
                "the records",
                "my memory",
            ],
            negs: &[
                "do not", "don't", "does not", "doesn't", "did not", "didn't", "have not",
                "haven't", "has not", "hasn't",
            ],
        },
        DenyForm::Cannot {
            subjects: &["i", "bot", "ai juggler"],
            cans: &[
                "cannot",
                "can't",
                "can not",
                "could not",
                "couldn't",
                "am not able to",
                "'m not able to",
                "am unable to",
                "'m unable to",
            ],
        },
        DenyForm::HaveNo {
            subjects: &["i", "bot", "my records", "my memory"],
            verbs: &[
                "have", "has", "hold", "holds", "keep", "keeps", "know", "knows", "see", "remember",
            ],
            negs: &["no", "nothing", "none"],
        },
        DenyForm::There {
            forms: &[
                ("there is", "no"),
                ("there are", "no"),
                ("there was", "no"),
                ("there were", "no"),
                ("there is", "nothing"),
                ("there are", "nothing"),
                ("there was", "nothing"),
                ("there were", "nothing"),
                ("there", "isn't"),
                ("there", "aren't"),
                ("there", "wasn't"),
                ("there", "weren't"),
            ],
        },
    ],
    filler: &[
        "t",
        "directly",
        "really",
        "currently",
        "yet",
        "any",
        "anything",
        "a",
        "able",
        "be",
        "exact",
        "individual",
        "much",
        "more",
        "something",
        "actually",
        "personal",
        "specific",
        "automatically",
        "been",
        "anyone",
        "anybody",
        "someone",
        // The object's clause word ("confirm if anyone is waiting", "how
        // much room is left"): it names nothing.
        "if",
        "whether",
        "how",
    ],
    spans: &[
        "second", "seconds", "minute", "minutes", "hour", "hours", "day", "days", "week", "weeks",
        "month", "months", "year", "years",
    ],
    frame_as_written: &[],
    frame_beaten_by: &[],
    waits: &[
        ("minute", 1),
        ("minutes", 1),
        ("hour", 60),
        ("hours", 60),
        ("day", 1440),
        ("days", 1440),
    ],
    day_names: &[
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
    wait_ones: &["an", "a", "one"],
    how_often: &["times", "time", "once", "twice"],
    ago: &["ago", "earlier"],
    wait_lead: &["in"],
    rough: &[
        "about",
        "around",
        "roughly",
        "approximately",
        "nearly",
        "almost",
        "some",
    ],
    vague: &["number", "numbers", "detail", "details"],
    done_between: &["also", "just", "already", "now"],
    done_with: &["track"],
    done_lead: &["i", "i've", "i have"],
    drafting: &[
        "draft", "write", "word", "compose", "phrase", "reword", "rephrase",
    ],
    user_self: &["me", "my", "mine", "myself"],
    able: &["i can", "i could", "i'm able to", "i am able to"],
    self_is: &["i am", "i'm", "my name is"],
    under_way: &["i'm", "i am", "i'm now", "i am now"],
    self_have: &["i have", "i've got", "i've", "i own"],
    self_my: &["my"],
    workings: &[
        "the records",
        "the arguments",
        "the given data",
        "the data given",
        "the data provided",
        "what i was given",
        "what i've been given",
        "the context",
        "my instructions",
        "the prompt",
        "i have read that",
        "i've read that",
        "i read that",
        "i have found that",
        "i've found that",
        "i found that",
    ],
    workings_lead: &["the question", "your question"],
    training: &[
        "my training",
        "from training",
        "trained on",
        "my general knowledge",
        "my own knowledge",
        "my knowledge cutoff",
    ],
    clarify: &[
        "what you mean",
        "what do you mean",
        "can you say more",
        "could you say more",
        "can you clarify",
        "could you clarify",
        "which one do you mean",
        "which do you mean",
        "can you be more specific",
        "could you be more specific",
    ],
    forget_verb: &["forget", "forgetting", "forgot", "forgotten"],
    card: &["card", "cards"],
    confirm: &[
        "confirm",
        "confirms",
        "confirmed",
        "confirming",
        "confirmation",
    ],
    future: &["will", "shall", "'ll", "going to"],
    pointer: &["following"],
    memory_word: crate::features::ai::world::pack::MEMORY_WORDS_EN,
    points_back: &[
        "forget",
        "remove",
        "stop",
        "remembering",
        "that",
        "this",
        "it",
        "those",
        "these",
        "them",
        "please",
        "the",
        "last",
        "one",
        "what",
        "i",
        "just",
        "told",
        "said",
        "you",
        "me",
    ],
    points_at: &[
        "that", "this", "it", "those", "these", "them", "one", "what",
    ],
    removal: &[
        "remove", "removes", "removing", "removed", "delete", "deletes", "deleting", "deleted",
        "erase", "erases", "erasing", "erased",
    ],
};

/// German.
pub static DE: Grammar = Grammar {
    negation: &[
        "nicht", "kein", "keine", "keinen", "keiner", "keines", "nie", "niemals", "nichts", "ohne",
    ],
    agrees: &[
        "ja",
        "jawohl",
        "klar",
        "gern",
        "gerne",
        "einverstanden",
        "genau",
        "mach das",
        "mach's",
        "machs",
    ],
    affirms: &["ja", "jawohl"],
    thanks: &["danke", "dankeschön"],
    dismissals: &["vergiss es", "vergessen es"],
    asides: &["bitte", "mach", "los", "einfach"],
    declines: &[
        "nein",
        "behalten",
        "behalte",
        "behalt",
        "lass",
        "stopp",
        "abbrechen",
        "warte",
        "nee",
    ],
    asks: &[
        "was", "welche", "welcher", "welches", "wer", "wie", "warum", "wann", "wo",
    ],
    can_not: &["kann nicht", "kann ich nicht", "nicht möglich"],
    i: &["ich"],
    self_forms: &["ich", "mir", "mich", "mein", "meine", "bot", "ai juggler"],
    of_you: &["über dich", "von dir", "über sie", "von ihnen"],
    you: &["du", "sie"],
    told_words: &["gesagt", "erzählt", "erwähnt"],
    noticed_words: &["getan", "gemacht", "geöffnet", "gearbeitet", "arbeitest"],
    noticing: &["bemerkt", "gelernt"],
    past: &["war", "waren", "letzte", "letzten", "gestern", "vor"],
    function: &[
        "ein", "eine", "einen", "der", "die", "das", "den", "dem", "des", "von", "in", "im", "an",
        "am", "um", "zu", "zum", "zur", "für", "mit", "bei", "und", "oder", "ist", "sind", "war",
        "hat", "haben", "dein", "deine", "mein", "meine", "seit", "bis", "nach", "vor", "pro",
        "je", "auf", "aus", "es", "du", "ich", "wir", "sie", "er",
    ],
    other: &["weitere", "andere", "weiteren", "anderen", "mehr"],
    counted: &["ein", "eine", "einen", "einem", "einer"],
    partitive: &["davon"],
    conj: &["und", "oder", "aber", "während"],
    conj_keep: &[("oder", &["mehr", "weniger"])],
    zero_of: &["kein", "keine", "keinen", "keiner", "keines", "0", "null"],
    any_of: &[],
    none_after: &["keine", "keiner", "0", "null"],
    not_read: &["gelesen", "geprüft", "geladen", "nachgesehen"],
    quantity: &[
        "einige", "einigen", "mehrere", "viele", "wenige", "paar", "manche", "alle", "beide",
        "deine", "dein", "deinen", "deiner", "meine", "unsere", "ihre", "diese", "dieser",
        "diesen", "jene", "ein", "eine", "einen", "eins",
    ],
    empty: &[
        "keine",
        "keinen",
        "nichts",
        "nicht gemessen",
        "nicht erfasst",
        "noch nicht",
        "leer",
    ],
    will: &["ich werde", "werde ich"],
    clause_end: &["weil", "da", "aber", "sondern", "denn", "außer"],
    lemmas: &[("-mal", "times"), ("mal", "times")],
    suffixes: &["ing", "ed", "es", "s"],
    said: &["gesagt", "erzählt", "erwähnt", "mitgeteilt"],
    holding: &[
        "habe",
        "haben",
        "kenne",
        "weiß",
        "sehe",
        "finde",
        "speichere",
        "behalte",
    ],
    reading: &[
        "sehen",
        "lesen",
        "zugreifen",
        "geben",
        "zeigen",
        "finden",
        "wissen",
        "sagen",
        "bestimmen",
        "prüfen",
        "berechnen",
        "bestätigen",
    ],
    attribution: &["sagt", "nennt", "zeigt", "besagt"],
    according: &["laut"],
    articles: &["der", "die", "das", "dem", "ein", "eine", "einen"],
    to: &["zu"],
    pronouns: &["es", "sie", "ihn", "das", "dies", "er"],
    owner_of: &["von", "für", "über"],
    numbers: &[
        ("null", 0),
        ("eins", 1),
        ("zwei", 2),
        ("zweimal", 2),
        ("drei", 3),
        ("vier", 4),
        ("fünf", 5),
        ("sechs", 6),
        ("sieben", 7),
        ("acht", 8),
        ("neun", 9),
        ("zehn", 10),
        ("elf", 11),
        ("zwölf", 12),
    ],
    times_suffix: &["-mal"],
    frames: DE_FRAMES,
    months: &[
        "jan", "feb", "mär", "apr", "mai", "jun", "jul", "aug", "sep", "okt", "nov", "dez",
    ],
    states: &[
        &["hängt", "blockiert"],
        &["fehlgeschlagen"],
        &["fertig", "beendet"],
        &["arbeitet", "läuft", "in gebrauch", "in nutzung"],
        &["wartet", "fragt", "außerhalb der nutzung", "nicht nutzbar"],
        &["pausiert"],
    ],
    deny: &[
        DenyForm::VerbThenNeg {
            subjects: &["ich"],
            verbs: &["habe", "kenne", "weiß", "sehe", "finde"],
            negs: &["keine", "kein", "keinen", "keinn", "nichts", "nicht"],
        },
        DenyForm::CanThenNeg {
            subjects: &["ich"],
            cans: &["kann"],
            negs: &["nicht", "keine", "kein", "keinen", "keinn"],
        },
        DenyForm::There {
            forms: &[
                ("es gibt", "keine"),
                ("es gibt", "kein"),
                ("es gibt", "keinen"),
                ("es gibt", "nichts"),
            ],
        },
    ],
    filler: &[
        "leider", "direkt", "genau", "genaue", "genauen", "etwas", "noch", "ob", "wie",
    ],
    spans: &[
        "sekunde", "sekunden", "minute", "minuten", "stunde", "stunden", "tag", "tage", "tagen",
        "woche", "wochen", "monat", "monate", "jahr", "jahre",
    ],
    frame_as_written: &["morgen"],
    frame_beaten_by: &[("tomorrow", "heute")],
    waits: &[
        ("minute", 1),
        ("minuten", 1),
        ("stunde", 60),
        ("stunden", 60),
        ("tag", 1440),
        ("tage", 1440),
        ("tagen", 1440),
    ],
    day_names: &[
        "montag",
        "dienstag",
        "mittwoch",
        "donnerstag",
        "freitag",
        "samstag",
        "sonntag",
    ],
    wait_ones: &["eine", "einer", "einen", "einem", "ein"],
    how_often: &["mal", "einmal", "zweimal"],
    // "vor 2 Stunden": "vor" is no wait's lead, so it is never a wait.
    ago: &["zuvor", "davor", "her"],
    wait_lead: &["in"],
    rough: &["etwa", "ungefähr", "circa", "rund", "knapp", "fast"],
    vague: &["zahlen", "details", "einzelheiten"],
    done_between: &["auch", "schon"],
    done_with: &[],
    done_lead: &["ich habe", "ich hab"],
    drafting: &[
        "entwirf",
        "entwerfen",
        "schreib",
        "schreibe",
        "formulier",
        "formuliere",
    ],
    user_self: &["mich", "mir", "mein", "meine", "meinen", "meiner", "meinem"],
    able: &["ich kann", "ich könnte"],
    self_is: &["ich bin", "mein name ist", "ich heiße"],
    under_way: &[],
    self_have: &["ich habe", "ich hab"],
    self_my: &["mein", "meine", "meinen", "meiner", "meinem"],
    workings: &[
        "die einträge",
        "den einträgen",
        "die argumente",
        "den argumenten",
        "die gegebenen daten",
        "den gegebenen daten",
        "der kontext",
        "dem kontext",
        "meine anweisungen",
        "ich habe gelesen, dass",
        "ich habe gefunden, dass",
    ],
    workings_lead: &["die frage", "deine frage"],
    training: &[
        "mein training",
        "meinem training",
        "trainingsdaten",
        "meinem allgemeinwissen",
    ],
    clarify: &[
        "was du meinst",
        "was meinst du",
        "was sie meinen",
        "kannst du das genauer",
        "welche meinst du",
        "welchen meinst du",
    ],
    forget_verb: &["vergessen", "vergesse", "vergiss", "vergaß"],
    card: &["karte", "karten"],
    confirm: &[
        "bestätigen",
        "bestätige",
        "bestätigst",
        "bestätigt",
        "bestätigung",
    ],
    future: &["wird", "werde", "werden", "wirst"],
    pointer: &["folgende", "folgendes", "folgenden"],
    memory_word: crate::features::ai::world::pack::MEMORY_WORDS_DE,
    points_back: &[
        "vergiss",
        "vergessen",
        "bitte",
        "das",
        "dies",
        "es",
        "die",
        "den",
        "letzte",
        "letzten",
        "was",
        "ich",
        "gerade",
        "eben",
        "dir",
        "mir",
        "gesagt",
        "erzählt",
        "habe",
        "hab",
    ],
    points_at: &["das", "dies", "es", "was"],
    removal: &[
        "löschen",
        "lösche",
        "löscht",
        "gelöscht",
        "entfernen",
        "entferne",
        "entfernt",
    ],
};

/// The grammar of `lang`.
#[must_use]
pub const fn of(lang: BotLang) -> &'static Grammar {
    match lang {
        BotLang::En => &EN,
        BotLang::De => &DE,
    }
}

/// The English month a German one is read as ("dez": "dec"); others as
/// they are.
#[must_use]
pub fn month_en(three: &str) -> &str {
    match three {
        "mär" => "mar",
        "mai" => "may",
        "okt" => "oct",
        "dez" => "dec",
        other => other,
    }
}

impl Grammar {
    /// Whether the words before a count (the nearest first) lead a wait
    /// (the reviewer, 2026-12-23): a wait's lead right before it, with
    /// only rough words between ("in about 13 hours", "in etwa 5
    /// Minuten"), and not right after how often ("3 times in 10
    /// minutes"). "in “web” for 3 days" and "in the last 7 days" are no
    /// waits.
    #[must_use]
    pub fn leads_wait(&self, before: &[String]) -> bool {
        let mut words = before
            .iter()
            .skip_while(|w| self.rough.contains(&w.as_str()));
        words
            .next()
            .is_some_and(|w| self.wait_lead.contains(&w.as_str()))
            && words
                .next()
                .is_none_or(|w| !self.how_often.contains(&w.as_str()))
    }
}

/// The grammars a text in `lang` is read with: its own, then English
/// (once).
#[must_use]
pub fn both(lang: BotLang) -> Vec<&'static Grammar> {
    match lang {
        BotLang::En => vec![&EN],
        BotLang::De => vec![&DE, &EN],
    }
}

#[cfg(test)]
#[path = "agree_tests.rs"]
mod agree_tests;
