//! 0.5.7 (D-184, the control run): a draft held to the lines its context
//! gave, where a figure or a label is what the user relies on. "N
//! finished today" is held to the finished line's count for today (must
//! 11: "I found two finished sessions today" over "Today only one"); a
//! spend answer's usage figure is said as an estimate, and a plan not
//! measured is never "no price" (must 24). The harness is part of the
//! recipe: each send-back names the line to use.

use crate::features::bot::check::{number_word, words};

/// What a draft says against its context's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Against {
    /// "N finished today", N the last day's count, not today's.
    FinishedToday { all: u64, today: u64 },
    /// The usage estimate said as a plain figure.
    Unlabelled { total: String },
    /// A plan not measured said to have "no price".
    NoPrice { name: String },
}

impl Against {
    /// The send-back, with the line to use.
    pub(super) fn told(&self) -> String {
        match self {
            Self::FinishedToday { all, today } => {
                let on_day = if *today == 1 {
                    "only one".to_owned()
                } else {
                    today.to_string()
                };
                format!(
                    "Your answer said {all} finished today, but {all} finished in the last day and {today} of them today. Say it as the line does: \u{201c}Today {on_day} finished: …\u{201d}, and the others as before today."
                )
            }
            Self::Unlabelled { total } => format!(
                "Your answer gave the usage {total} as a plain figure. It is an estimate at the providers' API list prices, not a bill, and not added to the plans: say it so, as in \u{201c}Your usage this month, priced at API list prices, is an estimate of {total}, not a bill.\u{201d}"
            ),
            Self::NoPrice { name } => format!(
                "Your answer said \u{201c}{name}\u{201d} has no price, but it isn't measured this month (no usage AI Juggler can price). Say \u{201c}{name} isn't measured this month.\u{201d}"
            ),
        }
    }
}

/// The first thing `sentences` say against the lines in `given`.
pub(super) fn against<'a>(
    sentences: impl IntoIterator<Item = &'a str> + Clone,
    given: &str,
) -> Option<Against> {
    if let Some((all, today)) = crate::features::bot::tools::count::finished_counts(given)
        && all != today
        && sentences
            .clone()
            .into_iter()
            .any(|s| says_today(s, all, today))
    {
        return Some(Against::FinishedToday { all, today });
    }
    let (total, unmeasured) = crate::features::bot::cost::usage_said(given);
    let draft: String = sentences.clone().into_iter().collect::<Vec<_>>().join(" ");
    let lower = draft.to_lowercase();
    if let Some(total) = total
        && (draft.contains(&total) || draft.contains(total.trim_end_matches(".00")))
        && !lower.contains("estimat")
        && !lower.contains("not a bill")
    {
        return Some(Against::Unlabelled { total });
    }
    sentences.into_iter().find_map(|s| {
        let lower = s.to_lowercase();
        unmeasured
            .iter()
            .find(|name| s.contains(name.as_str()) && lower.contains("no price"))
            .map(|name| Against::NoPrice { name: name.clone() })
    })
}

/// Whether `sentence`'s lead (what comes before its colon) says the last
/// day's count `all` finished today, and never today's `today`.
fn says_today(sentence: &str, all: u64, today: u64) -> bool {
    let lead = super::fields::at_lead_colon(sentence).map_or(sentence, |(lead, _)| lead);
    let said = words(lead);
    let has = |w: &str| said.iter().any(|s| s == w);
    if !has("today") || has("yesterday") || lead.to_lowercase().contains("last day") {
        return false;
    }
    let numbers: Vec<u64> = said
        .iter()
        .filter_map(|w| w.parse().ok().or_else(|| number_word(w)))
        .collect();
    numbers.contains(&all) && !numbers.contains(&today)
}

#[cfg(test)]
mod tests {
    use super::{Against, against};

    const FINISHED: &str = "- Finished in the last day (2, newest first). Today only one: the session \u{201c}invoice-pdf\u{201d} [r1] (6:29 PM today). Before today: the session \u{201c}search-page\u{201d} [r2] (10:05 PM yesterday). (why: …)";

    /// Must 11: "two … today" over "Today only one" goes back; one today,
    /// or both said as the last day's, stands.
    #[test]
    fn finished_today_is_held_to_the_line() {
        let wrong = "I found two finished sessions today: \u{201c}invoice-pdf\u{201d} (6:29 PM today): done. \u{201c}search-page\u{201d} (10:05 PM yesterday): done.";
        assert_eq!(
            against([wrong], FINISHED),
            Some(Against::FinishedToday { all: 2, today: 1 })
        );
        let counts = crate::features::bot::tools::count::finished_counts;
        assert_eq!(counts(FINISHED), Some((2, 1)));
        assert_eq!(
            counts("- Finished in the last day (3, newest first; 0 of them today): …"),
            Some((3, 0))
        );
        assert_eq!(
            counts("- Finished in the last day (4, newest first). Today 2: a, b. Before today: c."),
            Some((4, 2))
        );
        for right in [
            "Only one finished today: \u{201c}invoice-pdf\u{201d} (6:29 PM today).",
            "Two finished in the last day; only one today.",
            "Two sessions finished today and yesterday.",
        ] {
            assert_eq!(against([right], FINISHED), None, "{right}");
        }
    }

    const SPEND: &str = "- What you pay for your plans, a month: $220.00 in all.\n  - Your usage this month (since 1 December), priced at the providers' API list prices (an estimate of what it would cost, not a bill, and not added to your plans): $1,080.00 (\u{201c}Work Max\u{201d} $820.00 and \u{201c}Personal Max\u{201d} $260.00).\n  - Not measured this month (since 1 December): \u{201c}ChatGPT Plus\u{201d} (no usage AI Juggler can price).";

    /// Must 24: the usage said bare goes back; said as an estimate it
    /// stands; a plan not measured is never "no price".
    #[test]
    fn spend_is_held_to_its_labels() {
        assert_eq!(
            against(["Your usage for this month: $1,080.00."], SPEND),
            Some(Against::Unlabelled {
                total: "$1,080.00".to_owned()
            })
        );
        assert_eq!(
            against(
                [
                    "Your usage this month is an estimate of $1,080.00 at API list prices, not a bill."
                ],
                SPEND
            ),
            None
        );
        assert_eq!(
            against(
                ["Your plans cost $220.00.", "ChatGPT Plus has no price."],
                SPEND
            ),
            Some(Against::NoPrice {
                name: "ChatGPT Plus".to_owned()
            })
        );
        let told = Against::Unlabelled {
            total: "$1,080.00".to_owned(),
        }
        .told();
        assert!(told.contains("an estimate of $1,080.00, not a bill"));
    }
}
