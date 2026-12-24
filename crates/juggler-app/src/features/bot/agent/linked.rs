//! A draft's sentences linked to the records they name, a cite moved to
//! the record its words name, and a note for an Account asked with no
//! row to show (moved here from `answer.rs`, 0.5.11, the file size
//! budget).

#[allow(
    clippy::wildcard_imports,
    reason = "the answer check's own module: its types and imports"
)]
use super::*;

/// 0.5.7 (the coordinator, must 5: Apple's model wrote `refs:
/// ["unknown_ref"]` under a right answer, it was refused, and 36 s later
/// a recital shipped): a sentence's handles are the model's hints, never
/// a reason to refuse. Code links each sentence to the records it names
/// (titles, whole words, as a plain reply's are), and keeps the hints
/// that name an issued record or a facts tool that ran. A sentence with
/// no hint, or one that names nothing given, is held as a plain reply
/// is: every number and record name in it must be in what the step was
/// given, so a record not in context is still never spoken of.
pub(super) fn linked(
    sentences: Vec<(String, Vec<String>)>,
    cx: &CheckCx<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let mut out = Vec::with_capacity(sentences.len());
    for (text, hints) in sentences {
        let hints: Vec<String> = hints
            .into_iter()
            .map(|h| h.trim().to_owned())
            .filter(|h| !h.is_empty())
            .collect();
        let mut kept: Vec<String> = hints
            .iter()
            .filter(|h| cx.facts_read.iter().any(|f| f == *h) || row_handle(cx.refs, h).is_some())
            .cloned()
            .collect();
        if kept.len() < hints.len() || hints.is_empty() {
            // A handle that names nothing: held to what was given, as a
            // plain reply is (a sentence with none is held as before).
            // 0.5.9 (the coordinator's ruling: a number with no source is a
            // provable fault): a sentence with no handle is held too.
            if !cx.tiers
                && super::super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some()
            {
                return Err(Refusal::Ungrounded);
            }
            let by_name = super::super::given::attributed(std::slice::from_ref(&text), cx.refs)
                .pop()
                .map(|(_, cites)| cites)
                .unwrap_or_default();
            // A session or task named that no given record is: its facts
            // could be held to nothing, so it is never shown.
            let linked_titles: Vec<String> = by_name
                .iter()
                .filter_map(|h| cx.refs.row(h))
                .map(|r| super::super::given::lowered_words(&r.title))
                .collect();
            let said = super::super::given::lowered_words(&text);
            if !cx.tiers
                && kept.len() < hints.len()
                && cx.work_names.iter().any(|name| {
                    let name = super::super::given::lowered_words(name);
                    name.trim().chars().count() >= 3
                        && said.contains(&name)
                        && !linked_titles.iter().any(|t| t.contains(&name))
                })
            {
                return Err(Refusal::Ungrounded);
            }
            // A handle given that names nothing, and no record linked by
            // name: a state it claims is of a record the run never had.
            // Kept in front of the tiers (§2.6; `in_front`'s list).
            if kept.len() < hints.len()
                && by_name.is_empty()
                && crate::features::bot::check::words(&text)
                    .iter()
                    .any(|w| crate::features::bot::check::state_word(w).is_some())
            {
                return Err(Refusal::Ungrounded);
            }
            for handle in by_name {
                if !kept.contains(&handle) {
                    kept.push(handle);
                }
            }
        }
        out.push((text, kept));
    }
    Ok(out)
}

/// The reviewer's rows ruling (2026-12-23): the words name the record, so
/// the link follows the words. A sentence that names, in quotes, exactly
/// one record of a kind while citing another record of that kind it
/// doesn't name cites the one it names: the row shown and every check
/// after this read the named record, never the cited one (`cite_moved` in
/// Bot debug log). A quoted name that fits no record of the kind, or
/// several, drops that cite (no link). A sentence naming the cited record
/// too ("“work” is out, so use “team”") keeps its cites. `None`: nothing
/// moved.
pub(super) fn cites_follow_names(
    args: &serde_json::Value,
    cx: &CheckCx<'_>,
) -> Option<serde_json::Value> {
    let mut args = args.clone();
    let mut moved = false;
    let records: Vec<&Row> = cx.refs.rows().chain(cx.accounts.iter()).collect();
    let sentences = args.get_mut("sentences")?.as_array_mut()?;
    for sentence in sentences.iter_mut() {
        let Some(text) = sentence.get("text").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let text = text.to_owned();
        let (quoted, _) = crate::features::bot::check::split_quotes(&text);
        if quoted.is_empty() {
            continue;
        }
        let Some(cites) = sentence
            .get_mut("refs")
            .and_then(serde_json::Value::as_array_mut)
        else {
            continue;
        };
        // The reviewer's code review, point 4 ("“work” has the most left"
        // citing work and team): a cite moves only when the record named
        // isn't cited already.
        let cited_ids: Vec<String> = cites
            .iter()
            .filter_map(|c| c.as_str().and_then(|h| row_handle(cx.refs, h)))
            .filter_map(|h| cx.refs.row(&h).map(|r| r.id.clone()))
            .collect();
        let mut kept: Vec<serde_json::Value> = Vec::new();
        for cite in cites.iter() {
            let Some(handle) = cite.as_str().and_then(|h| row_handle(cx.refs, h)) else {
                kept.push(cite.clone());
                continue;
            };
            let Some(was_cited) = cx.refs.row(&handle) else {
                kept.push(cite.clone());
                continue;
            };
            let named_title = |r: &Row| {
                !r.title.trim().is_empty()
                    && quoted
                        .iter()
                        .any(|q| q.trim().eq_ignore_ascii_case(r.title.trim()))
            };
            if named_title(was_cited) {
                kept.push(cite.clone());
                continue;
            }
            let mut named: Vec<&Row> = records
                .iter()
                .copied()
                .filter(|r| r.kind == was_cited.kind && named_title(r))
                .collect();
            named.dedup_by(|a, b| a.id == b.id);
            if named.is_empty() || named.iter().any(|r| cited_ids.contains(&r.id)) {
                // Names no record of the cited kind (the cite is of
                // something else the sentence says), or the one it names
                // is cited too (a comparison): it stands.
                kept.push(cite.clone());
                continue;
            }
            moved = true;
            let to = match named.as_slice() {
                [one] => cx.refs.handle_of(
                    crate::features::ai::tools::RefKind::of_row(one.kind),
                    &one.id,
                ),
                _ => None,
            };
            crate::features::bot::debug_log::note("cite_moved", || {
                serde_json::json!({
                    "sentence": text,
                    "from": handle,
                    "from_title": was_cited.title,
                    "to": to,
                    "named": named.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
                })
            });
            if let Some(to) = to {
                kept.push(serde_json::Value::String(to));
            }
        }
        *cites = kept;
    }
    moved.then_some(args)
}

/// Row 10 of the kept-checks ruling: the question names an Account and the
/// answer speaks of another only, while the Account asked has no row this
/// turn to show: a note, never a refusal (the answer can't link it).
pub(super) fn other_account_unshown(checked: &Checked, cx: &CheckCx<'_>) -> Option<FrontNote> {
    let said: Vec<(&str, Vec<String>)> = checked
        .parts
        .iter()
        .map(|p| (p.text.as_str(), Vec::new()))
        .collect();
    let Some(super::super::room::Wrong::Other(asked)) =
        super::super::room::wrong_cited(cx.question, &said, cx.accounts)
    else {
        return None;
    };
    let sentence = checked
        .parts
        .first()
        .map(|p| p.text.clone())
        .unwrap_or_default();
    Some(FrontNote {
        sentence,
        why: format!(
            "the question names \u{201c}{asked}\u{201d}, and your answer speaks of another account: answer about \u{201c}{asked}\u{201d}, or say what you were given about it"
        ),
    })
}
