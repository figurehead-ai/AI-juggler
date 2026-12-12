#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::collections::HashMap;

use super::*;
use crate::features::ai::engine::Usage;
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;
use crate::features::reports::groups::{Progress, group};

/// A session in `project` (its id `p:<project>`), shared with the
/// briefer's tests.
pub(in crate::features::reports) fn session(name: &str, state: BotState, project: &str) -> Row {
    let mut r = row(BotRowKind::Session, name, Some(state));
    r.project_id = Some(format!("p:{project}"));
    r.project = Some(project.to_owned());
    r
}

fn outcome(name: &str, state: &str, project: &str) -> Outcome {
    Outcome {
        id: name.into(),
        name: name.into(),
        project: Some(project.into()),
        state: state.into(),
        need_new: true,
        ..Outcome::default()
    }
}

/// One project's group over `records`, measured at `progress` when given.
fn grouped(records: &[(Outcome, Row)], progress: Option<(u32, u32)>) -> Group {
    let pairs: Vec<(&Outcome, Option<&Row>)> = records.iter().map(|(o, r)| (o, Some(r))).collect();
    let mut measured = HashMap::new();
    if let (Some((done, total)), Some((_, row))) = (progress, records.first()) {
        measured.insert(
            row.project_id.clone().unwrap(),
            Progress {
                done,
                total,
                source: "tasks".into(),
            },
        );
    }
    group(&pairs, &measured, &[]).remove(0)
}

fn generated(text: &str) -> Generated {
    Generated {
        text: text.to_owned(),
        finish: Finish::Stop,
        usage: Usage::default(),
        calls: Vec::new(),
    }
}

fn brief(verdict: Verdict, progress: &str, decisions: &[&str], records: &[u32]) -> Brief {
    Brief {
        verdict,
        progress: progress.to_owned(),
        left: String::new(),
        decisions: decisions.iter().map(|d| (*d).to_owned()).collect(),
        records: records.to_vec(),
    }
}

/// Both projects' records, `shop-api`'s first.
fn evening() -> Vec<(Outcome, Row)> {
    let mut records = shop_api();
    records.extend(docs_site());
    records
}

/// `g`'s project over `records`, with nothing about it and no opener to
/// avoid.
fn plain<'g>(g: &'g Group, records: &[(Outcome, Row)]) -> Project<'g> {
    Project {
        group: g,
        records: records.to_vec(),
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    }
}

/// `shop-api`: one session asking the user.
pub(in crate::features::reports) fn shop_api() -> Vec<(Outcome, Row)> {
    let mut asks = outcome("Drop payments table", "asks", "shop-api");
    asks.task = None;
    vec![(
        asks,
        session("Drop payments table", BotState::AsksYou, "shop-api"),
    )]
}

/// `docs-site`: one session that closed a task.
pub(in crate::features::reports) fn docs_site() -> Vec<(Outcome, Row)> {
    let mut closed = outcome("Search page", "idle", "docs-site");
    closed.task = Some(crate::features::observe::TaskState::Done);
    vec![(closed, session("Search page", BotState::Idle, "docs-site"))]
}

/// §7 step 5: the call reads the project, its verdict as resolved, its
/// measured progress (or that there is none, to be described), its docs,
/// and each record numbered, a need marked; the rules carry the four
/// reasoning questions and the shape.
#[test]
fn the_call_reads_the_project_and_its_questions() {
    let records = docs_site();
    let g = grouped(&records, Some((12, 14)));
    let project = Project {
        group: &g,
        records: records.clone(),
        about: vec!["A documentation site for the shop.".into()],
        avoid: vec!["_ is".into()],
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let lines = facts(&project);
    assert!(lines[0].contains("“docs-site”"), "{}", lines[0]);
    assert!(
        lines[0].contains("12 of 14 tasks done (86%)"),
        "{}",
        lines[0]
    );
    assert!(lines[0].contains("A documentation site"), "{}", lines[0]);
    assert!(lines[1].contains("\"record\": 1"), "{}", lines[1]);
    let asked = request(&project, None, 0);
    assert!(
        asked.prompt.contains("already often begin \"_ is\""),
        "{}",
        asked.prompt
    );

    let unmeasured = grouped(&shop_api(), None);
    let project = Project {
        group: &unmeasured,
        records: shop_api(),
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let lines = facts(&project);
    assert!(
        lines[0].contains("none: describe it, never number it"),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].contains("\"waits on the user\": \"is waiting on your answer\""),
        "{}",
        lines[1]
    );

    let asked = request(&project, Some("The verdict must agree."), 1);
    assert!(
        asked
            .prompt
            .contains("Question: Where does this project stand?")
    );
    assert!(asked.prompt.contains("The verdict must agree."));
    for question in [
        "moving toward its goal",
        "blocking it",
        "What changed",
        "measured",
    ] {
        assert!(asked.instructions.contains(question), "{question}");
    }
    assert!(asked.shape.is_some());
}

/// The answer is read only in its shape and finished; a verdict outside
/// the five words is no answer.
#[test]
fn an_answer_is_read_only_in_its_shape() {
    let ok = parse(&generated(
        r#"{"verdict":"waiting_on_you","progress":"\"“shop-api” waits on you.\"","decisions":["“Drop payments table” asks whether to drop the old table."],"records":[1,1]}"#,
    ))
    .unwrap();
    assert_eq!(ok.verdict, Verdict::WaitingOnYou);
    assert_eq!(ok.progress, "“shop-api” waits on you.");
    assert_eq!(ok.records, vec![1]);
    assert!(
        parse(&generated(
            r#"{"verdict":"almost there","progress":"x","records":[1]}"#
        ))
        .is_none()
    );
    let mut cut = generated(r#"{"verdict":"moving","progress":"x","records":[1]}"#);
    cut.finish = Finish::Length;
    assert!(parse(&cut).is_none());
}

/// §8: the verdict agrees with the resolved state. A project with a
/// record that asks is waiting on the user (or stuck), never moving; a
/// quiet one is quiet; "done" needs the work done.
#[test]
fn the_verdict_agrees_with_the_state() {
    let records = shop_api();
    let g = grouped(&records, None);
    let asking = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    assert!(verdict_holds(Verdict::WaitingOnYou, &asking));
    assert!(verdict_holds(Verdict::Stuck, &asking));
    assert!(!verdict_holds(Verdict::Moving, &asking));
    assert!(!verdict_holds(Verdict::Done, &asking));
    assert!(!verdict_holds(Verdict::Quiet, &asking));

    let records = docs_site();
    let g = grouped(&records, Some((12, 14)));
    let measured = Project {
        group: &g,
        records: records.clone(),
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    assert!(verdict_holds(Verdict::Moving, &measured));
    assert!(
        !verdict_holds(Verdict::Done, &measured),
        "12 of 14 isn't done"
    );
    assert!(!verdict_holds(Verdict::WaitingOnYou, &measured));
    let g = grouped(&records, Some((14, 14)));
    let all = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    assert!(verdict_holds(Verdict::Done, &all));
}

/// §5 and §8: a figure is the project's own measured one; unmeasured, no
/// number or percent at all.
#[test]
fn a_figure_is_the_projects_own_measure() {
    let records = docs_site();
    let g = grouped(&records, Some((12, 14)));
    let project = Project {
        group: &g,
        records: records.clone(),
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let holds_with = |text: &str| figures_hold(&brief(Verdict::Moving, text, &[], &[1]), &project);
    assert!(holds_with(
        "“docs-site” is nearly done: 12 of its 14 tasks are finished."
    ));
    assert!(holds_with("“docs-site” is 86% done."));
    assert!(holds_with("“docs-site” closed its search page task."));
    assert!(!holds_with("“docs-site” is about 4% done."));
    assert!(!holds_with("“docs-site” has 11 of 14 tasks done."));

    let g = grouped(&records, None);
    let unmeasured = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let b = brief(Verdict::Moving, "“docs-site” is about 40% done.", &[], &[1]);
    assert!(!figures_hold(&b, &unmeasured));
    assert_eq!(holds(&b, &unmeasured), Err(Miss::Figure));
    assert!(
        Miss::Figure
            .told(&unmeasured)
            .contains("no number or percent")
    );
}

/// The briefing as 1 to 3 sentences: its progress over its records, each
/// decision over the records that wait on the user; one that cites none
/// of its project's records is empty.
#[test]
fn a_briefing_becomes_its_groups_sentences() {
    let records = evening();
    let g = grouped(&records[..1], None);
    let project = plain(&g, &records);
    let b = brief(
        Verdict::WaitingOnYou,
        "“shop-api” waits on you, and “Search page” closed a task.",
        &["“Drop payments table” asks whether to drop the old payments table."],
        &[1, 2],
    );
    let said = sentences(&b, &project);
    assert_eq!(said.len(), 2);
    assert_eq!(said[0].rows.len(), 2);
    assert_eq!(said[1].rows.len(), 1);
    assert_eq!(said[1].rows[0].id, "Drop payments table");
    assert_eq!(
        holds(&brief(Verdict::WaitingOnYou, "x", &[], &[7]), &project),
        Err(Miss::Empty)
    );
    assert_eq!(holds(&b, &project), Ok(()));
}

/// 0.5.7 (item 1, Dev), kept for the briefing's loop: its first step
/// names each record by the handle the run issued, never by raw id, so
/// the model's sentences can cite it (drafts were refused for `no_refs`
/// and `claim` when it saw only session ids); its goal is the project's
/// reasoning questions with its name to begin with.
#[test]
fn the_loops_facts_name_records_by_their_handles() {
    use crate::features::ai::tools::{RefKind, RefTable};
    let records = evening();
    let g = grouped(&records[..1], None);
    let project = plain(&g, &records);
    let mut refs = RefTable::default();
    let handles: Vec<String> = records.iter().map(|(_, row)| refs.issue(row)).collect();
    let lines = loop_facts(&project, &|row: &Row| {
        refs.handle_of(RefKind::of_row(row.kind), &row.id)
    });
    for (line, handle) in lines[1..].iter().zip(&handles) {
        assert!(line.contains(&format!("\"{handle}\"")), "{line}");
        assert!(!line.contains("\"record\""), "{line}");
    }
    let question = loop_question(&project);
    assert!(question.contains("“shop-api”"), "{question}");
    assert!(
        question.chars().count() <= 600,
        "{}",
        question.chars().count()
    );
}

/// 0.5.9 (the report-day gate: "is waiting on your answer" was posted as
/// a sentence of its own): a decision names a session of its project, as
/// written, in any language; one that names none sends the brief back.
#[test]
fn a_decision_names_its_session() {
    let records = shop_api();
    let g = grouped(&records, None);
    let asking = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let progress = "\u{201c}shop-api\u{201d} waits on you.";
    let named = brief(
        Verdict::WaitingOnYou,
        progress,
        &["\u{201c}Drop payments table\u{201d} asks whether to drop the old table."],
        &[1],
    );
    assert_eq!(holds(&named, &asking), Ok(()));
    // The progress names it, the decision doesn't.
    let bare = brief(
        Verdict::WaitingOnYou,
        "\u{201c}Drop payments table\u{201d} in \u{201c}shop-api\u{201d} waits on you.",
        &["is waiting on your answer"],
        &[1],
    );
    assert_eq!(holds(&bare, &asking), Err(Miss::Unnamed));
    // Nothing names the session that waits: its evidence is left out.
    let unnamed = brief(Verdict::WaitingOnYou, progress, &[], &[1]);
    assert_eq!(holds(&unnamed, &asking), Err(Miss::Evidence));
    // A session that doesn't wait on the user gets no decision: "“Search
    // page” asks you to close a task" names it, and is an invented ask.
    let records = docs_site();
    let g = grouped(&records, Some((12, 14)));
    let closed = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let told =
        "\u{201c}Search page\u{201d} closed a task in \u{201c}docs-site\u{201d}, 12 of 14 done.";
    assert_eq!(
        holds(&brief(Verdict::Moving, told, &[], &[1]), &closed),
        Ok(())
    );
    let invented = brief(
        Verdict::Moving,
        told,
        &["\u{201c}Search page\u{201d} asks you to close a task."],
        &[1],
    );
    assert_eq!(holds(&invented, &closed), Err(Miss::Unnamed));
    // The question quoted bare never holds either (its state unsaid).
    let quoted = brief(
        Verdict::WaitingOnYou,
        progress,
        &["\u{201c}Should I drop the old table?\u{201d}"],
        &[1],
    );
    assert!(holds(&quoted, &asking).is_err());
}

/// 0.5.9 (the report-day gate): what an agent's note says is left is its
/// own sentence, citing the session whose agent wrote it; the explicit
/// "none" Apple's schema needs is no sentence, and a "left" with no note
/// behind it isn't posted.
#[test]
fn what_a_note_says_is_left_is_told() {
    let mut records = docs_site();
    records[0].0.noted = true;
    let g = grouped(&records, Some((12, 14)));
    let project = Project {
        group: &g,
        records: records.clone(),
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let text = r#"{"verdict":"moving","progress":"“Search page” closed a task in “docs-site”.","left":"Its agent says the docs index is left.","decisions":[],"records":[1]}"#;
    let b = parse(&generated(text)).unwrap();
    let said = sentences(&b, &project);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[1].text, "Its agent says the docs index is left.");
    assert_eq!(said[1].rows[0].title, "Search page");
    let none = parse(&generated(
        &text.replace("Its agent says the docs index is left.", "none"),
    ))
    .unwrap();
    assert!(none.left.is_empty());
    records[0].0.noted = false;
    let unnoted = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    assert_eq!(sentences(&b, &unnoted).len(), 1);
}

/// NA1 (the night-away lab, 05:06): "“shop” is held up: “shop ·
/// started 12:15 AM” stopped with an error." stood beside "“shop ·
/// started 12:15 AM” in “shop” stopped with an error.": one record, one
/// state, said twice. Its decision tells it and the progress is dropped;
/// a record that moved, which the progress also told, gets code's line.
#[test]
fn a_need_is_told_once_by_its_decision() {
    let named = "shop \u{b7} started 12:15 AM";
    let mut records = vec![(
        outcome(named, "failed", "shop"),
        session(named, BotState::Failed, "shop"),
    )];
    let decision =
        format!("\u{201c}{named}\u{201d} in \u{201c}shop\u{201d} stopped with an error.");
    let g = grouped(&records, None);
    let project = plain(&g, &records);
    let pair = brief(
        Verdict::Stuck,
        &format!("\u{201c}shop\u{201d} is held up: \u{201c}{named}\u{201d} stopped with an error."),
        &[&decision],
        &[1],
    );
    let (said, untold) = told_once(sentences(&pair, &project), 1, &[], &project);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].text, decision);
    assert!(untold.is_empty());
    // With a record that moved, told by the progress too: code's line.
    let mut done = outcome("Refactor the settings screen", "finished", "shop");
    done.need_new = false;
    records.push((
        done,
        session("Refactor the settings screen", BotState::Finished, "shop"),
    ));
    let g = grouped(&records, None);
    let project = plain(&g, &records);
    let both = brief(
        Verdict::Stuck,
        &format!(
            "\u{201c}Refactor the settings screen\u{201d} finished, and \u{201c}{named}\u{201d} stopped with an error."
        ),
        &[&decision],
        &[1, 2],
    );
    let (said, untold) = told_once(sentences(&both, &project), 1, &[], &project);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(untold, [1]);
    // With no decision, progress tells the need itself.
    let alone = brief(Verdict::Stuck, &pair.progress, &[], &[1]);
    let first = &records[..1];
    let g = grouped(first, None);
    let (said, _) = told_once(
        sentences(&alone, &plain(&g, first)),
        0,
        &[],
        &plain(&g, first),
    );
    assert_eq!(said.len(), 1);
}

/// NA1 (11:09): an untitled session is "Untitled session" in its row and
/// "invoice-cli · started 1:29 AM" where it is told. Its decision was
/// taken for an invented ask (matched by title alone) and dropped, code's
/// line told it instead, and the progress told it a second time. Now the
/// brief holds, and a progress whose need code's line tells is dropped.
#[test]
fn an_untitled_sessions_decision_is_its_own() {
    let named = "invoice-cli \u{b7} started 1:29 AM";
    let mut asks = outcome(named, "asks", "invoice-cli");
    asks.task = None;
    let mut row = session(named, BotState::AsksYou, "invoice-cli");
    row.title = "Untitled session".to_owned();
    let records = vec![(asks, row)];
    let g = grouped(&records, None);
    let project = plain(&g, &records);
    let night = brief(
        Verdict::WaitingOnYou,
        "\u{201c}invoice-cli\u{201d} is waiting on you.",
        &[&format!(
            "\u{201c}{named}\u{201d} is waiting on your answer."
        )],
        &[1],
    );
    assert_eq!(holds(&night, &project), Ok(()));
    let (said, untold) = told_once(sentences(&night, &project), 1, &[], &project);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].text.contains(named));
    assert!(untold.is_empty());
    // With no decision, code's line tells the need: the progress goes.
    let bare = brief(Verdict::WaitingOnYou, &night.progress, &[], &[1]);
    let (said, _) = told_once(sentences(&bare, &project), 0, &[0], &project);
    assert!(said.is_empty(), "{said:?}");
    let (said, _) = told_once(sentences(&bare, &project), 0, &[], &project);
    assert_eq!(said.len(), 1);
}

/// An invented ask is dropped whole; the brief's other sentences stay.
#[test]
fn an_invented_ask_is_dropped_whole() {
    let records = docs_site();
    let g = grouped(&records, Some((12, 14)));
    let project = Project {
        group: &g,
        records,
        about: Vec::new(),
        avoid: Vec::new(),
        notes: Vec::new(),
        lang: crate::features::bot::dto::BotLang::En,
    };
    let invented = brief(
        Verdict::Moving,
        "\u{201c}docs-site\u{201d} is moving, with 12 of its 14 tasks done.",
        &["\u{201c}Search page\u{201d} asks you to close a task."],
        &[1],
    );
    assert_eq!(holds(&invented, &project), Err(Miss::Unnamed));
    let trimmed = without_invented_asks(&invented, &project);
    assert!(trimmed.decisions.is_empty());
    assert_eq!(trimmed.progress, invented.progress);
    assert_eq!(holds(&trimmed, &project), Err(Miss::Evidence));
}
