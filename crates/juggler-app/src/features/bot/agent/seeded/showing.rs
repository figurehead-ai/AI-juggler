//! Home's "Showing:" line: what it can show, each with its handle, and
//! what the question names left out (moved out of `seeded.rs`, 0.5.10,
//! for its size budget; unchanged).

use crate::features::bot::abilities::ITEM;

/// The most choices the "Showing:" line names: all of them up to this
/// many (the coordinator, must 39: "and 5 more" hid the one to pick).
const SHOWING_NAMED: usize = 8;

/// What Home's "Showing:" can show, each with its handle, as the line's
/// tail: what the question names left out and said so ("hide alder":
/// "leaving out “Alder · Claude” …"), then the projects the user works in
/// most first (the most marked), then the Accounts and pools; `None` when
/// there is none.
pub(super) fn showing_choices(
    world: &crate::features::bot::world::World,
    question: &str,
    refs: &mut crate::features::ai::tools::refs::RefTable,
) -> Option<(String, Vec<String>)> {
    use crate::features::ai::tools::refs::{Issued, RefKind};
    enum Choice<'w> {
        Project(&'w crate::features::bot::world::Named),
        Row(&'w crate::features::bot::dto::BotRowInfo, &'static str),
    }
    let asked = crate::features::bot::check::words(question);
    let named = |name: &str| {
        let first = name.split(" \u{b7} ").next().unwrap_or(name);
        crate::features::bot::check::words(first)
            .iter()
            .any(|w| w.len() > 2 && asked.contains(w))
    };
    // Pickers: most used first (the sessions in each project).
    let used = |id: &str| {
        world
            .sessions
            .iter()
            .filter(|s| s.project_id.as_deref() == Some(id))
            .count()
    };
    let mut projects: Vec<&crate::features::bot::world::Named> =
        world.projects.iter().filter(|p| !named(&p.name)).collect();
    projects.sort_by_key(|p| std::cmp::Reverse(used(&p.id)));
    let most = match projects.as_slice() {
        [first, second, ..] if used(&first.id) > used(&second.id) => Some(first.id.clone()),
        [first] if used(&first.id) > 0 => Some(first.id.clone()),
        _ => None,
    };
    let left_out = left_out(world, &named);
    let choices: Vec<Choice<'_>> = projects
        .into_iter()
        .map(Choice::Project)
        .chain(
            [(&world.accounts, "account"), (&world.pools, "pool")]
                .into_iter()
                .flat_map(|(rows, noun)| {
                    rows.iter()
                        .filter(|r| !r.name_hidden && !r.gone && !named(&r.title))
                        .map(move |r| Choice::Row(r, noun))
                }),
        )
        .collect();
    if choices.is_empty() {
        return None;
    }
    let more = choices.len().saturating_sub(SHOWING_NAMED);
    let mut handles = Vec::new();
    let said: Vec<String> = choices
        .into_iter()
        .take(SHOWING_NAMED)
        .map(|choice| match choice {
            Choice::Project(project) => {
                let handle = refs.issue_named(&Issued {
                    kind: RefKind::Project,
                    id: project.id.clone(),
                    name: project.name.clone(),
                });
                let mark = if most.as_deref() == Some(project.id.as_str()) {
                    " (you work in it most)"
                } else {
                    ""
                };
                let said = format!("project \u{201c}{}\u{201d} [{handle}]{mark}", project.name);
                handles.push(handle);
                said
            }
            Choice::Row(row, noun) => {
                let handle = refs.issue(row);
                let said = format!("{noun} \u{201c}{}\u{201d} [{handle}]", row.title);
                handles.push(handle);
                said
            }
        })
        .collect();
    let mut out = match left_out.split_last() {
        None => format!("{ITEM}it can show: "),
        Some((last, [])) => format!("{ITEM}leaving out {last}, it can show: "),
        Some((last, head)) => format!(
            "{ITEM}leaving out {} and {last}, it can show: ",
            head.join(", ")
        ),
    };
    out.push_str(&said.join(", "));
    if more > 0 {
        out.push_str(" and ");
        out.push_str(&more.to_string());
        out.push_str(" more");
    }
    Some((out, handles))
}

/// What Showing's line leaves out: the projects, Accounts and pools the
/// question names, quoted.
fn left_out(
    world: &crate::features::bot::world::World,
    named: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    world
        .projects
        .iter()
        .map(|p| &p.name)
        .chain(
            [&world.accounts, &world.pools]
                .into_iter()
                .flatten()
                .filter(|r| !r.name_hidden && !r.gone)
                .map(|r| &r.title),
        )
        .filter(|name| named(name))
        .map(|name| format!("\u{201c}{name}\u{201d}"))
        .collect()
}

/// The control run, must 39: "hide alder" offers what Showing can show,
/// the Alder accounts left out, each with its handle.
#[cfg(test)]
#[test]
fn showing_offers_its_choices_without_the_named() {
    use crate::features::bot::dto::BotRowKind;
    use crate::features::bot::world::{Named, World, tests_support::row};
    let mut alder = row(BotRowKind::Account, "Alder \u{b7} Claude", None);
    alder.id = "a1".to_owned();
    let mut birch = row(BotRowKind::Account, "Birch \u{b7} Claude", None);
    birch.id = "a2".to_owned();
    let project = |id: &str, name: &str| Named {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let mut session = row(BotRowKind::Session, "push-notifs", None);
    session.project_id = Some("p1".to_owned());
    let world = World {
        accounts: vec![alder, birch],
        projects: vec![
            project("p0", "cedar-site"),
            project("p1", "birch-mobile-api"),
        ],
        sessions: vec![session],
        ..World::default()
    };
    let mut refs = crate::features::ai::tools::refs::RefTable::default();
    let (said, handles) = showing_choices(&world, "hide alder", &mut refs).unwrap_or_default();
    assert_eq!(
        said,
        "\n  - leaving out \u{201c}Alder \u{b7} Claude\u{201d}, it can show: project \u{201c}birch-mobile-api\u{201d} [r1] (you work in it most), project \u{201c}cedar-site\u{201d} [r2], account \u{201c}Birch \u{b7} Claude\u{201d} [r3]"
    );
    assert_eq!(handles, ["r1", "r2", "r3"]);
}
