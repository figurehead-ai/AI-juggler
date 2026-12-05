//! A session's processes in tree order (moved out of [`super::model`] by
//! size, 0.5.5 J25): parents before children, each indented by depth.

use std::collections::{HashMap, HashSet};

use super::model::ProcNode;

/// Orders `nodes` as a tree (parents before children, depth set), each
/// node's children by pid; nodes whose parent isn't among them start at
/// depth 0 (or under `root`, when one is given and alive).
pub(super) fn tree_order(mut nodes: Vec<ProcNode>, root: Option<u32>) -> Vec<ProcNode> {
    let pids: HashSet<u32> = nodes.iter().map(|node| node.pid).collect();
    let mut children: HashMap<Option<u32>, Vec<usize>> = HashMap::new();
    nodes.sort_by_key(|node| (node.start_time, node.pid));
    for (index, node) in nodes.iter().enumerate() {
        let parent = node
            .parent_pid
            .filter(|parent| pids.contains(parent) && Some(node.pid) != root)
            .or_else(|| root.filter(|root| *root != node.pid && pids.contains(root)));
        children.entry(parent).or_default().push(index);
    }
    let mut order: Vec<(usize, u8)> = Vec::with_capacity(nodes.len());
    let mut seen: HashSet<usize> = HashSet::new();
    let mut stack: Vec<(usize, u8)> = children
        .get(&None)
        .map(|tops| tops.iter().rev().map(|index| (*index, 0)).collect())
        .unwrap_or_default();
    while let Some((index, depth)) = stack.pop() {
        if !seen.insert(index) {
            continue;
        }
        order.push((index, depth));
        if let Some(kids) = children.get(&Some(nodes[index].pid)) {
            for kid in kids.iter().rev() {
                stack.push((*kid, depth.saturating_add(1)));
            }
        }
    }
    // A cycle in stale parent links: whatever wasn't reached goes last.
    for index in 0..nodes.len() {
        if !seen.contains(&index) {
            order.push((index, 0));
        }
    }
    let mut slots: Vec<Option<ProcNode>> = nodes.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|(index, depth)| {
            slots[index].take().map(|mut node| {
                node.depth = depth;
                node
            })
        })
        .collect()
}
