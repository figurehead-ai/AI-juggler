//! ADR-0040 §2.6: the final answer, checked by the existing guard before
//! it is shown. A sentence that cites records goes through
//! [`written::decide_parts`] over the rows its handles name, as the tools
//! returned them (or [`usage::check`] when every row it cites is one
//! `account_usage` decided on); a sentence citing none goes through the
//! general route's checks ([`general::guard`], [`general::plain`]); every
//! sentence stating a time, a memory size or a share is checked by
//! [`environment::check`] against the facts this run read. An answer
//! saying a count the `count` tool made is checked against that count
//! ([`count::check`], 0.5.5 J16). A handle the run never issued fails the
//! whole answer.

use serde::Deserialize;

use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::count;
use crate::features::bot::dto::{BotRowKind, BotWrittenPart};
use crate::features::bot::environment::{self, Also, Environment};
use crate::features::bot::general;
use crate::features::bot::usage::{self, Verdict};
use crate::features::bot::written::{self, Decided};

/// One sentence as the model gives it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SentenceArg {
    text: String,
    #[serde(default)]
    refs: Vec<String>,
}

/// `answer`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerArgs {
    sentences: Vec<SentenceArg>,
    #[serde(default)]
    about_their_work: bool,
    /// 0.5.6: a native engine's plain reply (no tool's shape): held to
    /// the step's context ([`super::given`]), its records cited by code.
    #[serde(default)]
    plain: bool,
}

/// A checked answer: its sentences with their cites (1-based into
/// `rows`), the rows cited (in first-cited order), and whether it cites
/// none (a general answer, Bot's own words).
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The sentences.
    pub parts: Vec<BotWrittenPart>,
    /// The rows they cite.
    pub rows: Vec<Row>,
    /// It cites no record.
    pub general: bool,
}

/// Why an answer wasn't shown: a code for the step row, and what the
/// model is told on its one retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not the answer's shape.
    Shape,
    /// It cites a handle this run never issued.
    UnknownRef,
    /// It speaks of the user's work and cites nothing.
    WorkWithoutRefs,
    /// It states a time, size or share the facts don't hold.
    Fact,
    /// It holds a secret.
    Secret,
    /// The records' check refused it (its code).
    Check(&'static str),
    /// 0.5.6: a plain reply said a number or a name nothing given holds.
    Ungrounded,
    /// 0.5.6: it said Bot kept or forgot something no `remember` or
    /// `forget` did (the gate: "I kept …" after a refused call).
    Unkept,
    /// 0.5.6: every sentence listed records or their fields (they show
    /// as linked rows under the lead sentence).
    Dump,
    /// 0.5.6: every sentence hedged against a tool's own result or was a
    /// disclaimer.
    Hedge,
    /// 0.5.6: it said a count of a kind the rows shown under it don't
    /// hold ("2 blocked tasks" over 3 rows).
    Miscount,
}

impl Refusal {
    /// Its code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::UnknownRef => "unknown_ref",
            Self::WorkWithoutRefs => "work_without_refs",
            Self::Fact => "fact",
            Self::Secret => "secret",
            Self::Check(code) => code,
            Self::Ungrounded => "ungrounded",
            Self::Unkept => "unkept",
            Self::Dump => "dump",
            Self::Hedge => "hedge",
            Self::Miscount => "miscount",
        }
    }

    /// What the model is told before its one retry.
    #[must_use]
    pub const fn told(self) -> &'static str {
        match self {
            Self::Shape => {
                "Your answer wasn't in the answer's shape: one to three sentences, each with its handles."
            }
            Self::UnknownRef => {
                "Your answer cited a handle no tool gave in this conversation. Cite only handles from the results."
            }
            Self::WorkWithoutRefs => {
                "Your answer spoke of the user's work without citing records. Cite the records, or read them first."
            }
            Self::Fact => {
                "Your answer stated a time, size or share the facts don't hold. Say only what the results say."
            }
            Self::Secret => "Your answer held something that looks like a secret. Leave it out.",
            Self::Check(_) => {
                "Your answer said something the cited records don't hold. Say only what the results say, citing them."
            }
            Self::Ungrounded => {
                "Your reply said a number or a record's name that nothing given here holds. Say only what the context or a tool's result holds, or call a tool to read it first."
            }
            Self::Unkept => {
                "Your answer said you kept or forgot something, but nothing was kept or forgotten. Call remember (or forget) first, or say it wasn't done."
            }
            Self::Dump => {
                "Your answer listed the records. Answer in one or two short sentences (such as: You have 5 pools.); the records show as linked rows under it."
            }
            Self::Miscount => {
                "Your answer's count doesn't match the records the result holds. Say the number the result gives, of the kind it gives."
            }
            Self::Hedge => {
                "Your answer hedged. Lead with the answer and state what the results say as fact (such as: You have 4 accounts.); never doubt a tool's result or open with a disclaimer."
            }
        }
    }
}

/// What the check reads.
pub struct CheckCx<'a> {
    /// The run's ref table.
    pub refs: &'a RefTable,
    /// The question (masked).
    pub question: &'a str,
    /// The records' names a general answer may not state.
    pub names: &'a [String],
    /// The facts of now and this computer read in this run.
    pub env: &'a Environment,
    /// What the guard removed from what the run read (the echo check).
    pub removed: &'a [String],
    /// `account_usage`'s verdict, when the run read it.
    pub usage: Option<&'a Verdict>,
    /// 0.5.5 J16: the counts the `count` tool made in this run: a number
    /// is said only as one of them holds it (the count route, `by_count`).
    pub counts: &'a [crate::features::bot::count::Count],
    /// 0.5.5 J22 §3.2: the kinds the question asks about, read by code
    /// before step 1 (empty: none named).
    pub asked: &'a [crate::features::ai::kinds::Kind],
    /// The facts tools that answered in this run (`clock_env`,
    /// `machine_status`): a sentence citing one by name cites no record,
    /// and its fact is held to what that tool read by
    /// [`environment::check`].
    pub facts_read: &'a [String],
    /// 0.5.6: everything the step was given (context and results), that
    /// a plain reply's numbers and names are held to.
    pub given: &'a str,
    /// 0.5.6: what the step was given besides now (the context and the
    /// results): a clock time or a date a plain reply quotes from it is a
    /// record's, not now's.
    pub read: &'a str,
    /// 0.5.6: a `remember` or `forget` drafted in this run, so the
    /// answer may say what was kept or forgotten.
    pub memory_drafted: bool,
    /// 0.5.6: the rows a list answer shows under its lead sentence when
    /// it names none (the latest `records` or `count` result's, or what
    /// needs the user).
    pub listed: &'a [String],
}

fn cleaned(text: &str) -> String {
    let text = text.trim();
    text.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text)
        .trim()
        .to_owned()
}

/// The handle a cited ref stands for: `rN` as it is, a chip `@N` as the
/// row the run issued for that record.
fn row_handle(refs: &RefTable, cited: &str) -> Option<String> {
    let cited = cited.trim();
    if cited.starts_with('@') {
        let chip = refs.get(cited)?;
        return refs.handle_of(chip.kind, &chip.id);
    }
    refs.row(cited).map(|_| cited.to_owned())
}

/// Each sentence's citations as record numbers, and the cited handles in
/// first-cited order. A facts tool named as a citation (`clock_env`,
/// `machine_status`, when it ran) cites no record.
fn cite(
    sentences: &[(String, Vec<String>)],
    cx: &CheckCx<'_>,
) -> Result<(Vec<String>, Vec<BotWrittenPart>), Refusal> {
    let mut cited: Vec<String> = Vec::new();
    let mut parts: Vec<BotWrittenPart> = Vec::new();
    for (text, given_refs) in sentences {
        let mut numbers = Vec::new();
        for given in given_refs
            .iter()
            .filter(|r| !r.trim().is_empty())
            .filter(|r| !cx.facts_read.iter().any(|f| f == r.trim()))
        {
            let handle = row_handle(cx.refs, given).ok_or(Refusal::UnknownRef)?;
            let at = cited.iter().position(|h| *h == handle).unwrap_or_else(|| {
                cited.push(handle.clone());
                cited.len() - 1
            });
            let n = u32::try_from(at + 1).unwrap_or(u32::MAX);
            if !numbers.contains(&n) {
                numbers.push(n);
            }
        }
        parts.push(BotWrittenPart {
            text: text.clone(),
            cites: numbers,
        });
    }
    Ok((cited, parts))
}

/// Checks `args`, the `answer` call's arguments.
///
/// # Errors
///
/// The first [`Refusal`].
#[expect(
    clippy::too_many_lines,
    reason = "the answer's checks in order, each refusing on its own"
)]
pub fn check(args: &serde_json::Value, cx: &CheckCx<'_>) -> Result<Checked, Refusal> {
    let args: AnswerArgs = serde_json::from_value(args.clone()).map_err(|_| Refusal::Shape)?;
    let mut sentences: Vec<(String, Vec<String>)> = args
        .sentences
        .into_iter()
        .map(|s| (cleaned(&s.text), s.refs))
        .filter(|(text, _)| !text.is_empty())
        .collect();
    if args.plain {
        let text: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
        let text = super::given::tidy(&text.join("\n"));
        let mut split = super::given::sentences(&text);
        split.truncate(super::given::PLAIN_MAX);
        let text = split.join(" ");
        if super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some() {
            return Err(Refusal::Ungrounded);
        }
        sentences = super::given::attributed(&split, cx.refs);
    }
    // The records a plain reply named, before a listing sentence is cut.
    let named: Vec<String> = sentences
        .iter()
        .flat_map(|(_, cites)| cites.iter().cloned())
        .collect();
    let mut sentences = tidied(sentences, cx.refs, args.plain)?;
    let most = if args.plain {
        super::given::PLAIN_MAX
    } else {
        3
    };
    if sentences.is_empty() || sentences.len() > most {
        return Err(Refusal::Shape);
    }
    let all: String = sentences
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    if juggler_core::storage::memory::SecretScan::finds_secret(
        &crate::features::ai::memory::RedactionSecrets,
        &all,
    ) {
        return Err(Refusal::Secret);
    }
    if !cx.memory_drafted && claims_memory_change(&all) {
        return Err(Refusal::Unkept);
    }
    // A remember or forget is confirmed in one clean line: what else the
    // reply said is left out.
    if cx.memory_drafted && sentences.iter().any(|(t, _)| claims_memory_change(t)) {
        sentences.retain(|(t, _)| claims_memory_change(t));
    }
    let (cited, parts) = cite(&sentences, cx)?;
    let mut rows: Vec<Row> = cited
        .iter()
        .filter_map(|h| cx.refs.row(h).cloned())
        .collect();
    if args.plain && (rows.is_empty() || !cx.listed.is_empty()) {
        // The records a list's lead rests on show as linked rows under it,
        // those it named first: the result's list, else what it named.
        let under = if cx.listed.is_empty() {
            &named
        } else {
            cx.listed
        };
        let more: Vec<Row> = under
            .iter()
            .filter_map(|h| cx.refs.row(h).cloned())
            .filter(|row| !rows.iter().any(|r| r.kind == row.kind && r.id == row.id))
            .collect();
        // "You have 2 blocked tasks." shows the blocked ones.
        let said = crate::features::bot::check::words(&all);
        let stated: Vec<Row> = more
            .iter()
            .filter(|r| {
                r.state
                    .is_some_and(|s| said.iter().any(|w| w.starts_with(state_key(s))))
            })
            .cloned()
            .collect();
        rows.extend(if stated.is_empty() { more } else { stated });
        if miscounted(&all, &rows) {
            return Err(Refusal::Miscount);
        }
        rows.truncate(LISTED_MAX);
    }
    let general = rows.is_empty();
    if args.plain {
        // 0.5.6 (north star §5): a plain reply was held to what the step
        // was given (its numbers and names, above); the route-era checks
        // (asked kinds, a sentence per record's facts) don't apply. It is
        // still Bot's plain words (no link, no markup, no echo of what the
        // guard removed) and says the facts of now as they are.
        for part in &parts {
            if !plain_words(&part.text, cx.removed) {
                return Err(Refusal::Check("general"));
            }
            if environment::states_a_fact(&part.text)
                && !environment::quotes_read(&part.text, cx.read)
                && environment::check(&part.text, cx.env, cx.question, &Also::default()).is_err()
            {
                return Err(Refusal::Fact);
            }
        }
        return Ok(Checked {
            parts,
            rows,
            general,
        });
    }
    kinds_checked(&parts, &rows, cx)?;
    // 0.5.5 J16: an answer saying a count `count` made is checked against
    // that count (its number code's, never one the model added up).
    if let Some(shown) = by_count(&parts, &rows, cx) {
        return Ok(Checked {
            parts: shown,
            rows,
            general,
        });
    }
    if general && args.about_their_work && general::speaks_of_work(&all) {
        return Err(Refusal::WorkWithoutRefs);
    }
    let also = cx.usage.map_or_else(Also::default, |v| v.also.clone());
    let mut checked: Vec<BotWrittenPart> = Vec::new();
    let grounded: Vec<BotWrittenPart> = parts
        .iter()
        .filter(|p| !p.cites.is_empty())
        .cloned()
        .collect();
    // An Account's use is said only as `account_usage` decided it (D-160):
    // an answer citing an Account passes `usage::check` or isn't shown.
    let cites_account = rows.iter().any(|r| r.kind == BotRowKind::Account);
    let shown_grounded = if grounded.is_empty() {
        Vec::new()
    } else if cites_account {
        by_usage(&grounded, &rows, cx).ok_or(Refusal::Check("usage"))?
    } else {
        match written::decide_parts(
            grounded,
            &rows,
            cx.question,
            cx.removed,
            &crate::features::bot::check::Absent::default(),
        ) {
            Decided::Shown(shown) => shown,
            Decided::Records(code) => return Err(Refusal::Check(code)),
        }
    };
    let mut grounded_iter = shown_grounded.into_iter();
    for part in parts {
        if part.cites.is_empty() {
            // A plain reply's names and numbers were held to the context
            // above; the general guard (no name, no count) is for an
            // answer that chose to cite nothing.
            if (!args.plain && general::guard(&part.text, cx.names).is_err())
                || !plain_words(&part.text, cx.removed)
            {
                return Err(Refusal::Check("general"));
            }
            checked.push(part);
        } else {
            checked.push(grounded_iter.next().ok_or(Refusal::Shape)?);
        }
    }
    for part in &checked {
        if environment::states_a_fact(&part.text)
            && environment::check(&part.text, cx.env, cx.question, &also).is_err()
        {
            return Err(Refusal::Fact);
        }
    }
    Ok(Checked {
        parts: checked,
        rows,
        general,
    })
}

/// The usage route: when every row the answer cites is an Account
/// `account_usage` decided on, [`usage::check`] over that verdict, the
/// cites moved to its numbering and back.
fn by_usage(
    parts: &[BotWrittenPart],
    rows: &[Row],
    cx: &CheckCx<'_>,
) -> Option<Vec<BotWrittenPart>> {
    let verdict = cx.usage?;
    let to_verdict: Vec<u32> = rows
        .iter()
        .map(|row| {
            (row.kind == BotRowKind::Account)
                .then(|| verdict.rows.iter().position(|v| v.id == row.id))
                .flatten()
                .and_then(|at| u32::try_from(at + 1).ok())
        })
        .collect::<Option<Vec<u32>>>()?;
    renumbered(parts, &to_verdict, |moved| {
        usage::check(moved, verdict, cx.env, cx.question).ok()
    })
}

/// A check over another numbering of the rows (`to`: each cited row's
/// number there, in the answer's order): the cites moved to it, `check`
/// run, and the shown sentences' cites moved back.
fn renumbered(
    parts: &[BotWrittenPart],
    to: &[u32],
    check: impl FnOnce(&[BotWrittenPart]) -> Option<Vec<BotWrittenPart>>,
) -> Option<Vec<BotWrittenPart>> {
    let moved: Vec<BotWrittenPart> = parts
        .iter()
        .map(|p| BotWrittenPart {
            text: p.text.clone(),
            cites: p
                .cites
                .iter()
                .filter_map(|n| to.get(usize::try_from(*n).ok()?.checked_sub(1)?).copied())
                .collect(),
        })
        .collect();
    Some(
        check(&moved)?
            .into_iter()
            .map(|p| BotWrittenPart {
                cites: p
                    .cites
                    .iter()
                    .filter_map(|v| {
                        to.iter()
                            .position(|x| x == v)
                            .and_then(|at| u32::try_from(at + 1).ok())
                    })
                    .collect(),
                text: p.text,
            })
            .collect(),
    )
}

/// 0.5.5 J16: the count route: the first count this run made that the
/// whole answer says, by [`count::check`], every row it cites one that
/// count gave (cites moved to the count's numbering and back).
fn by_count(
    parts: &[BotWrittenPart],
    rows: &[Row],
    cx: &CheckCx<'_>,
) -> Option<Vec<BotWrittenPart>> {
    cx.counts.iter().find_map(|counted| {
        let to_count: Vec<u32> = rows
            .iter()
            .map(|row| {
                counted
                    .rows
                    .iter()
                    .position(|c| c.kind == row.kind && c.id == row.id)
                    .and_then(|at| u32::try_from(at + 1).ok())
            })
            .collect::<Option<Vec<u32>>>()?;
        renumbered(parts, &to_count, |moved| {
            count::check(moved, counted, cx.question, cx.removed).ok()
        })
    })
}

/// 0.5.5 J21 (J22 §3.2): every row cited is of an asked kind or linked to
/// one, and a sentence resting on none speaks of no other kind (an
/// absence of tasks is no answer to a question about pools).
fn kinds_checked(parts: &[BotWrittenPart], rows: &[Row], cx: &CheckCx<'_>) -> Result<(), Refusal> {
    use crate::features::ai::kinds;
    if rows.iter().any(|r| !kinds::may_cite(r.kind, cx.asked)) {
        return Err(Refusal::Check("kind"));
    }
    for part in parts {
        let said = crate::features::bot::check::words(&part.text);
        let within = if part.cites.is_empty() {
            kinds::speaks_only_of(&said, cx.asked)
        } else {
            kinds::speaks_within(&said, cx.asked)
        };
        if !within {
            return Err(Refusal::Check("kind"));
        }
    }
    Ok(())
}

/// Bot's own words saying it kept or forgot something ("I kept …", "I'll
/// remember …", "I've forgotten …"): first person only, so "a forgotten
/// memory leaves the world model" says nothing was done.
fn claims_memory_change(text: &str) -> bool {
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
    let offer = lower.contains("tell me") || lower.starts_with("if ") || lower.contains(" if you");
    !offer && SAID.iter().any(|said| lower.contains(said))
}

/// Bot's plain words: no link, no markup, no echo of what the guard
/// removed.
fn plain_words(text: &str, removed: &[String]) -> bool {
    general::plain(text, removed) && !crate::features::bot::check::echoes(text, removed)
}

/// The most rows a list answer shows under its lead sentence.
const LISTED_MAX: usize = 8;

/// 0.5.6: words that hedge against a tool's own result, or open with a
/// disclaimer the answer then disproves ("Bot doesn't directly explain …"
/// before the explanation).
const HEDGES: [&str; 24] = [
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
];

/// A record's field as a record's line gives it: an answer saying one
/// is pasting the record, not answering.
const FIELDS: [&str; 5] = [
    ", project \u{201c}",
    ", app \u{201c}",
    ", branch \u{201c}",
    ", pool \u{201c}",
    "(waiting on the user)",
];

/// A record's fields a reply pasted from a record's line (", since 10:17
/// PM today, project 'api', app 'Work'") and the protocol's own words
/// (`(about_their_work: true)`), taken out: the rows under the answer
/// carry them. Only those spans are removed; the words around them stay.
fn without_fields(text: &str) -> String {
    const FIELD: [&str; 8] = [
        ", since ",
        " since ",
        ", project ",
        ", app ",
        ", branch ",
        ", pool ",
        ", in pool ",
        " in pool ",
    ];
    let mut out = text.to_owned();
    // "(about_their_work: …)" and "(waiting on the user)".
    for open in ["(about_their_work", "(waiting on the user)"] {
        while let Some(at) = out.find(open) {
            let end = out[at..].find(')').map_or(out.len(), |e| at + e + 1);
            let start = out[..at].trim_end().len();
            out.replace_range(start..end, "");
        }
    }
    // A field runs to the next comma, period or end; a quoted value is
    // whole ('…' or “…”). "since" is a field only before a time ("since
    // 10:27 PM today"), never in "since you asked".
    let quoted = |rest: &str| rest.starts_with(['\'', '\u{201c}', '"']);
    loop {
        let found = FIELD
            .iter()
            .flat_map(|f| {
                out.match_indices(f)
                    .map(|(at, _)| (at, *f))
                    .collect::<Vec<_>>()
            })
            .filter(|(at, f)| {
                let rest = &out[at + f.len()..];
                quoted(rest)
                    || (f.ends_with("since ") && rest.starts_with(|c: char| c.is_ascii_digit()))
            })
            .min_by_key(|(at, f)| (*at, std::cmp::Reverse(f.len())));
        let Some((at, field)) = found else {
            break;
        };
        let value = at + field.len();
        let rest = &out[value..];
        let end = if quoted(rest) {
            let close = rest
                .char_indices()
                .skip(1)
                .find(|(_, c)| matches!(c, '\'' | '\u{201d}' | '"'))
                .map_or(rest.len(), |(i, c)| i + c.len_utf8());
            value + close
        } else {
            value + rest.find([',', '.', ';']).unwrap_or(rest.len())
        };
        out.replace_range(at..end, "");
    }
    out.trim().to_owned()
}

/// A sentence that says there is none: "nothing", or "anything" denied
/// ("I haven't stored anything").
fn says_nothing(text: &str) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .collect();
    words.contains(&"nothing")
        || (words.contains(&"anything")
            && words
                .iter()
                .any(|w| w.ends_with("n't") || *w == "not" || *w == "no"))
}

/// The question back an unclear question gets.
const CLARIFY: &str = "can you say more?";

fn hedges(text: &str) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    HEDGES.iter().any(|h| lower.contains(h)) || disclaims_acting(&lower)
}

/// Acts Bot disclaims doing ("I cannot decide the migration path or
/// resolve the blocked tasks."): Bot only reads, so saying it can't act
/// is a disclaimer, never an answer. "I can't find …" is an answer.
const ACTS: [&str; 13] = [
    "decide", "resolve", "fix", "change", "run", "act", "approve", "unblock", "do", "make",
    "answer", "address", "handle",
];

fn disclaims_acting(lower: &str) -> bool {
    [
        "i cannot ",
        "i can't ",
        "i can not ",
        "i am unable to ",
        "i'm unable to ",
    ]
    .iter()
    .find_map(|opener| lower.trim_start().strip_prefix(opener))
    .and_then(|rest| rest.split_whitespace().next())
    .is_some_and(|verb| ACTS.contains(&verb))
}

/// A lead-in that announces what follows ("I have the following
/// information: …"):
/// the words after it are the answer.
fn without_lead_in(text: &str) -> String {
    let Some((lead, rest)) = text.split_once(':') else {
        return text.to_owned();
    };
    let lead = lead.trim().to_lowercase();
    let rest = rest.trim();
    if !lead.contains("the following") || lead.split_whitespace().count() > 6 || rest.is_empty() {
        return text.to_owned();
    }
    let mut chars = rest.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// A sentence listing records: a record's field, three records named, or
/// two after a colon ("You have 2 sessions: api and web.").
fn lists(text: &str, refs: &RefTable) -> bool {
    let named = |part: &str| {
        super::given::attributed(&[part.to_owned()], refs)
            .first()
            .map_or(0, |(_, named)| named.len())
    };
    FIELDS.iter().any(|f| text.contains(f))
        || named(text) >= 3
        || text
            .split_once(':')
            .is_some_and(|(_, after)| named(after) >= 2)
}

/// 0.5.6 (the gate's words): the answer as a colleague says it. A hedge
/// or a disclaimer is left out; a sentence listing records keeps only its
/// lead ("You have 4 accounts: …" says "You have 4 accounts.") and the
/// records show as linked rows. Nothing left refuses.
fn tidied(
    sentences: Vec<(String, Vec<String>)>,
    refs: &RefTable,
    plain: bool,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let (mut hedged, mut dumped, mut said_nothing) = (false, false, false);
    let mut kept = Vec::new();
    for (text, cites) in sentences {
        let text = without_lead_in(&without_fields(&text));
        if text.is_empty() {
            continue;
        }
        // "Nothing" said once is the answer; again, a recited zero (the
        // gate: "I have nothing in my memory yet. … Long term, I have
        // nothing to remember.").
        let nothing = says_nothing(&text);
        if nothing && std::mem::replace(&mut said_nothing, true) {
            continue;
        }
        if hedges(&text) {
            hedged = true;
        } else if lists(&text, refs) {
            dumped = true;
            let lead = text.split_once(':').map(|(lead, _)| lead.trim());
            if let Some(lead) =
                lead.filter(|l| l.split_whitespace().count() >= 3 && !lists(l, refs))
            {
                // A plain lead's rows are the list's, shown under it.
                kept.push((
                    yours(format!("{lead}.")),
                    if plain { Vec::new() } else { cites },
                ));
            }
        } else {
            // A question back to the user ends the answer (the gate: "…can
            // you say more? The phrase doesn't match any data I know.").
            let asks_back = text.to_lowercase().ends_with(CLARIFY);
            kept.push((yours(text), cites));
            if asks_back {
                break;
            }
        }
    }
    if kept.is_empty() && dumped {
        return Err(Refusal::Dump);
    }
    if kept.is_empty() && hedged {
        return Err(Refusal::Hedge);
    }
    Ok(kept)
}

/// The stem of a state's word as an answer says it ("block" in "blocked",
/// "ask" in "asking").
const fn state_key(state: crate::features::bot::dto::BotState) -> &'static str {
    use crate::features::bot::dto::BotState;
    match state {
        BotState::AsksYou => "ask",
        BotState::Stuck => "stuck",
        BotState::Limit => "limit",
        BotState::Failed => "fail",
        BotState::Blocked => "block",
        BotState::InReview => "review",
        BotState::Working => "working",
        BotState::Idle => "idle",
        BotState::Finished => "finish",
        BotState::Ended => "ended",
        BotState::Done => "done",
        BotState::Ready => "ready",
        BotState::Todo => "todo",
        BotState::Cancelled => "cancel",
    }
}

/// The two narrow normalisers (the coordinator's ruling: never touching
/// other wording). The user's records are theirs: a small model's "I have
/// 5 pools" is said "You have 5 pools" (only "I have" and a number of a
/// record kind). A reply opening "I know it's …" or "I know the time is
/// …" drops "I know".
fn yours(text: String) -> String {
    if let Some(rest) = text.strip_prefix("I have ") {
        let mut words = rest.split_whitespace();
        let counted = words.next().is_some_and(|n| n.parse::<u32>().is_ok());
        let kind = words
            .take(2)
            .any(|w| kind_of_noun(&w.to_lowercase()).is_some());
        if counted && kind {
            return format!("You have {rest}");
        }
    }
    for opener in ["I know it's ", "I know it is ", "I know the time is "] {
        if let Some(rest) = text.strip_prefix(opener) {
            let said = opener.strip_prefix("I know ").unwrap_or(opener);
            let mut said = said.to_owned();
            if let Some(first) = said.get(..1) {
                said.replace_range(..1, &first.to_uppercase());
            }
            return format!("{said}{rest}");
        }
    }
    text
}

/// A record kind's noun ("tasks", "session").
fn kind_of_noun(word: &str) -> Option<BotRowKind> {
    let word = word.trim_end_matches(|c: char| !c.is_alphanumeric());
    Some(match word {
        "session" | "sessions" => BotRowKind::Session,
        "task" | "tasks" => BotRowKind::Task,
        "account" | "accounts" => BotRowKind::Account,
        "pool" | "pools" => BotRowKind::Pool,
        "app" | "apps" => BotRowKind::App,
        "project" | "projects" => BotRowKind::Project,
        _ => return None,
    })
}

/// 0.5.6 (the coordinator's checker bug): a number said of a record kind
/// ("2 blocked tasks", "You have 5 pools") against the rows shown of that
/// kind (those in a state the sentence names, when any): a mismatch is
/// sent back as a step. A list the result cut short isn't counted here.
fn miscounted(text: &str, rows: &[Row]) -> bool {
    let words = crate::features::bot::check::words(text);
    for (at, word) in words.iter().enumerate() {
        let Ok(said) = word.parse::<usize>() else {
            continue;
        };
        let Some(kind) = words
            .iter()
            .skip(at + 1)
            .take(2)
            .find_map(|w| kind_of_noun(w))
        else {
            continue;
        };
        let of_kind: Vec<&Row> = rows.iter().filter(|r| r.kind == kind).collect();
        if of_kind.is_empty() || of_kind.len() >= LISTED_MAX {
            continue;
        }
        let stated = of_kind
            .iter()
            .filter(|r| {
                r.state
                    .is_some_and(|s| words.iter().any(|w| w.starts_with(state_key(s))))
            })
            .count();
        let held = if stated == 0 { of_kind.len() } else { stated };
        if said != held {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record's pasted fields and the protocol's words are taken out;
    /// the sentence around them stays.
    #[test]
    fn pasted_fields_are_taken_out_and_the_words_kept() {
        assert_eq!(
            without_fields(
                "The session 'api' is asking whether to run it on staging, since 10:17 PM today, project 'api', app 'Work'."
            ),
            "The session 'api' is asking whether to run it on staging."
        );
        assert_eq!(
            without_fields("The task 'Write the notes' is also blocked (about_their_work: true)."),
            "The task 'Write the notes' is also blocked."
        );
        assert_eq!(
            without_fields("The api session asks you (waiting on the user)."),
            "The api session asks you."
        );
        // A plain comma clause is no field.
        assert_eq!(
            without_fields("You have 2 sessions, and one asks you."),
            "You have 2 sessions, and one asks you."
        );
        // Run 17: a time and a pool pasted without a leading comma.
        assert_eq!(
            without_fields(
                "The task to sign the build is blocked since 10:26 PM today, in pool 'Release'."
            ),
            "The task to sign the build is blocked."
        );
        // "since" before words is no field.
        assert_eq!(
            without_fields("It is quiet since you asked."),
            "It is quiet since you asked."
        );
    }

    /// The narrow normalisers touch only what they name.
    #[test]
    fn only_a_record_count_and_an_i_know_opener_are_normalised() {
        assert_eq!(yours("I have 5 pools.".to_owned()), "You have 5 pools.");
        assert_eq!(
            yours("I have 2 open sessions.".to_owned()),
            "You have 2 open sessions."
        );
        // Not a record kind, not a number: as said.
        assert_eq!(
            yours("I have 2 things to say.".to_owned()),
            "I have 2 things to say."
        );
        assert_eq!(yours("I have no idea.".to_owned()), "I have no idea.");
        assert_eq!(yours("I know it's 9:38 PM.".to_owned()), "It's 9:38 PM.");
        assert_eq!(
            yours("I know the time is 9:53 PM on Saturday.".to_owned()),
            "The time is 9:53 PM on Saturday."
        );
        assert_eq!(
            yours("I know what you mean.".to_owned()),
            "I know what you mean."
        );
    }

    /// A count of a kind is held to the rows shown of that kind.
    #[test]
    fn a_count_the_rows_dont_hold_is_sent_back() {
        use crate::features::bot::dto::BotState;
        let task = |title: &str, state: BotState| Row {
            state: Some(state),
            ..empty_row(BotRowKind::Task, title.to_owned(), title.to_owned())
        };
        let rows = vec![
            task("notes", BotState::Blocked),
            task("sign", BotState::Blocked),
            task("tag", BotState::Ready),
        ];
        assert!(!miscounted("2 tasks are blocked.", &rows));
        assert!(!miscounted("You have 3 tasks.", &rows));
        assert!(miscounted("You have 2 tasks.", &rows));
        assert!(miscounted("4 tasks are blocked.", &rows));
        // No kind named, or a kind none of the rows are: not counted.
        assert!(!miscounted("I remember 2 things.", &rows));
        assert!(!miscounted("You have 5 pools.", &rows));
    }
    use crate::features::bot::world::empty_row;

    fn named(refs: &mut RefTable, titles: &[&str]) {
        for title in titles {
            refs.issue(&empty_row(
                BotRowKind::Account,
                (*title).to_owned(),
                (*title).to_owned(),
            ));
        }
    }

    fn said(texts: &[&str]) -> Vec<(String, Vec<String>)> {
        texts
            .iter()
            .map(|t| ((*t).to_owned(), Vec::new()))
            .collect()
    }

    /// 0.5.6 (run 24): an announcing lead-in and a disclaimer of acting
    /// are left out; "I can't find …" stays an answer.
    #[test]
    fn a_lead_in_and_a_disclaimer_of_acting_are_left_out() {
        let refs = RefTable::default();
        assert_eq!(
            tidied(
                said(&[
                    "I have the following: The api session asks whether to run it on staging.",
                    "I cannot decide the migration path or resolve the blocked tasks.",
                ]),
                &refs,
                true
            )
            .unwrap(),
            said(&["The api session asks whether to run it on staging."])
        );
        assert!(!hedges("I can't find a session named billing."));
        // Run 25's words.
        assert_eq!(
            tidied(
                said(&[
                    "I have the following information: The API session is asking whether to migrate the users table.",
                    "Two tasks are blocked.",
                    "I cannot answer the migration question or resolve the blocked tasks directly.",
                    "You may need to address these separately.",
                ]),
                &refs,
                true
            )
            .unwrap(),
            said(&[
                "The API session is asking whether to migrate the users table.",
                "Two tasks are blocked.",
            ])
        );
    }

    /// 0.5.6 (run 26): an offer to remember is no claim of having kept
    /// anything; "I'll remember that you …" still is.
    #[test]
    fn an_offer_to_remember_is_no_claim() {
        assert!(!claims_memory_change(
            "Tell me something to keep in mind and I'll remember it."
        ));
        assert!(!claims_memory_change("If you tell me, I'll remember it."));
        assert!(claims_memory_change(
            "Got it, I'll remember that you like short answers."
        ));
    }

    /// 0.5.6 (run 20): "nothing" is said once; a second sentence of
    /// nothing is left out.
    #[test]
    fn nothing_is_said_once() {
        let refs = RefTable::default();
        assert_eq!(
            tidied(
                said(&[
                    "I have nothing in my memory yet.",
                    "I only keep this conversation short term.",
                    "Long term, I have nothing to remember.",
                ]),
                &refs,
                true
            )
            .unwrap(),
            said(&[
                "I have nothing in my memory yet.",
                "I only keep this conversation short term.",
            ])
        );
        // Run 22: the zero said again in other words.
        assert_eq!(
            tidied(
                said(&[
                    "I have nothing in my memory yet, only this conversation.",
                    "Long term, I haven't stored anything.",
                    "Tell me something to remember, and I will.",
                ]),
                &refs,
                true
            )
            .unwrap(),
            said(&[
                "I have nothing in my memory yet, only this conversation.",
                "Tell me something to remember, and I will.",
            ])
        );
        // A question with "anything" is no zero.
        assert!(!says_nothing("Is there anything else?"));
    }

    /// 0.5.6 (runs 17, 18): a question back to the user ends the answer;
    /// nothing after it is said.
    #[test]
    fn a_question_back_ends_the_answer() {
        let refs = RefTable::default();
        assert_eq!(
            tidied(
                said(&[
                    "I'm not sure what you mean \u{2014} can you say more?",
                    "The phrase doesn't match any data I know.",
                ]),
                &refs,
                true
            )
            .unwrap(),
            said(&["I'm not sure what you mean \u{2014} can you say more?"])
        );
    }

    /// 0.5.6 (the gate's words): a hedge or an opening disclaimer is left
    /// out; an answer of nothing else is refused.
    #[test]
    fn a_hedge_is_left_out_and_an_answer_of_only_hedges_refused() {
        let refs = RefTable::default();
        let kept = tidied(
            said(&[
                "Bot doesn't directly explain how reports are built.",
                "I post a report at 9:00 AM and 6:00 PM every day.",
            ]),
            &refs,
            true,
        )
        .unwrap();
        assert_eq!(
            kept,
            said(&["I post a report at 9:00 AM and 6:00 PM every day."])
        );
        assert_eq!(
            tidied(
                said(&["The records show 4 accounts, but the data doesn't confirm it."]),
                &refs,
                true
            ),
            Err(Refusal::Hedge)
        );
    }

    /// A sentence listing records keeps its lead; the records show as
    /// linked rows. A list with no lead is refused.
    #[test]
    fn a_listing_keeps_its_lead_and_a_bare_list_is_refused() {
        let mut refs = RefTable::default();
        named(&mut refs, &["work", "home", "lab", "spare"]);
        assert_eq!(
            tidied(
                said(&["You have 4 accounts: work, home, lab and spare."]),
                &refs,
                true
            )
            .unwrap(),
            said(&["You have 4 accounts."])
        );
        assert_eq!(
            tidied(said(&["work, home and lab."]), &refs, true),
            Err(Refusal::Dump)
        );
        assert_eq!(
            tidied(
                said(&[
                    "The api session, project \u{201c}shop\u{201d}, app \u{201c}Claude\u{201d}."
                ]),
                &refs,
                true
            )
            .unwrap(),
            // The pasted fields are taken out, the words kept.
            said(&["The api session."])
        );
        // Two named is an answer, not a list.
        assert_eq!(
            tidied(said(&["work and home are low."]), &refs, true).unwrap(),
            said(&["work and home are low."])
        );
    }
}
