//! A failed draft's parts (0.5.7, no refusal box): the sentence a
//! send-back names, and the sentences of a last draft that stand.

use super::answer::{CheckCx, Checked, check, each_sentence};

/// 0.5.7 (every send-back names the exact phrase and why): the first
/// sentence of a draft that fails the check on its own, and what in it
/// fails: the act it claims, the number or name nothing given holds, or
/// that sentence's own reason.
#[must_use]
pub fn failing_part(args: &serde_json::Value, cx: &CheckCx<'_>) -> Option<(String, String)> {
    each_sentence(args).into_iter().find_map(|(text, one)| {
        let refusal = check(&one, cx).err()?;
        let what = if let Some(act) = crate::features::bot::acting::claimed_act(&text) {
            format!("\u{201c}{act}\u{201d} says you did or will do something; you only read.")
        } else {
            match super::given::ungrounded(&text, cx.given, cx.question, cx.names) {
                Some(super::given::Ungrounded::Number(n)) => {
                    format!("{n} is in nothing you were given or read.")
                }
                Some(super::given::Ungrounded::Name(name)) => {
                    format!("\u{201c}{name}\u{201d} is in nothing you were given or read.")
                }
                None => refusal.told().to_owned(),
            }
        };
        Some((text, what))
    })
}

/// 0.5.7 (no refusal box): the sentences of a failed last draft that pass
/// on their own, checked together; when together they don't, each in
/// turn is kept if the ones kept so far still pass with it (P4, must 4:
/// "You haven't made any pools." and the total went for the first
/// sentence alone). `None` when no sentence passes.
#[must_use]
pub fn passing(args: &serde_json::Value, cx: &CheckCx<'_>) -> Option<Checked> {
    // Class C ("It's hidden because it is not active yet." alone): a
    // sentence leaning on the one before it goes when that one went.
    let mut before_kept = true;
    let kept: Vec<(serde_json::Value, Checked)> = each_sentence(args)
        .into_iter()
        .filter_map(|(text, one)| {
            let ok_one = check(&one, cx)
                .ok()
                .filter(|_| before_kept || !super::mend::leans_back(&text));
            before_kept = ok_one.is_some();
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
        return Some(first);
    }
    if let Ok(checked) = check(&together(&all), cx) {
        return Some(checked);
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
    Some(best)
}
