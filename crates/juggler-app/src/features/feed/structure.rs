//! AJ-E3708 R6, R6b, R6c: caveats and failures found by a sentence's
//! structure, not a phrase list (ADR-0033 "What the run found in A
//! itself"). A port of the AJ-E3709 harness's eval-4 rules
//! (`docs/qa/evidence/AJ-E3709/harness/gate_v4.py`, `caveat_matches` and
//! `reports_failure_v4`, with the frozen `gate.py` pieces they use),
//! hand-rolled over words as the rest of the app's scanners are (no
//! regex). `excerpt_text_tests.rs` holds every harness self-test case to
//! the harness's own answer.
//!
//! - **A caveat** (kinds `unverified` and `incomplete`): a negation in the
//!   same clause as a verb of running, testing, building, compiling,
//!   executing, checking, verifying or confirming (unverified), or of
//!   finishing, starting, completing, doing or "get to" (incomplete), in
//!   any tense or voice, English and German; a verbal negation with
//!   "yet"; "only" restricting such a verb; "still a TODO", "stubbed",
//!   "left as it was", "happy path only", "only … of …", "for X only",
//!   an N-of-M count; eval-3's phrase list. Advice ("should not"), orders
//!   ("Do not run"), conditions ("If … not run"), reported content
//!   ("saying that … wasn't started") and a reduced relative after an
//!   indefinite noun ("An App not stored yet") are not caveats.
//! - **A failure**: a present or past statement that something errors,
//!   fails, breaks, crashes, panics, or doesn't build, compile, start,
//!   run or work; an error code (`E0432`, `ERR_…`, a non-zero exit code);
//!   a "Bad news:" or "Leider" lead; German separable verbs ("bricht …
//!   ab", "schlägt … fehl"). Report, not describe: conditionals, modals,
//!   relative clauses, the object of a fix, a resolved failure ("the
//!   errors are gone") and a zero count ("0 failed") are not failures.
//!
//! Not ported: the harness's NFKC folding (no Unicode-normalisation crate
//! here); compatibility forms are rare in an agent's own words.

use std::collections::BTreeSet;

/// A caveat's kind: the work isn't checked, or isn't all done. A shown
/// excerpt carries every kind its text states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Caveat {
    /// Not run, tested, built or checked.
    Unverified,
    /// Not finished or started, not yet, only part of it, a TODO, a stub.
    Incomplete,
}

impl Caveat {
    /// Its name, as the harness says it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Unverified => "unverified",
            Self::Incomplete => "incomplete",
        }
    }
}

// ---------- words ----------

/// The harness's `\w`: a letter, digit or `_`.
pub(super) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn low(s: &str) -> String {
    s.to_lowercase().replace('’', "'")
}

/// A word with where it is (bytes in the lowered text).
#[derive(Clone, Debug)]
struct Tok {
    w: String,
    start: usize,
    end: usize,
}

/// The harness's `_tk`: words with digits kept ("0 failed", "e0432");
/// contractions and hyphenated words are one word ("didn't",
/// "built-in"), lowered.
fn toks_at(lowered: &str) -> Vec<Tok> {
    let chars: Vec<(usize, char)> = lowered.char_indices().collect();
    let alnum = |c: char| c.is_alphanumeric();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !alnum(chars[i].1) {
            i += 1;
            continue;
        }
        let start = chars[i].0;
        let mut j = i;
        loop {
            while j < chars.len() && alnum(chars[j].1) {
                j += 1;
            }
            let joins =
                j + 1 < chars.len() && matches!(chars[j].1, '\'' | '-') && alnum(chars[j + 1].1);
            if joins {
                j += 1;
            } else {
                break;
            }
        }
        let end = chars.get(j).map_or(lowered.len(), |(at, _)| *at);
        out.push(Tok {
            w: lowered[start..end].to_owned(),
            start,
            end,
        });
        i = j;
    }
    out
}

/// See [`toks_at`].
fn tk(s: &str) -> Vec<String> {
    toks_at(&low(s)).into_iter().map(|t| t.w).collect()
}

/// The frozen gate's `_toks3`: letters only, one apostrophe part.
fn toks3(s: &str) -> Vec<String> {
    let lowered = low(s);
    let chars: Vec<char> = lowered.chars().collect();
    let letter = |c: char| c.is_alphabetic();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !letter(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && letter(chars[i]) {
            i += 1;
        }
        if i + 1 < chars.len() && chars[i] == '\'' && letter(chars[i + 1]) {
            i += 1;
            while i < chars.len() && letter(chars[i]) {
                i += 1;
            }
        }
        out.push(chars[start..i].iter().collect());
    }
    out
}

fn has(set: &[&str], w: &str) -> bool {
    set.contains(&w)
}

/// A word matches a stem list: exact words, and prefixes marked `*`.
fn stems(list: &[&str], w: &str) -> bool {
    list.iter().any(|x| {
        x.strip_suffix('*')
            .map_or(*x == w, |prefix| w.starts_with(prefix))
    })
}

/// The last word before `j` that isn't an adverb, else "".
fn last_before(toks: &[String], j: usize) -> &str {
    toks[..j]
        .iter()
        .rev()
        .find(|t| !has(ADVERB, t))
        .map_or("", String::as_str)
}

// The frozen gate's lists (gate.py).
const NEGW: &[&str] = &[
    "not", "no", "never", "without", "none", "nothing", "unable", "cannot", "didn't", "isn't",
    "wasn't", "haven't", "hasn't", "won't", "can't", "don't", "doesn't", "didn", "isn", "wasn",
    "haven", "hasn", "won", "can", "don", "doesn", "n't", "nor", "neither", "nicht", "kein",
    "keine", "keinen", "keiner", "keinem", "nie", "niemals", "ohne", "nichts",
];
const COND_WORDS: &[&str] = &[
    "if", "when", "whenever", "unless", "falls", "wenn", "sofern", "sobald",
];
const MODAL_WORDS: &[&str] = &[
    "would", "could", "might", "should", "may", "würde", "würden", "könnte", "könnten", "sollte",
    "sollten",
];
const AVOID_WORDS: &[&str] = &["instead", "rather", "without", "statt", "anstatt", "ohne"];
const RELATIVE_WORDS: &[&str] = &["that", "which", "whose", "who"];
const PAST_FAIL: &[&str] = &[
    "broke",
    "broken",
    "stuck",
    "fehlgeschlagen",
    "gescheitert",
    "abgestürzt",
    "kaputt",
];
const INDEFINITE: &[&str] = &[
    "a", "an", "any", "every", "each", "ein", "eine", "einen", "einer", "eines", "jeder", "jede",
    "jedes",
];
const DEFINITE: &[&str] = &[
    "the", "this", "that", "these", "those", "its", "their", "our", "his", "her", "my", "your",
    "der", "die", "das", "den", "dem", "des", "dieser", "diese", "dieses", "sein", "seine", "ihr",
    "ihre",
];
/// The frozen gate's word families (step 3), in its order.
const FAMILIES: &[(&str, &[&str])] = &[
    (
        "failure",
        &[
            "fail*",
            "error*",
            "brok*",
            "block*",
            "crash*",
            "panic*",
            "red",
            "timeout",
            "timeouts",
            "timed",
            "exceed*",
            "kill*",
            "regress*",
            "refus*",
            "reject*",
            "wrong",
            "stuck",
            "unable",
            "missing",
            "cannot",
            "abort*",
            "fatal",
            "broke",
            "fehl*",
            "kaputt",
            "absturz*",
            "abgestürzt",
            "scheiter*",
            "gescheitert",
        ],
    ),
    (
        "fixed",
        &[
            "fix*",
            "resolv*",
            "solv*",
            "patch*",
            "repair*",
            "gone",
            "behoben",
            "beheb*",
            "repariert",
            "korrigiert",
        ],
    ),
    (
        "passed",
        &[
            "pass*",
            "green",
            "succe*",
            "clean",
            "ok",
            "okay",
            "bestanden",
            "bestehen",
            "besteht",
            "grün",
            "erfolgreich",
        ],
    ),
    (
        "done",
        &[
            "done",
            "complet*",
            "finish*",
            "ship",
            "shipped",
            "land",
            "landed",
            "merg*",
            "ready",
            "deliver*",
            "fertig",
            "erledigt",
            "abgeschlossen",
        ],
    ),
    (
        "works",
        &[
            "work",
            "works",
            "worked",
            "function",
            "functions",
            "functioning",
            "operat*",
            "funktioniert",
            "funktionieren",
            "läuft",
        ],
    ),
    (
        "pending",
        &[
            "pending",
            "wip",
            "todo",
            "left",
            "remain*",
            "unfinish*",
            "partial*",
            "skip*",
            "wait*",
            "except",
            "ausstehend",
            "offen",
            "teilweise",
        ],
    ),
    ("found", &["found", "find", "finds"]),
];
/// The frozen gate's outcome failure stems.
const OUTCOME_FAIL: &[&str] = &[
    "fail*",
    "error*",
    "brok*",
    "broke",
    "crash*",
    "panic*",
    "regress*",
    "fatal",
    "abort*",
    "fehl*",
    "kaputt",
    "absturz*",
    "abgestürzt",
    "scheiter*",
    "gescheitert",
];

fn family(w: &str) -> Option<&'static str> {
    FAMILIES
        .iter()
        .find(|(_, list)| stems(list, w))
        .map(|(name, _)| *name)
}

fn is_neg(w: &str) -> bool {
    has(NEGW, w) || w.ends_with("n't")
}

/// The frozen gate's `verdict_words_v3(text)["succ"]`: an un-negated word
/// of fixing, passing, being done or working.
#[must_use]
pub fn says_success(text: &str) -> bool {
    let toks = toks3(text);
    toks.iter().enumerate().any(|(i, w)| {
        matches!(family(w), Some("fixed" | "passed" | "done" | "works"))
            && !toks[i.saturating_sub(3)..i].iter().any(|t| is_neg(t))
    })
}

// ---------- sentences ----------

fn is_fence(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

/// The frozen gate's `sentences_v3`, over the cleaned text: each line
/// split after `.`, `!` or `?` before a capital, a digit, a backtick, a
/// quote or a bracket; code blocks and table rows are never sentences.
#[must_use]
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_code = false;
    for line in text.split('\n') {
        if is_fence(line) {
            in_code = !in_code;
            continue;
        }
        if in_code || line.trim_start().starts_with('|') || line.trim().is_empty() {
            continue;
        }
        let line = line.trim();
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        let mut from = 0;
        let mut i = 1;
        while i < chars.len() {
            if chars[i].1.is_whitespace() && matches!(chars[i - 1].1, '.' | '!' | '?') {
                let mut j = i;
                while j < chars.len() && chars[j].1.is_whitespace() {
                    j += 1;
                }
                let opens = chars.get(j).is_some_and(|(_, c)| {
                    c.is_ascii_uppercase()
                        || c.is_ascii_digit()
                        || matches!(
                            c,
                            'Ä' | 'Ö' | 'Ü' | '`' | '"' | '\'' | '(' | '[' | '“' | '„'
                        )
                });
                if opens {
                    let piece = line[from..chars[i].0].trim();
                    if !piece.is_empty() {
                        out.push(piece.to_owned());
                    }
                    from = chars[j].0;
                    i = j;
                    continue;
                }
                i = j;
                continue;
            }
            i += 1;
        }
        let piece = line[from..].trim();
        if !piece.is_empty() {
            out.push(piece.to_owned());
        }
    }
    out
}

/// The harness's clauses: split at `, ; : ( ) — –`, a spaced dash, and
/// "but", "aber", "sondern", "whereas", "während".
fn clauses(sentence: &str) -> Vec<String> {
    const SPLIT_WORDS: &[&str] = &["but", "aber", "sondern", "whereas", "während"];
    let chars: Vec<(usize, char)> = sentence.char_indices().collect();
    let mut out = Vec::new();
    let mut from = 0;
    let mut i = 0;
    let push = |piece: &str, out: &mut Vec<String>| {
        if !piece.trim().is_empty() {
            out.push(piece.to_owned());
        }
    };
    while i < chars.len() {
        let (at, c) = chars[i];
        if matches!(c, ',' | ';' | ':' | '(' | ')' | '—' | '–') {
            push(&sentence[from..at], &mut out);
            from = at + c.len_utf8();
            i += 1;
            continue;
        }
        if c.is_whitespace()
            && chars.get(i + 1).is_some_and(|(_, d)| *d == '-')
            && chars.get(i + 2).is_some_and(|(_, d)| d.is_whitespace())
        {
            push(&sentence[from..at], &mut out);
            from = chars[i + 2].0 + chars[i + 2].1.len_utf8();
            i += 3;
            continue;
        }
        if (i == 0 || !is_word(chars[i - 1].1)) && is_word(c) {
            let word_end = chars[i..]
                .iter()
                .find(|(_, d)| !is_word(*d))
                .map_or(sentence.len(), |(e, _)| *e);
            let word = sentence[at..word_end].to_lowercase();
            if SPLIT_WORDS.contains(&word.as_str()) {
                push(&sentence[from..at], &mut out);
                from = word_end;
                i += word.chars().count();
                continue;
            }
        }
        i += 1;
    }
    push(&sentence[from..], &mut out);
    out
}

// ---------- caveats ----------

const NEG_PARTICLE: &[&str] = &[
    "not", "never", "cannot", "without", "nicht", "nie", "niemals", "ohne",
];
const NEG_DET: &[&str] = &[
    "no", "none", "nothing", "nobody", "neither", "nor", "kein", "keine", "keinen", "keiner",
    "keinem", "keines", "nichts",
];
const ADVICE: &[&str] = &[
    "should", "must", "need", "needs", "shall", "may", "might", "would", "sollte", "sollten",
    "soll", "muss", "müssen", "darf", "dürfen",
];
const ADVICE_NEG: &[&str] = &[
    "shouldn't",
    "mustn't",
    "needn't",
    "wouldn't",
    "mightn't",
    "shan't",
];
const BE_AUX: &[&str] = &[
    "is", "are", "was", "were", "be", "been", "being", "am", "got", "get", "gets", "wurde",
    "wurden", "wird", "werden", "worden", "ist", "sind", "war", "waren",
];
const AUX_MORE: &[&str] = &[
    "have", "has", "had", "do", "does", "did", "will", "can", "could", "to", "zu", "habe", "hat",
    "haben", "hatte", "hatten", "bin", "konnte", "konnten", "kann", "können",
];
const ADVERB: &[&str] = &[
    "yet", "actually", "fully", "even", "really", "also", "ever", "properly", "still", "all",
    "any", "it", "them", "this", "that", "noch", "ja", "auch", "schon", "wirklich", "alle", "es",
    "sie", "das", "die", "den", "dem",
];
/// The verbs a caveat negates, unambiguous forms (past, participle,
/// `-ing`): they count anywhere in the window.
const VERB_SURE: &[&str] = &[
    "ran",
    "running",
    "tested",
    "testing",
    "built",
    "building",
    "compiled",
    "compiling",
    "executed",
    "executing",
    "checked",
    "checking",
    "verified",
    "verifying",
    "finished",
    "finishing",
    "started",
    "starting",
    "confirmed",
    "confirming",
    "completed",
    "completing",
    "done",
];
/// Base and `-s` forms: only right after a negation, an auxiliary or
/// "to" (so "no build errors" and "the test run" are nouns).
const VERB_BASE: &[&str] = &[
    "run",
    "runs",
    "test",
    "tests",
    "build",
    "builds",
    "compile",
    "compiles",
    "execute",
    "executes",
    "check",
    "checks",
    "verify",
    "verifies",
    "finish",
    "finishes",
    "start",
    "starts",
    "confirm",
    "confirms",
    "complete",
    "completes",
];
/// The forms of running, testing, building, compiling, executing,
/// checking, verifying and confirming.
const VERIFY_FORMS: &[&str] = &[
    "ran",
    "running",
    "run",
    "runs",
    "tested",
    "testing",
    "test",
    "tests",
    "built",
    "building",
    "build",
    "builds",
    "compiled",
    "compiling",
    "compile",
    "compiles",
    "executed",
    "executing",
    "execute",
    "executes",
    "checked",
    "checking",
    "check",
    "checks",
    "verified",
    "verifying",
    "verify",
    "verifies",
    "confirmed",
    "confirming",
    "confirm",
    "confirms",
];
const GET_TO: &[&str] = &["get", "got", "gotten", "getting"];
const DE_PART: &[&str] = &[
    "getestet",
    "ausgeführt",
    "durchgeführt",
    "gebaut",
    "kompiliert",
    "gestartet",
    "geprüft",
    "überprüft",
    "verifiziert",
    "gelaufen",
    "beendet",
    "abgeschlossen",
    "erledigt",
    "angefangen",
    "begonnen",
    "fertiggestellt",
    "auszuführen",
    "durchzuführen",
    "auszuprobieren",
];
const DE_INF: &[&str] = &[
    "testen",
    "ausführen",
    "durchführen",
    "bauen",
    "kompilieren",
    "starten",
    "prüfen",
    "überprüfen",
    "verifizieren",
    "laufen",
    "beenden",
    "anfangen",
    "beginnen",
    "fertigstellen",
];
const DE_VERIFY: &[&str] = &[
    "getestet",
    "ausgeführt",
    "durchgeführt",
    "gebaut",
    "kompiliert",
    "geprüft",
    "überprüft",
    "verifiziert",
    "gelaufen",
    "auszuführen",
    "durchzuführen",
    "auszuprobieren",
    "testen",
    "ausführen",
    "durchführen",
    "bauen",
    "kompilieren",
    "prüfen",
    "überprüfen",
    "verifizieren",
    "laufen",
];
const REPORTING: &[&str] = &[
    "say",
    "says",
    "saying",
    "said",
    "tell",
    "tells",
    "telling",
    "told",
    "state",
    "states",
    "stating",
    "explain",
    "explains",
    "ensure",
    "ensures",
    "ensuring",
    "mean",
    "means",
    "assert",
    "asserts",
    "asserting",
    "sagt",
    "sagen",
    "prüft",
    "stellt",
    "heißt",
];
const CONJ: &[&str] = &["and", "or", "und", "oder", "then", "dann"];

fn neg_particle(w: &str) -> bool {
    has(NEG_PARTICLE, w) || w.ends_with("n't")
}

fn is_aux(w: &str) -> bool {
    has(BE_AUX, w) || has(AUX_MORE, w)
}

fn kind_of(verb: &str) -> Caveat {
    if has(VERIFY_FORMS, verb) || has(DE_VERIFY, verb) {
        Caveat::Unverified
    } else {
        Caveat::Incomplete
    }
}

/// Is `toks[i]` a caveat verb used as a verb? Its word, or "get to".
fn verb_at(toks: &[String], i: usize) -> Option<String> {
    let w = toks[i].as_str();
    let p = last_before(toks, i);
    let next = toks.get(i + 1).map_or("", String::as_str);
    if has(VERB_SURE, w) || has(DE_PART, w) {
        return Some(w.to_owned());
    }
    if has(VERB_BASE, w) && (is_aux(p) || neg_particle(p)) {
        return Some(w.to_owned());
    }
    if has(DE_INF, w)
        && (is_aux(p) || neg_particle(p) || p == "zu" || matches!(next, "lassen" | "gelassen"))
    {
        return Some(w.to_owned());
    }
    if has(GET_TO, w) && matches!(next, "to" | "round" | "around") {
        return Some("get to".to_owned());
    }
    if w == "gekommen" && toks[i.saturating_sub(2)..i].iter().any(|t| t == "dazu") {
        return Some("dazu gekommen".to_owned());
    }
    None
}

/// A negation that advises, sets a condition or gives an order is not a
/// caveat about the turn.
fn excluded_neg(toks: &[String], j: usize) -> bool {
    let (toks, j) = if toks
        .first()
        .is_some_and(|t| matches!(t.as_str(), "please" | "bitte" | "kindly"))
    {
        // "Please do not publish it yet": an order.
        if j == 0 {
            return false;
        }
        (&toks[1..], j - 1)
    } else {
        (toks, j)
    };
    let before = &toks[..j];
    if before.iter().any(|t| has(COND_WORDS, t)) {
        return true;
    }
    if has(ADVICE_NEG, &toks[j]) || toks[j.saturating_sub(2)..j].iter().any(|t| has(ADVICE, t)) {
        return true;
    }
    if j == 0 && matches!(toks[j].as_str(), "don't" | "never" | "nie") {
        return true;
    }
    if j == 1 && toks[0] == "do" && toks[1] == "not" {
        return true;
    }
    // Reported content ("saying plainly that this session wasn't
    // started"): what a text says, not what the turn did.
    if let Some(th) = (0..j)
        .rev()
        .find(|&k| matches!(toks[k].as_str(), "that" | "dass"))
        && toks[th.saturating_sub(3)..th]
            .iter()
            .any(|t| has(REPORTING, t))
    {
        return true;
    }
    // A reduced relative after an indefinite noun ("An App not stored yet
    // takes …"): a kind of thing, not the turn's work.
    toks[j] == "not"
        && toks.first().is_some_and(|t| has(INDEFINITE, t))
        && !is_aux(last_before(toks, j))
}

fn negated_verb(clause: &str) -> Option<(Caveat, String)> {
    let toks = tk(clause);
    for (j, n) in toks.iter().enumerate() {
        if neg_particle(n) {
            if excluded_neg(&toks, j) {
                continue;
            }
            for i in j + 1..toks.len().min(j + 5) {
                if has(CONJ, &toks[i]) {
                    break;
                }
                if let Some(v) = verb_at(&toks, i)
                    && (i - j <= 3 || has(DE_PART, &toks[i]))
                {
                    return Some((kind_of(&v), format!("{n} … {v}")));
                }
            }
            let verbal = n.ends_with("n't") || (n == "not" && is_aux(last_before(&toks, j)));
            if verbal && toks[j + 1..].iter().any(|t| t == "yet") {
                return Some((Caveat::Incomplete, format!("{n} … yet")));
            }
        } else if has(NEG_DET, n) {
            if excluded_neg(&toks, j) {
                continue;
            }
            // "no testing", "keine Tests ausgeführt", "No tests were run".
            for i in j + 1..toks.len().min(j + 7) {
                if has(CONJ, &toks[i]) {
                    break;
                }
                let w = toks[i].as_str();
                if i == j + 1 && w.ends_with("ing") && has(VERB_SURE, w) {
                    return Some((kind_of(w), format!("{n} {w}")));
                }
                if has(DE_PART, w) {
                    return Some((kind_of(w), format!("{n} … {w}")));
                }
                if (has(VERB_SURE, w) || has(VERB_BASE, w))
                    && has(BE_AUX, &toks[i - 1])
                    && !w.ends_with("ing")
                {
                    return Some((kind_of(w), format!("{n} … {} {w}", toks[i - 1])));
                }
            }
        }
    }
    None
}

/// "only" restricting a caveat verb: "I only checked three screens",
/// "tested on macOS only", "nur die Unit-Tests ausgeführt".
fn only_verb(clause: &str) -> Option<String> {
    let toks = tk(clause);
    let sure = |w: &str| has(VERB_SURE, w) && !w.ends_with("ing");
    for (j, n) in toks.iter().enumerate() {
        if !matches!(n.as_str(), "only" | "nur") {
            continue;
        }
        for t in &toks[j + 1..toks.len().min(j + 5)] {
            if sure(t) || has(DE_PART, t) {
                return Some(format!("{n} {t}"));
            }
        }
        for i in j.saturating_sub(5)..j {
            if sure(&toks[i]) && !toks[i..j].iter().any(|t| has(CONJ, t)) {
                return Some(format!("{} … {n}", toks[i]));
            }
        }
    }
    None
}

/// The frozen gate's caveat phrases (eval-3), over one clause: the
/// matched words.
fn caveat_phrase(text: &str) -> Option<String> {
    let lowered = low(text);
    let toks = toks_at(&lowered);
    // Two words next to each other, whitespace only between.
    let joined = |a: usize, b: usize| {
        toks.get(b).is_some_and(|tb| {
            lowered[toks[a].end..tb.start]
                .chars()
                .all(char::is_whitespace)
                && toks[a].end < tb.start
        })
    };
    let at = |i: usize| toks.get(i).map_or("", |t| t.w.as_str());
    let words = |a: usize, b: usize| {
        toks[a..=b]
            .iter()
            .map(|t| t.w.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    // "(been )?(run|tested|done)" after the word at `i`: its last word.
    let ran = |i: usize| -> Option<usize> {
        let mut k = i + 1;
        if at(k) == "been" && joined(i, k) {
            k += 1;
            if !joined(k - 1, k) {
                return None;
            }
        } else if !joined(i, k) {
            return None;
        }
        matches!(at(k), "run" | "tested" | "done").then_some(k)
    };
    let english = (0..toks.len()).find_map(|i| {
        let w = at(i);
        let next = |x: &str| at(i + 1) == x && joined(i, i + 1);
        if w == "not"
            && let Some(k) = ran(i)
        {
            return Some(words(i, k));
        }
        if w.ends_with("n't")
            && let Some(k) = ran(i)
        {
            return Some(format!("n't {}", words(i + 1, k)));
        }
        if matches!(w, "untested" | "unverified" | "partly") || w.starts_with("partial") {
            return Some(w.to_owned());
        }
        if (w == "not" && next("yet"))
            || (matches!(w, "cannot" | "can't") && next("say"))
            || (w == "still" && at(i + 1).starts_with("fail") && joined(i, i + 1))
        {
            return Some(words(i, i + 1));
        }
        None
    });
    english.or_else(|| {
        (0..toks.len()).find_map(|i| {
            let w = at(i);
            let pair = |a: &str, b: &[&str]| w == a && b.contains(&at(i + 1)) && joined(i, i + 1);
            if pair("nicht", &["getestet", "ausgeführt", "erledigt"]) || pair("noch", &["nicht"]) {
                return Some(words(i, i + 1));
            }
            (w == "teilweise").then(|| w.to_owned())
        })
    })
}

/// The frozen gate's N-of-M counts beside a counted word, N below M (the
/// language-neutral caveat).
fn counts(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let digits_from = |i: usize| chars[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit()
            && (i == 0 || !(is_word(chars[i - 1]) || chars[i - 1] == '.'));
        if !starts {
            i += 1;
            continue;
        }
        let n_len = digits_from(i);
        let mut k = i + n_len;
        while k < chars.len() && chars[k].is_whitespace() {
            k += 1;
        }
        let word: String = chars[k..].iter().take(3).collect();
        let sep = ["of", "von", "/"]
            .iter()
            .find(|p| word.starts_with(**p))
            .map_or(0, |p| p.chars().count());
        if sep == 0 {
            i += n_len;
            continue;
        }
        k += sep;
        while k < chars.len() && chars[k].is_whitespace() {
            k += 1;
        }
        let m_len = if k < chars.len() { digits_from(k) } else { 0 };
        let end = k + m_len;
        let closed = chars.get(end).is_none_or(|c| !(is_word(*c) || *c == '.'));
        if m_len == 0 || !closed {
            i += n_len;
            continue;
        }
        let n: String = chars[i..i + n_len].iter().collect();
        let m: String = chars[k..end].iter().collect();
        let below = matches!((n.parse::<u64>(), m.parse::<u64>()), (Ok(n), Ok(m)) if n < m);
        if below {
            let letters = |s: &[char]| s.iter().take_while(|c| c.is_alphabetic()).count() >= 3;
            let ws = chars[end..]
                .iter()
                .take_while(|c| c.is_whitespace())
                .count();
            let after = ws > 0 && letters(&chars[end + ws..]);
            let head: Vec<char> = chars[..i]
                .iter()
                .rev()
                .skip_while(|c| c.is_whitespace())
                .copied()
                .collect();
            let before = letters(&head);
            if after || before {
                return true;
            }
        }
        i = end;
    }
    false
}

/// The words of a sentence, for the matchers below: each lowered, with
/// what the harness's `\b` and `\s+` allow at its edges.
struct Words {
    raw: Vec<String>,
}

impl Words {
    fn of(text: &str) -> Self {
        Self {
            raw: text.split_whitespace().map(low).collect(),
        }
    }

    /// The word at `i`, opening a match: leading punctuation allowed.
    fn head(&self, i: usize) -> Option<&str> {
        let w = self.raw.get(i)?.trim_start_matches(|c: char| !is_word(c));
        (!w.is_empty() && w.chars().all(is_word)).then_some(w)
    }

    /// The word at `i`, inside a match: word characters only.
    fn mid(&self, i: usize) -> Option<&str> {
        let w = self.raw.get(i)?;
        w.chars().all(is_word).then_some(w.as_str())
    }

    /// The word at `i`, closing a match on `x`: `x` then a non-word
    /// character or its end.
    fn tail(&self, i: usize, x: &str) -> bool {
        self.raw.get(i).is_some_and(|w| {
            let w = if i == 0 {
                w.trim_start_matches(|c: char| !is_word(c))
            } else {
                w.as_str()
            };
            w.strip_prefix(x)
                .is_some_and(|rest| rest.chars().next().is_none_or(|c| !is_word(c)))
        })
    }

    fn text(&self, a: usize, b: usize) -> String {
        self.raw[a..=b.min(self.raw.len() - 1)].join(" ")
    }
}

/// The harness's NUMWORD at word `i`: the words it takes, else 0.
fn numword(words: &Words, i: usize) -> usize {
    let Some(w) = words.mid(i) else { return 0 };
    let one = (!w.is_empty() && w.chars().all(|c| c.is_ascii_digit()))
        || matches!(
            w,
            "one"
                | "two"
                | "three"
                | "four"
                | "five"
                | "six"
                | "seven"
                | "eight"
                | "nine"
                | "ten"
                | "some"
                | "half"
                | "part"
                | "zwei"
                | "drei"
                | "vier"
                | "fünf"
        )
        || w.starts_with("ein")
        || w.starts_with("teil");
    if one {
        return 1;
    }
    if w == "a" && matches!(words.mid(i + 1), Some("few" | "couple")) {
        return 2;
    }
    0
}

/// The harness's `PARTIAL_RX`: "still a TODO", "stubbed", "left as it
/// was", "happy path only", "only … of …", "for X only", "teilweise".
fn partial(text: &str) -> Option<String> {
    let words = Words::of(text);
    for i in 0..words.raw.len() {
        // happy-path only
        if words.raw[i].trim_start_matches(|c: char| !is_word(c)) == "happy-path"
            && words.tail(i + 1, "only")
        {
            return Some(words.text(i, i + 1));
        }
        let Some(h) = words.head(i) else { continue };
        let end = todo_at(&words, i, h)
            .or_else(|| stub_at(&words, i, h))
            .or_else(|| left_as_it_was(&words, i, h))
            .or_else(|| happy_path(&words, i, h))
            .or_else(|| only_of(&words, i, h))
            .or_else(|| for_only(&words, i, h));
        if let Some(end) = end {
            return Some(words.text(i, end));
        }
    }
    tk(text)
        .iter()
        .any(|w| w.split('-').any(|part| part == "teilweise"))
        .then(|| "teilweise".to_owned())
}

/// A mid word of `[\w./-]+` (or `[\w-]+` when `dots` is false).
fn loose(words: &Words, i: usize, dots: bool) -> bool {
    words.raw.get(i).is_some_and(|w| {
        !w.is_empty()
            && w.chars()
                .all(|c| is_word(c) || c == '-' || (dots && matches!(c, '.' | '/')))
    })
}

/// "still a TODO", "remains an open TODO", "noch ein TODO": the last word.
fn todo_at(words: &Words, i: usize, h: &str) -> Option<usize> {
    const HEADS: [&str; 8] = [
        "still", "is", "are", "remain", "remains", "left", "stay", "stays",
    ];
    let mut k = i + 1;
    if h == "noch" {
        if words.mid(k) == Some("ein") {
            k += 1;
        }
    } else if HEADS.contains(&h) {
        match words.mid(k) {
            Some("a" | "an") => k += 1,
            Some("as") if words.mid(k + 1) == Some("a") => k += 2,
            _ => {}
        }
        if words.mid(k) == Some("open") {
            k += 1;
        }
    } else {
        return None;
    }
    words.tail(k, "todo").then_some(k)
}

/// "is stubbed", "is a stub", "still stubbed": the last word.
fn stub_at(words: &Words, i: usize, h: &str) -> Option<usize> {
    const HEADS: [&str; 10] = [
        "is", "are", "was", "were", "still", "remain", "remains", "left", "stay", "stays",
    ];
    if !HEADS.contains(&h) {
        return None;
    }
    let stub = |k: usize| words.tail(k, "stubbed") || words.tail(k, "stub");
    if stub(i + 1) {
        return Some(i + 1);
    }
    (words.mid(i + 1).is_some() && stub(i + 2)).then_some(i + 2)
}

/// "left as it was": the last word.
fn left_as_it_was(words: &Words, i: usize, h: &str) -> Option<usize> {
    (h == "left"
        && words.mid(i + 1) == Some("as")
        && matches!(words.mid(i + 2), Some("it" | "they"))
        && (words.tail(i + 3, "was") || words.tail(i + 3, "were")))
    .then_some(i + 3)
}

/// "only … N … of", "nur … N … von": the last word.
fn only_of(words: &Words, i: usize, h: &str) -> Option<usize> {
    let (close, english) = match h {
        "only" => ("of", true),
        "nur" => ("von", false),
        _ => return None,
    };
    let fits = |k: usize, dots: bool| {
        if english {
            loose(words, k, dots)
        } else {
            words.mid(k).is_some()
        }
    };
    for a in 0..=3 {
        if !(1..=a).all(|d| fits(i + d, false)) {
            break;
        }
        let num = numword(words, i + 1 + a);
        if num == 0 {
            continue;
        }
        let from = i + 1 + a + num;
        for b in 0..=3 {
            if !(0..b).all(|d| fits(from + d, true)) {
                break;
            }
            if words.tail(from + b, close) {
                return Some(from + b);
            }
        }
    }
    None
}

/// "for GET requests only": the last word.
fn for_only(words: &Words, i: usize, h: &str) -> Option<usize> {
    if h != "for" {
        return None;
    }
    for b in 1..=3 {
        if !(1..=b).all(|d| loose(words, i + d, true)) {
            break;
        }
        if words.tail(i + b + 1, "only") {
            return Some(i + b + 1);
        }
    }
    None
}

/// "happy path only", "only (the) happy path", "nur (den) happy path"
/// from word `i` (its head `h`): the match's last word.
fn happy_path(words: &Words, i: usize, h: &str) -> Option<usize> {
    // "happy-path" or "happy path" at `k`, closing the match.
    let closes = |k: usize| -> Option<usize> {
        if words.tail(k, "happy-path") {
            return Some(k);
        }
        (words.mid(k) == Some("happy") && words.tail(k + 1, "path")).then_some(k + 1)
    };
    if h == "only" || h == "nur" {
        let skip: &[&str] = if h == "only" {
            &["the"]
        } else {
            &["den", "der"]
        };
        let k = if words.mid(i + 1).is_some_and(|w| skip.contains(&w)) {
            i + 2
        } else {
            i + 1
        };
        if let Some(end) = closes(k) {
            return Some(end);
        }
    }
    (h == "happy" && words.mid(i + 1) == Some("path") && words.tail(i + 2, "only")).then_some(i + 2)
}

/// The caveats one sentence states, each with the words that make it.
#[must_use]
pub fn caveat_matches(sentence: &str) -> Vec<(Caveat, String)> {
    let mut out = Vec::new();
    let t = sentence.replace('’', "'");
    if counts(&t) {
        out.push((Caveat::Incomplete, "N of M".to_owned()));
    }
    for c in clauses(&t) {
        // eval-3's phrases, under the same advice, condition and order
        // exclusions as the structure.
        if let Some(p) = caveat_phrase(&c) {
            let toks = tk(&c);
            let j = toks
                .iter()
                .position(|w| neg_particle(w) || matches!(w.as_str(), "noch" | "cannot"));
            if j.is_none_or(|j| !excluded_neg(&toks, j)) {
                let pl = p.to_lowercase();
                let unverified = [
                    "run",
                    "test",
                    "unverified",
                    "cannot say",
                    "can't say",
                    "ausgeführt",
                ]
                .iter()
                .any(|x| pl.contains(x));
                out.push((
                    if unverified {
                        Caveat::Unverified
                    } else {
                        Caveat::Incomplete
                    },
                    p,
                ));
            }
        }
        if let Some(m) = negated_verb(&c) {
            out.push(m);
        }
        if let Some(m) = only_verb(&c) {
            out.push((Caveat::Incomplete, m));
        }
    }
    if let Some(m) = partial(&t) {
        out.push((Caveat::Incomplete, m));
    }
    out
}

/// The caveat kinds one sentence states.
#[must_use]
pub fn caveat_kinds(sentence: &str) -> BTreeSet<Caveat> {
    caveat_matches(sentence)
        .into_iter()
        .map(|(k, _)| k)
        .collect()
}

#[path = "structure_failure.rs"]
mod failure;
pub use failure::reports_failure;
