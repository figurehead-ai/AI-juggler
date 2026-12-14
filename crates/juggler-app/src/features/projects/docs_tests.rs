//! The project docs reader (0.5.9 briefings, §3): named files only, first
//! sections, measured plan steps, no links, no binaries, secrets scrubbed.

use std::fs;

use super::{DocKind, MAX_FILE_BYTES, MAX_FILES, read_docs};

fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

const README: &str = "# shop-api\n\n[![build](https://ci.example/badge.svg)](https://ci.example)\n\nThe shop's payments and orders API.\nIt serves the web shop and the mobile app.\n\nA second paragraph nobody needs here.\n\n## Install\n\nRun the installer.\n";

const CHANGELOG: &str = "# Changelog\n\n## 0.3.0\n\n### Added\n\n- Refunds by order.\n- A health check.\n\n## 0.2.0\n\n- Old news.\n";

const PLAN: &str = "# Plan\n\n## Payments\n\nMove to the new provider.\n\n- [x] Sandbox keys\n- [X] Webhooks\n- [ ] Refunds\n\n```\n- [ ] not a step, in code\n```\n\n## Launch\n\n- [ ] Status page\n";

#[test]
fn a_readme_gives_its_title_and_introduction_only() {
    let dir = folder(&[("README.md", README)]);
    let docs = read_docs(dir.path());
    assert!(!docs.gated);
    assert_eq!(docs.docs.len(), 1);
    let doc = &docs.docs[0];
    assert_eq!((doc.file, doc.kind), ("README.md", DocKind::About));
    assert_eq!(
        doc.digest,
        "# shop-api\nThe shop's payments and orders API.\nIt serves the web shop and the mobile app."
    );
}

#[test]
fn a_changelog_gives_its_newest_section_only() {
    let dir = folder(&[("CHANGELOG.md", CHANGELOG)]);
    let doc = &read_docs(dir.path()).docs[0];
    assert_eq!(doc.kind, DocKind::Changes);
    assert_eq!(
        doc.digest,
        "# Changelog\n## 0.3.0\n### Added\n- Refunds by order.\n- A health check."
    );
}

#[test]
fn a_plans_checklist_is_counted_outside_code() {
    let dir = folder(&[
        ("docs/plan/ROADMAP.md", PLAN),
        ("TODO.md", "- [x] one\n- [ ] two\n"),
    ]);
    let docs = read_docs(dir.path());
    let files: Vec<_> = docs.docs.iter().map(|doc| doc.file).collect();
    assert_eq!(files, ["docs/plan/ROADMAP.md", "TODO.md"]);
    assert_eq!(docs.docs[0].steps, Some((2, 4)));
    assert_eq!(docs.docs[1].steps, Some((1, 2)));
    assert_eq!(docs.steps(), Some((3, 6)));
    assert!(
        docs.docs[0]
            .digest
            .contains("## Payments\nMove to the new provider.")
    );
    assert!(!docs.docs[0].digest.contains("not a step"));
}

#[test]
fn only_named_files_and_at_most_six() {
    let dir = folder(&[
        ("README.md", README),
        ("ROADMAP.md", PLAN),
        ("PLAN.md", PLAN),
        ("docs/ROADMAP.md", PLAN),
        ("docs/PLAN.md", PLAN),
        ("TODO.md", PLAN),
        ("CHANGELOG.md", CHANGELOG),
        ("CLAUDE.md", "Use pnpm.\n"),
        ("NOTES.md", "# Private notes\n\nnot read\n"),
        (".env", "TOKEN=x\n"),
    ]);
    let docs = read_docs(dir.path());
    assert_eq!(docs.docs.len(), MAX_FILES);
    assert!(
        docs.docs
            .iter()
            .all(|doc| !doc.digest.contains("Private") && !doc.digest.contains("TOKEN"))
    );
    assert!(docs.docs.iter().all(|doc| doc.file != "CHANGELOG.md"));
}

#[test]
fn a_rules_file_keeps_its_paragraphs_without_headings() {
    let dir = folder(&[(
        "AGENTS.md",
        "# Rules\n\nThis is the shop's API; keep it small.\n\n## Style\n\nUse rustfmt.\n",
    )]);
    let doc = &read_docs(dir.path()).docs[0];
    assert_eq!(doc.kind, DocKind::Rules);
    assert_eq!(
        doc.digest,
        "This is the shop's API; keep it small.\nUse rustfmt."
    );
}

#[cfg(unix)]
#[test]
fn a_link_is_never_followed() {
    let outside = folder(&[("secret.md", "# Secret\n\nThe key is here.\n")]);
    let dir = folder(&[]);
    std::os::unix::fs::symlink(
        outside.path().join("secret.md"),
        dir.path().join("README.md"),
    )
    .unwrap();
    assert!(read_docs(dir.path()).docs.is_empty());
}

#[test]
fn a_binary_is_skipped_and_a_big_file_cut_at_the_cap() {
    let dir = folder(&[]);
    fs::write(dir.path().join("README.md"), b"# x\n\0\0binary").unwrap();
    assert!(read_docs(dir.path()).docs.is_empty());
    // A big plan: only the first 32 KB is read, so steps past it aren't
    // counted, and a character split at the cut is dropped.
    let mut big = "- [x] early\n".to_owned();
    while u64::try_from(big.len()).unwrap() < MAX_FILE_BYTES - 3 {
        big.push('a');
    }
    big.push('é');
    big.push_str("\n- [ ] late\n");
    fs::write(dir.path().join("PLAN.md"), big).unwrap();
    let docs = read_docs(dir.path());
    assert_eq!(docs.docs[0].steps, Some((1, 1)));
}

#[test]
fn secrets_are_scrubbed_from_a_digest() {
    let key = format!("sk-ant-api03-{}", "A".repeat(40));
    let dir = folder(&[(
        "README.md",
        &format!("# shop-api\n\nThe API. Its key: {key}\n"),
    )]);
    let doc = &read_docs(dir.path()).docs[0];
    assert!(!doc.digest.contains(&key), "{}", doc.digest);
    assert!(doc.digest.starts_with("# shop-api\nThe API."));
}
