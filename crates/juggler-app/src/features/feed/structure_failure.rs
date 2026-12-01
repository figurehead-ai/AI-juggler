//! AJ-E3708 R6b, R6c: a sentence that reports a failure, by its
//! structure (the harness's `reports_failure_v4`; see [`super`]).

use super::{
    ADVERB, AVOID_WORDS, COND_WORDS, DEFINITE, INDEFINITE, MODAL_WORDS, OUTCOME_FAIL, PAST_FAIL,
    RELATIVE_WORDS, family, has, is_neg, is_word, low, stems, tk,
};

const ZERO: &[&str] = &["0", "zero", "null"];
const RESOLVED_AFTER: &[&str] = &[
    "gone",
    "fixed",
    "resolved",
    "behoben",
    "weg",
    "verschwunden",
];
const COMPOUND_NEXT: &[&str] = &[
    "message",
    "messages",
    "handling",
    "handler",
    "handlers",
    "mapping",
    "mappings",
    "path",
    "paths",
    "case",
    "cases",
    "type",
    "types",
    "text",
    "texts",
    "page",
    "pages",
    "state",
    "states",
    "mode",
    "modes",
    "rate",
    "budget",
    "reporting",
    "reporter",
    "boundary",
    "boundaries",
    "variant",
    "variants",
    "branch",
    "branches",
    "class",
    "classes",
    "display",
    "behaviour",
    "behavior",
    "banner",
    "toast",
    "dialog",
    "screen",
    "view",
    "meldung",
    "meldungen",
    "behandlung",
];
const FIRST_PERSON: &[&str] = &["i", "we", "ich", "wir"];
const WORKV_RUN: &[&str] = &[
    "build",
    "builds",
    "compile",
    "compiles",
    "start",
    "starts",
    "run",
    "runs",
    "launch",
    "launches",
    "boot",
    "boots",
    "gebaut",
    "kompiliert",
    "gestartet",
    "gelaufen",
    "baut",
    "startet",
    "läuft",
    "lief",
];
const WORKV_OTHER: &[&str] = &[
    "work",
    "works",
    "load",
    "loads",
    "pass",
    "passes",
    "geklappt",
    "klappt",
    "klappte",
    "funktioniert",
    "funktionierte",
    "bestanden",
];
const DO_NEG: &[&str] = &[
    "doesn't", "don't", "didn't", "won't", "can't", "cannot", "couldn't",
];
const DO_AUX: &[&str] = &["does", "do", "did", "will", "can", "could"];
const CODE_EXCLUDE: &[&str] = &[
    "for",
    "handle",
    "handles",
    "handled",
    "handling",
    "map",
    "maps",
    "mapped",
    "mapping",
    "catch",
    "catches",
    "caught",
    "on",
    "about",
    "document",
    "documents",
    "documented",
    "explain",
    "explains",
    "explained",
];
/// The object of a fix or an inquiry ("Root-causes the intermittent
/// failures") describes.
const FIX_LIKE: &[&str] = &[
    "root-cause",
    "root-causes",
    "root-caused",
    "diagnose",
    "diagnoses",
    "diagnosed",
    "investigate",
    "investigates",
    "investigated",
    "debug",
    "debugs",
    "debugged",
    "explain",
    "explains",
    "explained",
    "untersucht",
    "erklärt",
];
/// A design idiom ("fails closed") is no event.
const IDIOM_NEXT: &[&str] = &[
    "closed",
    "open",
    "safe",
    "fast",
    "soft",
    "gracefully",
    "loudly",
];

fn fail_word(w: &str, next: &str) -> bool {
    if w == "timed" {
        return next == "out";
    }
    stems(OUTCOME_FAIL, w) || w == "killed" || w.starts_with("exceed")
}

/// The frozen gate's "report, not describe" exclusions at a failure
/// word's place.
fn common_excluded(toks: &[String], i: usize, past: bool, governed: bool, ci: usize) -> bool {
    let before = &toks[..i];
    let near = &toks[i.saturating_sub(3)..i];
    (governed && ci > 0 && !past)
        || near.iter().any(|t| is_neg(t))
        || (i > 0 && has(ZERO, &toks[i - 1]))
        || before.iter().any(|t| has(COND_WORDS, t))
        || near.iter().any(|t| has(MODAL_WORDS, t))
        || near.iter().any(|t| has(AVOID_WORDS, t))
        || before
            .iter()
            .any(|t| family(t) == Some("fixed") || has(FIX_LIKE, t))
        || (!past && before.iter().any(|t| has(RELATIVE_WORDS, t)))
}

/// "Bad news" or "Leider" opens the sentence.
fn bad_news_lead(s: &str) -> bool {
    let rest = low(s);
    let rest = rest.trim_start_matches(|c: char| !is_word(c));
    let boundary = |r: &str| r.chars().next().is_none_or(|c| !is_word(c));
    if let Some(r) = rest.strip_prefix("leider")
        && boundary(r)
    {
        return true;
    }
    rest.strip_prefix("bad")
        .filter(|r| r.starts_with(char::is_whitespace))
        .map(str::trim_start)
        .and_then(|r| r.strip_prefix("news"))
        .is_some_and(boundary)
}

/// A clause's characters, lowered, for the error-code scan.
struct Scan {
    lowered: String,
    chars: Vec<(usize, char)>,
}

impl Scan {
    fn of(clause: &str) -> Self {
        let lowered = low(clause);
        let chars = lowered.char_indices().collect();
        Self { lowered, chars }
    }

    fn at(&self, i: usize) -> Option<char> {
        self.chars.get(i).map(|(_, c)| *c)
    }

    fn byte(&self, i: usize) -> usize {
        self.chars.get(i).map_or(self.lowered.len(), |(b, _)| *b)
    }

    fn starts_word(&self, i: usize) -> bool {
        i == 0 || !self.at(i - 1).is_some_and(is_word)
    }

    fn word_end(&self, i: usize) -> bool {
        !self.at(i).is_some_and(is_word)
    }

    /// Spaces from `i`: how many.
    fn spaces(&self, i: usize) -> usize {
        (i..self.chars.len())
            .take_while(|&k| self.chars[k].1.is_whitespace())
            .count()
    }

    /// `-?\d+` at `i`: its length and value.
    fn digits(&self, i: usize) -> (usize, Option<i64>) {
        let neg = usize::from(self.at(i) == Some('-'));
        let n = (i + neg..self.chars.len())
            .take_while(|&k| self.chars[k].1.is_ascii_digit())
            .count();
        if n == 0 {
            return (0, None);
        }
        let s: String = self.chars[i..i + neg + n].iter().map(|(_, c)| *c).collect();
        (neg + n, s.parse().ok())
    }

    fn word_is(&self, i: usize, w: &str) -> bool {
        self.lowered
            .get(self.byte(i)..)
            .is_some_and(|r| r.starts_with(w))
    }

    /// "exit(ed) (with) code|status [:=] N" at `i`: where it ends, N.
    fn exit_code(&self, i: usize) -> Option<(usize, Option<i64>)> {
        if !self.word_is(i, "exit") || self.word_is(i, "exit-code") {
            return None;
        }
        let mut k = i + 4;
        if self.word_is(k, "ed") {
            k += 2;
        }
        let s = self.spaces(k);
        if s == 0 {
            return None;
        }
        k += s;
        if self.word_is(k, "with") && self.spaces(k + 4) > 0 {
            k += 4 + self.spaces(k + 4);
        }
        let word = ["code", "status"]
            .iter()
            .find(|w| self.word_is(k, w))
            .map(|w| w.len())?;
        k += word + self.spaces(k + word);
        if matches!(self.at(k), Some(':' | '=')) {
            k += 1;
        }
        k += self.spaces(k);
        let (n, code) = self.digits(k);
        (n > 0).then_some((k + n, code))
    }

    /// "Exit-Code N" at `i`: where it ends, N.
    fn exit_dash_code(&self, i: usize) -> Option<(usize, Option<i64>)> {
        if !self.word_is(i, "exit-code") {
            return None;
        }
        let k = i + 9;
        let s = self.spaces(k);
        let (n, code) = self.digits(k + s);
        (s > 0 && n > 0).then_some((k + s + n, code))
    }

    /// "E0" and three digits, not inside a word or a name, at `i`.
    fn rust_code(&self, i: usize) -> bool {
        self.at(i) == Some('e')
            && self.at(i + 1) == Some('0')
            && (i == 0
                || !self
                    .at(i - 1)
                    .is_some_and(|c| is_word(c) || matches!(c, '.' | '-')))
            && (i + 2..i + 5).all(|k| self.at(k).is_some_and(|c| c.is_ascii_digit()))
            && self.word_end(i + 5)
    }

    /// "ERR_" and word characters at `i`: where it ends.
    fn err_name(&self, i: usize) -> Option<usize> {
        if !self.word_is(i, "err_") {
            return None;
        }
        let n = (i + 4..self.chars.len())
            .take_while(|&k| self.chars[k].1.is_ascii_alphanumeric() || self.chars[k].1 == '_')
            .count();
        (n > 0 && self.word_end(i + 4 + n)).then_some(i + 4 + n)
    }

    /// "non-zero exit" or "nonzero exit" at `i`.
    fn non_zero_exit(&self, i: usize) -> bool {
        ["non-zero", "nonzero"].iter().any(|lead| {
            let k = i + lead.chars().count();
            let s = self.spaces(k);
            self.word_is(i, lead)
                && s > 0
                && self.word_is(k + s, "exit")
                && self.word_end(k + s + 4)
        })
    }
}

/// An error code in the clause: (where it starts, its exit code if any).
fn error_codes(clause: &str) -> Vec<(usize, Option<i64>)> {
    let scan = Scan::of(clause);
    let mut out = Vec::new();
    let mut i = 0;
    while i < scan.chars.len() {
        if scan.rust_code(i) {
            out.push((scan.byte(i), None));
            i += 5;
            continue;
        }
        if scan.starts_word(i) {
            if let Some(end) = scan.err_name(i) {
                out.push((scan.byte(i), None));
                i = end;
                continue;
            }
            if let Some((end, code)) = scan.exit_code(i).or_else(|| scan.exit_dash_code(i)) {
                out.push((scan.byte(i), code));
                i = end;
                continue;
            }
            if scan.non_zero_exit(i) {
                out.push((scan.byte(i), None));
            }
        }
        i += 1;
    }
    out
}

/// One clause, as the failure rule reads it.
struct Clause<'a> {
    toks: &'a [String],
    /// A sentence-initial condition governs what follows it.
    governed: bool,
    /// Its place in the sentence.
    ci: usize,
}

/// What a rule says of a word: a failure, the word is done with, or the
/// next rule's turn.
enum Step {
    Hit(String),
    Skip,
    Next,
}

impl Clause<'_> {
    fn excluded(&self, i: usize, past: bool) -> bool {
        common_excluded(self.toks, i, past, self.governed, self.ci)
    }

    /// Rule 1, a failure word, reported.
    fn failure_word(&self, i: usize) -> Step {
        let toks = self.toks;
        let w = toks[i].as_str();
        let next = toks.get(i + 1).map_or("", String::as_str);
        if !fail_word(w, next) {
            return Step::Next;
        }
        let past = w.ends_with("ed")
            || has(PAST_FAIL, w)
            || (w == "fehl"
                && toks
                    .iter()
                    .any(|t| matches!(t.as_str(), "schlug" | "schlugen")));
        let before = if i > 0 { toks[i - 1].as_str() } else { "" };
        let describes = has(INDEFINITE, before)
            || (!past && (has(DEFINITE, before) || has(COMPOUND_NEXT, next)))
            || (w.starts_with("fail") && has(IDIOM_NEXT, next))
            || self.excluded(i, past)
            || (!past
                && toks[i + 1..toks.len().min(i + 3)]
                    .iter()
                    .any(|t| has(COND_WORDS, t)));
        let resolved = toks.iter().enumerate().skip(i + 1).any(|(k, t)| {
            has(RESOLVED_AFTER, t)
                && !toks[(i + 1).max(k.saturating_sub(2))..k]
                    .iter()
                    .any(|x| is_neg(x))
        });
        if describes || resolved {
            Step::Skip
        } else {
            Step::Hit(format!("failure word: {w}"))
        }
    }

    /// Rule 2, a negated "works" verb: doesn't build, didn't work,
    /// klappt nicht, hat nicht geklappt, läuft nicht.
    fn negated_works(&self, i: usize) -> Step {
        const DE_BEFORE: &[&str] = &[
            "geklappt",
            "gebaut",
            "kompiliert",
            "gestartet",
            "gelaufen",
            "bestanden",
            "funktioniert",
        ];
        const DE_AFTER: &[&str] = &[
            "klappt",
            "klappte",
            "funktioniert",
            "funktionierte",
            "läuft",
            "lief",
            "baut",
            "startet",
            "kompiliert",
        ];
        let toks = self.toks;
        let w = toks[i].as_str();
        if !(has(WORKV_RUN, w) || has(WORKV_OTHER, w)) {
            return Step::Next;
        }
        if toks[..i].iter().any(|t| has(COND_WORDS, t)) || (self.governed && self.ci > 0) {
            return Step::Skip;
        }
        // "I didn't build it": a caveat, not a failure.
        if has(WORKV_RUN, w) && toks[..i].iter().any(|t| has(FIRST_PERSON, t)) {
            return Step::Skip;
        }
        let prev: Vec<&str> = toks[i.saturating_sub(3)..i]
            .iter()
            .map(String::as_str)
            .filter(|t| !has(ADVERB, t))
            .collect();
        let n = prev.len();
        let en = prev.last().is_some_and(|p| has(DO_NEG, p))
            || (n >= 2 && has(DO_AUX, prev[n - 2]) && prev[n - 1] == "not")
            || (n >= 2 && prev[n - 2..] == ["no", "longer"] && w.ends_with('s'));
        let nicht_before = toks[i.saturating_sub(4)..i].iter().any(|t| t == "nicht");
        let nicht_after = toks[i + 1..toks.len().min(i + 4)]
            .iter()
            .any(|t| t == "nicht");
        let de = (has(DE_BEFORE, w) && nicht_before) || (has(DE_AFTER, w) && nicht_after);
        let relative_s = toks[..i].iter().any(|t| has(RELATIVE_WORDS, t)) && w.ends_with('s');
        if (en || de) && !relative_s {
            Step::Hit(format!("negated: {w}"))
        } else {
            Step::Next
        }
    }

    /// Rule 3, German separable verbs: bricht … ab, stürzt … ab.
    fn separable(&self, i: usize) -> Option<String> {
        const SEPARABLE: &[&str] = &[
            "bricht",
            "brechen",
            "brach",
            "brachen",
            "stürzt",
            "stürzen",
            "stürzte",
            "stürzten",
        ];
        let toks = self.toks;
        let w = toks[i].as_str();
        if has(SEPARABLE, w)
            && let Some(k) = toks[i + 1..]
                .iter()
                .position(|t| t == "ab")
                .map(|k| k + i + 1)
        {
            let past = has(&["brach", "brachen", "stürzte", "stürzten"], w);
            if toks[i..k].iter().any(|t| is_neg(t)) || self.excluded(i, past) {
                return None;
            }
            return Some(format!("separable: {w} … ab"));
        }
        (has(&["abgebrochen", "abgestürzt"], w) && !self.excluded(i, true))
            .then(|| format!("failure word: {w}"))
    }
}

/// Rule 4, an error code or a non-zero exit code in the clause, reported.
fn code_in(clause: &str, governed: bool, ci: usize) -> Option<String> {
    let lowered = low(clause);
    error_codes(clause).into_iter().find_map(|(at, code)| {
        if code == Some(0) {
            return None;
        }
        let mut before = tk(&lowered[..at]);
        if before[before.len().saturating_sub(3)..]
            .iter()
            .any(|t| has(CODE_EXCLUDE, t))
        {
            return None;
        }
        let n = before.len();
        before.push("x".to_owned());
        (!common_excluded(&before, n, true, governed, ci)).then(|| "error code".to_owned())
    })
}

/// Why the sentence reports a failure (a short reason), or `None`: the
/// harness's `reports_failure_v4`.
#[must_use]
pub fn reports_failure(sentence: &str) -> Option<String> {
    if bad_news_lead(sentence) {
        return Some("lead".to_owned());
    }
    let mut governed = false;
    for (ci, part) in split_failure_clauses(sentence).iter().enumerate() {
        let toks = tk(part);
        if ci == 0 && toks.first().is_some_and(|t| has(COND_WORDS, t)) {
            governed = true;
        }
        let clause = Clause {
            toks: &toks,
            governed,
            ci,
        };
        for i in 0..toks.len() {
            match clause.failure_word(i) {
                Step::Hit(why) => return Some(why),
                Step::Skip => continue,
                Step::Next => {}
            }
            match clause.negated_works(i) {
                Step::Hit(why) => return Some(why),
                Step::Skip => continue,
                Step::Next => {}
            }
            if let Some(why) = clause.separable(i) {
                return Some(why);
            }
        }
        if let Some(why) = code_in(part, governed, ci) {
            return Some(why);
        }
    }
    None
}

/// The failure rule's clauses: split at `, ; : ( ) — –` and a spaced dash.
fn split_failure_clauses(sentence: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = sentence.char_indices().collect();
    let mut out = Vec::new();
    let mut from = 0;
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        if matches!(c, ',' | ';' | ':' | '(' | ')' | '—' | '–') {
            out.push(sentence[from..at].to_owned());
            from = at + c.len_utf8();
        } else if c.is_whitespace()
            && chars.get(i + 1).is_some_and(|(_, d)| *d == '-')
            && chars.get(i + 2).is_some_and(|(_, d)| d.is_whitespace())
        {
            out.push(sentence[from..at].to_owned());
            from = chars[i + 2].0 + chars[i + 2].1.len_utf8();
            i += 3;
            continue;
        }
        i += 1;
    }
    out.push(sentence[from..].to_owned());
    out
}
