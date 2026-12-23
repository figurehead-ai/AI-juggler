//! A failed draft's parts (0.5.7, no refusal box): the sentence a
//! send-back names, and (tests only since 0.5.11, D-200: no answer posts
//! a part of a draft) the sentences of a last draft that stand.

#[cfg(test)]
use super::answer::Checked;
use super::answer::{CheckCx, Refusal, check, each_sentence};

/// 0.5.7 (every send-back names the exact phrase and why): the first
/// sentence of a draft that fails the check on its own **for the same
/// refusal as the draft** (0.5.9, row 30: "thx" was told another
/// sentence's instruction, to call remember), and what in it fails: the
/// act it claims, the number or name nothing given holds, or that
/// refusal's own reason.
#[must_use]
pub fn failing_part(
    args: &serde_json::Value,
    refusal: Refusal,
    cx: &CheckCx<'_>,
) -> Option<(String, String)> {
    each_sentence(args).into_iter().find_map(|(text, one)| {
        let own = check(&one, cx).err().filter(|own| *own == refusal)?;
        let what = match (
            own,
            super::given::ungrounded(&text, cx.given, cx.question, cx.names),
        ) {
            // AJ-E3879: the act the sentence states that no call backs.
            (Refusal::Acting, _) => match super::did::of(&one) {
                Some(did) => super::did::unbacked(&did, cx.log)
                    .map_or_else(|| own.told().to_owned(), super::did::told),
                None => crate::features::bot::acting::claimed_act(&text).map_or_else(
                    || own.told().to_owned(),
                    |act| {
                        format!(
                            "\u{201c}{act}\u{201d} says you did or will do something no tool did."
                        )
                    },
                ),
            },
            // 0.5.11 (the reviewers): each of the four faults names its fact.
            (Refusal::RoomFigure, _) => match super::room::wrong_cited(
                cx.question,
                &[(text.as_str(), Vec::new())],
                cx.accounts,
            ) {
                Some(super::room::Wrong::Figure(title, n)) => {
                    super::room::figures_held(&title, cx.accounts).map_or_else(
                        || own.told().to_owned(),
                        |held| format!("{n}% is neither what is used nor what is left: {held}."),
                    )
                }
                _ => own.told().to_owned(),
            },
            (Refusal::UsageState, _) => {
                super::usage_said::against_record(
                    &[text.as_str()],
                    cx.accounts,
                    cx.env.clock.now_ms,
                    cx.lang,
                )
                    .map_or_else(|| own.told().to_owned(), |c| format!("{}.", c.truth))
            }
            (Refusal::NothingTold, _) => {
                "your memory holds 0 things the user told you".to_owned()
            }
            (Refusal::UsersActs, _) => super::answer::kept::users_act_as_own(&text, cx.given, cx.acted)
                .map_or_else(
                    || own.told().to_owned(),
                    |verb| {
                        format!(
                            "the user {verb}, as you were given it (\u{201c}you {verb} \u{2026}\u{201d}); say \u{201c}You {verb}\u{201d}"
                        )
                    },
                ),
            (Refusal::Unread | Refusal::Opens, _) => {
                super::disclaims::denial_in(&text).map_or_else(
                    || own.told().to_owned(),
                    |denied| format!("\u{201c}{denied}\u{201d} denies what you can do: {}", own.told()),
                )
            }
            (_, Some(super::given::Ungrounded::Number(n))) => {
                format!("{n} is in nothing you were given or read.")
            }
            (_, Some(super::given::Ungrounded::Name(name))) => {
                format!("\u{201c}{name}\u{201d} is in nothing you were given or read.")
            }
            (_, None) => own.told().to_owned(),
        };
        Some((text, what))
    })
}

/// 0.5.7 (no refusal box): the sentences of a failed last draft that pass
/// on their own, checked together; when together they don't, each in
/// turn is kept if the ones kept so far still pass with it (P4, must 4:
/// "You haven't made any pools." and the total went for the first
/// sentence alone). `None` when no sentence passes, or the lead doesn't.
#[cfg(test)]
#[must_use]
pub fn passing(args: &serde_json::Value, cx: &CheckCx<'_>) -> Option<Checked> {
    passing_without(args, cx, &[])
}

/// [`passing`], the sentences `without` names left out whatever this
/// check says of them (0.5.10, run 10: a claim a send-back refused).
/// 0.5.11 (D-200): no answer posts a part of a draft; the tests' measure
/// of which sentences pass alone.
#[cfg(test)]
#[must_use]
pub fn passing_without(
    args: &serde_json::Value,
    cx: &CheckCx<'_>,
    without: &[String],
) -> Option<Checked> {
    // 0.5.9 (the coordinator's ruling: never a fragment): with the
    // draft's lead sentence dropped, what is left ("You may need to check
    // them.") answers nothing; the run ends on code's own words instead.
    kept_sentences(args, cx, without).and_then(|(checked, lead)| lead.then_some(checked))
}

/// The sentences of `args` that pass on their own and together (as
/// [`passing`]), those `without` names left out, and whether its lead
/// sentence is among them (0.5.10, run 11, the coordinator's ruling: a
/// redraft repeating a refused claim keeps every sentence that checks,
/// the lead or not). `None` when no sentence passes.
#[cfg(test)]
#[must_use]
pub fn kept_sentences(
    args: &serde_json::Value,
    cx: &CheckCx<'_>,
    without: &[String],
) -> Option<(Checked, bool)> {
    // Class C ("It's hidden because it is not active yet." alone): a
    // sentence leaning on the one before it goes when that one went.
    let mut before_kept = true;
    let mut lead_kept = false;
    let kept: Vec<(serde_json::Value, Checked)> = each_sentence(args)
        .into_iter()
        .enumerate()
        .filter_map(|(at, (text, one))| {
            let ok_one = (!without.contains(&text))
                .then(|| check(&one, cx).ok())
                .flatten()
                .filter(|_| before_kept || !super::mend::leans_back(&text));
            before_kept = ok_one.is_some();
            lead_kept |= at == 0 && before_kept;
            ok_one.map(|c| (one, c))
        })
        .collect();
    let together = |ones: &[&serde_json::Value]| {
        serde_json::json!({
            "sentences": ones.iter().map(|one| one["sentences"][0].clone()).collect::<Vec<_>>(),
            "about_their_work": args["about_their_work"].as_bool().unwrap_or(false),
            "plain": args["plain"].as_bool().unwrap_or(false),
        })
    };
    let (first_one, first) = kept.first()?.clone();
    let all: Vec<&serde_json::Value> = kept.iter().map(|(one, _)| one).collect();
    if kept.len() == 1 {
        return Some((first, lead_kept));
    }
    if let Ok(checked) = check(&together(&all), cx) {
        return Some((checked, lead_kept));
    }
    let mut so_far = vec![&first_one];
    let mut best = first;
    for (one, _) in kept.iter().skip(1) {
        let mut trial = so_far.clone();
        trial.push(one);
        if let Ok(checked) = check(&together(&trial), cx) {
            so_far = trial;
            best = checked;
        }
    }
    Some((best, lead_kept))
}
