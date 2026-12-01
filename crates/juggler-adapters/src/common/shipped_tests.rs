use super::*;

fn commit(branch: Option<&str>, sha: &str, subject: &str, amended: bool) -> Shipped {
    Shipped::Commit(Commit {
        branch: branch.map(str::to_owned),
        sha: sha.to_owned(),
        subject: subject.to_owned(),
        amended,
    })
}

const COMMITTED: &str = "[feat/export a1b2c3d] Fix the login race\n 2 files changed, 10 insertions(+), 3 deletions(-)\n";

#[test]
fn a_commit_that_succeeded_is_read_from_its_line() {
    assert_eq!(
        parse("git commit -m 'Fix the login race'", Some(0), COMMITTED),
        vec![commit(
            Some("feat/export"),
            "a1b2c3d",
            "Fix the login race",
            false
        )]
    );
    // Its exit not kept (a store that doesn't say): its line is enough.
    assert_eq!(parse("git commit -am x", None, COMMITTED).len(), 1);
}

#[test]
fn git_options_chains_and_wrappers_are_read_through() {
    for command in [
        "git -C /work/web-app commit -m \"Fix the login race\"",
        "cd web-app && git add -A && git commit -m 'x'",
        "git -c user.name=bot --no-pager commit -F msg.txt; git log -1",
        "GIT_EDITOR=true env git commit --no-verify",
        "/usr/bin/git commit -m 'a;b && c'",
        // Codex's shell: its argument vector joined, or one script.
        "bash -lc git commit -m 'Fix the login race'",
        "zsh -lc \"cd web-app && git commit -m x\"",
    ] {
        assert_eq!(parse(command, Some(0), COMMITTED).len(), 1, "{command}");
    }
    // A word "commit" that isn't git's subcommand.
    for command in [
        "echo git commit",
        "git log --grep commit",
        "grep -r 'git commit' .",
    ] {
        assert!(parse(command, Some(0), COMMITTED).is_empty(), "{command}");
    }
}

#[test]
fn a_failed_commit_ships_nothing() {
    assert!(parse("git commit -m x", Some(1), COMMITTED).is_empty());
    let nothing = "On branch main\nnothing to commit, working tree clean\n";
    assert!(parse("git commit -m x", None, nothing).is_empty());
    // A hook that refused it prints no commit line.
    assert!(parse("git commit -m x", None, "pre-commit hook failed\n").is_empty());
}

#[test]
fn amend_root_and_detached_head_are_told_as_they_are() {
    assert_eq!(
        parse(
            "git commit --amend --no-edit",
            Some(0),
            "[main 0f1e2d3c] Add the export button\n Date: Mon\n"
        ),
        vec![commit(
            Some("main"),
            "0f1e2d3c",
            "Add the export button",
            true
        )]
    );
    assert_eq!(
        parse(
            "git commit -m init",
            Some(0),
            "[main (root-commit) 1234567] Initial commit\n"
        ),
        vec![commit(Some("main"), "1234567", "Initial commit", false)]
    );
    assert_eq!(
        parse(
            "git commit -m wip",
            Some(0),
            "[detached HEAD abcdef1] WIP\n"
        ),
        vec![commit(None, "abcdef1", "WIP", false)]
    );
}

#[test]
fn one_commit_line_per_commit_command() {
    let two = "[main 1111111] One\n 1 file changed\n[main 2222222] Two\n 1 file changed\n";
    assert_eq!(
        parse("git commit -m One && git commit -m Two", Some(0), two).len(),
        2
    );
    // One command, a log of other commits printed after: only the first.
    assert_eq!(
        parse("git commit -m One; git log --oneline", Some(0), two).len(),
        1
    );
    // Lines that aren't a commit's.
    for line in [
        "[main] no sha",
        "[main xyz1234] not hex",
        "[a b c 1234567] three words",
        "[main 1234567]",
    ] {
        assert!(parse("git commit -m x", Some(0), line).is_empty(), "{line}");
    }
}

#[test]
fn a_pull_request_is_read_from_the_link_it_printed() {
    let out = "Warning: 1 uncommitted change\n\nCreating pull request for feat/export into main in acme/web-app\n\nhttps://github.com/acme/web-app/pull/142\n";
    let shipped = parse(
        "gh pr create --title \"Add the export button\" --body x",
        Some(0),
        out,
    );
    assert!(
        matches!(&shipped[..], [Shipped::PullRequest(pr)]
            if pr.key() == "github.com/acme/web-app#142"
                && pr.title.as_deref() == Some("Add the export button")),
        "{shipped:?}"
    );
    // Enterprise, and the title given another way.
    let shipped = parse(
        "gh pr create -t Fix --fill",
        Some(0),
        "https://git.example.org/team/tool/pull/7\n",
    );
    assert!(
        matches!(&shipped[..], [Shipped::PullRequest(pr)] if pr.host == "git.example.org" && pr.title.as_deref() == Some("Fix"))
    );
    // No title given: none guessed.
    let shipped = parse(
        "gh pr create --fill",
        Some(0),
        "https://github.com/a/b/pull/3\n",
    );
    assert!(matches!(&shipped[..], [Shipped::PullRequest(pr)] if pr.title.is_none()));
}

#[test]
fn a_gitlab_merge_request_is_read() {
    let out = "!5 Add the export button (feat/export)\n https://gitlab.com/group/sub/repo/-/merge_requests/5\n";
    let shipped = parse("glab mr create --title=Export --yes", Some(0), out);
    assert!(
        matches!(&shipped[..], [Shipped::PullRequest(pr)] if pr.repo == "group/sub/repo" && pr.number == 5 && pr.title.as_deref() == Some("Export"))
    );
}

#[test]
fn a_pull_request_not_opened_ships_nothing() {
    // Failed, or one that already existed (its exit not kept).
    assert!(
        parse(
            "gh pr create --fill",
            Some(1),
            "https://github.com/a/b/pull/3"
        )
        .is_empty()
    );
    let exists = "a pull request for branch \"feat\" into branch \"main\" already exists:\nhttps://github.com/a/b/pull/3\n";
    assert!(parse("gh pr create --fill", None, exists).is_empty());
    // Another command's link, or no pull request link.
    assert!(parse("gh pr view 3", Some(0), "https://github.com/a/b/pull/3").is_empty());
    assert!(parse("gh pr create", Some(0), "https://github.com/a/b/issues/3").is_empty());
    assert!(parse("gh pr create", Some(0), "http://github.com/a/b/pull/3").is_empty());
}

#[test]
fn only_the_head_of_the_output_is_read() {
    let late = format!(
        "{}\nhttps://github.com/a/b/pull/3\n",
        "x".repeat(OUTPUT_HEAD)
    );
    assert!(parse("gh pr create --fill", Some(0), &late).is_empty());
    let wide = "é".repeat(OUTPUT_HEAD);
    assert!(head(&wide).len() <= OUTPUT_HEAD);
}

#[test]
fn a_pr_link_line_is_read_only_in_its_known_shape() {
    let line = serde_json::json!({
        "type": "pr-link", "prNumber": 142, "prRepository": "acme/web-app",
        "prUrl": "https://github.com/acme/web-app/pull/142",
        "sessionId": "s1", "timestamp": "2026-11-30T09:58:00Z",
    });
    assert_eq!(
        pr_link(&line).map(|pr| pr.key()),
        Some("github.com/acme/web-app#142".to_owned())
    );
    let without = |key: &str| {
        let mut line = line.clone();
        line.as_object_mut().unwrap().remove(key);
        line
    };
    for key in [
        "prNumber",
        "prRepository",
        "prUrl",
        "sessionId",
        "timestamp",
    ] {
        assert_eq!(pr_link(&without(key)), None, "without {key}");
    }
    let mut other = line.clone();
    other["prNumber"] = serde_json::json!(143);
    assert_eq!(pr_link(&other), None, "its number not the link's");
    let mut other = line.clone();
    other["prRepository"] = serde_json::json!("acme/other");
    assert_eq!(pr_link(&other), None, "its repository not the link's");
    let mut other = line;
    other["type"] = serde_json::json!("summary");
    assert_eq!(pr_link(&other), None);
}
