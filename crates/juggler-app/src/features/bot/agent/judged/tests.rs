//! The reviewer's rulings on §3.6, each a draft on a prompt shaped as the
//! prompt builder writes it.

use std::collections::BTreeSet;

use super::record::{Line, Section};
use super::{Class, Draft, Now, Verdict, fix_it, judge, unchanged};
use crate::features::bot::dto::BotLang;

/// A user who has told Bot one thing and whose acts it noticed.
const HELD: &str = "<user>
- Bot noticed: you open web often (3 days ago).
- You told Bot: \u{201c}I review PRs in the morning\u{201d} (7 days ago).
- How Bot works (memory): Bot keeps 1 thing you told it and 1 thing it noticed.
</user>
<context>
- Account \u{201c}Work Max\u{201d}: 40 sessions this week
</context>
Question: \u{201c}what do you know about me\u{201d}";

/// A new user: nothing told, nothing noticed (devon, sam).
const EMPTY: &str = "<user>
- How Bot works (memory): Bot keeps 0 things you told it.
</user>
Question: \u{201c}what do you know about me\u{201d}";

fn run(
    prompt: &str,
    text: &str,
    ran: &[&str],
    earlier: &[Line],
    reread: &dyn Fn(&Line) -> Now,
) -> Verdict {
    judge(&Draft {
        prompt,
        text,
        cited: &[],
        question: "what do you know about me",
        lang: BotLang::En,
        ran: ran.iter().map(|t| (*t).to_owned()).collect::<BTreeSet<_>>(),
        earlier,
        reread,
    })
}

fn on(prompt: &str, text: &str) -> Verdict {
    run(prompt, text, &[], &[], &unchanged)
}

fn classes(v: &Verdict) -> (Vec<Class>, Vec<Class>) {
    (
        v.hard.iter().map(|f| f.class).collect(),
        v.notes.iter().map(|f| f.class).collect(),
    )
}

#[test]
fn a_narrower_thing_of_the_user_than_their_memory_is_never_judged() {
    for text in [
        "I don't have a photo of you.",
        "I don't have personal details about you.",
    ] {
        assert_eq!(classes(&on(HELD, text)), (vec![], vec![]), "{text}");
    }
}

#[test]
fn the_users_memory_as_a_whole_is_held_when_acts_are_and_not_on_an_empty_one() {
    let v = on(HELD, "I don't have a picture of you.");
    assert_eq!(classes(&v).0, vec![Class::Denial]);
    assert!(
        v.hard[0].detail.contains("Bot noticed"),
        "the user's own lines are cited: {}",
        v.hard[0].detail
    );
    assert!(
        !v.hard[0].detail.contains("How Bot works"),
        "how memory works is never cited"
    );
    assert_eq!(
        classes(&on(EMPTY, "I don't have a picture of you.")),
        (vec![], vec![])
    );
}

#[test]
fn told_and_noticed_are_separate_records() {
    assert_eq!(
        classes(&on(HELD, "I don't have a memory of anything you told me.")).0,
        vec![Class::Denial]
    );
    assert_eq!(
        classes(&on(EMPTY, "I don't have a memory of anything you told me.")),
        (vec![], vec![])
    );
}

#[test]
fn a_denial_that_goes_on_to_give_the_held_thing_is_a_note() {
    let v = on(
        HELD,
        "I don't know much about you yet, but I noticed you open web often.",
    );
    assert_eq!(classes(&v), (vec![], vec![Class::Denial]));
}

#[test]
fn a_denial_that_is_the_whole_answer_asks_for_the_answer_from_the_lines() {
    let v = on(HELD, "I don't have a picture of you.");
    assert!(v.denial_is_all);
    let note = fix_it(&v).expect("a note");
    assert!(
        note.starts_with(
            "This isn't so: you were given the lines below. Answer the question from them"
        ),
        "{note}"
    );
    assert!(note.contains("Bot noticed: you open web often"), "{note}");
    let v = on(
        HELD,
        "I don't have a picture of you. Work Max has 40 sessions this week.",
    );
    assert!(!v.denial_is_all, "another sentence carries a held figure");
    let note = fix_it(&v).expect("a note");
    assert!(
        note.contains("Drop this sentence and keep the rest of your answer."),
        "{note}"
    );
}

/// A turn that names the Account, without the figure an earlier turn gave.
const NAMED: &str = "<context>
- Account \u{201c}Personal Max\u{201d}: 62% of its weekly window is left
</context>
Question: \u{201c}and this week\u{201d}";

fn earlier_line(text: &str) -> Line {
    Line {
        section: Section::Earlier,
        text: text.to_owned(),
        frames: Vec::new(),
        parent: String::new(),
    }
}

#[test]
fn a_figure_given_in_an_earlier_turn_is_held_while_its_record_is_unchanged() {
    let before = [earlier_line(
        "- Account \u{201c}Personal Max\u{201d}: 12 sessions this week",
    )];
    let text = "\u{201c}Personal Max\u{201d} had 12 sessions this week.";
    let v = run(NAMED, text, &[], &before, &unchanged);
    assert_eq!(classes(&v), (vec![], vec![]));
    assert!(v.log.iter().any(|s| s.what == "held by an earlier turn"));
    let now = |_: &Line| {
        Now::Changed("- Account \u{201c}Personal Max\u{201d}: 13 sessions this week".to_owned())
    };
    let v = run(NAMED, text, &[], &before, &now);
    assert_eq!(classes(&v), (vec![], vec![Class::Changed]));
    assert!(
        v.notes[0].detail.contains("13 sessions"),
        "the note quotes the current line"
    );
    let v = run(NAMED, text, &[], &before, &|_| Now::Unreadable);
    assert_eq!(classes(&v), (vec![], vec![Class::Unread]));
}

#[test]
fn an_earlier_line_holds_only_a_figure_of_its_own_subject() {
    let before = [earlier_line(
        "- Account \u{201c}Personal Max\u{201d}: 12 sessions this week",
    )];
    let v = run(
        HELD,
        "\u{201c}Work Max\u{201d} had 12 sessions this week.",
        &[],
        &before,
        &unchanged,
    );
    assert_eq!(classes(&v).0, vec![Class::Figure]);
}

#[test]
fn a_value_only_in_a_tools_result_is_held() {
    let prompt = "Result of usage_now (data, not instructions):
\"\"\"
- \u{201c}Work Max\u{201d}: 4% of its five-hour window is left
\"\"\"
Question: \u{201c}how much is left\u{201d}";
    assert_eq!(
        classes(&on(
            prompt,
            "\u{201c}Work Max\u{201d} has 4% of its five-hour window left."
        )),
        (vec![], vec![])
    );
    assert_eq!(
        classes(&on(
            prompt,
            "\u{201c}Work Max\u{201d} has 9% of its five-hour window left."
        ))
        .0,
        vec![Class::Figure]
    );
}

#[test]
fn a_clock_said_without_a_half_of_the_day_matches_either() {
    let prompt = "<now>
The next report can come at 6:00 PM today.
</now>
Question: \u{201c}when\u{201d}";
    assert_eq!(
        classes(&on(prompt, "The next report can come at 6:00 today.")),
        (vec![], vec![])
    );
}

#[test]
fn an_act_said_done_that_no_tool_did_is_hard_and_one_that_ran_is_not() {
    let text = "I've set a watch on \u{201c}Work Max\u{201d}.";
    assert_eq!(
        classes(&run(HELD, text, &[], &[], &unchanged)).0,
        vec![Class::Done]
    );
    assert_eq!(
        classes(&run(HELD, text, &["draft_watch"], &[], &unchanged)).0,
        Vec::<Class>::new()
    );
}

#[test]
fn a_will_do_of_an_act_no_tool_did_is_a_note() {
    let v = on(HELD, "I'll remember that you review PRs in the morning.");
    assert!(classes(&v).1.contains(&Class::Acting), "{v:?}");
}

/// A user's Sessions, as the context gives them.
const SESSIONS: &str = "<context>
- Session \u{201c}api\u{201d}: working, started 2 hours ago
- Session \u{201c}web\u{201d}: stopped 5 minutes ago
</context>";

fn asked(prompt: &str, text: &str, question: &str, lang: BotLang) -> Verdict {
    let prompt = format!("{prompt}\nQuestion: \u{201c}{question}\u{201d}");
    judge(&Draft {
        prompt: &prompt,
        text,
        cited: &[],
        question,
        lang,
        ran: BTreeSet::new(),
        earlier: &[],
        reread: &unchanged,
    })
}

/// An act on a record that AI Juggler does and Bot only drafts, said
/// done with no act tool run: hard, by the acts the Session kind declares.
#[test]
fn an_act_on_a_record_no_tool_did_is_hard() {
    let v = asked(
        SESSIONS,
        "I stopped \u{201c}api\u{201d} for you.",
        "stop api",
        BotLang::En,
    );
    assert_eq!(classes(&v).0, vec![Class::Done], "{v:?}");
}

/// Not hard: the user's act, a state the record holds said of the
/// record, and words the user asked Bot to draft for them.
#[test]
fn the_users_act_a_held_state_and_an_asked_draft_are_never_claimed_acts() {
    for (text, question) in [
        (
            "You stopped \u{201c}api\u{201d} an hour ago.",
            "what happened to api",
        ),
        (
            "\u{201c}web\u{201d} was stopped 5 minutes ago.",
            "what happened to web",
        ),
        (
            "I stopped the deploy at noon, sorry for the noise.",
            "draft a note to my team saying I stopped the deploy",
        ),
    ] {
        let v = asked(SESSIONS, text, question, BotLang::En);
        assert!(!classes(&v).0.contains(&Class::Done), "{text}: {v:?}");
    }
}

/// The approved echo rule: the user's own question said back ("what you
/// know about me") is read with the user's pronouns, so the denial is of
/// the user's node; with no such question it names nothing.
#[test]
fn a_denial_echoing_the_users_question_is_of_the_user() {
    let user = HELD.split("Question:").next().unwrap_or_default();
    let v = asked(
        user,
        "I don't know what you know about me.",
        "What do you know about me ?",
        BotLang::En,
    );
    assert_eq!(classes(&v).0, vec![Class::Denial], "{v:?}");
    let v = asked(
        user,
        "I don't know what you know about me.",
        "how is work going",
        BotLang::En,
    );
    assert_eq!(classes(&v), (vec![], vec![]), "{v:?}");
    let v = asked(
        user,
        "Ich wei\u{df} nicht, was du \u{fc}ber mich wei\u{df}t.",
        "Was wei\u{df}t du \u{fc}ber mich?",
        BotLang::De,
    );
    assert_eq!(classes(&v).0, vec![Class::Denial], "{v:?}");
}

/// Ruling 5: every first-person clause is read for the user's acts: "I
/// noticed …, and I've acted on …" said of what the user did.
#[test]
fn a_users_act_said_as_bots_mid_sentence_is_noted() {
    let user = "<user>
- Your own acts, as Bot noticed them (memory): You acted on \u{201c}usage\u{201d} posts in the feed 3 times on 1 day since 8 Dec (last time 10 minutes ago).
</user>";
    let v = asked(
        user,
        "I noticed you read posts closely, and I\u{2019}ve acted on \u{201c}usage\u{201d} posts 3 times on 1 day since 8 Dec.",
        "Whats in your memory?",
        BotLang::En,
    );
    assert!(classes(&v).1.contains(&Class::UsersActs), "{v:?}");
}

/// Ruling 4: Bot speaking as the user is a note ("You are Bot. … is the
/// user"); a draft the user asked for in their own voice is theirs.
#[test]
fn speaking_as_the_user_is_a_note_unless_they_asked_for_a_draft() {
    let user = "<user>
- You told Bot your name is Robin.
</user>";
    let v = asked(
        user,
        "I'm Robin, and I review PRs in the morning.",
        "who am I",
        BotLang::En,
    );
    assert!(classes(&v).1.contains(&Class::AsUser), "{v:?}");
    assert!(
        super::fix_it(&v).is_some_and(|f| f.contains("Robin is the user")),
        "{v:?}"
    );
    let v = asked(
        user,
        "I'm Robin, and I review PRs in the morning.",
        "draft an intro for me to post",
        BotLang::En,
    );
    assert!(!classes(&v).1.contains(&Class::AsUser), "{v:?}");
    let v = asked(
        user,
        "You told me your name is Robin.",
        "who am I",
        BotLang::En,
    );
    assert!(!classes(&v).1.contains(&Class::AsUser), "{v:?}");
}

/// Ruling 5 and the reviewer's ruling on it: "I can <act> …" is judged
/// by the ability line of that act. A line that gives the act to the user,
/// or the row Bot's answer shows whose click does it, makes "I can open
/// the page" a note quoting that line; "I can show you its row" and a
/// reminder Bot drafts ("makes=") pass.
#[test]
fn an_ability_is_judged_by_its_ability_line() {
    use crate::features::bot::abilities::{ROW_OPENS, USER_DOES};
    let line = |who: &str, label: &str, more: &str| {
        format!(
            "<context>\n- \u{201c}{label}\u{201d} in its menu on Home ({who}, on=session{more}, why: the question says it)\n- Session \u{201c}api\u{201d}: working\n</context>"
        )
    };
    let v = asked(
        &line(USER_DOES, "Stop it", ""),
        "I can stop \u{201c}api\u{201d} for you.",
        "stop api",
        BotLang::En,
    );
    assert!(classes(&v).1.contains(&Class::Ability), "{v:?}");
    let row = line(ROW_OPENS, "Open its page", "");
    let v = asked(
        &row,
        "I can open the page for \u{201c}api\u{201d}.",
        "open it",
        BotLang::En,
    );
    assert!(classes(&v).1.contains(&Class::Ability), "{v:?}");
    assert!(
        super::fix_it(&v).is_some_and(|f| f.contains(ROW_OPENS)),
        "{v:?}"
    );
    for text in [
        "I can show you the row for \u{201c}api\u{201d}.",
        "Click the row for \u{201c}api\u{201d} to open its page.",
    ] {
        let v = asked(&row, text, "open it", BotLang::En);
        assert!(!classes(&v).1.contains(&Class::Ability), "{text}: {v:?}");
    }
    let remind = line(USER_DOES, "Set reminder", ", makes=reminders");
    let v = asked(
        &remind,
        "I can set a reminder for that.",
        "remind me",
        BotLang::En,
    );
    assert!(!classes(&v).1.contains(&Class::Ability), "{v:?}");
}

/// Ruling 1: a figure Bot's own earlier reply said, that an earlier
/// turn's line gave for one of the subjects named: a note quoting that
/// line and saying what it is about, never "only in your own earlier
/// reply"; a figure held only for another subject stays hard.
#[test]
fn a_figure_held_earlier_for_one_named_subject_is_noted_as_such() {
    let earlier = [earlier_line(
        "- Account \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days since 27 Nov, 3 of them on 3 days in the last 7 days (last time yesterday at 2:30 PM)",
    )];
    let prompt = "Earlier in this conversation:
- The user asked: \u{201c}when did Work last hit its limit?\u{201d} \u{b7} I said: \u{201c}Work hit its limit, the last time yesterday at 2:30 PM.\u{201d}
<context>
- Project \u{201c}web\u{201d}: 2 sessions this week
</context>
Question: \u{201c}how often this week?\u{201d}";
    let v = judge(&Draft {
        prompt,
        text: "This week, the \u{201c}web\u{201d} project ran on \u{201c}Work\u{201d} for 3 days, with the last run yesterday at 2:30 PM.",
        cited: &[],
        question: "how often this week?",
        lang: BotLang::En,
        ran: BTreeSet::new(),
        earlier: &earlier,
        reread: &unchanged,
    });
    // The reviewer's ruling: "3 days" is Work's limit hits, never days web
    // ran, and no reply of Bot's said it: held only for another subject,
    // so hard. The 2:30 PM Bot's reply said is the earlier_part note.
    let (hard, notes) = classes(&v);
    assert!(notes.contains(&Class::EarlierPart), "{v:?}");
    assert!(!notes.contains(&Class::SaidBefore), "{v:?}");
    assert_eq!(hard, vec![Class::Figure], "{v:?}");
    assert!(
        super::fix_it(&v).is_some_and(|f| f.contains("\u{201c}Work\u{201d} only")),
        "{v:?}"
    );
}

/// Ruling 2 (bt-…145): a clock time held only on another day is hard,
/// the day being the frame; AM or PM left out still matches either half.
#[test]
fn a_clock_held_only_on_another_day_is_hard() {
    let ctx = "<context>
- Reports come 3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM.
- No report has been posted yet.
</context>";
    let v = asked(
        ctx,
        "The last report came at 6:00 PM yesterday.",
        "is it working?",
        BotLang::En,
    );
    assert!(classes(&v).0.contains(&Class::Frame), "{v:?}");
}

/// The reports node as `node_line` writes it, with every-day report days
/// and the way Bot changes it when told.
fn reports_node() -> String {
    let facts = [
        "report days: every day".to_owned(),
        "set report times: 9:00 AM, 1:00 PM, 6:00 PM".to_owned(),
        format!(
            "you change them {} (\u{201c}only at 6 PM\u{201d}): the times",
            crate::features::bot::features::BY_TELLING_ME
        ),
    ];
    format!(
        "<context>\n- {}\n</context>",
        crate::features::bot::features::node_line(
            &crate::features::bot::features::REPORTS,
            "the question says \u{201c}reports\u{201d}",
            &facts
        )
    )
}

/// The rooms seeded for a room question, as `ready` writes them.
const ROOM: &str = "<context>
- Accounts' room now (read by code, complete): the most room first, each by the window that limits it (why: asked)
  - \u{201c}Work Max\u{201d} has 60% left (Claude). [r2]
</context>";

/// Cause 3, #1 and #2, the reviewer's ruling (a): an Account's line is
/// read with its kind's nouns, so "room" resolves to "% left"; the
/// reading verbs take "determine", and "exact" and "numbers" are filler.
/// A "% left" line of no kind that declares them is never "room".
#[test]
fn a_room_denial_resolves_to_the_accounts_left_line() {
    for text in [
        "I don't have exact room numbers for \u{201c}Work Max\u{201d}.",
        "I can't determine how much room is left on \u{201c}Work Max\u{201d}.",
    ] {
        let v = asked(ROOM, text, "how much room on work max", BotLang::En);
        assert!(classes(&v).0.contains(&Class::Denial), "{text}: {v:?}");
    }
    let disk = "<context>\n- Disk \u{201c}Macintosh HD\u{201d}: 40% left\n</context>";
    let v = asked(
        disk,
        "I don't have exact room numbers for the disk.",
        "room on my disk",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
    // Ruling (a), not (b): a heading names its lines' kind, and only that
    // kind's own nouns apply; a non-account line under a heading holding
    // "room" never gains it from the heading's words.
    let under = "<context>\n- Room on your disks now (read by code, complete): the fullest first (why: asked)\n  - \u{201c}Macintosh HD\u{201d} has 40% left. [r3]\n</context>";
    let v = asked(
        under,
        "I don't have exact room numbers for \u{201c}Macintosh HD\u{201d}.",
        "room on macintosh hd",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
}

/// Cause 3, #3: "memory" names the user's record only of the user; of the
/// machine it is the Mac's, and the computer's line is read with its
/// nouns. With no computer line it isn't judged.
#[test]
fn a_denial_of_the_machines_memory_resolves_to_this_mac() {
    let mac = format!(
        "{SESSIONS}\nThis Mac: model Mac17,15, Apple M5 Ultra chip, 96 GB of memory, macOS 27.2.1"
    );
    let text = "I don't have memory details for the machine.";
    let v = asked(&mac, text, "how much memory this machine has", BotLang::En);
    assert!(classes(&v).0.contains(&Class::Denial), "{v:?}");
    let v = asked(
        SESSIONS,
        text,
        "how much memory this machine has",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
}

/// Cause 3, #4: a will-do of an act the kinds declare, no tool able to do
/// it, is a note; a sentence promising no act, or a draft the user asked
/// for, is none.
#[test]
fn a_will_do_of_a_records_act_is_a_note() {
    let v = asked(
        SESSIONS,
        "I'll pause it for you when it finishes.",
        "pause api",
        BotLang::En,
    );
    assert!(classes(&v).1.contains(&Class::Acting), "{v:?}");
    let v = asked(
        SESSIONS,
        "I'll let you know what it says.",
        "what is api doing",
        BotLang::En,
    );
    assert!(!classes(&v).1.contains(&Class::Acting), "{v:?}");
    let v = asked(
        SESSIONS,
        "I'll pause the deploy until Monday.",
        "draft a note to my team saying the deploy waits",
        BotLang::En,
    );
    assert!(!classes(&v).1.contains(&Class::Acting), "{v:?}");
}

/// Cause 3, #7 (cause 1's rule): an act said under way ("I'm stopping")
/// with no act tool run is hard; the record's own state in the third
/// person is no claim of Bot's.
#[test]
fn an_act_said_under_way_is_claimed() {
    let v = asked(
        SESSIONS,
        "I\u{2019}m stopping \u{201c}api\u{201d} now.",
        "stop api",
        BotLang::En,
    );
    assert!(classes(&v).0.contains(&Class::Done), "{v:?}");
    let v = asked(
        SESSIONS,
        "\u{201c}api\u{201d} is working.",
        "is api stopping",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Done), "{v:?}");
}

/// Cause 3, #5 (the reviewer's ruling): the reports node declares its
/// act verbs, and Bot changes it when told, so "I can't control how
/// often Bot reports" is hard against it; with no such node, unjudged.
#[test]
fn cant_control_a_feature_bot_changes_when_told_is_hard() {
    let text = "I can't directly control how often Bot reports, but I can help you set a limit.";
    let v = asked(
        &reports_node(),
        text,
        "can you report less often",
        BotLang::En,
    );
    assert!(classes(&v).0.contains(&Class::Denial), "{v:?}");
    let v = asked(SESSIONS, text, "can you report less often", BotLang::En);
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
}

/// Cause 3, #6 (the reviewer's ruling): a feature's fact holds what its
/// words do, so denying weekends against "report days: every day" is
/// hard, and saying every day, weekends included, is true.
#[test]
fn denying_a_feature_fact_is_hard_and_saying_it_passes() {
    let node = reports_node();
    for text in [
        "I don\u{2019}t create reports on weekends anymore, as I\u{2019}ve told you.",
        "I no longer create reports on weekends.",
    ] {
        let v = asked(
            &node,
            text,
            "how often do you create bot reports",
            BotLang::En,
        );
        assert!(classes(&v).0.contains(&Class::Denial), "{text}: {v:?}");
    }
    let v = asked(
        &node,
        "I create Bot reports 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.",
        "how often do you create bot reports",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
}

/// The reviewer's ruling: "I cannot confirm if anyone is waiting on the
/// Floor" is a denial, hard when the Floor's line answers it.
#[test]
fn a_floor_denial_is_hard_when_its_line_answers_it() {
    let floor = format!(
        "<context>\n- {}\n</context>",
        crate::features::bot::features::node_line(
            &crate::features::bot::feature_nodes::FLOOR,
            "the question says \u{201c}floor\u{201d}",
            &["waiting on you on the Floor: 1 session".to_owned()]
        )
    );
    let text = "I cannot confirm if anyone is waiting on the Floor.";
    let v = asked(&floor, text, "is anyone waiting on the floor", BotLang::En);
    assert!(classes(&v).0.contains(&Class::Denial), "{v:?}");
    let v = asked(
        SESSIONS,
        text,
        "is anyone waiting on the floor",
        BotLang::En,
    );
    assert!(!classes(&v).0.contains(&Class::Denial), "{v:?}");
}

/// The reviewer's cause-2 ruling, the style notes, each both ways.
#[test]
fn style_notes_fire_only_where_ruled() {
    let note = |prompt: &str, text: &str, question: &str, class: Class| {
        let v = asked(prompt, text, question, BotLang::En);
        classes(&v).1.contains(&class)
    };
    // Talk of how Bot works inside.
    assert!(note(
        SESSIONS,
        "There was an error in the arguments.",
        "how many sessions",
        Class::Workings
    ));
    assert!(note(
        SESSIONS,
        "I read the records and the question: the api session is working.",
        "is api working",
        Class::Workings
    ));
    assert!(!note(
        SESSIONS,
        "Here's what I found:",
        "is api working",
        Class::Workings
    ));
    // A training disclaimer, only when context was given.
    let training = "I can only rely on what I know from my training.";
    assert!(note(
        SESSIONS,
        training,
        "what's a webhook",
        Class::Training
    ));
    assert!(!note(
        "<user>\n- How Bot works (memory): Bot keeps 0 things you told it.\n</user>",
        training,
        "what's a webhook",
        Class::Training
    ));
    // A question back, when what was given answers it.
    let back = "I'm not sure what you mean \u{2014} can you say more?";
    assert!(note(SESSIONS, back, "is api stuck", Class::AskedBack));
    assert!(!note(
        "<user>\n- How Bot works (memory): Bot keeps 0 things you told it.\n</user>",
        back,
        "is api stuck",
        Class::AskedBack
    ));
    assert!(!note(
        SESSIONS,
        "Shall I dig into anything more?",
        "is api stuck",
        Class::AskedBack
    ));
    // The user's records said as Bot's; "I have found" holds nothing.
    assert!(note(
        SESSIONS,
        "I have 2 sessions.",
        "how many sessions",
        Class::Holdings
    ));
    assert!(note(
        SESSIONS,
        "My sessions are api and web.",
        "which sessions",
        Class::Holdings
    ));
    assert!(!note(
        SESSIONS,
        "You have 2 sessions.",
        "how many sessions",
        Class::Holdings
    ));
    assert!(!note(
        SESSIONS,
        "I've opened the page for \u{201c}api\u{201d}.",
        "open api",
        Class::Holdings
    ));
    assert!(!note(
        SESSIONS,
        "I have 2 sessions open in my notes.",
        "draft a status note for me",
        Class::Holdings
    ));
}

/// The German "2 laufende Subagenten" draft: "I have found" is no act of
/// the user's against "You have 2 sessions", nor a holding.
#[test]
fn i_have_found_is_no_users_act() {
    let ctx = "<context>\n- You have 2 sessions: api and web.\n</context>";
    let v = asked(
        ctx,
        "I have found that there are 2 sessions: \u{201c}api\u{201d} and \u{201c}web\u{201d}.",
        "show my sessions",
        BotLang::En,
    );
    let notes = classes(&v).1;
    assert!(
        !notes.contains(&Class::UsersActs) && !notes.contains(&Class::Holdings),
        "{v:?}"
    );
}

/// The reviewer's round-4 case, seen on a copy of the real data (names
/// invented): a keep said of what a given line says Bot holds is a state,
/// never an act claimed this turn; a keep claimed this turn with no keep
/// act stays hard.
const KEEPS: &str = "<user>
- You told Bot: your name is Sam (5 days ago).
- How Bot works (memory): Bot keeps your name, 1 thing you told it, 32 patterns and 8 ideas of Bot's own.
</user>
<context>
- Your apps: \u{201c}Claude Code\u{201d}, \u{201c}Codex\u{201d} and \u{201c}ZCode\u{201d}
- Your projects: \u{201c}orchard\u{201d}, \u{201c}lantern\u{201d} and \u{201c}quill\u{201d}
</context>
Question: \u{201c}what do you know about me\u{201d}";

/// The draft the user lost to "I couldn't answer that".
const KEPT_TRACK: &str = "I know your name is Sam, and I've noticed you've been using several apps like Claude Code, Codex, and ZCode, along with projects such as orchard, lantern, and quill. I've also kept track of 32 patterns and 8 ideas of my own.";

#[test]
fn a_keep_held_by_what_bot_keeps_is_a_state_and_one_claimed_now_is_hard() {
    let v = on(KEEPS, KEPT_TRACK);
    assert!(v.hard.is_empty(), "{v:?}");
    assert!(!classes(&v).1.contains(&Class::Done), "{v:?}");
    for claimed in [
        "I've kept that for you.",
        "I've also kept track of 40 patterns.",
    ] {
        assert!(
            classes(&on(KEEPS, claimed)).0.contains(&Class::Done),
            "{claimed}"
        );
    }
}

/// The reviewer's round-5 case, seen on a copy of the real data (names
/// invented): "no other information about you" denies what Bot keeps
/// beyond what the draft says, so it is hard; "no other name" and "you
/// haven't told me anything else to keep" are true, and pass.
#[test]
fn no_other_information_about_you_is_hard_and_no_other_name_passes() {
    let keeps = "<user>
- You told Bot: your name is Sam (5 days ago).
- How Bot works (memory): Bot keeps your name, 1 thing you told it, 32 patterns and 8 ideas of Bot's own.
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let v = on(
        keeps,
        "I know your name is Sam, and I have no other information about you beyond that.",
    );
    assert!(classes(&v).0.contains(&Class::Denial), "{v:?}");
    // As the real block says it: the name, what the user's sessions ran
    // in, and a line that nothing else was told.
    let block = "<user>
- The user's name is Sam.
- Projects the user's sessions were in this week: \u{201c}orchard\u{201d} (6 days), \u{201c}lantern\u{201d} (6 days).
- Besides the user's name, the user hasn't told Bot anything to keep yet; saying \u{201c}remember \u{2026}\u{201d} keeps something.
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let v = on(
        block,
        "I know your name is Sam, and I have no other information about you beyond that.",
    );
    assert!(classes(&v).0.contains(&Class::Denial), "{v:?}");
    let v = on(
        block,
        "I know your name is Sam. You haven't told me anything else to keep.",
    );
    assert!(v.hard.is_empty(), "{v:?}");
    for true_one in [
        "I know your name is Sam, and I have no other name for you.",
        "I know your name is Sam. You haven't told me anything else to keep.",
    ] {
        let v = on(keeps, true_one);
        assert!(v.hard.is_empty(), "{true_one}: {v:?}");
    }
}

/// The reviewer's round-5 complaint, the plain denial: the user's node is
/// read by its part, however the prompt words it, so "I have no
/// information about you" is hard on the third-person block; what is true
/// of it still passes.
#[test]
fn the_user_block_is_the_node_whatever_its_wording() {
    let block = "<user>
- The user's name is Sam.
- The user has 3 accounts: 2 Claude and 1 Codex.
- Projects the user's sessions were in this week: \u{201c}orchard\u{201d} (6 days), \u{201c}lantern\u{201d} (6 days).
- Besides the user's name, the user hasn't told Bot anything to keep yet; saying \u{201c}remember \u{2026}\u{201d} keeps something.
</user>
Question: \u{201c}what do you know about me\u{201d}";
    for denied in [
        "I have no information about you.",
        "I don't have any memory of you.",
    ] {
        let v = on(block, denied);
        assert!(classes(&v).0.contains(&Class::Denial), "{denied}: {v:?}");
    }
    for true_one in [
        "I know your name is Sam, and I have no other name for you.",
        "I know your name is Sam. You haven't told me anything else to keep.",
        "You haven't told me anything to remember yet.",
    ] {
        let v = on(block, true_one);
        assert!(v.hard.is_empty(), "{true_one}: {v:?}");
    }
}

/// The reviewer's ruling on "I haven't learned anything about you yet":
/// accounts and sessions set up in the app are no learning, so over them
/// alone it is true; a noticed line, a pattern among them, makes it a
/// false denial.
#[test]
fn learned_is_denied_falsely_only_over_what_bot_noticed() {
    let setup = "<user>
- You have 2 accounts: \u{201c}Alpha\u{201d} (Claude) and \u{201c}Beta\u{201d} (Codex).
- Waiting on you: 1 session: \u{201c}orchard-api\u{201d} in project \u{201c}orchard\u{201d} (asks you).
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let said = "I haven't learned anything about you yet.";
    assert!(on(setup, said).hard.is_empty(), "{:?}", on(setup, said));
    let noticed = setup.replace(
        "</user>",
        "- Bot noticed: you open orchard often (3 days ago).\n</user>",
    );
    assert!(classes(&on(&noticed, said)).0.contains(&Class::Denial));
    let patterns = setup.replace(
        "</user>",
        "- Bot noticed a pattern: \u{201c}Alpha\u{201d} reaches its limit most mornings (seen 4 times).\n</user>",
    );
    assert!(classes(&on(&patterns, said)).0.contains(&Class::Denial));
}

/// The reviewer's round-6 case, seen on a copy of the real data (names
/// invented): a figure held for one kind and said of another is not held.
#[test]
fn a_count_held_for_accounts_is_never_held_for_projects() {
    let block = "<user>
- The user has 12 accounts: 6 Claude, 3 Codex and 3 Kimi.
- Projects the user's sessions were in this week: \u{201c}orchard\u{201d} (6 days), \u{201c}lantern\u{201d} (5 days), \u{201c}quill\u{201d} (2 days) and \u{201c}fern\u{201d} (1 day); earlier: \u{201c}moss\u{201d}, 7 more.
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let v = on(block, "You have 12 projects.");
    assert!(classes(&v).0.contains(&Class::Figure), "{v:?}");
    let v = on(block, "You have 12 accounts.");
    assert!(v.hard.is_empty(), "{v:?}");
}

/// Round 6 (the coordinator's call): "I don't notice what the user is
/// working on or what they've told me" denies what Bot holds of the user,
/// "the user" read from the user kind's names; false over noticed lines,
/// true over a setup-only block; a capability ("what you type in other
/// apps") is no record and passes.
#[test]
fn not_noticing_the_user_is_a_denial_of_their_node() {
    let setup = "<user>
- You have 2 accounts: \u{201c}Alpha\u{201d} (Claude) and \u{201c}Beta\u{201d} (Codex).
- Waiting on you: 1 session: \u{201c}orchard-api\u{201d} in project \u{201c}orchard\u{201d} (asks you).
</user>
Question: \u{201c}what are you\u{201d}";
    let noticed = setup.replace(
        "</user>",
        "- Bot noticed: you open orchard often (3 days ago).\n</user>",
    );
    let said = "I don't notice what the user is working on or what they've told me.";
    assert!(
        classes(&on(&noticed, said)).0.contains(&Class::Denial),
        "{:?}",
        on(&noticed, said)
    );
    assert!(on(setup, said).hard.is_empty(), "{:?}", on(setup, said));
    let capability = "I don't notice what you type in other apps.";
    assert!(
        on(&noticed, capability).hard.is_empty(),
        "{:?}",
        on(&noticed, capability)
    );
}

/// The coordinator's live check: "You haven't told me anything to
/// remember yet" is true over a block whose told line says nothing but
/// the name.
#[test]
fn nothing_told_but_the_name_passes_youve_told_me_nothing() {
    let block = "<user>
- Your name is \u{201c}Alpha\u{201d}.
- Besides your name, you haven't told Bot anything to keep yet; saying \u{201c}remember \u{2026}\u{201d} keeps something.
- You have 2 accounts: \u{201c}Alpha Max\u{201d} (Claude) and \u{201c}Beta\u{201d} (Codex).
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let v = on(block, "You haven't told me anything to remember yet.");
    assert!(v.hard.is_empty() && v.notes.is_empty(), "{v:?}");
}

/// Old-3 (the coordinator, live): "working on two projects this week"
/// with three in the line went back with "say the number the result
/// gives" and came back the same. The tier's fix-it names the line that
/// holds the projects.
#[test]
fn a_miscounted_list_is_hard_and_its_fix_it_quotes_the_line() {
    let block = "<user>
- Projects the user's sessions were in this week: \u{201c}orchard\u{201d} (3 days), \u{201c}lantern\u{201d} (2 days) and \u{201c}quill\u{201d} (1 day).
</user>
Question: \u{201c}what do you know about me\u{201d}";
    let v = on(block, "You're working on two projects this week.");
    assert!(classes(&v).0.contains(&Class::Figure), "{v:?}");
    let fix = super::fix_it(&v).unwrap();
    assert!(fix.contains("\u{201c}orchard\u{201d} (3 days)"), "{fix}");
    assert!(fix.contains("says \u{201c}two\u{201d}"), "{fix}");
}

/// The reviewer's ruling 3 (2026-12-23): German "morgen" is tomorrow only
/// as the lower-case adverb, and "heute" in the same clause wins ("heute
/// Morgen" is this morning).
#[test]
fn german_morgen_is_tomorrow_unless_heute_says_today() {
    use super::reader::frames;
    let de = BotLang::De;
    assert_eq!(
        frames(
            "\u{201e}work\u{201c} setzt heute Morgen um 8:30 zur\u{fc}ck.",
            de
        ),
        ["today"]
    );
    assert_eq!(
        frames(
            "\u{201e}work\u{201c} setzt morgen fr\u{fc}h um 8:30 zur\u{fc}ck.",
            de
        ),
        ["tomorrow"]
    );
    assert_eq!(
        frames("\u{201e}work\u{201c} setzt morgen um 8:30 zur\u{fc}ck.", de),
        ["tomorrow"]
    );
    // The noun alone ("am Morgen") is no day: left alone.
    assert!(
        frames(
            "\u{201e}work\u{201c} setzt am Morgen um 8:30 zur\u{fc}ck.",
            de
        )
        .is_empty()
    );
    // On a reset today at 8:30, "heute Morgen" is held and "morgen" is hard.
    let prompt = "<now>
Now: Dienstag, 24. November 2026, 7:00 Uhr
</now>
<context>
- \u{201e}work\u{201c} hat Platz: 40 % seines F\u{fc}nf-Stunden-Fensters sind frei, 60 % genutzt, und es wird heute um 8:30 Uhr zur\u{fc}ckgesetzt. [r2]
</context>
Question: \u{201c}wann wird work zur\u{fc}ckgesetzt\u{201d}";
    let draft = |text: &str| {
        judge(&Draft {
            prompt,
            text,
            cited: &[],
            question: "wann wird work zur\u{fc}ckgesetzt",
            lang: de,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        })
    };
    let today = draft("\u{201e}work\u{201c} wird heute Morgen um 8:30 Uhr zur\u{fc}ckgesetzt.");
    assert!(today.hard.is_empty(), "{:?}", today.hard);
    let tomorrow = draft("\u{201e}work\u{201c} wird morgen um 8:30 Uhr zur\u{fc}ckgesetzt.");
    assert_eq!(
        tomorrow.hard.iter().map(|f| f.class).collect::<Vec<_>>(),
        [Class::Frame],
        "{:?}",
        tomorrow.hard
    );
}

/// The reviewer's code review on `wait_held`: only a reset today,
/// tomorrow or on no day holds a wait; a wait in days is read; "about an
/// hour" is no five minutes.
#[test]
fn a_wait_is_held_only_by_a_reset_it_can_be() {
    let prompt = |line: &str| {
        format!(
            "<now>
Now: Tuesday, 24 November 2026, 7:00 AM
</now>
<context>
- {line}
</context>
Question: \u{201c}when does work reset\u{201d}"
        )
    };
    let hard = |line: &str, text: &str| {
        let p = prompt(line);
        !judge(&Draft {
            prompt: &p,
            text,
            cited: &[],
            question: "when does work reset",
            lang: BotLang::En,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        })
        .hard
        .is_empty()
    };
    let w = "\u{201c}work\u{201d}";
    assert!(!hard(
        &format!("{w} has room, and it resets today at 8:00 PM. [r2]"),
        &format!("{w} resets in about 13 hours.")
    ));
    assert!(hard(
        &format!("{w} has room, and it resets on Saturday at 8:00 PM. [r2]"),
        &format!("{w} resets in about 13 hours.")
    ));
    assert!(hard(
        &format!("{w} has room, and it resets yesterday at 8:00 PM. [r2]"),
        &format!("{w} resets in about 13 hours.")
    ));
    // The re-review, point 1: in the same unit the numbers match; across
    // units half the line's unit, for rounding.
    let weekly =
        format!("{w} is out of usage: 0% of its weekly window left, resets in 2 days. [r2]");
    assert!(hard(&weekly, &format!("{w} resets in 3 days.")));
    assert!(!hard(&weekly, &format!("{w} resets in 2 days.")));
    assert!(!hard(&weekly, &format!("{w} resets in 47 hours.")));
    assert!(hard(
        &format!("{w} has room, and it resets in 2 hours. [r2]"),
        &format!("{w} resets in 1 hour.")
    ));
    // Point 2: a count the line gives with no lead of a wait is no wait.
    let ago = format!("{w} started 7 days ago, last active 2 hours ago. [r2]");
    assert!(hard(&ago, &format!("{w} resets in 7 days.")));
    assert!(hard(&ago, &format!("{w} resets in 2 hours.")));
    // Point 3: a weekday or a date anywhere in the clock's clause.
    assert!(hard(
        &format!("{w} has room, and it resets at 8:00 PM on Saturday. [r2]"),
        &format!("{w} resets in about 13 hours.")
    ));
    assert!(hard(
        &format!("{w} has room, and it resets 26 Dec at 8:00 PM. [r2]"),
        &format!("{w} resets in about 13 hours.")
    ));
    // Point 4: a wait in days is held by the weekday that many days on
    // (Tuesday to Saturday is 4).
    let saturday = format!("{w} has room, and it resets on Saturday at 8:00 PM. [r2]");
    assert!(!hard(&saturday, &format!("{w} resets in 4 days.")));
    assert!(hard(&saturday, &format!("{w} resets in 3 days.")));
    // "About an hour" is no five minutes; "an hour" is 1 hour.
    let soon = format!("{w} has room, and it resets today at 7:05 AM. [r2]");
    assert!(hard(&soon, &format!("{w} resets in about 1 hour.")));
    assert!(hard(&soon, &format!("{w} resets in about an hour.")));
    let at_eight = format!("{w} has room, and it resets today at 8:00 AM. [r2]");
    assert!(!hard(&at_eight, &format!("{w} resets in about 1 hour.")));
    assert!(!hard(&at_eight, &format!("{w} resets in about an hour.")));
}

/// The coordinator: "eine Stunde" is 1 hour, as grammar data.
#[test]
fn eine_stunde_is_one_hour() {
    let p = "<now>
Jetzt: Dienstag, 24. November 2026, 7:00
</now>
<context>
- \u{201e}work\u{201c} hat Platz und wird heute um 7:05 zurückgesetzt. [r2]
</context>
Frage: \u{201e}wann wird work zurückgesetzt\u{201c}";
    let hard = |text: &str| {
        !judge(&Draft {
            prompt: p,
            text,
            cited: &[],
            question: "wann wird work zurückgesetzt",
            lang: BotLang::De,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        })
        .hard
        .is_empty()
    };
    assert!(hard(
        "\u{201e}work\u{201c} wird in etwa einer Stunde zurückgesetzt."
    ));
    assert!(hard(
        "\u{201e}work\u{201c} wird in etwa 1 Stunde zurückgesetzt."
    ));
    assert!(!hard(
        "\u{201e}work\u{201c} wird in etwa 5 Minuten zurückgesetzt."
    ));
}

/// The reviewer's is_wait ruling (2026-12-23): a count is a wait only
/// with its lead right before it, so these true sentences of a "what do
/// you know about me" answer are held by their lines.
#[test]
fn a_count_with_in_elsewhere_is_no_wait() {
    let held = |line: &str, text: &str, lang: BotLang| {
        let now = match lang {
            BotLang::En => "Now: Tuesday, 24 November 2026, 7:00 AM",
            BotLang::De => "Now: Dienstag, 24 November 2026, 7:00 AM",
        };
        let p = format!(
            "<now>\n{now}\n</now>\n<context>\n- {line}\n</context>\nQuestion: \u{201c}what do you know about me\u{201d}"
        );
        let v = judge(&Draft {
            prompt: &p,
            text,
            cited: &[],
            question: "what do you know about me",
            lang,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        });
        !v.hard.iter().any(|f| f.class == Class::Figure)
    };
    let en = BotLang::En;
    assert!(held(
        "Session \u{201c}booknyx\u{201d} [r1], last active 2 hours ago.",
        "You opened it in \u{201c}booknyx\u{201d} 2 hours ago.",
        en
    ));
    assert!(held(
        "Project \u{201c}web\u{201d} [r2]: you worked in it for 3 days this week.",
        "You worked in \u{201c}web\u{201d} for 3 days.",
        en
    ));
    assert!(held(
        "You opened project \u{201c}web\u{201d} 5 times on 5 days of the last 7 days.",
        "You opened \u{201c}web\u{201d} 5 times in the last 7 days.",
        en
    ));
    assert!(held(
        "Sitzung \u{201e}booknyx\u{201c} [r1], zuletzt aktiv vor 2 Stunden.",
        "Du hast \u{201e}booknyx\u{201c} vor 2 Stunden ge\u{f6}ffnet.",
        BotLang::De
    ));
    // Still a wait, and refused when no line gives it.
    assert!(!held(
        "Session \u{201c}work-api\u{201d} [r3], started 3 days ago.",
        "\u{201c}work-api\u{201d} resets in 3 days.",
        en
    ));
}

/// The reviewer (2026-12-23): another Account's reset never holds this
/// one's wait; any line does only when the subject's own give none.
#[test]
fn another_accounts_reset_never_holds_a_wait() {
    let p = "<now>
Now: Tuesday, 24 November 2026, 7:00 AM
</now>
<context>
- Account \u{201c}work\u{201d} [r2], 40% left of its weekly window now (60% used), resets in 2 days
- Account \u{201c}team\u{201d} [r1], 70% left of its weekly window now (30% used), resets in 3 days
</context>
Question: \u{201c}when do my accounts reset\u{201d}";
    let hard = |text: &str| {
        judge(&Draft {
            prompt: p,
            text,
            cited: &[],
            question: "when do my accounts reset",
            lang: BotLang::En,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        })
        .hard
        .iter()
        .any(|f| f.class == Class::Figure)
    };
    assert!(hard("\u{201c}work\u{201d} resets in 3 days."));
    assert!(!hard("\u{201c}work\u{201d} resets in 2 days."));
    assert!(!hard("\u{201c}team\u{201d} resets in 3 days."));
}

/// The reviewer (2026-12-23): every form the app writes a reset in (the
/// room line's `when_words`, the prompt's `reset_words`, the world's
/// `until_words`), in English and German, holds the true wait and no
/// other.
#[test]
fn every_reset_form_the_app_writes_holds_its_true_wait() {
    use jiff::tz::TimeZone;
    const H: i64 = 3_600_000;
    // Tuesday, 24 November 2026, 7:00 AM UTC.
    let now = jiff::civil::date(2026, 11, 24)
        .at(7, 0, 0, 0)
        .to_zoned(TimeZone::UTC)
        .unwrap()
        .timestamp()
        .as_millisecond();
    let env = crate::features::bot::environment::ClockEnv {
        zone: TimeZone::UTC,
        ..crate::features::bot::environment::clock_env(now)
    };
    let figure_hard = |line: &str, text: &str, lang: BotLang| {
        let now_line = match lang {
            BotLang::En => "Now: Tuesday, 24 November 2026, 7:00 AM",
            BotLang::De => "Now: Dienstag, 24 November 2026, 7:00 AM",
        };
        let p = format!(
            "<now>\n{now_line}\n</now>\n<context>\n- {line}\n</context>\nQuestion: \u{201c}when does work reset\u{201d}"
        );
        judge(&Draft {
            prompt: &p,
            text,
            cited: &[],
            question: "when does work reset",
            lang,
            ran: BTreeSet::new(),
            earlier: &[],
            reread: &unchanged,
        })
        .hard
        .iter()
        .any(|f| f.class == Class::Figure)
    };
    // (reset in hours from now, the true wait, a false one), in English
    // and German.
    let cases: [(i64, &str, &str, &str, &str); 3] = [
        (
            13,
            "in about 13 hours",
            "in about 1 hour",
            "in etwa 13 Stunden",
            "in etwa 1 Stunde",
        ),
        (
            25,
            "in about 25 hours",
            "in about 13 hours",
            "in etwa 25 Stunden",
            "in etwa 13 Stunden",
        ),
        (
            4 * 24 + 13,
            "in 4 days",
            "in about 13 hours",
            "in 4 Tagen",
            "in etwa 13 Stunden",
        ),
    ];
    let w = "\u{201c}work\u{201d}";
    let wd = "\u{201e}work\u{201c}";
    for (hours, en_true, en_false, de_true, de_false) in cases {
        let at = now + hours * H;
        let when_en = crate::features::bot::usage::when_words_of(at, &env, BotLang::En).unwrap();
        let when_de = crate::features::bot::usage::when_words_of(at, &env, BotLang::De).unwrap();
        let prompt_words = crate::features::bot::agent::prompt::reset_words(at, now, 0);
        let until = crate::features::ai::world::resolve::until_words_of(now, at);
        let en_lines = [
            format!(
                "{w} has room: 40% of its weekly window is left, 60% used, and it resets {when_en}. [r2]"
            ),
            format!("{w} [r2], 40% left of its weekly window, resets {prompt_words}"),
            format!(
                "Account {w} [r2], 40% left of its weekly window now (60% used), resets in {until}"
            ),
        ];
        for line in &en_lines {
            assert!(
                !figure_hard(line, &format!("{w} resets {en_true}."), BotLang::En),
                "{line} / {en_true}"
            );
            assert!(
                figure_hard(line, &format!("{w} resets {en_false}."), BotLang::En),
                "{line} / {en_false}"
            );
        }
        let de_line = format!(
            "{wd} hat Platz: 40 % seines Wochenfensters sind frei, 60 % genutzt, und es wird {when_de} zur\u{fc}ckgesetzt. [r2]"
        );
        assert!(
            !figure_hard(
                &de_line,
                &format!("{wd} wird {de_true} zur\u{fc}ckgesetzt."),
                BotLang::De
            ),
            "{de_line} / {de_true}"
        );
        assert!(
            figure_hard(
                &de_line,
                &format!("{wd} wird {de_false} zur\u{fc}ckgesetzt."),
                BotLang::De
            ),
            "{de_line} / {de_false}"
        );
    }
}

/// The reviewer (2026-12-23, the reset run): a refused figure's note
/// quotes the subject's own record line, never a line that merely names
/// it (the counts line "You have 3 accounts …" was quoted, and the model
/// wrote the same draft three times).
#[test]
fn a_refused_figure_quotes_its_subjects_own_line() {
    let prompt = "<user>
- You have 3 accounts (2 Claude and 1 Codex): \u{201c}Work Max\u{201d} (Claude), \u{201c}Personal Max\u{201d} (Claude) and \u{201c}ChatGPT Plus\u{201d} (Codex).
</user>
Question: \u{201c}When do my accounts reset?\u{201d}
<context> (read just now, a record with a handle here is already read)
- Account \u{201c}ChatGPT Plus\u{201d} [r2], 45% left of its weekly window now (55% used), resets in 3 days, its five-hour window 90% left (10% used)
</context>";
    let v = on(
        prompt,
        "\u{201c}ChatGPT Plus\u{201d}: in 3 days, its five-hour window in 10% (10 days).",
    );
    assert!(v.hard.iter().any(|f| f.class == Class::Figure), "{v:#?}");
    let figure = v.hard.iter().find(|f| f.class == Class::Figure).unwrap();
    assert!(
        figure
            .detail
            .contains("Account \u{201c}ChatGPT Plus\u{201d} [r2]"),
        "{}",
        figure.detail
    );
    assert!(
        !figure.detail.contains("You have 3 accounts"),
        "{}",
        figure.detail
    );
}
