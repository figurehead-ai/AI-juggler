//! AJ-E3871's pure rules: the topics as data, the walk's acts, the next
//! topic, the core line and the memory's words.

use super::{BotSetupState, COUNTED, SetupAct, TOPICS, Walk, act_of, core_line, info, topic};

fn walking(done: &[&str], skipped: &[&str]) -> Walk {
    Walk {
        state: BotSetupState::Walking,
        at_ms: 1,
        done: done.iter().map(|s| (*s).to_owned()).collect(),
        skipped: skipped.iter().map(|s| (*s).to_owned()).collect(),
    }
}

/// The design's §4 table: nine topics, the name first, permissions after
/// adding apps, tasks before the tour; ids unique; each teaches from a
/// guide page that ships.
#[test]
fn the_topics_are_the_designs_in_its_order() {
    let ids: Vec<&str> = TOPICS.iter().map(|t| t.id).collect();
    assert_eq!(
        ids,
        [
            "name",
            "apps",
            "add",
            "permissions",
            "keep_running",
            "pools",
            "reports",
            "tasks",
            "tour"
        ]
    );
    assert_eq!(usize::try_from(COUNTED).unwrap(), TOPICS.len() - 1);
    let pages: Vec<&str> = crate::features::bot::tools::guide::PAGES
        .iter()
        .map(|(p, _)| *p)
        .collect();
    for t in &TOPICS {
        assert!(pages.contains(&t.page), "{} teaches from {}", t.id, t.page);
        if let Some(heading) = t.heading {
            assert!(
                crate::features::bot::tools::guide::chunks()
                    .iter()
                    .any(|c| c.page == t.page && c.heading == heading),
                "{}: {} has no heading {heading:?}",
                t.id,
                t.page
            );
        }
    }
}

/// The tasks topic only explains (the maintainer's ruling 2026-12-11):
/// it says Bot never creates a task. Pools aren't taught as failover
/// (the design's change log): its lines say what a pool is in the guide.
#[test]
fn tasks_are_explained_and_pools_are_what_the_guide_says() {
    let tasks = topic("tasks").unwrap();
    assert!(
        tasks.teach.contains("never create a task"),
        "{}",
        tasks.teach
    );
    let pools = topic("pools").unwrap();
    assert!(pools.teach.contains("never starts, stops or types into"));
    assert!(!pools.teach.to_lowercase().contains("runs out"));
    let add = topic("add").unwrap();
    assert!(add.teach.contains("never switches by itself"));
}

/// The draft's words: a topic's id, `skip <id>`, `skip`, `later`;
/// anything else is refused, said to the model.
#[test]
fn draft_words_name_a_topic_or_an_act() {
    assert_eq!(act_of("pools"), Ok(SetupAct::Propose("pools".to_owned())));
    assert_eq!(
        act_of(" Pools. "),
        Ok(SetupAct::Propose("pools".to_owned()))
    );
    assert_eq!(
        act_of("skip pools"),
        Ok(SetupAct::SkipTopic("pools".to_owned()))
    );
    assert_eq!(act_of("skip"), Ok(SetupAct::SkipAll));
    assert_eq!(act_of("later"), Ok(SetupAct::Pause));
    assert!(act_of("failover").is_err());
    assert!(act_of("skip failover").is_err());
}

/// Per topic, not all or nothing (§5): skipping pools leaves reports
/// next; the name counts as done once it is known; the walk is done when
/// every topic is settled.
#[test]
fn skipping_one_topic_skips_only_it() {
    let walk = walking(&["apps", "add", "permissions", "keep_running"], &[]);
    assert_eq!(walk.next(true).unwrap().id, "pools");
    let skipped = walk.applied(&SetupAct::SkipTopic("pools".to_owned()), 2, true);
    assert_eq!(skipped.next(true).unwrap().id, "reports");
    assert_eq!(skipped.skipped, ["pools"]);
    assert_eq!(skipped.state, BotSetupState::Walking);
    assert_eq!(walk.next(false).unwrap().id, "name");
    let mut all = skipped;
    for id in ["reports", "tasks", "tour"] {
        all = all.marked_done(id, 3, true);
    }
    assert_eq!(all.state, BotSetupState::Done);
}

/// Skip and later end the walk's offer; a proposed topic resumes it at
/// the topic proposed, keeping what was done.
#[test]
fn skip_and_later_are_kept_and_a_proposal_resumes() {
    let walk = walking(&["apps"], &[]);
    let skipped = walk.applied(&SetupAct::SkipAll, 2, true);
    assert_eq!(skipped.state, BotSetupState::Skipped);
    let paused = walk.applied(&SetupAct::Pause, 2, true);
    assert_eq!(paused.state, BotSetupState::Paused);
    let resumed = skipped.applied(&SetupAct::Propose("add".to_owned()), 3, true);
    assert_eq!(resumed.state, BotSetupState::Walking);
    assert_eq!(resumed.done, ["apps"]);
    assert_eq!(resumed.next(true).unwrap().id, "add");
}

/// The core line (§4.1) names what's next by its id, what was done and
/// skipped, and how to propose a step, while the walk is under way; none
/// otherwise (a walk not under way starts or resumes with `start`).
#[test]
fn the_core_line_keeps_the_walks_place() {
    let line = core_line(Some(&walking(&["apps"], &["pools"])), true).unwrap();
    assert!(
        line.contains("next \u{201c}Adding your apps\u{201d} (id add, 2 of 8)"),
        "{line}"
    );
    assert!(line.contains("done: What you use"), "{line}");
    assert!(line.contains("skipped: Pools"), "{line}");
    assert!(line.contains("as a setup draft"), "{line}");
    assert!(!line.contains('='), "{line}");
    assert!(
        core_line(Some(&walking(&[], &[])), false)
            .unwrap()
            .contains("id name, first")
    );
    assert_eq!(core_line(None, false), None);
    for act in [SetupAct::SkipAll, SetupAct::Pause] {
        assert_eq!(
            core_line(Some(&walking(&[], &[]).applied(&act, 2, false)), false),
            None
        );
    }
    let mut done = walking(&[], &[]);
    done.state = BotSetupState::Done;
    assert_eq!(core_line(Some(&done), true), None);
    // The 4K row's `you` share is 90; a core section past it takes
    // droppable room, never the question.
    assert!(crate::features::ai::run::estimate(&line) < 80, "{line}");
}

/// `start` goes on at the next topic, whatever the walk's state; a topic
/// with nothing to click is done once proposed.
#[test]
fn start_resolves_to_the_next_topic() {
    assert_eq!(act_of("start"), Ok(SetupAct::Next));
    assert_eq!(act_of("continue"), Ok(SetupAct::Next));
    let skipped = walking(&["apps"], &[]).applied(&SetupAct::SkipAll, 2, true);
    assert_eq!(
        skipped.resolved(&SetupAct::Next, true),
        SetupAct::Propose("add".to_owned())
    );
    let resumed = skipped.applied(&SetupAct::Next, 3, true);
    assert_eq!(resumed.state, BotSetupState::Walking);
    let shown = walking(&[], &[]).applied(&SetupAct::Propose("apps".to_owned()), 2, true);
    assert_eq!(shown.done, ["apps"], "nothing to click: done once said");
    let pools = walking(&[], &[]).applied(&SetupAct::Propose("pools".to_owned()), 2, true);
    assert!(
        pools.done.is_empty(),
        "a button's topic waits for its click"
    );
}

/// The window's view: the name counts as done once known, and the next
/// topic carries its place.
#[test]
fn the_window_sees_the_next_topic_and_its_place() {
    let view = info(Some(&walking(&["apps"], &[])), true);
    assert_eq!(view.next.as_deref(), Some("add"));
    assert_eq!(view.number, 2);
    assert_eq!(view.done, ["name", "apps"]);
    assert_eq!(info(None, false).state, BotSetupState::None);
}

/// What Bot remembers says the walk in Bot's words to the user.
#[test]
fn the_memory_says_the_walk_plainly() {
    let walk = walking(&["name", "apps", "add"], &["pools"]);
    assert_eq!(
        walk.said(),
        "You're setting AI Juggler up with me: 2 of 8 steps done. Skipped: Pools."
    );
    assert_eq!(
        walk.applied(&SetupAct::SkipAll, 2, true).said(),
        "You skipped setting AI Juggler up with me."
    );
}
