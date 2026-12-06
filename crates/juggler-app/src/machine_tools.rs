//! This Mac's AI tools on their own (#120): the sessions of CLI apps
//! grouped by tool (heaviest first), each its own tree, whichever terminal
//! it runs in (AI Juggler's or the user's own, 0.5.7); then each tool's
//! desktop app (the Claude app, the Codex app in `ChatGPT.app`), whose
//! sessions share the app's process, so one entry per app; then each tool
//! in a terminal no open session is known for, then every other app's AI
//! sessions the Processes view found (AJ-E2407: any tool, any app), with
//! each group's totals. The groups and their words come from the adapters'
//! shapes (`running_setups`) and the Processes graph, never from a list
//! here. Split from `machine_health` (the size budget: a feature to a
//! module).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use juggler_supervisor::ObservedTree;

use crate::features::processes::model::Graph;
use crate::machine_health::{OBSERVED_TOOL, ObservedWords, TreeInput};
use crate::state::AppState;

/// An open session of a CLI app (a `claude`, a `codex` in a terminal) the
/// conversation index knows, by the process running it: what its tree on
/// This Mac carries to be that session's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CliSession {
    /// Its key, where a session id goes (`seen::key_of`).
    pub key: String,
    /// Its name, as its rail row says it.
    pub name: String,
    /// Its tool.
    pub tool: String,
    /// Its Account's name.
    pub account_label: String,
}

/// The open CLI-app sessions the conversation index knows, by the pid of
/// the process running each (its first place). A desktop app's sessions
/// are left out: they run inside the app's own process, which This Mac
/// lists as the app. A conversation an AI Juggler session runs is that
/// session's (`seen::outside_open` leaves it out). Takes the storage lock
/// for a moment; the caller holds none.
pub(crate) fn cli_sessions(state: &Arc<AppState>, now_ms: i64) -> HashMap<u32, CliSession> {
    let rows: Vec<_> = crate::features::sessions::seen::outside_open(state)
        .into_iter()
        .filter(crate::features::conversations::dto::ConversationInfo::in_a_terminal)
        .filter(|row| row.pid.is_some())
        .collect();
    let keys: Vec<String> = rows
        .iter()
        .map(crate::features::sessions::seen::key_of)
        .collect();
    let mut names = crate::features::sessions::names::names_of(state, &keys, now_ms);
    rows.into_iter()
        .zip(keys)
        .filter_map(|(row, key)| {
            Some((
                row.pid?,
                CliSession {
                    name: names.remove(&key).unwrap_or_else(|| {
                        crate::features::notifications::needs::conversation_name(&row, now_ms)
                    }),
                    key,
                    tool: row.tool,
                    account_label: row.account_label,
                },
            ))
        })
        .collect()
}

/// Pure: each observed tree in a terminal or an editor that runs an open
/// CLI-app session (`by_pid`, the pid of the process running it, which is
/// the tree's root or one of `pids_of(root)`) becomes that session's row:
/// its key, name, tool and Account, listed with every other session of its
/// tool. Desktop apps' trees stay one per app (their sessions share the
/// app's process). One session to a tree: the root's own, else the first.
pub(crate) fn as_sessions(
    trees: &mut [TreeInput],
    by_pid: &HashMap<u32, CliSession>,
    pids_of: impl Fn(u32) -> Vec<u32>,
) {
    if by_pid.is_empty() {
        return;
    }
    for tree in trees
        .iter_mut()
        .filter(|tree| tree.session_id.is_none())
        .filter(|tree| matches!(tree.place, Some("terminal" | "editor")))
    {
        let Some(root) = tree.root_pid else {
            continue;
        };
        let session = by_pid.get(&root).or_else(|| {
            let mut pids = pids_of(root);
            pids.sort_unstable();
            pids.iter().find_map(|pid| by_pid.get(pid))
        });
        let Some(session) = session else {
            continue;
        };
        tree.session_id = Some(session.key.clone());
        tree.title = Some(session.name.clone());
        tree.tool = Some(session.tool.clone());
        tree.account_label = Some(session.account_label.clone());
        tree.observed = None;
        tree.app = None;
    }
}

/// AJ-E2407: the AI sessions other apps run, from the Processes view's
/// graph (any tool, any app), measured by the collector's trees for that
/// view. A session whose root an observed tree already counts (the Claude
/// tools' own scan: the Claude app's whole tree) is left to that row.
pub(crate) fn graph_trees(
    graph: &Graph,
    observed: &HashMap<u32, ObservedTree>,
    extra: &HashMap<u32, ObservedTree>,
) -> Vec<TreeInput> {
    let counted: HashSet<u32> = observed
        .values()
        .flat_map(|tree| tree.pids.iter().copied())
        .collect();
    // A session whose root runs inside another's tree (an agent running a
    // test runner whose workers are sessions too) is counted by that tree:
    // the go sitting saw "node about 14 GB" while node's processes held
    // about 3.6 GB, each level of nesting counted again.
    let roots: Vec<u32> = graph
        .apps
        .iter()
        .filter(|app| !app.ours)
        .flat_map(|app| app.sessions.iter())
        .filter(|session| session.alive)
        .filter_map(|session| session.root_pid)
        .collect();
    let inside: HashSet<u32> = roots
        .iter()
        .filter_map(|root| extra.get(root).map(|tree| (root, tree)))
        .flat_map(|(root, tree)| tree.pids.iter().copied().filter(move |pid| pid != root))
        .collect();
    let counted: HashSet<u32> = counted.into_iter().chain(inside).collect();
    let mut out = Vec::new();
    // Two sessions in one app's process (a desktop app's) are one tree.
    let mut seen: HashSet<u32> = HashSet::new();
    for app in graph.apps.iter().filter(|app| !app.ours) {
        for session in app.sessions.iter().filter(|session| session.alive) {
            let Some(root) = session.root_pid else {
                continue;
            };
            if !seen.insert(root) {
                continue;
            }
            let Some(tree) = extra.get(&root).filter(|_| !counted.contains(&root)) else {
                continue;
            };
            let mut input = TreeInput {
                root_pid: Some(root),
                session_id: None,
                place: Some(match app.kind.as_deref() {
                    Some("terminal") => "terminal",
                    Some("editor") => "editor",
                    _ => "desktop",
                }),
                tool: Some(session.tool.clone()),
                account_label: None,
                stats: tree.stats,
                ring: tree.ring.iter().copied().collect(),
                hog_rules: Vec::new(),
                app: Some(app.name.clone()),
                title: (!session.title.trim().is_empty()).then(|| session.title.clone()),
                observed: None,
            };
            // Its group and words, as the Claude tools' scan gives theirs.
            let label = app_group_label(&input);
            input.observed = Some(ObservedWords {
                group: format!("app:{}:{}", app.name, session.tool),
                who: label.clone(),
                label,
            });
            out.push(input);
        }
    }
    out
}

/// Another app's group in words: the app for a desktop app (`ChatGPT`),
/// else the tool in it (`Codex in Terminal`).
fn app_group_label(tree: &TreeInput) -> String {
    let app = tree.app.clone().unwrap_or_default();
    match (tree.place, tree.tool.as_deref()) {
        (Some("terminal" | "editor"), Some(tool)) => {
            format!("{} in {app}", crate::features::quota::provider_name(tool))
        }
        _ => app,
    }
}

/// AI tools' share of the Mac.
#[derive(Clone, PartialEq, Debug, Default, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ToolTotalsInfo {
    /// How many trees.
    pub count: u32,
    /// The memory includes estimates (a tree measured by summing its
    /// processes' memory).
    pub memory_estimate: bool,
    /// Share of the whole Mac's CPU (all cores), percent; `null` until
    /// measured.
    pub cpu_pct: Option<f64>,
    /// Memory, bytes.
    #[ts(type = "number")]
    pub rss_bytes: u64,
}

/// One AI tool's share of This Mac (the menu bar, AJ-E1411).
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ToolGroupInfo {
    /// The tool's id (its adapter's) for a group of sessions; for an
    /// app's group, its key: an app's id (`claude-app`, `codex-app`) or
    /// `terminal:<tool>`.
    pub tool: String,
    /// The tool in words ("Claude Code", "Claude app", `ChatGPT (Codex)`,
    /// "claude in a terminal").
    pub label: String,
    /// How an alert names an app's group ("The Claude app"); `null` for
    /// a group of sessions (each is named by its own name).
    pub who: Option<String>,
    /// Its trees are sessions, one each, with a page: a CLI app's
    /// sessions, in AI Juggler's terminal or the user's own. Otherwise an
    /// app's group: a desktop app's sessions share its process, so they
    /// are its windows, one entry per app.
    pub ours: bool,
    /// The tool's figures, as [`ToolTotalsInfo`].
    pub totals: ToolTotalsInfo,
    /// CPU as Home's rows count it: the tool's trees summed, 100% is one
    /// core busy (Activity Monitor's measure). `None` until every tree
    /// is measured.
    pub cpu_one_core_pct: Option<f64>,
}

#[allow(clippy::cast_precision_loss)] // shares for display
pub(crate) fn totals(trees: &[&TreeInput], cores: u32) -> ToolTotalsInfo {
    let measured: Vec<f64> = trees.iter().filter_map(|tree| tree.stats.cpu_pct).collect();
    ToolTotalsInfo {
        count: u32::try_from(trees.len()).unwrap_or(u32::MAX),
        memory_estimate: trees.iter().any(|tree| tree.place.is_some()),
        cpu_pct: (!trees.is_empty() && measured.len() == trees.len())
            .then(|| (measured.iter().sum::<f64>() / f64::from(cores.max(1))).min(100.0))
            .or_else(|| trees.is_empty().then_some(0.0)),
        rss_bytes: trees.iter().map(|tree| tree.stats.rss_bytes).sum(),
    }
}

/// CPU summed over trees as Home's rows count it (100% is one core);
/// `None` while any tree is unmeasured.
pub(crate) fn one_core(trees: &[&TreeInput]) -> Option<f64> {
    trees
        .iter()
        .map(|tree| tree.stats.cpu_pct)
        .sum::<Option<f64>>()
}

/// The group a tree is listed under: its [`ToolGroupInfo::tool`] — the
/// tool of a session (the observed tool when its tool isn't known yet), or
/// an app's group: its app, its tool in a terminal (both from the
/// adapters' shapes), or `app:<app>:<tool>` for another app's sessions
/// the Processes view found.
pub(crate) fn group_of(tree: &TreeInput) -> String {
    // A session (a CLI app's, in any terminal) is listed under its tool.
    if tree.session_id.is_some() {
        return tree
            .tool
            .clone()
            .unwrap_or_else(|| OBSERVED_TOOL.to_string());
    }
    match (&tree.observed, tree.place) {
        (Some(words), _) => words.group.clone(),
        (None, Some(place)) => place.to_string(),
        (None, None) => tree
            .tool
            .clone()
            .unwrap_or_else(|| OBSERVED_TOOL.to_string()),
    }
}

/// Each AI tool on its own: the sessions (`ours`: every tree that is a
/// session, in any terminal) grouped by Provider (heaviest first), then
/// each tool's desktop app, then each tool in a terminal (each heaviest
/// first).
pub(crate) fn by_tool(
    ours: &[&TreeInput],
    theirs: &[&TreeInput],
    cores: u32,
) -> Vec<ToolGroupInfo> {
    let mut providers: std::collections::BTreeMap<String, Vec<&TreeInput>> =
        std::collections::BTreeMap::new();
    for tree in ours {
        providers.entry(group_of(tree)).or_default().push(tree);
    }
    let mut groups: Vec<ToolGroupInfo> = providers
        .into_iter()
        .map(|(provider, trees)| ToolGroupInfo {
            label: crate::features::quota::provider_name(&provider),
            tool: provider,
            who: None,
            ours: true,
            totals: totals(&trees, cores),
            cpu_one_core_pct: one_core(&trees),
        })
        .collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.totals.rss_bytes));
    for place in ["desktop", "terminal"] {
        let mut keyed: std::collections::BTreeMap<String, Vec<&TreeInput>> =
            std::collections::BTreeMap::new();
        for tree in theirs
            .iter()
            .copied()
            .filter(|tree| tree.place == Some(place) && tree.app.is_none())
        {
            keyed.entry(group_of(tree)).or_default().push(tree);
        }
        let mut found: Vec<ToolGroupInfo> = keyed
            .into_iter()
            .map(|(key, trees)| {
                let words = trees.iter().find_map(|tree| tree.observed.as_ref());
                ToolGroupInfo {
                    label: words.map_or_else(|| key.clone(), |words| words.label.clone()),
                    who: words.map(|words| words.who.clone()),
                    tool: key,
                    ours: false,
                    totals: totals(&trees, cores),
                    cpu_one_core_pct: one_core(&trees),
                }
            })
            .collect();
        found.sort_by_key(|group| std::cmp::Reverse(group.totals.rss_bytes));
        groups.extend(found);
    }
    // AJ-E2407: every other app's sessions, by app and tool, heaviest first.
    let mut apps: std::collections::BTreeMap<String, Vec<&TreeInput>> =
        std::collections::BTreeMap::new();
    for tree in theirs.iter().copied().filter(|tree| tree.app.is_some()) {
        apps.entry(group_of(tree)).or_default().push(tree);
    }
    let mut others: Vec<ToolGroupInfo> = apps
        .into_iter()
        .map(|(key, trees)| {
            let words = trees.iter().find_map(|tree| tree.observed.as_ref());
            ToolGroupInfo {
                label: words.map_or_else(|| key.clone(), |words| words.label.clone()),
                who: words.map(|words| words.who.clone()),
                tool: key,
                ours: false,
                totals: totals(&trees, cores),
                cpu_one_core_pct: one_core(&trees),
            }
        })
        .collect();
    others.sort_by_key(|group| std::cmp::Reverse(group.totals.rss_bytes));
    groups.extend(others);
    groups
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::features::processes::model::tests_support::session;
    use crate::features::processes::model::{AppNode, Rollup, SessionNode};
    use juggler_supervisor::LiveProcessStats;

    fn app(name: &str, kind: &str, sessions: Vec<SessionNode>) -> AppNode {
        AppNode {
            key: format!("a:{name}"),
            app_id: None,
            name: name.into(),
            pid: None,
            ours: false,
            kind: Some(kind.into()),
            sessions,
            rollup: Rollup::default(),
        }
    }

    fn measured(rss: u64, pids: &[u32]) -> ObservedTree {
        ObservedTree {
            stats: LiveProcessStats {
                child_count: 1,
                cpu_pct: Some(3.0),
                rss_bytes: rss,
            },
            pids: pids.to_vec(),
            ..ObservedTree::default()
        }
    }

    /// The go sitting (2026-11-07): "node about 14 GB" while node's
    /// processes held about 3.6 GB. A session inside another's tree is
    /// counted once, by the tree it's in.
    #[test]
    fn a_session_inside_another_sessions_tree_is_counted_once() {
        let graph = Graph {
            apps: vec![app(
                "node",
                "terminal",
                vec![
                    session("claude-code", "Outer", 100, true),
                    session("claude-code", "Worker", 101, true),
                    session("claude-code", "Its worker", 102, true),
                    session("claude-code", "Apart", 200, true),
                ],
            )],
            ..Graph::default()
        };
        let extra = HashMap::from([
            (100, measured(3 << 30, &[100, 101, 102])),
            (101, measured(2 << 30, &[101, 102])),
            (102, measured(1 << 30, &[102])),
            (200, measured(1 << 30, &[200])),
        ]);
        let trees = graph_trees(&graph, &HashMap::new(), &extra);
        let roots: Vec<Option<u32>> = trees.iter().map(|tree| tree.root_pid).collect();
        assert_eq!(roots, vec![Some(100), Some(200)]);
        let total: u64 = trees.iter().map(|tree| tree.stats.rss_bytes).sum();
        assert_eq!(total, 4 << 30, "3 GB and 1 GB, never 7 GB");
    }

    /// AJ-E2407: This Mac lists every other app's AI sessions the Processes
    /// view found, by app and tool, each by its title; a session a Claude
    /// tool's own row already counts, or one that ended, isn't counted twice.
    #[test]
    fn other_apps_sessions_come_from_the_graph_grouped_by_app_and_tool() {
        let graph = Graph {
            apps: vec![
                app(
                    "ChatGPT",
                    "desktop",
                    vec![
                        session("codex", "Landing page", 7300, true),
                        session("codex", "Old one", 7310, false),
                    ],
                ),
                app(
                    "Terminal",
                    "terminal",
                    vec![session("codex", "", 7400, true)],
                ),
                app(
                    "Claude",
                    "desktop",
                    vec![session("claude-code", "Blog", 9001, true)],
                ),
            ],
            ..Graph::default()
        };
        // The Claude app's own tree (its scan's row) holds 9001.
        let observed = HashMap::from([(9000, measured(4 << 30, &[9000, 9001]))]);
        let extra = HashMap::from([
            (7300, measured(195 << 20, &[7300])),
            (7310, measured(10 << 20, &[7310])),
            (7400, measured(700 << 20, &[7400])),
            (9001, measured(300 << 20, &[9001])),
        ]);
        let trees = graph_trees(&graph, &observed, &extra);
        let roots: Vec<Option<u32>> = trees.iter().map(|tree| tree.root_pid).collect();
        assert_eq!(roots, vec![Some(7300), Some(7400)]);
        assert_eq!(trees[0].title.as_deref(), Some("Landing page"));
        assert_eq!(trees[1].title, None, "no title: its app's name shows");
        let theirs: Vec<&TreeInput> = trees.iter().collect();
        let groups = by_tool(&[], &theirs, 8);
        let words: Vec<(&str, &str)> = groups
            .iter()
            .map(|group| (group.tool.as_str(), group.label.as_str()))
            .collect();
        assert_eq!(
            words,
            vec![
                ("app:Terminal:codex", "Codex in Terminal"),
                ("app:ChatGPT:codex", "ChatGPT"),
            ],
            "heaviest first, none of them under the Claude app"
        );
        assert!(groups.iter().all(|group| !group.ours));
    }

    fn busy(
        root: Option<u32>,
        session: Option<&str>,
        place: Option<&'static str>,
        group: &str,
    ) -> TreeInput {
        TreeInput {
            root_pid: root,
            session_id: session.map(str::to_string),
            place,
            observed: place.map(|_| ObservedWords {
                group: group.into(),
                label: group.into(),
                who: group.into(),
            }),
            tool: Some("claude-code".into()),
            account_label: None,
            stats: LiveProcessStats {
                child_count: 2,
                cpu_pct: Some(120.0),
                rss_bytes: 3 << 30,
            },
            ring: (0..=30)
                .map(|i| juggler_supervisor::TreeSample {
                    at_ms: i * 2_000,
                    cpu_pct: Some(120.0),
                    rss_bytes: 3 << 30,
                })
                .collect(),
            hog_rules: Vec::new(),
            app: None,
            title: None,
        }
    }

    /// 2026-12-06 ruling: a `claude` in the user's own terminal is a
    /// session on This Mac as one in AI Juggler's terminal is: its own
    /// tree with its key (its page, its actions), its name, listed with
    /// the tool's other sessions, judged by the same CPU and memory rules
    /// and alerted on by itself. A desktop app's sessions share the app's
    /// process: the app stays one entry.
    #[test]
    fn a_session_in_the_users_own_terminal_is_its_own_tree() {
        let key = crate::features::sessions::seen::source_key("acct-work", "c-1");
        let mut trees = vec![
            busy(None, Some("s-1"), None, "claude-code"),
            busy(Some(501), None, Some("terminal"), "terminal:claude-code"),
            // A session whose process is a child of its tree's root.
            busy(Some(700), None, Some("terminal"), "terminal:claude-code"),
            busy(Some(600), None, Some("desktop"), "claude-app"),
        ];
        let session = |key: &str, name: &str| CliSession {
            key: key.into(),
            name: name.into(),
            tool: "claude-code".into(),
            account_label: "work".into(),
        };
        let child = crate::features::sessions::seen::source_key("acct-work", "c-2");
        let by_pid = HashMap::from([
            (501, session(&key, "Tidy the build script")),
            (701, session(&child, "Fix the flaky test")),
            // A desktop app's session runs inside the app's process.
            (
                601,
                session(
                    &crate::features::sessions::seen::source_key("acct-work", "c-3"),
                    "Blog",
                ),
            ),
        ]);
        as_sessions(&mut trees, &by_pid, |root| match root {
            700 => vec![700, 701],
            600 => vec![600, 601],
            _ => vec![root],
        });
        assert_eq!(trees[1].session_id.as_deref(), Some(key.as_str()));
        assert_eq!(trees[1].title.as_deref(), Some("Tidy the build script"));
        assert_eq!(trees[1].account_label.as_deref(), Some("work"));
        assert_eq!(trees[2].session_id.as_deref(), Some(child.as_str()));
        assert_eq!(trees[3].session_id, None, "the desktop app stays one entry");

        let mut machine = crate::machine_health::health_of(
            &juggler_supervisor::machine::MachineSnapshot::default(),
            &juggler_supervisor::machine::RoomThresholds::default(),
        );
        machine.cores = 8;
        machine.sampled = true;
        let info = crate::machine_health::assemble(machine, &trees, (0, 0));
        // One group of Claude Code sessions, then the Claude app.
        let groups: Vec<(&str, bool, u32)> = info
            .by_tool
            .iter()
            .map(|group| (group.tool.as_str(), group.ours, group.totals.count))
            .collect();
        assert_eq!(groups, [("claude-code", true, 3), ("claude-app", false, 1)]);
        // The same heavy rule for both sessions: CPU and memory.
        let heavy = |id: &str| {
            info.heavy
                .iter()
                .find(|tree| tree.session_id.as_deref() == Some(id))
                .and_then(|tree| tree.heavy_note.clone())
        };
        assert_eq!(heavy("s-1"), heavy(&key));
        assert!(heavy(&key).is_some_and(|note| note.contains("CPU") && note.contains("GB")));
        // The app's windows: CPU only (its helpers share memory).
        assert!(info.heavy.iter().any(
            |tree| tree.session_id.is_none() && tree.heavy_note.as_deref() == Some("CPU 120%")
        ));
        // Each session working the Mac hard is told of by itself, the one
        // in the user's terminal by its own name.
        let mut engine = crate::machine_alerts::AlertEngine::default();
        engine.evaluate(&info, 0);
        let active = engine.active();
        let heavy: Vec<(Option<&str>, Option<&str>)> = active
            .iter()
            .filter(|alert| alert.kind == "heavy")
            .map(|alert| (alert.session_id.as_deref(), alert.subject_name.as_deref()))
            .collect();
        assert!(heavy.contains(&(Some("s-1"), None)), "{heavy:?}");
        assert!(
            heavy.contains(&(Some(key.as_str()), Some("Tidy the build script"))),
            "{heavy:?}"
        );
    }
}
