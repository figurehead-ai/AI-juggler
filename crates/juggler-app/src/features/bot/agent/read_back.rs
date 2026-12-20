//! 0.5.7 (D-184, the control run): a draft held to the lines its context
//! gave, where a figure or a label is what the user relies on. "N
//! finished today" is held to the finished line's count for today (must
//! 11: "I found two finished sessions today" over "Today only one"); a
//! spend answer's usage figure is said as an estimate, and a plan not
//! measured is never "no price" (must 24). The harness is part of the
//! recipe: each send-back names the line to use.

use crate::features::bot::check::{number_word, words};

#[path = "figures.rs"]
pub(super) mod figures;
#[path = "listing.rs"]
pub(crate) mod listing;
#[path = "whose.rs"]
mod whose;
#[path = "windowed.rs"]
mod windowed;

/// What a draft says against its context's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Against {
    /// "N finished today", N the last day's count, not today's.
    FinishedToday { all: u64, today: u64 },
    /// The usage estimate said as a plain figure.
    Unlabelled { total: String },
    /// A plan not measured said to have "no price".
    NoPrice { name: String },
    /// Asked to act, an answer naming none of the actions the user does.
    NoWhere { label: String },
    /// 0.5.10 (run 8: "0 unread" over "2 unread", "12 processes left
    /// behind" over "Left behind: 6"): a figure said otherwise than the
    /// read-by-code line gives it ([`figures`]).
    Figure { said: String, line: String },
    /// 0.5.10 (run 9: "the account that changed most recently is
    /// “team-a”" where Accounts keep no time of change, "all read" over
    /// names marked unread, "3 … still open" over one): a newest or a
    /// state said otherwise than our complete listing holds ([`listing`]).
    Listed { said: String, line: String },
    /// 0.5.10 (run 10, 21 and 131: "in the “Work” branch" over "on branch
    /// “main”", a message's writer nothing given named): a branch or a
    /// writer said otherwise than our lines, or where none says one
    /// ([`whose`]).
    Stated { said: String, line: String },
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
            Self::NoWhere { label } => format!(
                "They asked you to do this, and you can't yet: say so in one clause, then where they do it, naming \u{201c}{label}\u{201d} as \u{201c}What the user can do for this\u{201d} gives it."
            ),
            Self::Figure { said, line } => format!(
                "Your answer said \u{201c}{said}\u{201d}, but the line you were given says \u{201c}{line}\u{201d}. Say that figure as the line does."
            ),
            Self::Stated { said, line } => format!(
                "Your answer said \u{201c}{said}\u{201d}, but {line}. Say only what the lines you were given hold."
            ),
            // 0.5.10 (run 12): a line that is quoted names already
            // ("“Tag the release”") is said as it is, never in doubled
            // quotes.
            Self::Listed { said, line } if line.starts_with('\u{201c}') => format!(
                "Your answer said \u{201c}{said}\u{201d}, but the list you were given says {line}. Say it as that list does."
            ),
            Self::Listed { said, line } => format!(
                "Your answer said \u{201c}{said}\u{201d}, but the list you were given says \u{201c}{line}\u{201d}. Say it as that list does."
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
    act_asked: bool,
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
    // The sentence saying the figure says what it is (the control run,
    // must 24: "You have spent $1,080.00 … including $220.00 on your
    // plans" passed on another sentence's "its estimate is low").
    if let Some(total) = total
        && sentences.clone().into_iter().any(|s| {
            let lower = s.to_lowercase();
            (s.contains(&total) || s.contains(total.trim_end_matches(".00")))
                && !lower.contains("estimat")
                && !lower.contains("not a bill")
        })
    {
        return Some(Against::Unlabelled { total });
    }
    // 0.5.10 (run 8, 165, 168, 171, 177): a figure our read-by-code lines
    // give otherwise, a provable fault on every path.
    if let Some(figure) = sentences
        .clone()
        .into_iter()
        .find_map(|s| figures::contradicted(s, given))
    {
        return Some(Against::Figure {
            said: figure.said,
            line: figure.line,
        });
    }
    // 0.5.10 (run 10, 241): a count over a window is that window's.
    if let Some(miscounted) = windowed::against(sentences.clone(), given) {
        return Some(Against::Figure {
            said: miscounted.said,
            line: miscounted.line,
        });
    }
    if let Some(stated) = whose::against(sentences.clone(), given) {
        return Some(Against::Stated {
            said: stated.said,
            line: stated.line,
        });
    }
    if let Some(listed) = sentences
        .clone()
        .into_iter()
        .find_map(|s| listing::against(s, given))
    {
        return Some(Against::Listed {
            said: listed.said,
            line: listed.line,
        });
    }
    if act_asked {
        let actions = crate::features::bot::abilities::your_actions(given);
        let plain = |text: &str| {
            text.to_lowercase()
                .replace('\u{2026}', "...")
                .trim_end_matches(['.', ':'])
                .to_owned()
        };
        let draft = plain(&sentences.clone().into_iter().collect::<Vec<_>>().join(" "));
        if let Some(first) = actions.first()
            && !actions.iter().any(|label| draft.contains(&plain(label)))
        {
            return Some(Against::NoWhere {
                label: first.clone(),
            });
        }
    }
    sentences.into_iter().find_map(|s| {
        let lower = s.to_lowercase();
        unmeasured
            .iter()
            .find(|name| {
                s.contains(name.as_str())
                    && ["no price", "no list price", "no pricing"]
                        .iter()
                        .any(|w| lower.contains(w))
            })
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
            against([wrong], FINISHED, false),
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
            assert_eq!(against([right], FINISHED, false), None, "{right}");
        }
    }

    /// The coordinator, must 38 and 39: asked to act, an answer that names
    /// none of the user's actions goes back naming one.
    #[test]
    fn an_order_answered_names_where() {
        let given = "- What the user can do for this in AI Juggler (I only read so far):\n  - \u{201c}Showing:\u{201d} above Home's feed (choose one) (the user does it, why: the question says \u{201c}hide\u{201d})\n  - leaving out \u{201c}Alder\u{201d}, it can show: project \u{201c}birch\u{201d} [r3]";
        assert_eq!(
            crate::features::bot::abilities::your_actions(given),
            ["Showing:"]
        );
        assert_eq!(
            against(["The account Alder needs a sign-in."], given, true),
            Some(Against::NoWhere {
                label: "Showing:".to_owned()
            })
        );
        assert_eq!(
            against(
                ["I can't hide it yet; choose birch in Showing above Home's feed."],
                given,
                true
            ),
            None
        );
        assert_eq!(
            against(["The account Alder needs a sign-in."], given, false),
            None
        );
    }

    const SPEND: &str = "- What you pay for your plans, a month: $220.00 in all.\n  - Your usage this month (since 1 December), priced at the providers' API list prices (an estimate of what it would cost, not a bill, and not added to your plans): $1,080.00 (\u{201c}Work Max\u{201d} $820.00 and \u{201c}Personal Max\u{201d} $260.00).\n  - Not measured this month (since 1 December): \u{201c}ChatGPT Plus\u{201d} (no usage AI Juggler can price).";

    /// Must 24: the usage said bare goes back; said as an estimate it
    /// stands; a plan not measured is never "no price".
    #[test]
    fn spend_is_held_to_its_labels() {
        assert_eq!(
            against(["Your usage for this month: $1,080.00."], SPEND, false),
            Some(Against::Unlabelled {
                total: "$1,080.00".to_owned()
            })
        );
        assert_eq!(
            against(
                [
                    "Your usage this month is an estimate of $1,080.00 at API list prices, not a bill."
                ],
                SPEND,
                false
            ),
            None
        );
        assert_eq!(
            against(
                ["Your plans cost $220.00.", "ChatGPT Plus has no price."],
                SPEND,
                false
            ),
            Some(Against::NoPrice {
                name: "ChatGPT Plus".to_owned()
            })
        );
        assert_eq!(
            against(
                ["The 'ChatGPT Plus' usage has no list price, so its estimate is low."],
                SPEND,
                false
            ),
            Some(Against::NoPrice {
                name: "ChatGPT Plus".to_owned()
            })
        );
        // The label belongs to the sentence with the figure.
        assert_eq!(
            against(
                [
                    "You have spent $1,080.00 this month, including $220.00 on your plans.",
                    "Some usage has no list price, so its estimate is low."
                ],
                SPEND,
                false
            ),
            Some(Against::Unlabelled {
                total: "$1,080.00".to_owned()
            })
        );
        let told = Against::Unlabelled {
            total: "$1,080.00".to_owned(),
        }
        .told();
        assert!(told.contains("an estimate of $1,080.00, not a bill"));
    }
}
