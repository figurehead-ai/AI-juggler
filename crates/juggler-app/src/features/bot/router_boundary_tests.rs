//! 0.5.6 (the coordinator's ruling): the older router's question readers
//! ([`super::question`]'s `read`, `asks_list`, `asks_count`, `kinds_of`;
//! [`super::search`]'s `asks_for_records`) parse a tool's own query and
//! ⌘K's search, never Bot's loop. Outside the tools, search and the
//! look-up they share, a question's reading gives only its language, the
//! words after a post's quote, and the user's aliases. Recorded in the
//! ADR-0040 amendment; this test keeps it.

use std::path::{Path, PathBuf};

/// Where the readers may be used freely: the reader itself, the tools
/// (each parses the model's own query), the count tool's engine, the
/// usage tool's kinds, ⌘K's search and the look-up it shares.
const INSIDE: [&str; 6] = [
    "question.rs",
    "tools/",
    "count.rs",
    "usage.rs",
    "search.rs",
    "lookup.rs",
];

/// What the rest of the app may take from a question's reading.
const ELSEWHERE: [&str; 5] = [
    "question::after_post(",
    "question::language(",
    "question::GERMAN",
    "question::read(",
    "question::Usage",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_test(rel: &str) -> bool {
    rel.ends_with("tests.rs")
        || rel.contains("real_model")
        || rel.contains("fixture")
        || rel.ends_with("fake.rs")
        || rel.starts_with("matrix")
}

#[test]
fn the_question_readers_stay_in_the_tools_and_search() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/features/bot");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut wrong = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if is_test(&rel) || INSIDE.iter().any(|inside| rel.starts_with(inside)) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            // Bot's loop (its answer and check path) reads none of it.
            if rel.starts_with("agent/")
                && ["question::", "lookup::", "search::"]
                    .iter()
                    .any(|r| code.contains(r))
            {
                wrong.push(format!("{rel}:{}: {line}", n + 1));
                continue;
            }
            for (at, _) in code.match_indices("question::") {
                let rest = &code[at..];
                let fine = ELSEWHERE.iter().any(|ok| rest.starts_with(ok))
                    && (!rest.starts_with("question::read(") || rest.contains(").lang"));
                // `use super::question::read;` then `read(…)` for its
                // language (commands.rs), checked below.
                if !fine && !rest.starts_with("question::read;") {
                    wrong.push(format!("{rel}:{}: {line}", n + 1));
                }
            }
            if text.contains("question::read;") {
                for (at, _) in code.match_indices("reading.") {
                    if !code[at..].starts_with("reading.lang") {
                        wrong.push(format!("{rel}:{}: {line}", n + 1));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the question's reading used outside the tools and search:\n{}",
        wrong.join("\n")
    );
}
