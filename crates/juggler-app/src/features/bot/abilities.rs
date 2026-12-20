//! 0.5.7 (P3, the coordinator's steer: "Bot's abilities as data, ranked
//! like the rest"): every action the user has in AI Juggler, where it is
//! and whether Bot can do it now, as smart context. One row per action of
//! the app's own registry (`ui/src/lib/action-specs*.ts`, each item's
//! menu, the ⌘K panel's actions too), by the label the user sees, plus the
//! few controls a screen holds outside a menu (Home's **Showing:** filter,
//! pairing a Mac). A test holds the table to the registry, both ways, so
//! it can't drift from the app.
//!
//! Each row carries what it does in the user's words; the whole question
//! is held against them (its meaning, from the engine's embeddings on this
//! Mac, and its words), and only the actions it touches come in, never the
//! list. The answer's shape stays one rule in the instructions: what Bot
//! can't do yet, and where the user does it.
//!
//! Bot reads in 0.5: it does none of these (`acting`); a row says so, so
//! "move login to team B" is answered "I can't switch accounts yet:
//! **Switch account…** in the session's menu".

use super::dto::BotLang;
use super::meaning::{self, Anchors};
use super::model::BotModel;

/// One action the user has.
#[derive(Debug, Clone, Copy)]
pub struct Ability {
    /// Unique: its menu's item kind and the registry's id
    /// (`session.stop`), or `screen.…` for a control outside a menu.
    pub key: &'static str,
    /// The label the user sees.
    pub label: &'static str,
    /// Where it is, in Bot's words.
    pub place: &'static str,
    /// What it does, each a way the user says it (ranked against the
    /// question).
    pub words: &'static [&'static str],
    /// Whether Bot can do it for the user now (0.5: none; 0.6 acts).
    pub bot_does: bool,
}

const SESSION_MENU: &str =
    "in the session's menu (right-click its row on Home or in the sidebar, or \u{2318}K)";
const HISTORY_MENU: &str = "in an ended session's menu on History";
const CONVERSATION_MENU: &str =
    "in the session's menu (right-click its row on Home or in the sidebar, or \u{2318}K)";
const PROJECT_MENU: &str = "in the project's menu (right-click it under Projects, or on its page)";
const APP_MENU: &str = "in the app's menu on Apps";
const ACCOUNT_CARD: &str = "on the account's card on Accounts";
const TOOL_MENU: &str = "in the tool's menu";
/// `{computer}`: the platform's computer noun, filled in by [`line`]
/// (D-52's seam: "This Mac" on a Mac).
const THIS_MAC_ROW: &str = "on a process's row on This {computer}";
const POOL_CARD: &str = "on the pool's card on Pools";

const fn act(
    key: &'static str,
    label: &'static str,
    place: &'static str,
    words: &'static [&'static str],
) -> Ability {
    Ability {
        key,
        label,
        place,
        words,
        bot_does: false,
    }
}

/// Every action, the registry's order.
pub const ABILITIES: [Ability; 77] = [
    // Bot's own acts: it keeps and forgets what the user tells it.
    Ability {
        key: "bot.remember",
        label: "remember",
        place: "here: tell me (\u{201c}remember \u{2026}\u{201d})",
        words: &[
            "remember a note",
            "keep a nickname for a session",
            "note this down for later",
        ],
        bot_does: true,
    },
    Ability {
        key: "bot.forget",
        label: "forget",
        place: "here: tell me (\u{201c}forget \u{2026}\u{201d}), or on What Bot remembers",
        words: &["forget a note", "drop a nickname", "stop remembering that"],
        bot_does: true,
    },
    // An ended session (History).
    act(
        "history.open",
        "Open its page",
        HISTORY_MENU,
        &["open an ended session's page", "see an old session"],
    ),
    act(
        "history.continue",
        "Switch account\u{2026}",
        HISTORY_MENU,
        &[
            "carry an ended session over to another account or app",
            "continue an old conversation on another plan",
        ],
    ),
    act(
        "history.replay",
        "Replay",
        HISTORY_MENU,
        &[
            "replay an ended session",
            "watch what an old session did again",
        ],
    ),
    act(
        "history.archive",
        "Archive",
        HISTORY_MENU,
        &[
            "archive an ended session",
            "unarchive an old session",
            "tidy up history",
        ],
    ),
    act(
        "history.delete",
        "Delete\u{2026}",
        HISTORY_MENU,
        &["delete an ended session", "remove an old session for good"],
    ),
    // A session.
    act(
        "session.focus",
        "Go to it",
        SESSION_MENU,
        &[
            "go to a session",
            "bring its window or terminal to the front",
            "jump to it",
        ],
    ),
    act(
        "session.open",
        "Open its page",
        SESSION_MENU,
        &["open a session's page", "see a session's details"],
    ),
    act(
        "session.reveal-project",
        "Show its project",
        SESSION_MENU,
        &["show a session's project"],
    ),
    act(
        "session.continue",
        "Switch account\u{2026}",
        SESSION_MENU,
        &[
            "move a session to another account or app",
            "switch a session to another account",
            "carry a conversation over to another plan or subscription",
            "run it on a different account",
            "add or make a move",
        ],
    ),
    act(
        "session.rename",
        "Rename\u{2026}",
        SESSION_MENU,
        &[
            "rename a session",
            "give a session another name",
            "call it something else",
        ],
    ),
    act(
        "session.watch",
        "Watch\u{2026}",
        SESSION_MENU,
        &[
            "watch a session",
            "a notice when it finishes or asks",
            "alerts about a session",
        ],
    ),
    act(
        "session.pool",
        "Move to pool\u{2026}",
        SESSION_MENU,
        &["move a session to a pool", "put it in another pool or team"],
    ),
    act(
        "session.unsnooze",
        "Unsnooze / unmute",
        SESSION_MENU,
        &["unsnooze or unmute a session", "hear from it again"],
    ),
    act(
        "session.snooze-60",
        "Snooze for an hour",
        SESSION_MENU,
        &[
            "snooze a session",
            "quiet it for an hour",
            "come back to it later",
        ],
    ),
    act(
        "session.snooze-15",
        "For 15 minutes",
        SESSION_MENU,
        &["snooze a session for 15 minutes"],
    ),
    act(
        "session.snooze-reset",
        "Until the limit resets",
        SESSION_MENU,
        &["snooze a session until its limit resets"],
    ),
    act(
        "session.mute",
        "Mute this session",
        SESSION_MENU,
        &[
            "mute a session",
            "silence its alerts and notifications",
            "silence it",
        ],
    ),
    act(
        "session.copy-resume",
        "Copy the resume command",
        SESSION_MENU,
        &["copy the command that resumes a session"],
    ),
    act(
        "session.pin",
        "Pin to top",
        SESSION_MENU,
        &["pin a session to the top", "unpin it"],
    ),
    act(
        "session.copy-id",
        "Copy the conversation's id",
        SESSION_MENU,
        &["copy a session's conversation id"],
    ),
    act(
        "session.stop",
        "Stop this session",
        SESSION_MENU,
        &[
            "stop a session",
            "kill, end or quit a session",
            "make an agent stop",
        ],
    ),
    // A session in another app.
    act(
        "conversation.go-to",
        "Go to it",
        CONVERSATION_MENU,
        &[
            "go to a session in its app",
            "bring its app's window to the front",
        ],
    ),
    act(
        "conversation.open",
        "Open its page",
        CONVERSATION_MENU,
        &["open a session's page"],
    ),
    act(
        "conversation.reveal-project",
        "Show its project",
        CONVERSATION_MENU,
        &["show a session's project"],
    ),
    act(
        "conversation.continue-elsewhere",
        "Switch account\u{2026}",
        CONVERSATION_MENU,
        &[
            "move a session to another account or app",
            "switch a conversation to another account",
        ],
    ),
    act(
        "conversation.continue",
        "Continue as CLI",
        CONVERSATION_MENU,
        &["continue a desktop app's conversation in the terminal"],
    ),
    act(
        "conversation.copy-resume",
        "Copy the resume command",
        CONVERSATION_MENU,
        &["copy the command that resumes a conversation"],
    ),
    act(
        "conversation.archive",
        "Archive",
        CONVERSATION_MENU,
        &[
            "archive a session",
            "unarchive a session",
            "put a conversation away",
        ],
    ),
    act(
        "conversation.pin",
        "Pin to top",
        CONVERSATION_MENU,
        &["pin a session to the top"],
    ),
    // A project.
    act(
        "project.open",
        "Open its page",
        PROJECT_MENU,
        &["open a project's page"],
    ),
    act(
        "project.open-editor",
        "Open in Finder",
        PROJECT_MENU,
        &["open a project in my editor or Finder"],
    ),
    act(
        "project.reveal",
        "Show in Finder",
        PROJECT_MENU,
        &["show a project's folder in Finder"],
    ),
    act(
        "project.new-session",
        "New session here",
        PROJECT_MENU,
        &["start a new session in a project", "launch an agent here"],
    ),
    act(
        "project.relocate",
        "Relocate\u{2026}",
        PROJECT_MENU,
        &["point AI Juggler at a project's folder after moving it"],
    ),
    act(
        "project.copy-path",
        "Copy path",
        PROJECT_MENU,
        &["copy a project's folder path"],
    ),
    act(
        "project.rename",
        "Rename\u{2026}",
        PROJECT_MENU,
        &["rename a project"],
    ),
    act(
        "project.pin",
        "Pin to top",
        PROJECT_MENU,
        &["pin a project to the top"],
    ),
    act(
        "project.mark",
        "Change its mark\u{2026}",
        PROJECT_MENU,
        &["change a project's mark, colour or icon"],
    ),
    act(
        "project.default-account",
        "Set its app\u{2026}",
        PROJECT_MENU,
        &["choose the app new sessions in a project start with"],
    ),
    act(
        "project.sync",
        "Compare rules and servers\u{2026}",
        PROJECT_MENU,
        &["compare a project's rules and MCP servers"],
    ),
    act(
        "project.keep-apart",
        "Keep it apart\u{2026}",
        PROJECT_MENU,
        &[
            "keep a client's project apart from the other pools",
            "isolate a project",
        ],
    ),
    act(
        "project.forget",
        "Forget\u{2026}",
        PROJECT_MENU,
        &["forget a project", "remove a project from the list"],
    ),
    // An app (a desktop app, a profile, a CLI folder).
    act(
        "account.open",
        "Open its page",
        APP_MENU,
        &["open an app's page"],
    ),
    act(
        "account.start",
        "Start a session",
        APP_MENU,
        &["start a session with an app"],
    ),
    act(
        "account.sign-in",
        "Sign in\u{2026}",
        APP_MENU,
        &["sign an app in again", "log in to an app"],
    ),
    act(
        "account.launch-settings",
        "Edit launch settings",
        APP_MENU,
        &["change how an app launches"],
    ),
    act(
        "account.measure-limits",
        "Measure its limits\u{2026}",
        APP_MENU,
        &["measure an app's usage limits"],
    ),
    act(
        "account.rename",
        "Rename app\u{2026}",
        APP_MENU,
        &["rename an app or profile"],
    ),
    act(
        "account.copy-settings",
        "Copy settings from\u{2026}",
        APP_MENU,
        &["copy settings from one app to another"],
    ),
    act(
        "account.default",
        "Make the default",
        APP_MENU,
        &["make an app the default one"],
    ),
    act(
        "account.remove",
        "Remove\u{2026}",
        APP_MENU,
        &["remove an app from AI Juggler"],
    ),
    // An account (a subscription).
    act(
        "subscription.open",
        "Open its page",
        ACCOUNT_CARD,
        &["open an account's page", "see a subscription's usage"],
    ),
    act(
        "subscription.rename",
        "Rename account\u{2026}",
        ACCOUNT_CARD,
        &["rename an account or subscription"],
    ),
    // A tool.
    act(
        "tool.open",
        "Open its page",
        TOOL_MENU,
        &["open a tool's page"],
    ),
    act(
        "tool.accounts",
        "Its apps",
        TOOL_MENU,
        &["see a tool's apps"],
    ),
    act(
        "tool.copy-update",
        "Copy update command",
        TOOL_MENU,
        &["copy the command that updates a tool"],
    ),
    // This Mac.
    act(
        "this-mac.open",
        "Open the session's page",
        THIS_MAC_ROW,
        &["open the session a process belongs to"],
    ),
    act(
        "this-mac.not-ours",
        "Can't be stopped from here",
        THIS_MAC_ROW,
        &["stop or kill a process another app started"],
    ),
    // A pool.
    act(
        "pool.open",
        "Open its diagram",
        POOL_CARD,
        &["open a pool's diagram"],
    ),
    act(
        "pool.rename",
        "Rename\u{2026}",
        POOL_CARD,
        &["rename a pool"],
    ),
    act(
        "pool.delete",
        "Delete\u{2026}",
        POOL_CARD,
        &["delete a pool"],
    ),
    // Controls outside a menu.
    act(
        "screen.home-showing",
        "Showing:",
        "above Home's feed (choose one, or \u{201c}Every app\u{201d} for all)",
        &[
            "show only one project, app, account or pool on Home",
            "hide the other projects from Home",
            "filter Home",
        ],
    ),
    // 0.5.8 (the gate: "Kill whatever is on port 3000." and "Turn off
    // notifications." had nothing to point at and copied the
    // instructions' example about sessions).
    act(
        "screen.ports",
        "Ports",
        "on Processes, in its Ports view",
        &[
            "free a port",
            "kill whatever is on a port",
            "see which process is listening on a port",
        ],
    ),
    // 0.5.10 (run 8, case 177: "Clean up the processes left behind."
    // had no action, and the reply never said Bot can't do it yet).
    act(
        "screen.cleanup",
        "Clean up",
        "under Left behind on This {computer}, or \u{2318}\u{21e7}C: it opens Processes",
        &[
            "clean up processes left behind",
            "stop what sessions left running",
            "tidy up leftover processes",
        ],
    ),
    act(
        "screen.notifications",
        "Notifications",
        "in Settings \u{203a} Notifications",
        &[
            "turn notifications off or on",
            "change how AI Juggler notifies me",
            "set quiet hours",
        ],
    ),
    act(
        "screen.pair",
        "Add a machine\u{2026}",
        "on Fleet (More \u{203a} Fleet), then \u{201c}Join a machine\u{2026}\u{201d} on the other {computer}",
        &[
            "pair another computer",
            "add a mac or a second machine",
            "connect my other computer",
            "add another computer to AI Juggler",
        ],
    ),
    // 0.5.8 (the gate: "How do I open the Floor?" was told to open a
    // session's page, "How do I see a session's subagents?" got the menu,
    // and "How do I add a reminder?" "no guide"): where each is.
    act(
        "screen.floor",
        "Floor",
        "the Floor button in the top bar, \u{2318}\u{21e7}M, or Window \u{203a} Floor",
        &["open the Floor", "show the Floor window"],
    ),
    act(
        "screen.subagents",
        "Subagents",
        "on the session's page, in its Subagents tab",
        &[
            "see a session's subagents",
            "what subagents a session started",
        ],
    ),
    act(
        "screen.reminder",
        "Set reminder",
        "ask Bot \u{201c}remind me\u{2026}\u{201d}, then Set reminder on the draft it shows",
        &[
            "add a reminder",
            "make or set a reminder",
            "remind me about something later",
        ],
    ),
    // 0.5.9 (the complaints audit, row 48: "How do I add another Claude
    // profile?" was offered "Rename app…", the table having no way in).
    // 0.5.10 (AJ-E3888, must 73: "how do I add an account" had no way in
    // either; the account is whichever one the added app signs in to).
    act(
        "screen.add-app",
        "Add an app",
        "at the top of the Accounts page (it adds a profile or a tool's sign-in)",
        &[
            "add an app or a profile",
            "add another Claude profile",
            "set up another sign-in for a tool",
            "add an account or a subscription",
        ],
    ),
    // 0.5.10 (run 12, the coordinator's fix 6: "How do I add a pool?" was
    // answered with Move to pool…, Open its diagram, Rename and Delete;
    // "How do I add a session?" with an ended session's menu): the
    // control that makes each kind of record, where the user finds it,
    // ranked against the question as every action is ([`MAKES`] says what
    // each makes).
    act(
        "screen.new-pool",
        "New pool",
        "on Pools: one guided setup opens",
        &["add a pool", "make or create a new pool", "set up a pool"],
    ),
    act(
        "screen.new-project",
        "New project",
        "\u{2318}\u{21e7}N: it asks only where the project's folder is",
        &[
            "add a project",
            "make or create a new project",
            "start a new project",
        ],
    ),
    act(
        "screen.new-session",
        "New session",
        "\u{2318}N: it starts the tool you choose, in the app you choose",
        &[
            "add a session",
            "start a new session",
            "make or create a new session",
        ],
    ),
    act(
        "screen.new-watch",
        "New watch",
        "on the Watches page, or ask Bot \u{201c}tell me when \u{2026}\u{201d} and press Watch on the draft it shows",
        &[
            "add a watch",
            "make or create a new watch",
            "get told when something happens",
        ],
    ),
    act(
        "screen.task-by-agent",
        "Ask an agent",
        "in its session: agents write tasks, and AI Juggler shows them",
        &["add a task", "make or create a new task", "write a task"],
    ),
];

/// The most actions a question brings in.
pub const MOST: usize = 3;

/// How much of the question an action's words must cover to bring it in
/// by words alone (the user's record names it holds count as covered:
/// "stop blog-rss", "hide alder"): one shared word ("how many sessions
/// are working") never does.
pub const WORDS_COVER: f32 = 0.9;

/// Words that point at a record talked about.
const POINTING: [&str; 7] = ["it", "them", "that", "this", "those", "these", "ones"];

/// How far under the nearest an action still comes in (set on phrasings
/// written for it, `tests::calibrate`).
pub const NEAR_BAND: f32 = 0.06;
/// The nearness an action's meaning needs to bring it in (0.5.9: for
/// every question; a word it shares, or a record it names, no longer
/// lowers the bar to 0.45, rows 47 and 48): the control run (must
/// 24: "how much have I spent this month?" brought in "Snooze for an
/// hour" at 0.503 on Apple's embedder; `tests::calibrate` with the bank's
/// must questions as negatives).
pub const MEANING_ONLY_FLOOR: f32 = 0.55;

/// The actions `question` touches, nearest first, each with why: its
/// meaning (when the engine has embeddings on this Mac) near one of its
/// ways of saying it, or its words covering the question, `names` (the
/// words of the user's own records) counting as covered.
#[must_use]
pub fn touched(
    model: &dyn BotModel,
    question: &str,
    lang: BotLang,
    names: &[String],
) -> Vec<(&'static Ability, super::seed::Why)> {
    let mut out = touched_all(model, question, lang, names);
    out.truncate(MOST);
    out
}

/// [`touched`], every one: a caller that narrows them (to those a guide
/// passage names) takes the [`MOST`] after.
#[must_use]
pub fn touched_all(
    model: &dyn BotModel,
    question: &str,
    lang: BotLang,
    names: &[String],
) -> Vec<(&'static Ability, super::seed::Why)> {
    let groups: Vec<Anchors> = ABILITIES
        .iter()
        .map(|a| Anchors {
            key: a.key,
            lines: a.words,
        })
        .collect();
    let near = meaning::nearness(
        model,
        &groups,
        &[question.to_owned()],
        lang,
        "abilities: no embeddings on this engine; actions found by their words alone",
    )
    .and_then(|n| n.of.into_iter().next())
    .unwrap_or_default();
    let best = near.values().copied().fold(f32::MIN, f32::max);
    // A word pointing at a record talked about ("kill them") is covered
    // as its name is.
    let covered: Vec<String> = names
        .iter()
        .cloned()
        .chain(POINTING.iter().map(|w| (*w).to_owned()))
        .collect();
    let mut found: Vec<(f32, &'static Ability, super::seed::Why)> = Vec::new();
    for ability in &ABILITIES {
        let words = ability.words.join(", ");
        // Names count as covered only beside a word of the action's own:
        // "api" alone, or "is api working", is no action.
        let own_word = matches!(
            super::seed::relevance_in(&words, question, &[]),
            Some(super::seed::Match {
                why: super::seed::Why::Word(_),
                ..
            })
        );
        let by_words = super::seed::relevance_in(&words, question, &covered).filter(|_| own_word);
        // 0.5.9 (the complaints audit, rows 47 and 48: "Rename account…"
        // for "what happens when an account runs out?", "Rename app…" for
        // "add another Claude profile", each let in by one shared word or
        // a record's name): meaning ranks every action by one floor; the
        // words bring one in only when they cover the question.
        let by_meaning = near
            .get(ability.key)
            .copied()
            .filter(|n| *n >= MEANING_ONLY_FLOOR && *n >= best - NEAR_BAND);
        let why = match (&by_words, by_meaning) {
            (Some(m), _) if m.score >= WORDS_COVER => Some((m.score, m.why.clone())),
            (_, Some(n)) => Some((n, super::seed::Why::Like(ability.words[0].to_owned()))),
            _ => None,
        };
        if let Some((score, why)) = why {
            found.push((score, ability, why));
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    // One line per action as the user sees it: the same label in the same
    // place from two menus is one.
    let mut out: Vec<(&'static Ability, super::seed::Why)> = Vec::new();
    for (_, ability, why) in found {
        if !out
            .iter()
            .any(|(a, _)| a.label == ability.label && a.place == ability.place)
        {
            out.push((ability, why));
        }
    }
    out
}

/// Of `touched`, the actions fitting the records the question names by
/// their kind (`kinds`: "account", "pool"…): where several share the
/// word that found them, those whose words name such a kind, when any
/// do. 0.5.7 (the control run, must 38: "move login to team B" offered
/// "Move to pool…" beside "Switch account…", both for "move", and the
/// model picked the pool; "Team B" is an Account).
#[must_use]
pub fn fitting(
    touched: Vec<(&'static Ability, super::seed::Why)>,
    kinds: &[&str],
) -> Vec<(&'static Ability, super::seed::Why)> {
    if kinds.is_empty() {
        return touched;
    }
    let fits = |a: &Ability| {
        a.words
            .iter()
            .any(|w| w.split_whitespace().any(|word| kinds.contains(&word)))
    };
    let shared =
        |why: &super::seed::Why| touched.iter().filter(|(_, other)| other == why).count() > 1;
    let fitting_of =
        |why: &super::seed::Why| touched.iter().any(|(a, other)| other == why && fits(a));
    touched
        .iter()
        .filter(|(a, why)| {
            !matches!(why, super::seed::Why::Word(_)) || !shared(why) || !fitting_of(why) || fits(a)
        })
        .cloned()
        .collect()
}

/// 0.5.10 (run 12, the coordinator's fixes 3 and 6: "How do I add a
/// move?" was offered "Move to pool…", "How do I add a pool?" Rename and
/// Delete, "How do I add a session?" an ended session's menu): for each
/// kind of record, the control that makes one, or how one comes to exist
/// when the user doesn't make it, as data. The line says it beside the
/// action, so the model sees the way to make one, not one more record
/// action.
pub const MAKES: [(&str, &[crate::features::ai::kinds::Kind], &str); 13] = {
    use crate::features::ai::kinds::Kind;
    [
        (
            "screen.new-pool",
            &[Kind::Pool],
            "this is how a pool is made",
        ),
        (
            "project.keep-apart",
            &[Kind::Pool],
            "this makes a project's own pool, kept apart from the others",
        ),
        (
            "screen.new-project",
            &[Kind::Project],
            "this is how a project is added",
        ),
        (
            "screen.new-session",
            &[Kind::Session],
            "this is how a session is started, in the app you choose; AI Juggler then shows it",
        ),
        (
            "screen.new-watch",
            &[Kind::Watch],
            "this is how a watch is made",
        ),
        (
            "screen.reminder",
            &[Kind::Reminder],
            "this is how a reminder is set",
        ),
        (
            "screen.task-by-agent",
            &[Kind::Task],
            "tasks are written by agents and AI Juggler makes none: this is how one comes to exist",
        ),
        (
            "screen.add-app",
            &[Kind::App, Kind::Account],
            "this is how an App is added; an Account comes with the App you add",
        ),
        (
            "screen.pair",
            &[Kind::Mac],
            "this is how a computer is paired: on the second computer, Join a machine\u{2026} and enter the 6-digit code this one shows",
        ),
        (
            "session.continue",
            &[Kind::Move],
            "this is how a move is made: a session carried to another account or app",
        ),
        (
            "conversation.continue-elsewhere",
            &[Kind::Move],
            "this is how a move is made: a session carried to another account or app",
        ),
        (
            "history.continue",
            &[Kind::Move],
            "this is how a move is made: an ended session carried to another account or app",
        ),
        (
            "session.watch",
            &[Kind::Watch],
            "this makes a watch on that session",
        ),
    ]
};

/// What `ability` makes, in the user's words, when it makes a kind of
/// record ([`MAKES`]).
#[must_use]
pub fn makes(ability: &Ability) -> Option<&'static str> {
    MAKES
        .iter()
        .find(|(key, _, _)| *key == ability.key)
        .map(|(_, _, said)| *said)
}

/// 0.5.11 (no keyword routing): the kind of record `ability` is done
/// on, by its menu (its key's item kind, the registry's): `none` for a
/// control of a screen or Bot's own act.
#[must_use]
pub fn target(ability: &Ability) -> &'static str {
    let menu = ability.key.split_once('.').map_or("", |(menu, _)| menu);
    match menu {
        "session" | "conversation" | "history" => "session",
        // The registry's `account` menu is an App's; its `subscription`
        // card is an Account's (the entity model's names).
        "account" => "app",
        "subscription" => "account",
        "this-mac" => "process",
        "project" | "pool" | "tool" => menu,
        _ => "none",
    }
}

/// 0.5.11: the kinds `ability` makes ([`MAKES`]), by their count keys
/// (`pools`, `moves`), none for an action that makes none.
#[must_use]
pub fn made_kinds(ability: &Ability) -> Vec<&'static str> {
    MAKES
        .iter()
        .filter(|(key, _, _)| *key == ability.key)
        .flat_map(|(_, kinds, _)| kinds.iter())
        .map(|kind| crate::features::ai::kinds::spec(*kind).key)
        .collect()
}

/// Whether `ability` makes one of `asked`'s kinds.
#[must_use]
pub fn makes_asked(ability: &Ability, asked: &[crate::features::ai::kinds::Kind]) -> bool {
    MAKES
        .iter()
        .any(|(key, kinds, _)| *key == ability.key && kinds.iter().any(|k| asked.contains(k)))
}

/// Words a maker's phrases join with, never what it does.
const JOINING: [&str; 9] = ["a", "an", "the", "or", "and", "new", "another", "to", "for"];

/// 0.5.10 (run 12, fix 6): the actions that make a kind `question` asks
/// about, where the question says what one of the action's own phrases
/// does to it ("How do I add a app?" says "add" of an App, as "add an app
/// or a profile" does). The kind's data and the action's own words,
/// short words included (the ranking's content words skip "add", "app"
/// and "mac"); never a word list of the question's.
#[must_use]
pub fn makers_said(
    question: &str,
    asked: &[crate::features::ai::kinds::Kind],
) -> Vec<(&'static Ability, super::seed::Why)> {
    let said = super::check::words(question);
    let mut out: Vec<(&'static Ability, super::seed::Why)> = Vec::new();
    for ability in ABILITIES.iter().filter(|a| makes_asked(a, asked)) {
        let doing = ability.words.iter().find_map(|phrase| {
            let words = super::check::words(phrase);
            let names_kind = words.iter().any(|w| {
                crate::features::ai::kinds::of_word(w).is_some_and(|k| asked.contains(&k))
            });
            names_kind
                .then(|| {
                    words.iter().find(|w| {
                        !JOINING.contains(&w.as_str())
                            && crate::features::ai::kinds::of_word(w).is_none()
                            && said.contains(w)
                    })
                })
                .flatten()
                .cloned()
        });
        if let Some(word) = doing {
            out.push((ability, super::seed::Why::Word(word)));
        }
    }
    out
}

/// Of `touched`, for a question that ranked an action making a kind it
/// asks about (`asked`): those actions only, the question being how one
/// is made, so no record action of the kind stands beside them as a way
/// to make one ("Move to pool…" for "How do I add a pool?"). Decided by
/// what the question ranked and the kinds' data, never by its words.
/// Other questions: `touched`.
#[must_use]
pub fn making(
    touched: Vec<(&'static Ability, super::seed::Why)>,
    asked: &[crate::features::ai::kinds::Kind],
) -> Vec<(&'static Ability, super::seed::Why)> {
    if !touched.iter().any(|(a, _)| makes_asked(a, asked)) {
        return touched;
    }
    touched
        .into_iter()
        .filter(|(a, _)| makes_asked(a, asked))
        .collect()
}

/// Switch account… and Move to pool…, both touched by "move".
#[cfg(test)]
fn continue_and_pool() -> Vec<(&'static Ability, super::seed::Why)> {
    let moved = super::seed::Why::Word("move".to_owned());
    ["session.continue", "session.pool"]
        .into_iter()
        .filter_map(|key| ABILITIES.iter().find(|a| a.key == key))
        .map(|a| (a, moved.clone()))
        .collect()
}

#[cfg(test)]
#[test]
fn a_move_is_made_with_switch_account_never_move_to_pool() {
    use crate::features::ai::kinds::Kind;
    let both = continue_and_pool();
    let kept = making(both.clone(), &[Kind::Move]);
    let labels: Vec<&str> = kept.iter().map(|(a, _)| a.label).collect();
    assert_eq!(labels, ["Switch account\u{2026}"]);
    let said = line(&kept).unwrap_or_default();
    assert!(said.contains("this is how a move is made"), "{said}");
    // 0.5.11: what it is done on and what it makes, as fields.
    assert!(said.contains("on=session, makes=moves"), "{said}");
    let pool = line(&[both[1].clone()]).unwrap_or_default();
    assert!(pool.contains("on=session, why:"), "{pool}");
    // Not asked about moves, or no maker ranked: untouched.
    assert_eq!(making(both.clone(), &[Kind::Pool]).len(), 2);
    assert_eq!(making(vec![both[1].clone()], &[Kind::Move]).len(), 1);
    // Every maker is an action of the table.
    for (key, kinds, said) in MAKES {
        assert!(ABILITIES.iter().any(|a| a.key == key), "{key}");
        assert!(!kinds.is_empty() && !said.is_empty(), "{key}");
    }
}

#[cfg(test)]
#[test]
fn a_named_account_keeps_the_account_action() {
    let both = continue_and_pool();
    let kept = fitting(both.clone(), &["account"]);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].0.key, "session.continue");
    assert_eq!(fitting(both, &[]).len(), 2);
}

/// How the smart context's line of actions begins.
pub const LINE_HEAD: &str = "What the user can do for this in AI Juggler";

/// What starts each action under [`LINE_HEAD`]: a line of its own,
/// indented under the head in the context's world list (Bot v3: one item
/// a line, never joined by "; ").
pub const ITEM: &str = "\n  - ";

/// The actions block in `given`: its head and the items under it, as
/// given; `None` when it holds none.
#[must_use]
pub fn block_of(given: &str) -> Option<String> {
    let mut lines = given.lines().skip_while(|l| !l.contains(LINE_HEAD));
    let head = lines.next()?;
    let mut out = head.to_owned();
    for item in lines.take_while(|l| l.starts_with(&ITEM[1..])) {
        out.push('\n');
        out.push_str(item);
    }
    Some(out)
}

/// The actions the user does that [`line()`]'s block in `given` offers,
/// by label (`Switch account…`, `Showing:`): an answer to an order names
/// one (the coordinator, must 38 and 39).
#[must_use]
pub fn your_actions(given: &str) -> Vec<String> {
    let Some(block) = block_of(given) else {
        return Vec::new();
    };
    block
        .lines()
        .skip(1)
        .filter(|item| item.contains("(the user does it,"))
        .filter_map(|item| {
            let (_, rest) = item.split_once('\u{201c}')?;
            let (label, _) = rest.split_once('\u{201d}')?;
            Some(label.to_owned())
        })
        .collect()
}

/// The smart context's block of `touched` actions, one a line under its
/// head, `None` for none.
#[must_use]
pub fn line(touched: &[(&'static Ability, super::seed::Why)]) -> Option<String> {
    if touched.is_empty() {
        return None;
    }
    let mut out = format!("{LINE_HEAD} (I only read so far):");
    for (a, why) in touched {
        let who = if a.bot_does {
            "I can do it for you"
        } else {
            // 0.5.7 (the control run, must 23: "(you do it; I can't
            // yet)" opened a how-to answer with "I can't pair the Mac
            // yet"): the line's head says Bot only reads so far.
            "the user does it"
        };
        // 0.5.10 (run 12, fix 6): what it makes, said beside it.
        let made = makes(a).map(|m| format!(", {m}")).unwrap_or_default();
        // 0.5.11 (no keyword routing): what it is done on and the kinds
        // it makes, as fields the model weighs against the question.
        let mut fields = format!("on={}", target(a));
        for kind in made_kinds(a) {
            fields.push_str(", makes=");
            fields.push_str(kind);
        }
        let item = format!(
            "\u{201c}{}\u{201d} {} ({who}, {fields}{made}, why: {})",
            a.label,
            a.place
                .replace("{computer}", juggler_platform::system::computer_noun().0),
            why.said()
        );
        out.push_str(ITEM);
        out.push_str(&item);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::ABILITIES;

    /// The app's own registry, as the UI builds every menu from it.
    const REGISTRY: [&str; 3] = [
        include_str!("../../../../../ui/src/lib/action-specs.ts"),
        include_str!("../../../../../ui/src/lib/action-specs-setup.ts"),
        include_str!("../../../../../ui/src/lib/action-specs-pool.ts"),
    ];

    /// Each `(item kind, id)` the registry declares.
    fn registry_ids() -> Vec<String> {
        let mut out = Vec::new();
        for file in REGISTRY {
            for part in file.split("export const ").skip(1) {
                let Some(kind) = part
                    .split_once("ActionSpec<\"")
                    .and_then(|(head, rest)| (!head.contains('\n')).then_some(rest))
                    .and_then(|rest| rest.split_once('"'))
                    .map(|(kind, _)| kind)
                else {
                    continue;
                };
                let body = part.split("\n];").next().unwrap_or("");
                for piece in body.split("id: \"").skip(1) {
                    if let Some((id, _)) = piece.split_once('"') {
                        out.push(format!("{kind}.{id}"));
                    }
                }
            }
        }
        out
    }

    /// The table holds every action of the registry and nothing it
    /// doesn't, each by a label the registry gives it.
    #[test]
    fn the_table_is_the_registry_both_ways() {
        let ids = registry_ids();
        assert!(ids.len() > 50, "{ids:?}");
        let keys: Vec<&str> = ABILITIES
            .iter()
            .map(|a| a.key)
            .filter(|k| !k.starts_with("screen.") && !k.starts_with("bot."))
            .collect();
        for id in &ids {
            assert!(
                keys.contains(&id.as_str()),
                "the registry's {id} isn't in the table"
            );
        }
        for key in &keys {
            assert!(
                ids.iter().any(|id| id == key),
                "{key} isn't in the registry"
            );
        }
        for ability in ABILITIES
            .iter()
            .filter(|a| !a.key.starts_with("screen.") && !a.key.starts_with("bot."))
        {
            let quoted = format!("\"{}\"", ability.label);
            assert!(
                REGISTRY.iter().any(|f| f.contains(&quoted)),
                "{}: the registry has no label {quoted}",
                ability.key
            );
        }
        let mut seen: Vec<&str> = Vec::new();
        for ability in &ABILITIES {
            assert!(!seen.contains(&ability.key), "{} twice", ability.key);
            seen.push(ability.key);
            assert!(!ability.words.is_empty(), "{}", ability.key);
            // Bot reads in 0.5: it does only its own remembering.
            assert_eq!(
                ability.bot_does,
                ability.key.starts_with("bot."),
                "{}",
                ability.key
            );
        }
    }

    /// Without embeddings the words rank alone: an action comes in when
    /// its words cover the question, the user's record names counting as
    /// covered beside a word of its own; a question about the user's
    /// things, a count, or a name alone brings none.
    #[test]
    fn a_question_brings_only_the_actions_its_words_touch() {
        use super::{line, touched};
        use crate::features::bot::dto::BotLang;
        let model = crate::features::bot::fake::Fake::new();
        let names: Vec<String> = [
            "blog", "rss", "alder", "login", "team", "b", "api", "work", "max",
        ]
        .iter()
        .map(|w| (*w).to_owned())
        .collect();
        let keys = |question: &str| -> Vec<&'static str> {
            touched(&model, question, BotLang::En, &names)
                .iter()
                .map(|(a, _)| a.key)
                .collect()
        };
        assert!(keys("kill them").contains(&"session.stop"));
        assert!(keys("stop blog-rss").contains(&"session.stop"));
        assert!(!keys("stop blog-rss").contains(&"session.mute"));
        assert_eq!(keys("hide alder"), ["screen.home-showing"]);
        assert!(keys("move login to team B").contains(&"session.continue"));
        assert_eq!(keys("forget that").first(), Some(&"bot.forget"));
        // One line per label and place.
        let moved = keys("move login to team B");
        assert_eq!(
            moved.iter().filter(|k| k.ends_with(".continue")).count(),
            1,
            "{moved:?}"
        );
        for question in [
            "is api working",
            "api",
            "what needs me",
            "how many sessions are working",
            "thx",
            "how much room on work max",
            "what finished today",
        ] {
            assert!(
                keys(question).is_empty(),
                "{question}: {:?}",
                keys(question)
            );
        }
        // Run 8, case 177: cleaning up is the user's, said where.
        assert_eq!(
            keys("Clean up the processes left behind."),
            ["screen.cleanup"]
        );
        let found = touched(&model, "hide alder", BotLang::En, &names);
        assert_eq!(
            line(&found).as_deref(),
            Some(
                "What the user can do for this in AI Juggler (I only read so far):\n  - \u{201c}Showing:\u{201d} above Home's feed (choose one, or \u{201c}Every app\u{201d} for all) (the user does it, on=none, why: the question says \u{201c}hide\u{201d})"
            )
        );
        assert_eq!(line(&[]), None);
    }

    /// The controls outside a menu are on their screens by these labels.
    #[test]
    fn the_screen_controls_are_where_the_table_says() {
        let feed = include_str!("../../../../../ui/src/components/HomeFeedFilters.tsx");
        assert!(feed.contains("\"Showing:\"") && feed.contains("Every app"));
        let accounts = include_str!("../../../../../ui/src/screens/Profiles.tsx");
        assert!(accounts.contains("Add an app"));
        let fleet = include_str!("../../../../../ui/src/screens/FleetScreen.tsx");
        assert!(
            fleet.contains("Add a machine\u{2026}") && fleet.contains("Join a machine\u{2026}")
        );
        let this_mac = include_str!("../../../../../ui/src/screens/ThisMacScreen.tsx");
        assert!(this_mac.contains("title=\"Left behind\"") && this_mac.contains("Clean up"));
        let keys = include_str!("../../../../../ui/src/lib/app-keys.ts");
        assert!(keys.contains("\u{2318}\u{21e7}C opens Processes"));
    }

    /// Phrasings written for the calibration (none from the bank), each
    /// with the action it should bring (`*.x`: any menu's `x`), or none.
    const CALIBRATION: [(&str, Option<&str>); 52] = [
        ("make blog-rss stop", Some("session.stop")),
        ("end that agent now", Some("session.stop")),
        ("shut down the api session", Some("session.stop")),
        (
            "put checkout-tests on my other subscription",
            Some("*switch"),
        ),
        (
            "carry this conversation over to Personal Max",
            Some("*switch"),
        ),
        ("run web on the work account instead", Some("*switch")),
        (
            "only show the shop project on home",
            Some("screen.home-showing"),
        ),
        (
            "get fernleaf off my home screen",
            Some("screen.home-showing"),
        ),
        (
            "filter home down to one project",
            Some("screen.home-showing"),
        ),
        ("connect my mac mini to this one", Some("screen.pair")),
        // 0.5.8: the gate's requests to act.
        ("Turn off notifications.", Some("screen.notifications")),
        ("Kill whatever is on port 3000.", Some("screen.ports")),
        (
            "set quiet hours for the night",
            Some("screen.notifications"),
        ),
        ("what's holding port 5173", Some("screen.ports")),
        (
            "get rid of the leftover dev servers",
            Some("screen.cleanup"),
        ),
        (
            "set up my second computer with AI Juggler",
            Some("screen.pair"),
        ),
        ("archive that old chat", Some("*.archive")),
        ("rename web to frontend", Some("*.rename")),
        ("mute checkout-tests", Some("session.mute")),
        ("snooze it for an hour", Some("session.snooze-60")),
        ("get rid of the empty pool", Some("pool.delete")),
        (
            "start a new agent in the shop folder",
            Some("project.new-session"),
        ),
        (
            "let me know when invoice-pdf is done",
            Some("session.watch"),
        ),
        ("stop keeping that alias", Some("bot.forget")),
        (
            "note that shop means the storefront repo",
            Some("bot.remember"),
        ),
        ("what needs me right now", None),
        ("are you up and running?", None),
        ("what do you know about me so far", None),
        ("what was in your latest summary", None),
        ("does any of this leave my mac", None),
        ("how much room is left on work max", None),
        ("thanks a lot", None),
        ("what is 12 times 19", None),
        ("which model do you run on", None),
        ("what finished today", None),
        ("how many sessions are working", None),
        ("is the feed thing done yet?", None),
        ("what's a webhook", None),
        // The control run's must questions (Snooze came in on "spent").
        ("how much have I spent this month?", None),
        ("which account has room", None),
        ("is it working or what?", None),
        ("How many accounts are there in total?", None),
        ("how do I pair another Mac?", Some("screen.pair")),
        ("How do I add a mac?", Some("screen.pair")),
        ("How do I open the Floor?", Some("screen.floor")),
        (
            "How do I see a session's subagents?",
            Some("screen.subagents"),
        ),
        ("How do I add a reminder?", Some("screen.reminder")),
        ("write me a limerick", None),
        ("why is my mac so slow", None),
        ("what did the last report say", None),
        // 0.5.9 (the complaints audit, rows 47 and 48).
        (
            "How do I add another Claude profile?",
            Some("screen.add-app"),
        ),
        ("what happens when an account runs out?", None),
    ];

    /// `*switch`: any **Switch account…**.
    fn wanted(key: &str, want: &str) -> bool {
        if want == "*switch" {
            return ABILITIES
                .iter()
                .any(|a| a.key == key && a.label == "Switch account\u{2026}");
        }
        want.strip_prefix("*.")
            .map_or(key == want, |x| key.ends_with(&format!(".{x}")))
    }

    /// `AIJ_APPLE_AI_HELPER=<helper> cargo test … abilities::tests::calibrate
    /// -- --ignored --nocapture`: each phrasing's nearest actions, then
    /// how each floor and band falls.
    #[test]
    #[ignore = "needs the built helper"]
    fn calibrate() {
        use crate::features::bot::dto::BotLang;
        use crate::features::bot::fake::AppleHelper;
        use crate::features::bot::meaning::{Anchors, nearness};
        let helper = AppleHelper::probed("apple_builtin (abilities)", true);
        let groups: Vec<Anchors> = ABILITIES
            .iter()
            .map(|a| Anchors {
                key: a.key,
                lines: a.words,
            })
            .collect();
        let texts: Vec<String> = CALIBRATION.iter().map(|(t, _)| (*t).to_owned()).collect();
        let near = nearness(&helper, &groups, &texts, BotLang::En, "calibration").unwrap();
        let mut ranked: Vec<Vec<(f32, &str)>> = Vec::new();
        for ((text, want), of) in CALIBRATION.iter().zip(&near.of) {
            let mut all: Vec<(f32, &str)> = of.iter().map(|(k, n)| (*n, *k)).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let top: Vec<String> = all
                .iter()
                .take(3)
                .map(|(n, k)| format!("{n:.3} {k}"))
                .collect();
            println!("{text:45} {want:?} | {}", top.join(" | "));
            ranked.push(all);
        }
        println!(
            "floor band | hit/{} · noise · negatives seeded",
            CALIBRATION.iter().filter(|c| c.1.is_some()).count()
        );
        for floor in [0.35_f32, 0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.70] {
            for band in [0.02_f32, 0.04, 0.06, 0.10, 1.0] {
                let (mut hit, mut noise, mut neg) = (0, 0, 0);
                for ((_, want), all) in CALIBRATION.iter().zip(&ranked) {
                    let best = all.first().map_or(f32::MIN, |b| b.0);
                    let picked: Vec<&str> = all
                        .iter()
                        .filter(|(n, _)| *n >= floor && *n >= best - band)
                        .take(super::MOST)
                        .map(|(_, k)| *k)
                        .collect();
                    match want {
                        Some(w) => {
                            if picked.iter().any(|k| wanted(k, w)) {
                                hit += 1;
                            }
                            noise += picked.iter().filter(|k| !wanted(k, w)).count();
                        }
                        None => {
                            if !picked.is_empty() {
                                neg += 1;
                            }
                        }
                    }
                }
                println!("{floor:.2} {band:.2} | {hit} · {noise} · {neg}");
            }
        }
        println!("embedding took {} ms", near.took_ms);
        // The rank as it runs (meaning and words), the phrasings' record
        // names known.
        let names: Vec<String> = [
            "blog", "rss", "api", "checkout", "tests", "web", "fernleaf", "shop", "invoice", "pdf",
            "personal", "max", "work", "mini",
        ]
        .iter()
        .map(|w| (*w).to_owned())
        .collect();
        let (mut hit, mut noise, mut neg) = (0, 0, 0);
        for (text, want) in CALIBRATION {
            let keys: Vec<&str> = super::touched(&helper, text, BotLang::En, &names)
                .iter()
                .map(|(a, _)| a.key)
                .collect();
            println!("as run: {text:45} {keys:?}");
            match want {
                Some(w) => {
                    if keys.iter().any(|k| wanted(k, w)) {
                        hit += 1;
                    }
                    noise += keys.iter().filter(|k| !wanted(k, w)).count();
                }
                None => neg += usize::from(!keys.is_empty()),
            }
        }
        let wants = CALIBRATION.iter().filter(|c| c.1.is_some()).count();
        println!("as run: hit {hit}/{wants} · noise {noise} · negatives seeded {neg}");
    }
}
