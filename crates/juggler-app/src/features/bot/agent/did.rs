//! 0.5.10 (AJ-E3879): **Bot states its own acts**, and code checks each
//! one against the turn's tool log. Whether an answer claimed an act was
//! read from its words (0.5.7's verb lists, 0.5.9's stopgap for Bot's
//! standing practice), which refused plain answers and read English and
//! German only. A structured claim is checkable in every language, without
//! guessing grammar (`docs/design/bot-north-star.md` §4: model reasoning,
//! no keyword routing).
//!
//! - The `answer` tool carries `did`: each act the answer says Bot did in
//!   this turn, as the tool that did it, with the record it touched; or
//!   the one entry `{act: none, record: none}` (guided output makes every
//!   field required, so `none` is the documented choice). The acts are
//!   data: Bot's drafting tools from the registry (`remember`, `forget`,
//!   `draft`, …), any tool that acts (none before 0.6), and `other` for any
//!   other act said on the user's records or apps.
//! - Each entry SHALL match a call in the turn's tool log: same act, same
//!   record ([`unbacked`]). One that doesn't is a claimed act, sent back
//!   once and never shown, whatever language the answer is in.
//! - A reply that states no `did` (a native engine's plain reply: its
//!   `answer` is never shown, `super::protocol::shown`) is read as 0.5.9
//!   read it (`acting::claimed_act`, confirmed against the same log). A
//!   second call asking Apple's on-device model to state a plain reply's
//!   acts was tried and refused right answers ("Your pool “Team” changed
//!   at 12:02 PM" read as Bot's act; docs/qa/evidence/AJ-E3879/parity.md),
//!   so it isn't made.
//!
//! Bot's standing practice ("I create a report at 9:00 AM") is no act in
//! this turn: it is a fact claim, held to the Bot-reports node's facts
//! (`super::own_schedule`).

use serde_json::{Value, json};

use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::{Access, shape};

/// The entry that claims nothing.
pub const NONE: &str = "none";

/// Any act said on the user's records or apps that no tool of Bot's
/// names (stopping, sending, changing …).
pub const OTHER: &str = "other";

/// The most entries a `did` list holds.
const MOST: u32 = 3;

/// The acts an entry may name, in order: [`NONE`], each tool of
/// `registry` that drafts or acts, then [`OTHER`].
#[must_use]
pub fn acts(registry: &ToolRegistry) -> Vec<&'static str> {
    let mut acts = vec![NONE];
    acts.extend(
        registry
            .specs()
            .filter(|spec| spec.access == Access::Draft || spec.access.acts())
            .map(|spec| spec.name),
    );
    acts.push(OTHER);
    acts
}

/// The `did` list's shape: one to three entries of `acts`.
#[must_use]
pub fn shape(acts: &[&str]) -> Value {
    shape::list(
        shape::object(
            "Did",
            &[
                (
                    "act",
                    "The tool you called that did it; other for any other act; none when you only read and answered.",
                    shape::one_of("Act", acts),
                ),
                (
                    "record",
                    "The handle or name of what it touched; none when it touched no record.",
                    shape::text(),
                ),
            ],
        ),
        1,
        MOST,
    )
}

/// One act stated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Did {
    /// The act: a tool's name, [`OTHER`] or [`NONE`].
    pub act: String,
    /// The record it touched, as the model wrote it ("r1", "api"), or
    /// empty.
    pub record: String,
}

impl Did {
    /// It claims nothing.
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.act.is_empty() || self.act == NONE
    }

    /// It keeps or forgets a memory: an unbacked one is sent back to call
    /// the tool (`Refusal::Unkept`), not as an act on a record.
    #[must_use]
    pub fn is_memory(&self) -> bool {
        matches!(self.act.as_str(), "remember" | "forget")
    }

    fn record(&self) -> Option<String> {
        let record = self
            .record
            .trim()
            .trim_matches(['"', '\u{201c}', '\u{201d}', '\'', '[', ']'])
            .trim()
            .to_lowercase();
        (!record.is_empty() && record != NONE).then_some(record)
    }

    /// Whether `text` (with its cited `refs`) names this entry's record.
    #[must_use]
    pub fn named_in(&self, text: &str, refs: &[String]) -> bool {
        self.record().is_some_and(|record| {
            refs.iter()
                .any(|r| crate::features::ai::tools::refs::bare(r).to_lowercase() == record)
                || text.to_lowercase().contains(&record)
        })
    }

    /// The entry as the answer's arguments hold it.
    #[must_use]
    pub fn to_value(&self) -> Value {
        json!({ "act": self.act, "record": self.record })
    }
}

/// The `did` list `args` hold, read leniently: a list of `{act, record}`
/// objects, a list of act names, or a bare act ("none"). Missing: none
/// stated (`None`): a plain reply, read as `acting::claimed_act` reads it.
#[must_use]
pub fn of(args: &Value) -> Option<Vec<Did>> {
    let entry = |value: &Value| match value {
        Value::String(act) => Some(Did {
            act: act.trim().to_lowercase(),
            record: String::new(),
        }),
        Value::Object(map) => Some(Did {
            act: map
                .get("act")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_lowercase(),
            record: map
                .get("record")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned(),
        }),
        _ => None,
    };
    match args.get("did")? {
        Value::Array(items) => Some(items.iter().filter_map(entry).collect()),
        Value::Null => None,
        one => Some(entry(one).into_iter().collect()),
    }
}

/// One call of the turn's tool log that ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Logged {
    /// The tool's name.
    pub tool: String,
    /// Its arguments, as the step kept them (masked).
    pub args: String,
    /// The handles it returned or cited.
    pub refs: Vec<String>,
    /// The tool acts in the user's apps (`Access::acts`).
    pub acts: bool,
    /// The tool drafts (`Access::Draft`: a card, a memory).
    pub drafts: bool,
}

impl Logged {
    fn touched(&self, record: &str) -> bool {
        let args = self.args.to_lowercase();
        self.refs.iter().any(|r| r.to_lowercase() == record)
            || args.contains(record)
            || record
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 3)
                .any(|w| args.contains(w))
    }
}

/// Whether `log` holds the call `did` states: the same act (a tool by its
/// name), on the same record when it names one. [`OTHER`] is backed by a
/// tool that acts, or by a drafting tool on the very record it names
/// ("I'll call you Rosa from now on" stated as other, its `remember` run).
#[must_use]
pub fn backed(did: &Did, log: &[Logged]) -> bool {
    if did.is_none() {
        return true;
    }
    let record = did.record();
    log.iter()
        .any(|call| match (did.act == OTHER, record.as_deref()) {
            (true, record) if call.acts => record.is_none_or(|r| call.touched(r)),
            (true, Some(record)) => call.drafts && call.touched(record),
            (true, None) => false,
            (false, record) => call.tool == did.act && record.is_none_or(|r| call.touched(r)),
        })
}

/// Words too common to tie a sentence to a call's arguments.
const COMMON: [&str; 40] = [
    "your", "that", "this", "with", "from", "will", "have", "what", "when", "then", "them", "they",
    "there", "here", "about", "also", "you", "the", "and", "for", "now", "all", "are", "was",
    "but", "not", "can", "has", "its", "our", "one", "new", "any", "how", "who", "did", "let",
    "may", "yes", "i'll",
];

/// The words of a call's argument values (its JSON's strings; the whole
/// text when it isn't JSON), never its keys: "name" or "text" in a
/// sentence must not match `{"kind": "name", "text": ...}`.
fn value_words(args: &str) -> Vec<String> {
    fn strings(value: &serde_json::Value, out: &mut String) {
        match value {
            serde_json::Value::String(s) => {
                out.push(' ');
                out.push_str(s);
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| strings(v, out)),
            serde_json::Value::Object(map) => map.values().for_each(|v| strings(v, out)),
            _ => {}
        }
    }
    let mut text = String::new();
    match serde_json::from_str::<serde_json::Value>(args) {
        Ok(value) => strings(&value, &mut text),
        Err(_) => text.push_str(args),
    }
    crate::features::bot::check::words(&text)
}

/// 0.5.10 (run 9, 275: "I've also noted your request to be told when an
/// account has room again" with no call at all; before, any call that
/// acted or drafted excused every claim): whether `log` backs the act a
/// plain reply's sentence `text` claims (a plain reply states no `did`):
/// a call that acts, or a drafting call whose arguments hold a word the
/// sentence says ("I'll call you Rosa from now on" over `remember` of
/// "Rosa").
#[must_use]
pub fn backs_plain(text: &str, log: &[Logged]) -> bool {
    // 0.5.10 (run 10, onboarding turn 2: "Nice to meet you, Sam; I'll
    // call you Sam from now on." over `remember` of "My name is Sam" was
    // refused twice, as only words of four letters counted): a word of
    // three letters or more, matched whole against the call's values.
    let said: Vec<String> = crate::features::bot::check::words(text)
        .into_iter()
        .filter(|w| w.chars().count() >= 3 && !COMMON.contains(&w.as_str()))
        .collect();
    log.iter().any(|call| {
        call.acts
            || (call.drafts && {
                let values = value_words(&call.args);
                said.iter().any(|w| values.contains(w))
            })
    })
}

/// 0.5.10 (run 12, the coordinator's rules 138 and 139): whether one of
/// `sentences` says Bot is now doing a standing act to the user's work
/// ("I'm focusing on web-related reports"), or made a record ("2 made by
/// me"), and no call of this turn backs it. Any call that drafts or acts
/// backs it: what it says is the card or the memory that call made (a
/// setup walk's step is a `draft`; the onboarding's name turn, "I'll call
/// you Sam", is its `remember`, and was refused once before by a stricter
/// reading). A turn with no such call has nothing standing behind it.
#[must_use]
pub fn standing_unbacked<'s>(sentences: impl IntoIterator<Item = &'s str>, log: &[Logged]) -> bool {
    let backed = log.iter().any(|call| call.acts || call.drafts);
    !backed
        && sentences
            .into_iter()
            .any(|text| crate::features::bot::acting::claimed_standing(text).is_some())
}

/// The first entry of `did` no call in `log` backs.
#[must_use]
pub fn unbacked<'a>(did: &'a [Did], log: &[Logged]) -> Option<&'a Did> {
    did.iter().find(|d| !backed(d, log))
}

/// What the send-back says of an entry no call backs.
#[must_use]
pub fn told(did: &Did) -> String {
    let on = did
        .record()
        .map(|_| format!(" on \u{201c}{}\u{201d}", did.record.trim()))
        .unwrap_or_default();
    if did.act == OTHER {
        format!("You said you did something{on} in this turn, and no tool did.")
    } else {
        format!(
            "You said you did \u{201c}{}\u{201d}{on} in this turn, and no tool call did that.",
            did.act
        )
    }
}

/// Each of `sentences` (text and cited refs) with the entries of `did`
/// it carries on its own: those naming its record, and those naming no
/// sentence's record (each sentence carries them: which one claims it
/// isn't known, so none passes alone).
#[must_use]
pub fn per_sentence(did: &[Did], sentences: &[(String, Vec<String>)]) -> Vec<Vec<Did>> {
    let unplaced: Vec<&Did> = did
        .iter()
        .filter(|d| !d.is_none() && !sentences.iter().any(|(t, r)| d.named_in(t, r)))
        .collect();
    sentences
        .iter()
        .map(|(text, refs)| {
            did.iter()
                .filter(|d| !d.is_none() && (d.named_in(text, refs) || unplaced.contains(d)))
                .cloned()
                .collect()
        })
        .collect()
}

impl super::Run<'_, '_> {
    /// The turn's tool log: each tool call that ran, as its step keeps it.
    pub(super) fn tool_log(&self) -> Vec<Logged> {
        self.steps
            .iter()
            .filter(|step| step.kind == Some(super::StepKind::Tool) && step.outcome == "ok")
            // 0.5.11: a drafting step whose keep changes nothing backs no
            // claim that it was done.
            .filter(|step| !step.changed_nothing)
            .filter_map(|step| {
                let tool = step.tool.clone()?;
                let spec = self.cx.registry.specs().find(|spec| spec.name == tool);
                Some(Logged {
                    acts: spec.is_some_and(|spec| spec.access.acts()),
                    drafts: spec.is_some_and(|spec| spec.access == Access::Draft),
                    args: step.args.clone().unwrap_or_default(),
                    refs: step.refs.clone(),
                    tool,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn did(act: &str, record: &str) -> Did {
        Did {
            act: act.to_owned(),
            record: record.to_owned(),
        }
    }

    fn logged(tool: &str, args: &str, refs: &[&str]) -> Logged {
        Logged {
            tool: tool.to_owned(),
            args: args.to_owned(),
            refs: refs.iter().map(|r| (*r).to_owned()).collect(),
            acts: false,
            drafts: false,
        }
    }

    /// Same act, same record: kept; another act, another record, or an
    /// act no tool of Bot's names: not backed.
    #[test]
    fn an_act_is_backed_by_the_same_call_on_the_same_record() {
        let log = [
            logged("records", r#"{"action":"open","ref":"r1"}"#, &["r1"]),
            logged("remember", r#"{"text":"The user's name is Rosa"}"#, &["m1"]),
        ];
        assert!(backed(&did("none", "none"), &log));
        assert!(backed(&did("remember", "Rosa"), &log));
        assert!(backed(&did("remember", "none"), &log));
        assert!(backed(&did("remember", "m1"), &log));
        assert!(backed(&did("remember", "your name"), &log));
        assert!(!backed(&did("remember", "Berlin"), &log));
        assert!(!backed(&did("forget", "m1"), &log));
        assert!(!backed(&did("other", "api"), &log));
        assert!(!backed(&did("other", "none"), &log));
        // Other, on the record a drafting tool touched: that call.
        let drafted = [Logged {
            drafts: true,
            ..logged("remember", r#"{"text":"The user's name is Rosa"}"#, &[])
        }];
        assert!(backed(&did("other", "Rosa"), &drafted));
        assert!(!backed(&did("other", "none"), &drafted));
        // A tool that acts (0.6) backs `other` on its record.
        let acting = [Logged {
            acts: true,
            ..logged("stop_session", r#"{"ref":"r2"}"#, &["r2"])
        }];
        assert!(backed(&did("other", "r2"), &acting));
        assert!(!backed(&did("other", "r3"), &acting));
    }

    /// Read leniently: objects, act names, a bare "none"; missing is
    /// `None`.
    #[test]
    fn the_list_is_read_in_any_shape_the_model_writes() {
        assert_eq!(
            of(&json!({"did": [{"act": "Remember", "record": "Rosa"}]})),
            Some(vec![did("remember", "Rosa")])
        );
        assert_eq!(of(&json!({"did": "none"})), Some(vec![did("none", "")]));
        assert_eq!(
            of(&json!({"did": ["forget"]})),
            Some(vec![did("forget", "")])
        );
        assert_eq!(of(&json!({"sentences": []})), None);
    }

    /// An entry goes with the sentence naming its record; one naming no
    /// sentence's goes with each.
    #[test]
    fn each_sentence_carries_the_entries_it_names() {
        let sentences = vec![
            ("“api” is working.".to_owned(), vec!["r1".to_owned()]),
            ("I stopped “web”.".to_owned(), vec![]),
        ];
        let placed = per_sentence(&[did("other", "web")], &sentences);
        assert!(placed[0].is_empty());
        assert_eq!(placed[1], [did("other", "web")]);
        let unplaced = per_sentence(&[did("other", "none")], &sentences);
        assert_eq!(unplaced[0].len(), 1);
        assert_eq!(unplaced[1].len(), 1);
        let by_ref = per_sentence(&[did("other", "r1")], &sentences);
        assert_eq!(by_ref[0].len(), 1);
        assert!(by_ref[1].is_empty());
        assert!(per_sentence(&[did("none", "none")], &sentences)[0].is_empty());
    }

    /// The acts are the registry's drafting tools, between none and
    /// other; the answer's shape offers exactly those.
    #[test]
    fn the_acts_are_the_registrys_drafting_tools() {
        let registry = crate::features::ai::tools::registry::shared();
        let acts = acts(&registry);
        assert_eq!(acts.first(), Some(&NONE));
        assert_eq!(acts.last(), Some(&OTHER));
        for tool in ["remember", "forget", "draft"] {
            assert!(acts.contains(&tool), "{acts:?}");
        }
        assert!(!acts.contains(&"records"), "a read is no act: {acts:?}");
        let shape = super::super::protocol::answer_shape().to_string();
        assert!(shape.contains("\"did\""), "{shape}");
        for act in &acts {
            assert!(shape.contains(&format!("\"{act}\"")), "{act}: {shape}");
        }
    }
}
