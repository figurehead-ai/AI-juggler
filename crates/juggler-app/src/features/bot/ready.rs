//! 0.5.7 answer-ready facts (the coordinator's control run: where the
//! prompt held the facts, a strong model answered well): smart context
//! sections whose lines answer their questions without a read. Each is
//! ranked like every section ([`super::seed::seeded_by`]: its own
//! description against the whole question), never by a word list.
//! - **Accounts' room:** each Account's share used and when it resets, the
//!   most room first ([`super::usage::room`]), kept as the run's usage
//!   verdict so the answer's check reads it back (D-160).
//! - **This Mac's load:** CPU, memory and its pressure, heat, and the
//!   processes using the most, from AI Juggler's own monitor.
//! - **What shipped** (the final-tip bank, must 25: "what shipped today"
//!   read tasks and pools and said "Nothing else shipped today" beside a
//!   merged pull request): Home's pull requests, newest first, each with
//!   its state and when, described in the user's words for it.

use super::environment::MachineStatus;
use super::seed::Section;
use super::usage::Verdict;

/// Accounts' room, as a smart context section.
pub const ACCOUNTS: Section = Section {
    key: "accounts_room",
    label: "Accounts' room: how much each account or subscription has left or used, when its limit resets, which has room, usage",
    screens: &["Accounts"],
};

/// This Mac's load, as a smart context section.
pub const MAC: Section = Section {
    key: "mac_load",
    label: "This computer's load: how busy or slow it is, CPU, memory and heat, fans, a hot computer",
    // "This computer": the screen the platform names after its computer
    // noun ("This Mac"), as `seed` matches it.
    screens: &["This computer", "Processes"],
};

/// What shipped, as a smart context section.
pub const SHIPPED: Section = Section {
    key: "shipped",
    // 0.5.10 (run 8, cases 158 and 161: "How many commits did agents make
    // this week?" and "What did agents ship this week?" didn't bring it).
    label: "What shipped: pull requests merged, landed or released, commits made, what went out or got done today, this week or lately, and which are still open",
    screens: &["Home"],
};

/// What the user pays and spends, as a smart context section (P7, must
/// 24 and 34: "how much have I spent this month?" and "what did that
/// cost?" read usage, and the plan total never reached the prompt).
pub const SPEND: Section = Section {
    key: "spend",
    // 0.5.11 (the gate, must 35: "Give me last month's per-client
    // numbers for invoicing" brought nothing, and Bot said it had no such
    // figures): invoicing, a client's numbers and last month are its words too.
    label: "What you pay and spend: plan prices a month, money spent, the cost, the bill, numbers for invoicing each client, this month and last month, usage worth at list prices",
    screens: &[],
};

/// 0.5.8 (the gate: "What's on the Floor right now?", "What is there to
/// clean up?", "How much space do my backups take?" and "How many unread
/// notifications?" were answered with the pool list or "I couldn't find
/// anything": nothing held AI Juggler's own state): each screen's status,
/// read by code from its own source (`bot::status`), as a section.
/// 0.5.10 (AJ-E3872 req. 2): this and the five below are the sections of
/// AI Juggler's feature nodes (`bot::feature_nodes`), which read their
/// settings and status now.
pub const FLOOR: Section = Section {
    key: "status_floor",
    // 0.5.8: "which sessions are on it" seeded it on "how many sessions
    // do I have"; the Floor's own name brings its questions in.
    label: "The Floor: what the Floor window shows, who on it is waiting on you",
    screens: &["Floor"],
};

/// What there is to clean up, as a section.
pub const CLEANUP: Section = Section {
    key: "status_cleanup",
    label: "What to clean up: processes left behind or that didn't stop, ports still held, whether automatic clean-up is on, space to free",
    screens: &["Processes"],
};

/// The notification centre and the alerts, as one section (two sections
/// as near in meaning as these cancel each other's margin).
pub const NOTIFICATION_CENTRE: Section = Section {
    key: "status_notification_centre",
    // 0.5.8 (the gate on ac55ea2ad): "an account almost out of room" seeded
    // it on "How many accounts are there?", and the reply read out the
    // room instead of the count; a kind's name belongs to that kind.
    label: "Notifications and alerts: the notices that came in, how many are unread, the latest, alerts and warnings that need you",
    screens: &[],
};

/// Move backups, as a section.
pub const BACKUPS: Section = Section {
    key: "status_backups",
    label: "Backups kept from moves: how many, the space they take on disk, which are older than a day",
    screens: &[],
};

/// AI settings, as a section.
pub const AI_SETTINGS: Section = Section {
    key: "settings_ai",
    label: "AI settings: which AI jobs are on or off, the model that writes summaries, reviews, reports and Bot's answers, the models AI Juggler uses",
    screens: &["Settings"],
};

/// Notification settings, as a section.
pub const NOTIFY_SETTINGS: Section = Section {
    key: "settings_notifications",
    label: "Notification settings: which notifications are on, quiet hours, batching, whether last messages are shown",
    screens: &[],
};

/// The answer-ready sections.
pub const SECTIONS: [Section; 10] = [
    ACCOUNTS,
    MAC,
    SHIPPED,
    SPEND,
    FLOOR,
    CLEANUP,
    NOTIFICATION_CENTRE,
    BACKUPS,
    AI_SETTINGS,
    NOTIFY_SETTINGS,
];

/// The spend lines a smart context's spend section holds at most.
pub const SPEND_MAX: usize = 8;

/// The spend section's line: what the spend read says (code's own
/// lines: plan prices, then usage at list prices, labelled an estimate),
/// and why it came in; `None` when it says nothing.
#[must_use]
pub fn spend_line(facts: &[String], why: &str) -> Option<String> {
    spend_lines(facts, "What you pay and spend this month", why)
}

/// [`spend_line`] for last month, whole (0.5.11).
#[must_use]
pub fn spend_line_last_month(facts: &[String], why: &str) -> Option<String> {
    spend_lines(facts, "What you paid and spent last month", why)
}

/// [`spend_line`] for one Account, `name`, the one talked about.
#[must_use]
pub fn spend_line_for(facts: &[String], name: &str, why: &str) -> Option<String> {
    spend_lines(
        facts,
        &format!("What \u{201c}{name}\u{201d}, the account talked about, costs this month"),
        why,
    )
}

fn spend_lines(facts: &[String], head: &str, why: &str) -> Option<String> {
    if facts.is_empty() {
        return None;
    }
    // 0.5.7 (the control run, must 24: one run-on line, plan prices and
    // usage side by side, was summed into one "spent"): one fact a line.
    let said: Vec<String> = facts
        .iter()
        .take(SPEND_MAX)
        .map(|fact| format!("  - {}", fact.trim_start_matches("- ")))
        .collect();
    Some(format!(
        "{head} (read by code, why: {why}):\n{}",
        said.join("\n")
    ))
}

/// What shipped's line opens with this (one shared head, read back by the
/// smart context so it comes in once).
pub const SHIPPED_HEAD: &str = "Pull requests on Home, newest first, and what shipped (";

/// The pull requests a smart context's What shipped holds at most.
pub const SHIPPED_MAX: usize = 6;

/// What shipped's line: Home's pull requests in `items` (newest first),
/// each with its state and when (`now_ms`'s clock), and the handle
/// `handle` gives it (the final bank, must 25: with none, the model looked
/// "PR #112" up as a record's ref, twice, and was refused), then the
/// commits made while sessions ran in those `days` (0.5.10, run 8, case
/// 158: the request held none), and why it came in; `None` when the feed
/// holds neither.
#[must_use]
pub fn shipped_line(
    items: &[crate::features::feed::dto::FeedItemInfo],
    now_ms: i64,
    days: i64,
    why: &str,
    handle: &mut dyn FnMut(&crate::features::feed::dto::FeedItemInfo, &str) -> Option<String>,
) -> Option<String> {
    let mut seen: Vec<&str> = Vec::new();
    let said: Vec<String> = items
        .iter()
        .filter(|item| item.kind == "pr")
        .filter_map(|item| item.facts.pr.as_ref().map(|pr| (item, pr)))
        .filter(|(_, pr)| {
            let new = !seen.contains(&pr.url.as_str());
            seen.push(&pr.url);
            new
        })
        .take(SHIPPED_MAX)
        .map(|(item, pr)| {
            let name = super::written::neutral(&super::listed_more::pr_base_name(pr));
            let cite = handle(item, &name).map_or(String::new(), |h| format!(" [{h}]"));
            let at_ms = item.at_ms;
            format!(
                "\u{201c}{name}\u{201d}{cite}, {}",
                // 0.5.11 (the 0.5.70 gate, rosa 25: an open pull request
                // under a "What shipped" head was told as shipped): each
                // says whether it shipped, under a neutral head.
                match pr.state.as_deref() {
                    Some("merged") => "merged (shipped)",
                    Some("closed") => "closed without a merge (not shipped)",
                    _ => "open (not shipped yet)",
                }
            ) + &format!(" ({})", super::environment::time_words(at_ms, now_ms))
        })
        .collect();
    let commits: u64 = items
        .iter()
        .filter(|item| item.kind == "commits")
        .filter_map(|item| item.facts.commits.as_ref())
        .map(|c| u64::from(c.count))
        .sum();
    if said.is_empty() && commits == 0 {
        return None;
    }
    // Bot v3 (principle 2): one fact a line under the head, never
    // "; "-joined.
    let fact = super::features::NODE_FACT;
    let prs = if said.is_empty() {
        "none".to_owned()
    } else {
        said.join(fact)
    };
    Some(format!(
        "{SHIPPED_HEAD}why: {why}):{fact}{prs}{fact}commits made while sessions ran, the last {}: {commits}",
        if days == 1 {
            "day".to_owned()
        } else {
            format!("{days} days")
        }
    ))
}

/// The everyday name of the tool a record signs in to or runs on: its
/// provider id's first word, capitalised ("Claude" of `claude-code`,
/// "Codex", "Gemini" of `gemini-cli`); `None` for a word under three
/// letters.
#[must_use]
pub fn tool_word(provider: &str) -> Option<String> {
    let word = provider.split(['-', '_']).next()?;
    let mut letters = word.chars();
    let first = letters.next()?;
    (word.chars().count() >= 3).then(|| first.to_uppercase().chain(letters).collect())
}

/// The words `rows` are known by, for the smart context's ranking: each
/// one's name and the tool it signs in to ("work", "max", "claude"),
/// lower case, once each.
#[must_use]
pub fn names_of(rows: &[super::dto::BotRowInfo]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for row in rows {
        let tool = row.provider.as_deref().and_then(tool_word);
        for name in std::iter::once(row.title.clone()).chain(tool) {
            for word in name.split(|c: char| !c.is_alphanumeric()) {
                let word = word.to_lowercase();
                if !word.is_empty() && !names.contains(&word) {
                    names.push(word);
                }
            }
        }
    }
    names
}

/// The Accounts' room line: the verdict's sentences, each with its
/// Account's handle (`handles`, in the verdict's row order) and the tool
/// it signs in to (0.5.7: "how much is left on my claude" names an
/// Account by its tool), and why it came in.
#[must_use]
pub fn room_line(verdict: &Verdict, handles: &[String], why: &str) -> Option<String> {
    if verdict.sentences.is_empty() {
        return None;
    }
    let said: Vec<String> = verdict
        .sentences
        .iter()
        .map(|(text, rows)| {
            let at = |n: &u32| usize::try_from(n.saturating_sub(1)).ok();
            let cites: Vec<&str> = rows
                .iter()
                .filter_map(|n| handles.get(at(n)?))
                .map(String::as_str)
                .collect();
            let tools: Vec<String> = rows
                .iter()
                .filter_map(|n| verdict.rows.get(at(n)?)?.provider.as_deref())
                .filter_map(tool_word)
                .collect();
            let mut said = text.clone();
            // 0.5.10 (run 8, cases 133, 184 and 195: "work" was out of
            // usage, and the reply named "Work", which has no reading):
            // two Accounts named alike but for case are told apart.
            for row in rows.iter().filter_map(|n| verdict.rows.get(at(n)?)) {
                if let Some(note) = case_twin_note(&row.title, &verdict.rows) {
                    let name = format!("\u{201c}{}\u{201d}", row.title);
                    said = said.replacen(&name, &format!("{name} ({note})"), 1);
                }
            }
            if !tools.is_empty() {
                said = format!("{} ({}).", said.trim_end_matches('.'), tools.join(", "));
            }
            if !cites.is_empty() {
                said = format!("{said} [{}]", cites.join(" "));
            }
            said
        })
        .collect();
    // 0.5.11 (the gate's 0.5.70 run, must 51 on the long-running fixture:
    // the ranking was one paragraph after six other lines, and the answer
    // credited the Account its own lines led with): one Account a line,
    // the most room first, as every listing is (Bot v3 principle 2).
    // 0.5.11 (the 0.5.90 gate, must 10 on a session's screen: one Account
    // named of the two with room): how many have room and how many don't,
    // counted by code, before the list.
    let tally = verdict.tally().map_or(String::new(), |t| format!("{t}; "));
    Some(format!(
        "Accounts' room now (read by code, complete): {tally}the most room first, each by the window that limits it (why: {why}){}{}",
        super::features::NODE_FACT,
        said.join(super::features::NODE_FACT)
    ))
}

/// How `name` differs from another of `rows` named the same but for case
/// ("lower-case w, not “Work”"); `None` when none is.
fn case_twin_note(name: &str, rows: &[super::dto::BotRowInfo]) -> Option<String> {
    let twin = rows
        .iter()
        .map(|r| r.title.as_str())
        .find(|other| *other != name && other.to_lowercase() == name.to_lowercase())?;
    let (own, _) = name.chars().zip(twin.chars()).find(|(a, b)| a != b)?;
    let case = if own.is_uppercase() {
        "capital"
    } else {
        "lower-case"
    };
    Some(format!("{case} {own}, not \u{201c}{twin}\u{201d}"))
}

/// This Mac's load line, and why it came in; `None` before the monitor's
/// first sample.
#[must_use]
pub fn load_line(machine: &MachineStatus, why: &str) -> Option<String> {
    let mut now: Vec<String> = Vec::new();
    if let Some(cpu) = machine.cpu_pct {
        now.push(format!("CPU {}% of all cores", cpu.round()));
    }
    if let Some(pressure) = &machine.pressure {
        now.push(format!("memory pressure {pressure}"));
    }
    if let Some(thermal) = &machine.thermal {
        now.push(format!("heat {thermal}"));
    }
    if let Some(room) = &machine.room {
        now.push(format!("AI Juggler's summary: {room}"));
    }
    if !machine.left_behind.is_empty() {
        let left: Vec<String> = machine
            .left_behind
            .iter()
            .take(3)
            .map(|(session, count, bytes)| {
                #[expect(clippy::cast_precision_loss, reason = "a size said in GB")]
                let gb = *bytes as f64 / 1_000_000_000.0;
                format!(
                    "{count} process{} of \u{201c}{}\u{201d} ({gb:.1} GB)",
                    if *count == 1 { "" } else { "es" },
                    super::written::neutral(session)
                )
            })
            .collect();
        now.push(format!(
            "left behind after their session closed: {}",
            left.join(", ")
        ));
    }
    if !machine.heaviest.is_empty() {
        let heavy: Vec<String> = machine
            .heaviest
            .iter()
            .map(|(name, cpu)| {
                format!(
                    "\u{201c}{}\u{201d} {}% of one core",
                    super::written::neutral(name),
                    cpu.round()
                )
            })
            .collect();
        now.push(format!("using the most: {}", heavy.join(", ")));
    }
    if now.is_empty() {
        return None;
    }
    // Bot v3 (principle 2): one fact a line under the head, never
    // "; "-joined.
    let fact = super::features::NODE_FACT;
    Some(format!(
        "This {}'s load now (read by code, why: {why}):{fact}{}",
        juggler_platform::system::computer_noun().0,
        now.join(fact)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_line_names_each_accounts_tool_and_handle() {
        use crate::features::bot::world::tests_support::account;
        let mut verdict = Verdict::default();
        verdict.sentences = vec![("\u{201c}Work Max\u{201d} has 60% left.".to_owned(), vec![1])];
        verdict.rows = vec![crate::features::bot::dto::BotRowInfo {
            provider: Some("claude-code".to_owned()),
            ..account("Work Max", 40)
        }];
        assert_eq!(
            room_line(&verdict, &["r2".to_owned()], "asked").as_deref(),
            Some(
                "Accounts' room now (read by code, complete): the most room first, each by the window that limits it (why: asked)\n  - \u{201c}Work Max\u{201d} has 60% left (Claude). [r2]"
            )
        );
        assert_eq!(tool_word("codex").as_deref(), Some("Codex"));
        // Run 8, cases 133, 184 and 195: "work" out of usage was said of
        // "Work", which has no reading.
        verdict.sentences = vec![
            (
                "\u{201c}work\u{201d} is out of usage: 0% of its weekly window is left.".to_owned(),
                vec![1],
            ),
            (
                "\u{201c}Work\u{201d} has no usage reading.".to_owned(),
                vec![2],
            ),
        ];
        verdict.rows = vec![account("work", 100), account("Work", 0)];
        assert_eq!(
            room_line(&verdict, &["r1".to_owned(), "r2".to_owned()], "asked").as_deref(),
            Some(
                "Accounts' room now (read by code, complete): the most room first, each by the window that limits it (why: asked)\n  - \u{201c}work\u{201d} (lower-case w, not \u{201c}Work\u{201d}) is out of usage: 0% of its weekly window is left. [r1]\n  - \u{201c}Work\u{201d} (capital W, not \u{201c}work\u{201d}) has no usage reading. [r2]"
            )
        );
        assert_eq!(tool_word("gemini-cli").as_deref(), Some("Gemini"));
        assert_eq!(tool_word("ai"), None);
    }

    /// A question naming one of the user's Accounts, by its name or its
    /// tool, brings the Accounts' room; one that only shares the tool's
    /// name with other words doesn't.
    #[test]
    fn a_question_naming_an_account_brings_the_room() {
        use crate::features::bot::seed::{Here, seeded_naming};
        use crate::features::bot::world::tests_support::account;
        let rows = [
            crate::features::bot::dto::BotRowInfo {
                provider: Some("claude-code".to_owned()),
                ..account("Personal Max", 40)
            },
            crate::features::bot::dto::BotRowInfo {
                provider: Some("codex".to_owned()),
                ..account("Business Plus", 70)
            },
        ];
        let names = names_of(&rows);
        assert_eq!(
            names,
            ["personal", "max", "claude", "business", "plus", "codex"]
        );
        let ranks = |asked: &str, names: &[String]| {
            seeded_naming(&ACCOUNTS, asked, Here::default(), None, names).is_some()
        };
        assert!(ranks("how much is left on my claude", &names));
        assert!(ranks("is the business one out", &names));
        assert!(!ranks("is the business one out", &[]));
        assert!(!ranks("how many claude sessions are working", &names));
        // A name is matched whole: "working" is no Account named "work".
        assert!(!ranks("is api working", &names_of(&[account("work", 100)])));
    }

    /// Must 25 (final tip): "what shipped today" brings What shipped; its
    /// line says each pull request once, with its state and when, newest
    /// first; a feed with none brings nothing.
    #[test]
    fn what_shipped_is_brought_in_with_each_pull_request_s_state_and_time() {
        use crate::features::bot::seed::{Here, seeded_by};
        use crate::features::bot::tools::tests::{NOW, post};
        use crate::features::feed::dto::FeedPrInfo;
        assert!(seeded_by(&SHIPPED, "what shipped today", Here::default(), None).is_some());
        assert!(seeded_by(&SHIPPED, "is api working", Here::default(), None).is_none());
        let pr = |id: &str, number: u32, state: &str, ago: i64| {
            let mut item = post(id, "pr", "a pull request", ago);
            item.facts.pr = Some(FeedPrInfo {
                repo: "owner/web".to_owned(),
                number,
                url: format!("https://example.test/pr/{number}"),
                title: Some("Fix the login".to_owned()),
                state: Some(state.to_owned()),
                ..FeedPrInfo::default()
            });
            item
        };
        let items = [
            pr("n:1", 57, "merged", 10),
            pr("n:2", 57, "open", 300),
            pr("n:3", 12, "open", 60),
            post("n:4", "turn_end", "web finished", 5),
        ];
        let line = shipped_line(&items, NOW, 7, "asked what shipped", &mut |_, _| None).unwrap();
        assert!(
            line.starts_with("Pull requests on Home, newest first, and what shipped (why: asked what shipped):\n  - \u{201c}web PR 57 Fix the login\u{201d}, merged (shipped) ("),
            "{line}"
        );
        assert_eq!(line.matches("PR 57").count(), 1, "{line}");
        assert!(
            line.contains("PR 12 Fix the login\u{201d}, open (not shipped yet) ("),
            "{line}"
        );
        assert!(
            line.ends_with("\n  - commits made while sessions ran, the last 7 days: 0"),
            "{line}"
        );
        let facts = line.split_once(":\n").map_or("", |(_, f)| f);
        assert!(!facts.contains("; "), "one fact a line: {line}");
        assert_eq!(
            shipped_line(&items[3..], NOW, 7, "x", &mut |_, _| None),
            None
        );
    }

    /// Run 8, cases 158 and 161 ("How many commits did agents make this
    /// week?" said none, truth 4; "What did agents ship this week?" said
    /// nothing shipped): the questions bring What shipped, and its line
    /// says the commits too, with or without a pull request.
    #[test]
    fn what_shipped_says_the_commits_and_this_weeks_questions_bring_it() {
        use crate::features::bot::seed::{Here, seeded_by};
        use crate::features::bot::tools::tests::{NOW, post};
        use crate::features::feed::dto::FeedCommitsInfo;
        for asked in [
            "How many commits did agents make this week?",
            "What did agents ship this week?",
        ] {
            assert!(
                seeded_by(&SHIPPED, asked, Here::default(), None).is_some(),
                "{asked}"
            );
        }
        for asked in ["what are my agents doing", "how many sessions are working"] {
            assert!(
                seeded_by(&SHIPPED, asked, Here::default(), None).is_none(),
                "{asked}"
            );
        }
        let mut item = post("n:1", "commits", "4 new commits on main while it ran", 30);
        item.facts.commits = Some(FeedCommitsInfo {
            count: 4,
            branch: Some("main".to_owned()),
            from_start: true,
        });
        let line = shipped_line(&[item], NOW, 7, "x", &mut |_, _| None).unwrap();
        assert_eq!(
            line,
            "Pull requests on Home, newest first, and what shipped (why: x):\n  - none\n  - commits made while sessions ran, the last 7 days: 4"
        );
    }

    #[test]
    fn the_load_line_names_heat_and_the_heaviest() {
        let machine = MachineStatus {
            cpu_pct: Some(87.4),
            pressure: Some("warning".to_owned()),
            thermal: Some("serious".to_owned()),
            heaviest: vec![("node".to_owned(), 182.0), ("cargo".to_owned(), 95.6)],
            ..MachineStatus::default()
        };
        assert_eq!(
            load_line(&machine, "asked from This Mac").as_deref(),
            // D-52's seam: "Mac" on macOS, "computer" elsewhere.
            Some(format!(
                "This {}'s load now (read by code, why: asked from This Mac):\n  - CPU 87% of all cores\n  - memory pressure warning\n  - heat serious\n  - using the most: \u{201c}node\u{201d} 182% of one core, \u{201c}cargo\u{201d} 96% of one core",
                juggler_platform::system::computer_noun().0
            ))
            .as_deref()
        );
        assert_eq!(load_line(&MachineStatus::default(), "x"), None);
        // The final bank, must 37: what was left behind is said, with
        // whose it is and its size.
        let left = MachineStatus {
            left_behind: vec![("snapshot-fix".to_owned(), 3, 3_600_000_000)],
            ..MachineStatus::default()
        };
        assert_eq!(
            load_line(&left, "x").as_deref(),
            Some(format!(
                "This {}'s load now (read by code, why: x):\n  - left behind after their session closed: 3 processes of \u{201c}snapshot-fix\u{201d} (3.6 GB)",
                juggler_platform::system::computer_noun().0
            ))
            .as_deref()
        );
    }

    /// The final bank, must 34: the account talked about is said on its
    /// own, by name, as code's lines.
    #[test]
    fn the_account_talked_about_has_its_own_spend_line() {
        let facts = ["- What you pay for “Birch · Claude”, a month: $100.00.".to_owned()];
        assert_eq!(
            spend_line_for(&facts, "Birch · Claude", "the question says “cost”").as_deref(),
            Some(
                "What “Birch · Claude”, the account talked about, costs this month (read by code, why: the question says “cost”):\n  - What you pay for “Birch · Claude”, a month: $100.00."
            )
        );
        assert_eq!(spend_line_for(&[], "Birch · Claude", "x"), None);
    }
}
