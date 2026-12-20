//! 0.5.11 (no keyword routing, `docs/design/bot-north-star.md` §4): the
//! kinds and states the model's own tool calls asked for this run, read
//! from their typed arguments, never from the question's words. What the
//! last resort shows and what a draft is held to are read off these
//! (instead of the kind words a question says).

use serde_json::Value;

use crate::features::ai::kinds::{self, Kind};

/// One kind a call read, and the states it asked for (empty: any).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queried {
    /// The kind.
    pub kind: Kind,
    /// The state words the call passed (`needs_you`, `open`, …); empty:
    /// any.
    pub states: Vec<String>,
}

/// A call's `records` action that reads an Account's usage.
const USAGE: [&str; 5] = ["out_of_usage", "near_limit", "resets", "most_room", "usage"];

/// The kinds (and states) one call `name` with `args` asked for: none for
/// a call that reads no kind of record.
#[must_use]
pub fn of_call(name: &str, args: &Value) -> Vec<Queried> {
    let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or("").trim();
    let mut states: Vec<String> = std::iter::once(text("state"))
        .chain(
            args.get("states")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        )
        .filter(|s| !s.is_empty() && *s != "any")
        .map(str::to_owned)
        .collect();
    states.dedup();
    let words: Vec<&str> = match name {
        "records" if USAGE.contains(&text("action")) => vec!["accounts"],
        "records" if matches!(text("action"), "count" | "find" | "open") => vec![text("kind")],
        "search_records" => args
            .get("kinds")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect(),
        "count" => vec![text("of")],
        "tasks" => vec!["tasks"],
        "pools" | "pool_messages" => vec!["pools"],
        "account_usage" => vec!["accounts"],
        _ => Vec::new(),
    };
    let mut out: Vec<Queried> = Vec::new();
    for word in words {
        // "records" (or a search with no kind) is sessions and tasks.
        let read: Vec<Kind> = match word {
            "" | "records" => vec![Kind::Session, Kind::Task],
            word => kinds::of_word(word).into_iter().collect(),
        };
        for kind in read {
            if !out.iter().any(|q| q.kind == kind) {
                out.push(Queried {
                    kind,
                    states: states.clone(),
                });
            }
        }
    }
    if name == "search_records" && out.is_empty() {
        out = of_call(
            "records",
            &serde_json::json!({ "action": "find", "kind": "records" }),
        );
        for q in &mut out {
            q.states.clone_from(&states);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Kind, of_call};

    /// The kinds and states come from the call's typed arguments.
    #[test]
    fn a_call_s_kinds_and_states_come_from_its_arguments() {
        let find = of_call(
            "records",
            &json!({"action": "find", "kind": "pools", "state": "open", "words": "running sessions"}),
        );
        assert_eq!(find.len(), 1);
        assert_eq!(find[0].kind, Kind::Pool, "the words name no kind");
        assert_eq!(find[0].states, ["open"]);
        let usage = of_call(
            "records",
            &json!({"action": "most_room", "kind": "records"}),
        );
        assert_eq!(usage[0].kind, Kind::Account);
        let search = of_call(
            "search_records",
            &json!({"kinds": ["session", "task"], "states": ["finished", "done"]}),
        );
        assert_eq!(
            search.iter().map(|q| q.kind).collect::<Vec<_>>(),
            [Kind::Session, Kind::Task]
        );
        assert_eq!(search[1].states, ["finished", "done"]);
        assert!(of_call("guide", &json!({"query": "sessions"})).is_empty());
        let every = of_call("records", &json!({"action": "find", "kind": "records"}));
        assert_eq!(every.len(), 2);
        assert!(every[0].states.is_empty(), "any is no state");
    }
}
