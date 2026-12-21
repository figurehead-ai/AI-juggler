//! 0.5.6 (the coordinator's ruling): the older router's question readers
//! parse a tool's own query and ⌘K's search, never Bot's loop. 0.5.11 (no
//! keyword routing): the free-text reader is Search's private module
//! (`search/reader.rs`: `read`, `asks_list`, `asks_count`, `kinds_of`),
//! which the compiler keeps from the rest of Bot; [`super::question`]
//! holds only the typed filter the tools fill, a text's words, its
//! language and the words after a post's quote. Outside the tools, search
//! and the look-up they share, a question gives only its language and the
//! words after a post's quote. Recorded in the ADR-0040 amendment; this
//! test keeps it.

use std::path::{Path, PathBuf};

/// Where the readers may be used freely: the reader itself, the tools
/// (each parses the model's own query), the count tool's engine, the
/// usage tool's kinds, ⌘K's search and the look-up it shares.
const INSIDE: [&str; 7] = [
    "question.rs",
    "tools/",
    "count.rs",
    "usage.rs",
    "search.rs",
    "search/",
    "lookup.rs",
];

/// What the rest of the app may take from a question's reading.
const ELSEWHERE: [&str; 4] = [
    "question::after_post(",
    "question::language(",
    "question::GERMAN",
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
                if !ELSEWHERE.iter().any(|ok| code[at..].starts_with(ok)) {
                    wrong.push(format!("{rel}:{}: {line}", n + 1));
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
