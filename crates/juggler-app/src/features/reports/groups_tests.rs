#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;

/// A session in `project` (or, with none, in the App `app`), in `state`.
fn session(name: &str, state: &str, project: Option<&str>, app: &str) -> (Outcome, Row) {
    let mut r = row(BotRowKind::Session, name, Some(BotState::Working));
    r.project = project.map(str::to_owned);
    r.project_id = project.map(|p| format!("proj-{p}"));
    r.app_label = Some(app.to_owned());
    r.app_id = Some(format!("app-{app}"));
    let outcome = Outcome {
        id: name.to_owned(),
        name: name.to_owned(),
        project: project.map(str::to_owned),
        state: state.to_owned(),
        need_new: matches!(state, "asks" | "failed"),
        account: Some(app.to_owned()),
        ..Outcome::default()
    };
    (outcome, r)
}

/// `group` over owned records.
fn grouped(
    records: &[(Outcome, Row)],
    progress: &HashMap<String, Progress>,
    cared: &[String],
) -> Vec<Group> {
    let refs: Vec<(&Outcome, Option<&Row>)> = records.iter().map(|(o, r)| (o, Some(r))).collect();
    group(&refs, progress, cared)
}

fn labels(groups: &[Group]) -> Vec<String> {
    groups.iter().map(|g| g.key.label()).collect()
}

/// §2: one group a project, needs-you first, then the most changed, then
/// the quiet; a session with no project under its App.
#[test]
fn groups_rank_needs_then_changes_then_quiet() {
    let records = vec![
        session("Docs pass", "idle", Some("mobile-app"), "Work"),
        session("Search page", "finished", Some("docs-site"), "Work"),
        session("Link check", "finished", Some("docs-site"), "Work"),
        session(
            "Drop the payments table",
            "asks",
            Some("shop-api"),
            "Personal",
        ),
        session("Scratch", "finished", None, "Codex"),
    ];
    let groups = grouped(&records, &HashMap::new(), &[]);
    assert_eq!(
        labels(&groups),
        ["shop-api", "docs-site", "Codex, no project", "mobile-app"]
    );
    assert_eq!(groups[0].verdict, Verdict::WaitingOnYou);
    assert_eq!(groups[0].needs, 1);
    assert_eq!(groups[0].records, ["Drop the payments table"]);
    assert_eq!(groups[1].verdict, Verdict::Done);
    assert_eq!(groups[1].changed, 2);
    assert_eq!(groups[1].records, ["Search page", "Link check"]);
    assert_eq!(groups[3].verdict, Verdict::Quiet);
    assert!(groups.iter().all(|g| g.written));
    assert_eq!(rest_line(&groups), None);
}

/// Every session counts the same: a Desktop app's and a CLI app's sessions
/// in one project make one group, however they were started.
#[test]
fn one_project_one_group_across_apps() {
    let records = vec![
        session("Port the parser", "working", Some("api"), "Claude app"),
        session("Cart endpoints", "finished", Some("api"), "Claude Code CLI"),
    ];
    let groups = grouped(&records, &HashMap::new(), &[]);
    assert_eq!(labels(&groups), ["api"]);
    assert_eq!(groups[0].verdict, Verdict::Moving);
}

/// §5: a figure only from a measured source, by the project's id; a
/// broken one (more done than total, or none) is no figure.
#[test]
fn progress_is_measured_or_absent() {
    let records = vec![
        session("Search page", "finished", Some("docs-site"), "Work"),
        session("Billing form", "working", Some("billing-ui"), "Work"),
        session("Odd", "working", Some("odd"), "Work"),
    ];
    let progress = HashMap::from([
        (
            "proj-docs-site".to_owned(),
            Progress {
                done: 12,
                total: 14,
                source: "tasks".to_owned(),
            },
        ),
        (
            "proj-odd".to_owned(),
            Progress {
                done: 5,
                total: 3,
                source: "tasks".to_owned(),
            },
        ),
    ]);
    let groups = grouped(&records, &progress, &[]);
    let of = |name: &str| groups.iter().find(|g| g.key.label() == name).unwrap();
    let docs = of("docs-site").progress.clone().unwrap();
    assert_eq!((docs.done, docs.total), (12, 14));
    assert!(docs.nearly_done());
    assert_eq!(of("billing-ui").progress, None);
    assert_eq!(of("odd").progress, None);
}

/// "Almost complete" needs 80% (§5).
#[test]
fn nearly_done_is_four_fifths() {
    let p = |done, total| Progress {
        done,
        total,
        source: "plan:ROADMAP.md".to_owned(),
    };
    assert!(p(4, 5).nearly_done());
    assert!(!p(3, 5).nearly_done());
    assert!(!p(0, 0).nearly_done());
}

/// A project the user cares about leads the others at the same needs.
#[test]
fn cared_projects_lead() {
    let records = vec![
        session("A", "finished", Some("web"), "Work"),
        session("B", "finished", Some("web"), "Work"),
        session("C", "finished", Some("shop-api"), "Work"),
    ];
    let groups = grouped(&records, &HashMap::new(), &["proj-shop-api".to_owned()]);
    assert_eq!(labels(&groups), ["shop-api", "web"]);
}

/// §2: at most six written; the rest is one code-written line.
#[test]
fn at_most_six_written_the_rest_one_line() {
    let names = ["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9"];
    let records: Vec<(Outcome, Row)> = names
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let state = if i < 6 { "finished" } else { "idle" };
            session(p, state, Some(p), "Work")
        })
        .collect();
    let groups = grouped(&records, &HashMap::new(), &[]);
    assert_eq!(groups.iter().filter(|g| g.written).count(), WRITTEN_MAX);
    assert_eq!(
        rest_line(&groups).as_deref(),
        Some("3 other projects were quiet.")
    );
}

/// The groups are stored as JSON (`bot_reports.groups`) and read back.
#[test]
fn groups_round_trip_as_json() {
    let records = vec![session("Search page", "asks", Some("docs-site"), "Work")];
    let groups = grouped(&records, &HashMap::new(), &[]);
    let json = serde_json::to_string(&groups).unwrap();
    assert!(json.contains(r#""kind":"project""#), "{json}");
    assert!(json.contains(r#""verdict":"waiting_on_you""#), "{json}");
    let back: Vec<Group> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, groups);
}

/// A record the window has no row for groups by its outcome's project or
/// App, else under Other.
#[test]
fn a_record_without_a_row_still_groups() {
    let (with_project, _) = session("A", "finished", Some("web"), "Work");
    let mut bare = Outcome {
        id: "B".to_owned(),
        name: "B".to_owned(),
        state: "finished".to_owned(),
        ..Outcome::default()
    };
    let refs = vec![(&with_project, None), (&bare, None)];
    let groups = group(&refs, &HashMap::new(), &[]);
    assert_eq!(labels(&groups), ["web", "Other sessions"]);
    assert_eq!(groups[0].key.project_id(), None);
    bare.account = Some("Codex".to_owned());
    let refs = vec![(&bare, None)];
    assert_eq!(
        labels(&group(&refs, &HashMap::new(), &[])),
        ["Codex, no project"]
    );
}

/// Our tasks: done of all but the dropped; none without tasks.
#[test]
fn progress_from_tasks_skips_dropped() {
    use juggler_core::tasks::TaskStatus as S;
    let p = Progress::of_tasks([S::Done, S::Done, S::InProgress, S::Cancelled, S::Ready]).unwrap();
    assert_eq!((p.done, p.total, p.source.as_str()), (2, 4, "tasks"));
    assert_eq!(Progress::of_tasks([S::Cancelled]), None);
    assert_eq!(Progress::of_tasks([]), None);
}

/// A plan file's checklist, named by its file.
#[test]
fn progress_from_a_plan_names_its_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("ROADMAP.md"),
        "# Roadmap\n\n- [x] Search page\n- [x] Export\n- [ ] Changelog\n",
    )
    .unwrap();
    let docs = crate::features::projects::docs::read_docs(dir.path());
    let p = Progress::of_plan(&docs).unwrap();
    assert_eq!(
        (p.done, p.total, p.source.as_str()),
        (2, 3, "plan:ROADMAP.md")
    );
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        Progress::of_plan(&crate::features::projects::docs::read_docs(empty.path())),
        None
    );
}
