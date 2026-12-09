//! 0.5.7 (class E of the persona bank: "how much have I spent this
//! month?" was answered "I don't have spending data"): **what the user
//! pays and what their usage is worth**, by Account, project and period,
//! as code-written lines for Bot's `spend` read
//! ([`super::tools::spend`]). Read-only, from the tables Usage and the
//! Accounts screen read: each Account's plan price (its terms), and its
//! usage events priced at the providers' API list prices by the cost
//! ledger (the monthly caps' own pricing, `budget::spent`).
//!
//! The plan is what the user pays; the usage figure is an estimate, never
//! a bill, and the two are never added (must-pass 24). An Account whose
//! usage AI Juggler can't price is named as not measured.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Arc;

use crate::features::ai::tools::reads::{SpendAsk, SpendPeriod};
use crate::state::AppState;

/// The most projects a by-project reading names.
const PROJECTS_NAMED: usize = 5;

/// "$1,080.00".
fn usd(amount: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "money said to the cent; amounts are small and positive"
    )]
    let cents = (amount.max(0.0) * 100.0).round() as u64;
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${grouped}.{:02}", cents % 100)
}

fn quoted(name: &str) -> String {
    format!("\u{201c}{}\u{201d}", super::written::neutral(name))
}

/// "a", "a and b", "a, b and c" (also Bot's about lines).
pub(super) fn joined(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// The period's first moment (and its end: now, or the month's end), in
/// this computer's zone, and how Bot says it.
fn bounds(period: SpendPeriod, now_ms: i64) -> Option<(i64, i64, String)> {
    let zone = crate::features::schedule::zone::local();
    let now = jiff::Timestamp::from_millisecond(now_ms)
        .ok()?
        .to_zoned(zone.clone());
    let at = |date: jiff::civil::Date| {
        date.to_zoned(zone.clone())
            .ok()
            .map(|z| z.timestamp().as_millisecond())
    };
    let today = now.date();
    let month =
        |d: jiff::civil::Date| super::environment::month_name(d.month(), super::dto::BotLang::En);
    Some(match period {
        SpendPeriod::Today => (at(today)?, now_ms, "today".to_owned()),
        SpendPeriod::Yesterday => {
            let day = today.yesterday().ok()?;
            (at(day)?, at(today)?, "yesterday".to_owned())
        }
        SpendPeriod::ThisWeek => {
            let back = i64::from(today.weekday().to_monday_zero_offset());
            let monday = today.checked_sub(jiff::Span::new().days(back)).ok()?;
            (at(monday)?, now_ms, "this week (since Monday)".to_owned())
        }
        SpendPeriod::ThisMonth => {
            let first = today.first_of_month();
            (
                at(first)?,
                now_ms,
                format!("this month (since 1 {})", month(first)),
            )
        }
        SpendPeriod::LastMonth => {
            let first = today.first_of_month();
            let before = first.yesterday().ok()?.first_of_month();
            (
                at(before)?,
                at(first)?,
                format!("last month ({})", month(before)),
            )
        }
        SpendPeriod::All => (0, now_ms, "since AI Juggler started recording".to_owned()),
    })
}

/// What one Account cost and was worth in the period.
struct Spent {
    name: String,
    /// Its Account (subscription) or, with none, its own folder: two
    /// folders of one Account pay one plan.
    plan: String,
    fee: Option<f64>,
    /// The usage at list prices; `None`: none of it could be priced.
    usage: Option<f64>,
    /// Some of its usage has no list price (the figure is low).
    unpriced: bool,
}

/// The lines for `ask` at `now_ms`.
#[must_use]
pub fn lines(state: &Arc<AppState>, ask: &SpendAsk, now_ms: i64) -> Vec<String> {
    let Some((start, end, when)) = bounds(ask.period, now_ms) else {
        return vec!["- The period couldn't be read.".to_owned()];
    };
    // Which project each conversation belongs to, as Usage's caps fold
    // them; read only when a project is asked about.
    let projects: HashMap<(String, String), String> = if ask.project.is_some() || ask.by_project {
        crate::features::conversations::commands::list_impl(state)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|c| Some(((c.account_id, c.id), c.project_id?)))
            .collect()
    } else {
        HashMap::new()
    };
    let Ok(storage) = state.storage.lock() else {
        return vec!["- What you spent couldn't be read just now.".to_owned()];
    };
    let catalog = crate::features::pricing::pricing_catalog(&storage);
    let usage = storage.usage();
    let accounts: Vec<(String, String)> = storage
        .accounts()
        .list()
        .unwrap_or_default()
        .into_iter()
        .map(|a| (a.id.to_string(), a.label))
        .filter(|(id, _)| ask.account.as_ref().is_none_or(|only| only == id))
        .collect();
    let project_names = crate::features::projects::names(&storage);
    let mut spent = Vec::new();
    let mut by_project: HashMap<String, f64> = HashMap::new();
    let mut project_events = Vec::new();
    for (id, name) in &accounts {
        // The plan's price is its Account's (as Accounts shows it), else
        // the folder's own until it moves (D-62).
        let terms = storage.terms();
        let owner = terms.owner(id).ok().flatten();
        let fee = owner
            .as_deref()
            .and_then(|account| terms.account(account).ok().flatten())
            .and_then(|t| t.fee_usd)
            .or_else(|| terms.effective(id).ok().and_then(|t| t.fee_usd));
        let events = usage.events_between(id, start, end).unwrap_or_default();
        let in_project = |e: &juggler_core::quota::UsageEvent| {
            e.session
                .as_ref()
                .and_then(|s| projects.get(&(e.account.clone(), s.clone())))
        };
        if ask.by_project {
            for event in &events {
                if let Some(project) = in_project(event) {
                    let (one, _) =
                        juggler_core::budget::spent(std::slice::from_ref(event), &catalog);
                    *by_project.entry(project.clone()).or_default() += one.unwrap_or(0.0);
                }
            }
        }
        if let Some(only) = &ask.project {
            project_events.extend(
                events
                    .iter()
                    .filter(|e| in_project(e).is_some_and(|p| p == only))
                    .cloned(),
            );
        }
        let (priced, unpriced) = juggler_core::budget::spent(&events, &catalog);
        let measured = !events.is_empty() && priced.is_some();
        spent.push(Spent {
            name: name.clone(),
            plan: owner.unwrap_or_else(|| id.clone()),
            fee,
            usage: measured.then(|| priced.unwrap_or(0.0)),
            unpriced: unpriced && measured,
        });
    }
    drop(storage);
    let mut out = vec![format!("- Period: {when}.")];
    plan_lines(&spent, &mut out);
    usage_lines(&spent, &when, &mut out);
    if let Some(only) = &ask.project {
        let name = project_names.get(only).cloned().unwrap_or_default();
        let (priced, _) = juggler_core::budget::spent(&project_events, &catalog);
        out.push(match priced.filter(|_| !project_events.is_empty()) {
            Some(amount) => format!(
                "- Usage of project {} {when}, at list prices (an estimate): {}.",
                quoted(&name),
                usd(amount)
            ),
            None => format!(
                "- Project {}: no priced usage recorded {when}.",
                quoted(&name)
            ),
        });
    }
    if ask.by_project {
        out.push(by_project_line(by_project, &project_names, &when));
    }
    out
}

/// The usage by project, at list prices, the costliest first.
fn by_project_line(
    by_project: HashMap<String, f64>,
    project_names: &HashMap<String, String>,
    when: &str,
) -> String {
    let mut ranked: Vec<(String, f64)> = by_project
        .into_iter()
        .filter(|(_, amount)| *amount > 0.0)
        .map(|(id, amount)| (project_names.get(&id).cloned().unwrap_or_default(), amount))
        .filter(|(name, _)| !name.is_empty())
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if ranked.is_empty() {
        return format!("- By project: no priced usage tied to a project {when}.");
    }
    let named: Vec<String> = ranked
        .iter()
        .take(PROJECTS_NAMED)
        .map(|(name, amount)| format!("{} {}", quoted(name), usd(*amount)))
        .collect();
    let mut line = format!(
        "- Usage by project {when}, at list prices (an estimate): {}",
        joined(&named)
    );
    if ranked.len() > PROJECTS_NAMED {
        let _ = write!(line, ", and {} more", ranked.len() - PROJECTS_NAMED);
    }
    line.push('.');
    line
}

/// What the user pays: each plan's price a month, and their sum; the
/// Accounts with no price set named.
fn plan_lines(spent: &[Spent], out: &mut Vec<String>) {
    let mut seen = HashSet::new();
    let spent: Vec<&Spent> = spent
        .iter()
        .filter(|s| seen.insert(s.plan.as_str()))
        .collect();
    let priced: Vec<String> = spent
        .iter()
        .filter_map(|s| s.fee.map(|fee| format!("{} {}", quoted(&s.name), usd(fee))))
        .collect();
    if !priced.is_empty() {
        let total: f64 = spent.iter().filter_map(|s| s.fee).sum();
        out.push(format!(
            "- What you pay for your plans, a month: {} in all ({}).",
            usd(total),
            joined(&priced)
        ));
    }
    let unset: Vec<String> = spent
        .iter()
        .filter(|s| s.fee.is_none())
        .map(|s| quoted(&s.name))
        .collect();
    if !unset.is_empty() {
        out.push(format!(
            "- No plan price set for {} (set it on Accounts).",
            joined(&unset)
        ));
    }
}

/// What the usage is worth at list prices: an estimate, never a bill and
/// never added to the plans; what isn't measured named.
fn usage_lines(spent: &[Spent], when: &str, out: &mut Vec<String>) {
    let measured: Vec<&Spent> = spent.iter().filter(|s| s.usage.is_some()).collect();
    if !measured.is_empty() {
        let total: f64 = measured.iter().filter_map(|s| s.usage).sum();
        let each: Vec<String> = measured
            .iter()
            .map(|s| format!("{} {}", quoted(&s.name), usd(s.usage.unwrap_or(0.0))))
            .collect();
        out.push(format!(
            "- Your usage {when}, priced at the providers' API list prices (an estimate of what it would cost, not a bill, and not added to your plans): {} ({}).",
            usd(total),
            joined(&each)
        ));
    }
    let low: Vec<String> = measured
        .iter()
        .filter(|s| s.unpriced)
        .map(|s| quoted(&s.name))
        .collect();
    if !low.is_empty() {
        out.push(format!(
            "- Some usage of {} has no list price, so its estimate is low.",
            joined(&low)
        ));
    }
    let names: HashSet<&str> = measured.iter().map(|s| s.name.as_str()).collect();
    let unmeasured: Vec<String> = spent
        .iter()
        .filter(|s| !names.contains(s.name.as_str()))
        .map(|s| quoted(&s.name))
        .collect();
    if !unmeasured.is_empty() {
        out.push(format!(
            "- Not measured {when}: {} (no usage AI Juggler can price).",
            joined(&unmeasured)
        ));
    }
}

/// What the usage lines said in `given`: the usage estimate's total as
/// written (`$1,080.00`) and the plans not measured, by name. The answer
/// check holds a spend answer to them (the control run, must 24: the
/// estimate said as a bare figure, "no price" for a plan not measured).
#[must_use]
pub fn usage_said(given: &str) -> (Option<String>, Vec<String>) {
    const PRICED: &str = "not added to your plans): ";
    let total = given.find(PRICED).and_then(|at| {
        let rest = &given[at + PRICED.len()..];
        // "$1,080.00 (…" ends at the space; the cents' dot stays.
        let end = rest.find([' ', '\n']).unwrap_or(rest.len());
        let figure = rest[..end].trim_end_matches(['.', ',']);
        figure.starts_with('$').then(|| figure.to_owned())
    });
    let unmeasured = given
        .lines()
        .filter_map(|line| {
            let line = line.trim_start_matches([' ', '-']);
            line.starts_with("Not measured ").then_some(line)?;
            let names = line.split_once(": ")?.1;
            Some(
                names
                    .split('\u{201c}')
                    .skip(1)
                    .filter_map(|n| n.split_once('\u{201d}').map(|(n, _)| n.to_owned()))
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect();
    (total, unmeasured)
}

#[cfg(test)]
mod tests {
    use super::usd;

    /// Must-pass 24 (Maya): the plans first, what they cost a month in
    /// all; the usage at list prices apart, as an estimate.
    #[test]
    fn maya_hears_her_plans_then_her_usage_as_an_estimate() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let fx = crate::features::bot::personas::fixture("maya").unwrap();
        let said = super::lines(
            &fx.state,
            &crate::features::ai::tools::reads::SpendAsk::default(),
            fx.now,
        );
        assert!(
            said.iter()
                .any(|l| l.starts_with("- What you pay for your plans, a month: $220.00 in all")),
            "{said:#?}"
        );
        assert!(said.iter().any(|l| l.contains("an estimate")), "{said:#?}");
    }

    #[test]
    fn money_is_said_to_the_cent_with_thousands_marked() {
        assert_eq!(usd(1080.0), "$1,080.00");
        assert_eq!(usd(20.0), "$20.00");
        assert_eq!(usd(1234567.891), "$1,234,567.89");
        assert_eq!(usd(0.0), "$0.00");
    }
}
