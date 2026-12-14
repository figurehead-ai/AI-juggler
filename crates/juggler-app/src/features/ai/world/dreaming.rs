//! Dreaming's consolidation (Bot memory v2 §8, 0.5.10): while Bot is
//! idle, after gyrus's own pass (tiers, the score, fading outcomes,
//! duplicates, [`gyrus::dream`]), Bot's memories are consolidated by
//! code, no model:
//!
//! 1. **Roll up.** An event node past its kind's retention is compacted
//!    into its Pattern: the pattern already holds its count, days and
//!    dated evidence (the write path counted them), so the event goes and
//!    the pattern notes it (`rolled_up`). Consolidation derives; it never
//!    rewrites the pattern's counts (complementary learning systems, 1995).
//! 2. **Patterns' shape.** Rate per week, the usual day and time, the
//!    trend, the worst and last outcome ([`super::pattern::shape`]),
//!    stored when a fact in it changed.
//! 3. **Reflections on probation** (the model's, [`super::reflect`]): one
//!    is promoted when every pattern it cites has happened again (a later
//!    pattern agrees), contradicted and put away when one it cites is now
//!    happening less, and retired when one it cites is gone.
//!
//! Every move is logged per item, ids and verbs (`Consolidated.moved`),
//! so "What Bot did while idle" can say it.

use gyrus::{Authority, Batch, Label, NewLink, NewNode, NodeRow, Op, Tier};
use jiff::tz::TimeZone;
use juggler_core::storage::memory::world::WorldReader;
use serde_json::{Value, json};

use super::event::{int, text};
use super::pack::{self, Sort};
use super::pattern;

/// The nodes read at a time.
pub const PAGE: usize = 200;
/// The items a pass logs by id (the rest are counted).
pub const MOVED_LOGGED: usize = 50;

const DAY_MS: f64 = 86_400_000.0;

/// How sure a promoted reflection is.
pub const PROMOTED_CONFIDENCE: f32 = 0.8;

/// What a consolidation planned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Consolidated {
    /// Events compacted into their pattern.
    pub rolled_up: usize,
    /// Patterns whose shape changed.
    pub shaped: usize,
    /// Reflections promoted out of probation.
    pub promoted: usize,
    /// Reflections a pattern now contradicts, put away.
    pub contradicted: usize,
    /// Reflections whose evidence is gone, retired.
    pub retired: usize,
    /// (key, verb) per item moved, at most [`MOVED_LOGGED`]; the verb is a
    /// code (`rolled_up`, `promoted`, `contradicted`, `retired`): the log
    /// refuses words, and with them the whole pass's line.
    pub moved: Vec<(String, &'static str)>,
    /// Items moved past the log's [`MOVED_LOGGED`].
    pub moved_more: usize,
    /// It stopped at the write budget (the next pass carries on).
    pub stopped: bool,
}

impl Consolidated {
    fn moved(&mut self, key: &str, verb: &'static str) {
        if self.moved.len() < MOVED_LOGGED {
            self.moved.push((key.to_owned(), verb));
        } else {
            self.moved_more += 1;
        }
    }
}

/// A stored node written again with new `props`, everything else as it
/// is (an upsert never lowers a tier, a priority or an outcome).
#[must_use]
pub fn restate(row: &NodeRow, props: Value) -> NewNode {
    let label = if row.untrusted {
        Label::Untrusted(row.label.clone())
    } else {
        Label::Trusted(row.label.clone())
    };
    NewNode {
        props,
        tier: row.tier,
        priority: row.priority,
        salience: row.salience,
        confidence: row.confidence,
        importance: row.importance,
        intensity: row.intensity,
        valence: row.valence,
        authority: row.authority,
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        ..NewNode::new(&row.kind, &row.key, label, row.as_of)
    }
}

/// Plans one consolidation (see the module) over what `reader` holds, at
/// most `max_ops` writes.
#[must_use]
pub fn plan(
    reader: &WorldReader<'_>,
    now_ms: i64,
    zone: &TimeZone,
    max_ops: usize,
) -> (Batch, Consolidated) {
    let mut batch = Batch::new();
    let mut out = Consolidated::default();
    roll_up(reader, now_ms, max_ops, &mut batch, &mut out);
    shape(reader, now_ms, zone, max_ops, &mut batch, &mut out);
    for sort in [Sort::State, Sort::Procedure] {
        probation(reader, sort, now_ms, zone, max_ops, &mut batch, &mut out);
    }
    (batch, out)
}

/// Every row of `kind`, a page at a time, until `each` says stop.
fn each_row(reader: &WorldReader<'_>, kind: &str, mut each: impl FnMut(&NodeRow) -> bool) {
    let mut after = 0;
    loop {
        let Ok(rows) = reader.of_kind(kind, after, PAGE) else {
            return;
        };
        for row in &rows {
            if !each(row) {
                return;
            }
        }
        match rows.last() {
            Some(last) if rows.len() == PAGE => after = last.id,
            _ => return,
        }
    }
}

fn full(batch: &Batch, out: &mut Consolidated, max_ops: usize) -> bool {
    let over = batch.ops.len() >= max_ops;
    out.stopped |= over;
    over
}

/// Step 1: events past their kind's retention go into their pattern.
fn roll_up(
    reader: &WorldReader<'_>,
    now_ms: i64,
    max_ops: usize,
    batch: &mut Batch,
    out: &mut Consolidated,
) {
    let Some(kind) = Sort::Event.node_kind() else {
        return;
    };
    let mut patterns: Vec<(NodeRow, i64)> = Vec::new();
    each_row(reader, kind, |row| {
        if full(batch, out, max_ops) {
            return false;
        }
        let Some(ev) = text(&row.props, "event").and_then(pack::event) else {
            return true;
        };
        #[expect(clippy::cast_precision_loss, reason = "ages in ms fit an f64")]
        let age = now_ms.saturating_sub(int(&row.props, "last")) as f64 / DAY_MS;
        if age < ev.retention || row.authority == Authority::User {
            return true;
        }
        // An event names its pattern (0.5.10: a kind that splits by
        // values has one per value); one written before by its subject.
        let pattern_key = text(&row.props, super::gate::PATTERN)
            .map(str::to_owned)
            .or_else(|| text(&row.props, "subject").and_then(|s| pack::pattern_key(ev.name, s)));
        if let Some(key) = pattern_key {
            match patterns.iter_mut().find(|(p, _)| p.key == key) {
                Some((_, n)) => *n += 1,
                None => {
                    if let Ok(Some(p)) = reader.node(&key) {
                        patterns.push((p, 1));
                    }
                }
            }
        }
        batch.op(Op::Remove {
            key: row.key.clone(),
        });
        out.rolled_up += 1;
        out.moved(&row.key, "rolled_up");
        true
    });
    for (row, n) in patterns {
        let mut props = row.props.clone();
        props["rolled_up"] = json!(int(&props, "rolled_up") + n);
        batch.node(restate(&row, props));
    }
}

/// Takes the node `key` an earlier step planned out of `batch`, if any.
fn planned(batch: &mut Batch, key: &str) -> Option<NewNode> {
    let at = batch
        .ops
        .iter()
        .position(|op| matches!(op, Op::Upsert(n) if n.key == key))?;
    match batch.ops.remove(at) {
        Op::Upsert(node) => Some(node),
        _ => None,
    }
}

/// How much a pattern's rate per week must move to be stored again.
const PER_WEEK_STEP: f64 = 0.5;

/// Step 2: each pattern's shape, stored when a fact in it changed.
fn shape(
    reader: &WorldReader<'_>,
    now_ms: i64,
    zone: &TimeZone,
    max_ops: usize,
    batch: &mut Batch,
    out: &mut Consolidated,
) {
    let Some(kind) = Sort::Pattern.node_kind() else {
        return;
    };
    each_row(reader, kind, |row| {
        if full(batch, out, max_ops) {
            return false;
        }
        if row.archived {
            return true;
        }
        // A pattern the roll-up already restated is changed there.
        let planned = planned(batch, &row.key);
        let base = planned.as_ref().map_or(&row.props, |n| &n.props);
        let fresh = pattern::shape(base, now_ms, zone).to_json();
        let was = row.props.get("shape").cloned().unwrap_or(Value::Null);
        let moved = |name: &str| fresh.get(name) != was.get(name);
        let rate = |v: &Value| v.get("per_week").and_then(Value::as_f64).unwrap_or(-1.0);
        let changed = ["weekday", "part", "trend", "worst", "last"]
            .iter()
            .any(|n| moved(n))
            || (rate(&fresh) - rate(&was)).abs() >= PER_WEEK_STEP;
        if changed {
            let mut node = planned.unwrap_or_else(|| restate(row, row.props.clone()));
            node.props["shape"] = fresh;
            batch.node(node);
            out.shaped += 1;
        } else if let Some(node) = planned {
            batch.node(node);
        }
        true
    });
}

/// What a cited memory says now about a reflection resting on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cited {
    /// It happened again since.
    Agrees,
    /// Nothing new.
    Same,
    /// It happens less now.
    Contradicts,
    /// It is gone.
    Gone,
}

/// Step 3: reflections on probation of `sort` (written by the model,
/// `probation` in their props).
fn probation(
    reader: &WorldReader<'_>,
    sort: Sort,
    now_ms: i64,
    zone: &TimeZone,
    max_ops: usize,
    batch: &mut Batch,
    out: &mut Consolidated,
) {
    let Some(kind) = sort.node_kind() else {
        return;
    };
    let fewer = pack::quality(TREND).and_then(|q| match q.scale {
        pack::Scale::Ordinal(words) => words.first().copied(),
        pack::Scale::Numeric { .. } => None,
    });
    each_row(reader, kind, |row| {
        if full(batch, out, max_ops) {
            return false;
        }
        let on_probation = row.props.get("probation").and_then(Value::as_bool) == Some(true);
        if row.authority != Authority::Model || !on_probation || row.valid_to.is_some() {
            return true;
        }
        let cites: Vec<String> = row
            .props
            .get("cites")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let verdicts: Vec<(String, Cited)> = cites
            .iter()
            .map(|key| {
                let then = row
                    .props
                    .get("cite_counts")
                    .and_then(|m| m.get(key))
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let verdict = match reader.node(key) {
                    Ok(Some(source)) if !source.archived => {
                        let shape = pattern::shape(&source.props, now_ms, zone);
                        if fewer.is_some() && shape.trend == fewer {
                            Cited::Contradicts
                        } else if int(&source.props, "count") > then {
                            Cited::Agrees
                        } else {
                            Cited::Same
                        }
                    }
                    _ => Cited::Gone,
                };
                (key.clone(), verdict)
            })
            .collect();
        if verdicts.is_empty() || verdicts.iter().any(|(_, v)| *v == Cited::Gone) {
            put_away(batch, &row.key, now_ms);
            out.retired += 1;
            out.moved(&row.key, "retired");
        } else if let Some((against, _)) = verdicts.iter().find(|(_, v)| *v == Cited::Contradicts) {
            batch.link(NewLink::new(&row.key, CONTRADICTS, against, "dream"));
            put_away(batch, &row.key, now_ms);
            out.contradicted += 1;
            out.moved(&row.key, "contradicted");
        } else if verdicts.iter().all(|(_, v)| *v == Cited::Agrees) {
            let mut props = row.props.clone();
            props["probation"] = json!(false);
            props["promoted_at"] = json!(now_ms);
            let mut node = restate(row, props);
            node.tier = node.tier.max(Tier::Mid);
            node.confidence = PROMOTED_CONFIDENCE;
            batch.node(node);
            out.promoted += 1;
            out.moved(&row.key, "promoted");
        }
        true
    });
}

/// A reflection that no longer holds: closed (no longer current, kept in
/// its history) and put away.
fn put_away(batch: &mut Batch, key: &str, now_ms: i64) {
    batch.op(Op::Close {
        key: key.to_owned(),
        at: now_ms,
    });
    batch.op(Op::Archive {
        key: key.to_owned(),
    });
}

/// The quality dimension a pattern's trend is on.
const TREND: &str = "trend";
/// The link from a reflection to the pattern that contradicts it.
const CONTRADICTS: &str = "contradicts";
