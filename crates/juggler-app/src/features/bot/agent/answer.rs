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
    let (cited, parts) = cite(&sentences, cx)?;
    let rows: Vec<Row> = cited
        .iter()
        .filter_map(|h| cx.refs.row(h).cloned())
        .collect();
    let general = cited.is_empty();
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

/// Bot's plain words: no link, no markup, no echo of what the guard
/// removed.
fn plain_words(text: &str, removed: &[String]) -> bool {
    general::plain(text, removed) && !crate::features::bot::check::echoes(text, removed)
}
