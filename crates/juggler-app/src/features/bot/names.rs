//! 0.5.11: the names a listing and a find say, shared by the smart
//! context's listings ([`super::agent`]) and the record tools
//! ([`super::tools`]): a record's name in quotation marks, the names none
//! of a kind has, and how many a list names before it counts the rest.

/// A record's name as a listing says it: neutral, in quotation marks.
pub(crate) fn quoted(name: &str) -> String {
    format!("\u{201c}{}\u{201d}", super::written::neutral(name))
}

/// 0.5.10 (run 8, cases 7, 14 and 55: "Find the account called web."
/// named an Account): the names the question names that none of `names`
/// (a kind's records) is called, each with the kinds that hold it: "none
/// is called “web”, a project's and a pool's name". Crossed from the
/// records the question named, never its words alone.
pub(crate) fn not_called(resolved: &[(&'static str, String)], names: &[String]) -> Option<String> {
    let norm = |s: &str| s.trim().to_lowercase();
    let mut said: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (_, name) in resolved {
        let key = norm(name);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key.clone());
        let held = names
            .iter()
            .any(|n| n.split(" \u{b7} ").any(|part| norm(part) == key));
        if held {
            continue;
        }
        let mut kinds: Vec<String> = Vec::new();
        for (kind, other) in resolved {
            let owner = format!(
                "{} {kind}'s",
                if kind.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
                    "an"
                } else {
                    "a"
                }
            );
            if norm(other) == key && !kinds.contains(&owner) {
                kinds.push(owner);
            }
        }
        said.push(format!(
            "none is called {}, {} name",
            quoted(name),
            juggler_core::words::and_list(&kinds)
        ));
    }
    // Each a line of its own (Bot v3, never "; "-joined).
    (!said.is_empty()).then(|| said.join(super::abilities::ITEM))
}

/// The most names a kind's listing, or a find past its rows, says (the
/// rest counted).
pub const LISTED_MAX: usize = 12;

#[cfg(test)]
mod tests {
    /// Run 8, cases 7, 14 and 55 ("Find the account called web." named
    /// an Account): a name the question resolved to other kinds' records
    /// is said with whose name it is; none for one the kind holds.
    #[test]
    fn a_name_no_record_of_the_kind_has_is_said() {
        let named = [("project", "web".to_owned()), ("pool", "web".to_owned())];
        let accounts = ["Work".to_owned(), "work".to_owned()];
        assert_eq!(
            super::not_called(&named, &accounts).as_deref(),
            Some("none is called \u{201c}web\u{201d}, a project's and a pool's name")
        );
        let pools = ["web \u{b7} all sessions".to_owned()];
        assert_eq!(super::not_called(&named, &pools), None);
        assert_eq!(super::not_called(&[], &accounts), None);
    }
}
