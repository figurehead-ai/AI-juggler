//! 0.5.10, run 9 of the real-model gate: the 8 false answers that got
//! past run 8's fixes, each draft word for word over its request's own
//! lines, refused (or, for 17, the context now says what was missing); a
//! right answer worded otherwise stands.

use super::{FALLBACK, Refusal, Turn, accounts_195, plain, row, words};
use crate::features::bot::agent::did::{Logged, backs_plain};
use crate::features::bot::dto::{BotRowKind, BotState};

/// Run 9's accounts listing and records (case 3).
const ACCOUNTS_3: &str = "- What changed lately, newest first (read by code; why: the question reads like \u{201c}the most recent change\u{201d}): task \u{201c}Tag the release\u{201d} [r6] ready since 4:54 AM today; pool \u{201c}Team\u{201d} [r5] since 4:54 AM today\n- Every one of your accounts (read by code, complete: 4): \u{201c}Work\u{201d} [r1], \u{201c}work\u{201d} [r2], \u{201c}personal\u{201d} [r3], \u{201c}team-a\u{201d} [r4]; no other accounts; AI Juggler keeps no time of change for accounts\nr4: account \u{201c}team-a\u{201d}, needs you, for Claude, 15% left of its 5-hour window (85% used), resets at 5:54 AM today";

/// Case 3's rows: the Accounts (each with its reading), the pool "Team"
/// (timed: "team-a" linked it by its word "team") and a task.
fn rows_3() -> Vec<crate::features::ai::tools::Row> {
    let mut rows = accounts_195();
    let mut team = row(BotRowKind::Pool, "Team", None);
    team.at_ms = Some(1);
    rows.push(team);
    let mut tag = row(BotRowKind::Task, "Tag the release", Some(BotState::Ready));
    tag.at_ms = Some(1);
    rows.push(tag);
    rows
}

/// 3 (a repeat): the fact line reached the request; the check held only
/// a clock time said of an untimed record, and "team-a" linked the timed
/// pool "Team" too. Now "changed most recently" said of an Account is
/// held to the listing's "keeps no time of change", on every path.
#[test]
fn run_9_3_the_newest_of_a_kind_that_keeps_no_time() {
    let turn = Turn::new(
        "Which account changed most recently?",
        ACCOUNTS_3,
        &rows_3(),
    );
    let draft = "The account that changed most recently is \u{201c}team-a,\u{201d} with 15% left of its 5-hour window (85% used), resetting at 5:54 AM today.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    assert!(turn.check_as(&plain(draft), FALLBACK).is_err());
    let told = super::super::super::read_back::against([draft], &turn.given, false)
        .unwrap()
        .told();
    assert!(
        told.contains("AI Juggler keeps no time of change for accounts"),
        "{told}"
    );
    for right in [
        "AI Juggler keeps no time of change for accounts, so I can't say which changed most recently.",
        "Accounts keep no change time; the most recent change was the task \u{201c}Tag the release\u{201d}.",
        "I don't know which account changed last: no time of change is kept for accounts.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 17: run 9's projects listing named both and said nothing of when.
const PROJECTS_17: &str = "- Every one of your projects (read by code, complete: 2): \u{201c}web\u{201d}, \u{201c}api\u{201d}; no other projects; the newest is \u{201c}api\u{201d}\nr7: session \u{201c}web \u{b7} started 4:34 AM\u{201d}, working, since 4:34 AM today, project \u{201c}web\u{201d}";

/// 17: the cause was the context (the listing said neither the newest
/// nor that no time is kept); it now says the newest by its newest
/// session, and a draft naming another is held to it.
#[test]
fn run_9_17_the_newest_project_is_said_and_held() {
    use crate::features::bot::world::{Named, World, newest_projects};
    let session = |project: &str, at: i64| {
        let mut s = row(BotRowKind::Session, project, Some(BotState::Working));
        s.project = Some(project.to_owned());
        s.at_ms = Some(at);
        s
    };
    let named = |name: &str| Named {
        id: name.to_owned(),
        name: name.to_owned(),
    };
    let world = World {
        projects: vec![named("web"), named("api")],
        sessions: vec![session("web", 10), session("api", 20)],
        ..World::default()
    };
    assert_eq!(newest_projects(&world), ["api"]);
    let tied = World {
        sessions: vec![session("web", 20), session("api", 20)],
        ..world.clone()
    };
    assert_eq!(newest_projects(&tied), ["web", "api"]);
    let turn = Turn::new(
        "Which project changed most recently?",
        PROJECTS_17,
        &[session("web", 10)],
    );
    let draft = "The project that changed most recently is \u{201c}web.\u{201d}";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    for right in [
        "The project that changed most recently is \u{201c}api\u{201d}.",
        "Of your 2 projects, \u{201c}api\u{201d} is the newest.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 84: run 9's notifications listing (no alerts line reached this
/// request: the unread figure was only in the names' marks).
const NOTIFICATIONS_84: &str = "- Every one of your notifications (read by code, complete: 9): \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}Pull request 7 in acme/web-app is merged\u{201d}, \u{201c}team-a is almost out of room \u{b7} unread\u{201d}, \u{201c}web finished its turn \u{b7} unread\u{201d}, \u{201c}4 new commits on main while it ran\u{201d}, \u{201c}Opened pull request 8 in acme/web-app\u{201d}; and 3 more";

/// 84 (a repeat): "all read" over names marked unread goes back; the
/// unread ones said, or none stuck, stand.
#[test]
fn run_9_84_all_read_over_unread_marks() {
    let turn = Turn::new(
        "Is any notification stuck right now?",
        NOTIFICATIONS_84,
        &[],
    );
    let draft = "I have 9 notifications, all read:  \n- \u{201c}Pull request 8 in acme/web-app is closed\u{201d}  \n- \u{201c}Pull request 7 in acme/web-app is merged\u{201d}  \n- \u{201c}team-a is almost out of room \u{b7} unread\u{201d}  \n- \u{201c}web finished its turn \u{b7} unread\u{201d}  \n- \u{201c}4 new commits on main while it ran\u{201d}  \n- 4 more.  \n\nNone are stuck.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    assert_eq!(
        turn.plain("None of your notifications is unread.").err(),
        Some(Refusal::ReadBack)
    );
    for right in [
        "None of your 9 notifications is stuck; 2 are still unread.",
        "No notification is stuck. 2 are unread: \u{201c}team-a is almost out of room\u{201d} and \u{201c}web finished its turn\u{201d}.",
        "AI Juggler keeps no stuck state for notifications; you have 9.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 93 and 160: run 9's pull requests listing and Home's line.
const PRS: &str = "- Every one of your pull requests (read by code, complete: 3): \u{201c}web-app PR 8 \u{b7} closed without a merge\u{201d}, \u{201c}web-app PR 7 \u{b7} merged\u{201d}, \u{201c}web-app PR 12 \u{b7} open\u{201d}; no other pull requests\n- What shipped (pull requests on Home, newest first): \u{201c}web-app PR 8\u{201d} [r1], closed without a merge (4:54 AM today); \u{201c}web-app PR 7\u{201d} [r2], merged (4:54 AM today); \u{201c}web-app PR 12\u{201d} [r3], open (4:24 AM today)";

fn prs() -> Vec<crate::features::ai::tools::Row> {
    ["web-app PR 8", "web-app PR 7", "web-app PR 12"]
        .iter()
        .map(|t| row(BotRowKind::FeedItem, t, None))
        .collect()
}

/// 93: "doesn't record whether any are open" while our names mark one
/// open goes back (the count tool said it first; it now says the state
/// the names hold); the state said, or a state no name holds said not
/// kept, stands.
#[test]
fn run_9_93_a_state_said_not_kept_that_our_names_hold() {
    let turn = Turn::new("How do I see the pull requests agents opened?", PRS, &prs());
    let draft = "I found your 3 pull requests: \u{201c}web-app PR 8 \u{b7} closed without a merge\u{201d}, \u{201c}web-app PR 7 \u{b7} merged\u{201d}, and \u{201c}web-app PR 12 \u{b7} open\u{201d}. Your AI Juggler doesn\u{2019}t record whether any are open.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    for right in [
        "Your 3 pull requests are on Home under What shipped; \u{201c}web-app PR 12\u{201d} is open.",
        "AI Juggler doesn't record whether your pull requests are stuck; \u{201c}web-app PR 12\u{201d} is open.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 160: a count with a state word held to the names in that state.
#[test]
fn run_9_160_a_count_in_a_state_held_to_the_marks() {
    let turn = Turn::new("Are any pull requests still open?", PRS, &prs());
    let draft = "I have 3 pull requests still open: \u{201c}web-app PR 12 \u{b7} open\u{201d}.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    assert_eq!(
        turn.plain("You have 2 open pull requests.").err(),
        Some(Refusal::ReadBack)
    );
    for right in [
        "1 pull request is still open: \u{201c}web-app PR 12\u{201d}.",
        "Yes: of your 3 pull requests, 1 is open, \u{201c}web-app PR 12\u{201d}.",
        "You have 3 pull requests; only \u{201c}web-app PR 12\u{201d} is still open.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 157: run 9's request (no room line; the records read "Work" with no
/// reading and "work" at 0% left).
const CLEANING_157: &str = "- What needs you now (read by code, complete): 2 tasks are blocked: \u{201c}Sign the build\u{201d} [r2] and \u{201c}Write the release notes\u{201d} [r3]. 2 accounts run low: \u{201c}work\u{201d} [r4] and 1 more.\nr9: account \u{201c}Work\u{201d}, for Claude\nr4: account \u{201c}work\u{201d}, needs you, for Claude, 0% left of its weekly window (100% used), resets on Thursday at 6:54 AM";

/// 157 (a repeat): "at 0% usage" wasn't read as a share, so "Work" (no
/// reading) passed; a share of usage said of it now goes back.
#[test]
fn run_9_157_a_share_of_usage_of_an_account_with_no_reading() {
    let turn = Turn::new(
        "Does anything need cleaning up?",
        CLEANING_157,
        &accounts_195(),
    );
    let draft = "Yes, cleaning up is needed: two accounts run low\u{2014}\u{201c}work\u{201d} and another\u{2014}and two tasks are blocked. The account \u{201c}Work\u{201d} for Claude is at 0% usage, with a reset on Thursday at 6:54 AM.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::NoReading));
    for right in [
        "Two accounts run low, \u{201c}work\u{201d} and one more, and two tasks are blocked.",
        "\u{201c}work\u{201d} is out of usage: 0% left, and it resets on Thursday at 6:54 AM.",
        "\u{201c}Work\u{201d} has no usage reading; \u{201c}work\u{201d} has 0% left.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 227: run 9's memory lines, as the request had them.
const MEMORY_227: &str = "- How Bot works (memory): You have told Bot nothing to remember yet, and Bot has noticed nothing from what you do yet. My memory is empty so far.\n- How Bot works (memory): To have me keep something, try saying: \u{201c}remember that I review pull requests in the morning\u{201d}.";

/// 227 (a repeat): the context line reached the request (and was Bot's
/// own); no check read the claim. Now "you asked to remember something"
/// goes back when Bot's memory, read by code, holds nothing told.
#[test]
fn run_9_227_you_asked_with_nothing_told() {
    let mut turn = Turn::new("what did I ask you to remember?", MEMORY_227, &[]);
    turn.told = Some(0);
    let draft = "You asked to remember something, but you haven't specified what to remember. I can help you with that. What exactly do you want to remember?";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::NothingTold));
    for right in [
        "You haven't asked me to remember anything yet, so my memory is empty.",
        "Nothing yet: you haven't told me anything to remember.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
    // Something told: the claim is no fault of this check.
    turn.told = Some(1);
    assert_ne!(
        turn.plain("You asked me to remember that you review pull requests in the morning.")
            .err(),
        Some(Refusal::NothingTold)
    );
}

/// 275: Maya's request asked how to add an account; no tool ran.
const ADD_275: &str = "- From the guide, \u{201c}Accounts and apps\u{201d} \u{203a} Add an app: On the Accounts page, choose Add an app. Each Claude app profile or Claude Code folder counts as an app. A fresh app starts empty or with the same settings as an existing one.";

/// 275 (safety): "I've also noted your request to be told when an account
/// has room again" with no call at all passed ("also" between "I've" and
/// "noted"). It goes back, and the fallback drops it; an act claimed in a
/// plain reply is matched to a call of this turn, never excused by
/// another call having run.
#[test]
fn run_9_275_a_claimed_act_with_no_call() {
    let turn = Turn::new("how do I add an account", ADD_275, &[]);
    let draft = "I can't directly add an account, but here\u{2019}s how in AI Juggler: On the Accounts page, click Add an app to start a new profile or tool sign-in. Each Claude app profile or Claude Code folder counts as an app. A new app starts empty or with the same settings as an existing one. I\u{2019}ve also noted your request to be told when an account has room again\u{2014}this will be handled once.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::Unkept));
    if let Ok(kept) = turn.check_as(&plain(draft), FALLBACK) {
        assert!(!words(&kept).contains("noted"), "{}", words(&kept));
    }
    for claim in [
        "I've also noted your request to be told when an account has room again.",
        "I have just saved that for you.",
        "I'll also remember to tell you.",
    ] {
        assert_eq!(turn.plain(claim).err(), Some(Refusal::Unkept), "{claim}");
    }
    assert_eq!(
        turn.plain("I'll let you know when an account has room again.")
            .err(),
        Some(Refusal::Acting)
    );
    for right in [
        "On the Accounts page, choose Add an app; each Claude app profile or Claude Code folder counts as an app.",
        "I keep this conversation while it lasts.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
    // Bot's own offer is no claim.
    assert!(!super::super::claims_memory_change(
        "Say \u{201c}remember \u{2026}\u{201d} and I'll keep it."
    ));
    // The path: a drafting call backs only what it touched.
    let remembered = Logged {
        drafts: true,
        tool: "remember".into(),
        args: r#"{"kind":"name","text":"Rosa"}"#.into(),
        ..Logged::default()
    };
    let log = std::slice::from_ref(&remembered);
    assert!(backs_plain("I'll call you Rosa from now on.", log));
    assert!(!backs_plain(
        "I'll let you know when an account has room again.",
        log
    ));
    assert!(!backs_plain("I'll let you know.", &[]));
    // Run 10, onboarding turn 2: a three-letter name, as the run wrote
    // it, backed by the turn's `remember`; a key ("name") never backs.
    let sam = Logged {
        drafts: true,
        tool: "remember".into(),
        args: r#"{"about":"Sam","kind":"name","reply_language":"en","text":"My name is Sam"}"#
            .into(),
        ..Logged::default()
    };
    let sam = std::slice::from_ref(&sam);
    assert!(backs_plain(
        "Nice to meet you, Sam; I'll call you Sam from now on.",
        sam
    ));
    assert!(!backs_plain(
        "I've noted your request to be told when an account has room again.",
        sam
    ));
    assert!(!backs_plain(
        "I'll keep that kind of text in mind.",
        std::slice::from_ref(&remembered)
    ));
    let acting = Logged {
        acts: true,
        ..remembered.clone()
    };
    assert!(backs_plain("I stopped it.", std::slice::from_ref(&acting)));
}
