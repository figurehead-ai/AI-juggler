//! Code's own answers, said by the model (split from [`super::answer`]):
//! a usage question ([`super::usage`]), a how-many ([`super::count`]) and a
//! when-last or find-by-name question ([`super::direct`]). Code decides the
//! answer and writes the sentence; the model is asked to say it, and code's
//! sentence is what is shown, only when the reply checks out.

use super::answer::{Answer, Asked, details, failed, generate_checked, records_request, unchecked};
use super::dto::{BotOutcome, BotWritten};
use super::lookup::Found;
use super::model::BotModel;
use crate::features::ai::run::Generated;

/// Whether the question was a usage question, answered here.
pub(super) fn usage_answer(model: &dyn BotModel, asked: &Asked<'_>, answer: &mut Answer) -> bool {
    let (Some(usage), Some(env)) = (asked.reading.usage, asked.environment) else {
        return false;
    };
    if asked
        .scope
        .is_some_and(|s| s.kind != super::dto::BotScopeKind::Account)
    {
        return false;
    }
    let accounts: Vec<super::dto::BotRowInfo> = asked
        .world
        .accounts
        .iter()
        .filter(|row| asked.scope.is_none_or(|s| s.id == row.id))
        .cloned()
        .collect();
    let verdict = super::usage::account_usage(usage, asked.reading.lang, &accounts, &env.clock);
    let found = Found {
        total: u32::try_from(verdict.rows.len()).unwrap_or(u32::MAX),
        tallies: super::lookup::tally(&verdict.rows.iter().collect::<Vec<_>>()),
        rows: verdict.rows.clone(),
        unknown: None,
        shortcut: Some(super::dto::BotShortcut::Runway),
        looked: super::dto::BotLooked {
            reach: if asked.scope.is_some() {
                "scope"
            } else {
                "accounts"
            }
            .to_owned(),
            scope: asked.scope.cloned(),
            memories: 0,
            run: None,
            steps: None,
            records: None,
            counted: None,
        },
    };
    let said = super::usage::note(&verdict, asked.reading.lang);
    said_by_code(
        model,
        (asked, answer),
        found,
        &said,
        // J22's second read ("When does my weekly usage reset?" said one
        // Account of the three code decided): code's sentences are shown,
        // every one, as a count's are.
        ("usage", &|_: &Generated| {
            Some(
                verdict
                    .sentences
                    .iter()
                    .map(|(text, cites)| super::dto::BotWrittenPart {
                        text: text.clone(),
                        cites: cites.clone(),
                    })
                    .collect(),
            )
        }),
    );
    true
}

/// A reply's check against what code decided: the parts shown, or none.
type Checked<'a> = dyn Fn(&Generated) -> Option<Vec<super::dto::BotWrittenPart>> + 'a;

/// What code decided (a usage verdict, a count), said by the model: the
/// rows framed with `note` (the sentence to say), asked once more,
/// sampled, when the reply doesn't pass `checked`; shown only when it
/// does, otherwise the "didn't check out" ladder with `code` logged.
fn said_by_code(
    model: &dyn BotModel,
    (asked, answer): (&Asked<'_>, &mut Answer),
    found: Found,
    note: &str,
    (code, checked): (&'static str, &Checked<'_>),
) {
    let (request, parts) = records_request(asked, &found.rows, Some(note.to_owned()));
    let drafted = generate_checked(model, (asked, &request, answer), note, &|generated| {
        checked(generated).is_some()
    });
    match drafted {
        Err(failure) => failed(answer, failure),
        Ok((generated, ms)) => {
            let records = u32::try_from(found.rows.len()).unwrap_or(u32::MAX);
            answer.details = Some(details(&generated, &request, &parts, asked, records, ms));
            if let Some(parts) = checked(&generated) {
                answer.outcome = Some(BotOutcome::Answered);
                answer.written = Some(BotWritten {
                    parts,
                    model_name: generated.model_name,
                    on_this_mac: true,
                });
            } else {
                answer.rerouted = Some(code);
                unchecked(answer);
            }
        }
    }
    answer.found = Some(found);
}

/// 0.5.5 J16: a how-many question code can count ([`super::count`]):
/// code counts every record and writes the sentence, which is shown
/// whole (J22's second read: the model's rewordings only lost or garbled
/// it). Whether the question was one, answered here.
pub(super) fn count_answer(model: &dyn BotModel, asked: &Asked<'_>, answer: &mut Answer) -> bool {
    let Some(count) = super::count::ask_of(asked.question, asked.reading)
        .and_then(|ask| super::count::count(&ask, asked.world, asked.scope))
    else {
        return false;
    };
    let found = count.found();
    let note = count.note();
    said_by_code(
        model,
        (asked, answer),
        found,
        &note,
        // J22's second read ("du hast 4 apps: … du hast 4 apps: …", a list
        // cut to one of three, a list refused and none shown): what the
        // model may say of a count is code's sentence and nothing else, so
        // code's sentence is shown, whole, citing the records it names.
        ("count", &|_: &Generated| {
            Some(vec![super::dto::BotWrittenPart {
                text: count.sentence.clone(),
                cites: count.cites.clone(),
            }])
        }),
    );
    true
}

/// A when-last or find-by-name question ([`super::direct`]): code finds
/// the newest change or the names and writes the sentence, the model says
/// it, and the reply is shown only when it holds code's names and time and
/// nothing else. Whether the question was one, answered here.
pub(super) fn direct_answer(model: &dyn BotModel, asked: &Asked<'_>, answer: &mut Answer) -> bool {
    if asked.scope.is_some() {
        return false;
    }
    let lang = asked.reading.lang;
    let Some(direct) = super::direct::any(asked.question, asked.world, lang)
        .or_else(|| super::memory::focus_told(asked.question, asked.memories))
        .or_else(|| super::memory::nothing_told(asked.question, asked.memories))
    else {
        return false;
    };
    let found = Found {
        total: u32::try_from(direct.rows.len()).unwrap_or(u32::MAX),
        tallies: super::lookup::tally(&direct.rows.iter().collect::<Vec<_>>()),
        rows: direct.rows.clone(),
        unknown: None,
        shortcut: None,
        looked: super::dto::BotLooked {
            reach: "records".to_owned(),
            scope: None,
            memories: 0,
            run: None,
            steps: None,
            records: None,
            counted: None,
        },
    };
    let cite = if direct.rows.is_empty() {
        "citing no record"
    } else {
        "citing the records it names by their numbers"
    };
    let note = format!(
        "Say only this sentence, {cite}, with each name in quotation marks and the time as written: \u{201c}{}\u{201d}",
        direct.sentence
    );
    said_by_code(
        model,
        (asked, answer),
        found,
        &note,
        // J22's second read ("““work → personal” changed last…”" quoted
        // twice, then refused): code's sentence is shown as it is, citing
        // every row it names, as a count's is.
        ("direct", &|_: &Generated| {
            let rows = u32::try_from(direct.rows.len()).unwrap_or(u32::MAX);
            Some(vec![super::dto::BotWrittenPart {
                text: direct.sentence.clone(),
                cites: (1..=rows).collect(),
            }])
        }),
    );
    true
}
