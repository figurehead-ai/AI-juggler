//! The overlay's controls: the floor switcher, the View button and the
//! Mac alert's chip, in one style (a dark chip, an underline).

use super::{Out, Quad};
use crate::camera::View;
use crate::driver::Chip;
use crate::flags::{DANGER, WARNING};
use crate::tex::Icon;

/// The controls' accent: the floor in view's underline, View's, and the
/// "opened" note's edge (selection and the user's own clicks, never a
/// status).
pub(super) const ACCENT: [f32; 4] = [0.53, 0.53, 0.96, 1.0];

/// This Mac's alert as the overlay shows it: what kind (the alert's
/// `kind`: `memory_pressure`, `swap`, `cpu`, `thermal`, `disk`, `heavy`)
/// and whether it's critical.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacAlert<'a> {
    /// The alert's kind.
    pub kind: &'a str,
    /// Critical (macOS's critical memory pressure or heat, a disk out of
    /// room): red; otherwise amber.
    pub critical: bool,
}

/// The Mac chip's words: what (`MAC MEMORY`) and its state (`HIGH`), and
/// its badge. Short, in the controls' voice, never an alarm.
#[must_use]
pub fn mac_chip_words(alert: MacAlert<'_>) -> (&'static str, &'static str, Icon) {
    match (alert.kind, alert.critical) {
        ("memory_pressure", false) => ("MAC MEMORY", "HIGH", Icon::Low),
        ("memory_pressure", true) => ("MAC MEMORY", "CRITICAL", Icon::Out),
        ("swap", _) => ("MAC MEMORY", "SWAPPING", Icon::Low),
        ("cpu", _) => ("MAC CPU", "BUSY", Icon::Hot),
        ("thermal", false) => ("MAC", "HOT", Icon::Hot),
        ("thermal", true) => ("MAC", "OVERHEATING", Icon::Hot),
        ("disk", _) => ("MAC DISK", "FULL", Icon::Out),
        ("heavy", _) => ("MAC", "WORKING HARD", Icon::Hot),
        _ => ("MAC", "CHECK", Icon::Low),
    }
}

/// The Mac chip: the floor tabs' and View's style (a dark chip, an
/// underline), its badge, "MAC MEMORY: HIGH" with the state in amber, or
/// red when critical; right under View. Still: no pulse, no flashing
/// (WCAG 2.3.1, Reduce motion). Its place.
pub(super) fn mac_chip(o: &mut Out<'_>, alert: MacAlert<'_>, u: f32, w: f32) -> [f32; 4] {
    let (what, state, icon) = mac_chip_words(alert);
    let what = format!("{what}: ");
    // AJ-E3616: the one rule's `room`: L3 when critical, else L2
    let tone = if alert.critical { DANGER } else { WARNING };
    let bw = 17.0 * u + o.text_w(&what, u) + o.text_w(state, u);
    let r = [(w - bw - 12.0 * u).round(), 30.0 * u, bw, 12.0 * u];
    o.rect(r[0], r[1], r[2], r[3], [0.11, 0.1, 0.15, 0.85]);
    o.rect(r[0], r[1] + r[3], r[2], u, tone);
    if let Some(src) = o.scene.ui.badge.get(&icon).copied() {
        o.q.push(Quad {
            dst: [r[0] + 3.0 * u, r[1] + 1.5 * u, 9.0 * u, 9.0 * u],
            src,
            tint: [1.0; 4],
        });
    }
    let tx = r[0] + 14.0 * u;
    o.text(tx, r[1] + 2.5 * u, &what, u, [0.85, 0.84, 0.92, 1.0]);
    o.text(tx + o.text_w(&what, u), r[1] + 2.5 * u, state, u, tone);
    r
}

pub(super) fn view_button(o: &mut Out<'_>, u: f32, w: f32) -> [f32; 4] {
    let label = "VIEW";
    let bw = o.text_w(label, u) + 22.0 * u;
    let r = [(w - bw - 12.0 * u).round(), 14.0 * u, bw, 12.0 * u];
    o.rect(r[0], r[1], r[2], r[3], [0.11, 0.1, 0.15, 0.85]);
    o.rect(r[0], r[1] + r[3], r[2], u, ACCENT);
    o.text(
        r[0] + 5.0 * u,
        r[1] + 2.5 * u,
        label,
        u,
        [0.96, 0.94, 1.0, 1.0],
    );
    // a small arrow down: it opens a menu
    let (ax, ay) = (r[0] + r[2] - 12.0 * u, r[1] + 5.0 * u);
    for step in 0..3 {
        let st = step as f32;
        o.rect(
            ax + st * u,
            ay + st * u,
            (5.0 - 2.0 * st) * u,
            u,
            [0.85, 0.83, 0.96, 1.0],
        );
    }
    r
}

/// The floor switcher: Building, then each floor from the top.
pub(super) fn switcher(o: &mut Out<'_>, view: &View, u: f32) -> Vec<Chip> {
    let mut chips = Vec::new();
    let mut x = 16.0 * u;
    let mut items: Vec<(String, Option<usize>)> = vec![("BUILDING".into(), None)];
    items.extend(
        (0..o.scene.floors)
            .rev()
            .map(|f| (o.scene.floor_label(f), Some(f))),
    );
    for (s, floor) in items {
        let active = view.focus == floor;
        // AJ-E3516: each floor's waiting count on its tab
        let tower = floor.and_then(|f| o.scene.tower_floors.get(f));
        let waiting = tower.map_or(0, |t| t.waiting);
        let broken = tower.is_some_and(|t| t.broken);
        let count = (waiting > 0).then(|| format!("!{waiting}"));
        let extra = count.as_ref().map_or(0.0, |c| o.text_w(c, u) + 4.0 * u);
        let r = [x, 14.0 * u, o.text_w(&s, u) + extra + 10.0 * u, 12.0 * u];
        o.rect(
            r[0],
            r[1],
            r[2],
            r[3],
            if active {
                [0.16, 0.14, 0.22, 0.95]
            } else {
                [0.11, 0.1, 0.15, 0.75]
            },
        );
        if active {
            o.rect(r[0], r[1] + r[3], r[2], u, ACCENT);
        }
        o.text(
            r[0] + 5.0 * u,
            r[1] + 2.5 * u,
            &s,
            u,
            if active {
                [1.0; 4]
            } else {
                [0.7, 0.72, 0.8, 1.0]
            },
        );
        if let Some(c) = &count {
            // AJ-E3616: the floor's L2 and L3 sessions in the tab's own
            // ink (the bell's rule: the count is neutral), red only while
            // one on it broke
            let own = if active {
                [1.0; 4]
            } else {
                [0.7, 0.72, 0.8, 1.0]
            };
            let tone = count_tone(broken, own);
            o.text(r[0] + 9.0 * u + o.text_w(&s, u), r[1] + 2.5 * u, c, u, tone);
        }
        chips.push((r, floor));
        x += r[2] + 4.0 * u;
    }
    chips
}

/// AJ-E1548 #23: the first-open line, what the Floor's pieces mean, in
/// the controls' style; its last row says how it goes (a click on it,
/// kept on this Mac by the app). Only the overlay's glyphs
/// ([`crate::tex::GLYPHS`]).
pub const INTRO: [&str; 3] = [
    "EACH AREA IS ONE APP · EACH FLOOR A PAGE OF APPS",
    "EACH PERSON IS A SESSION: TYPING IS WORKING, WAVING NEEDS YOU",
    "CLICK HERE TO HIDE THIS",
];

/// The first-open line, bottom left over the hint line, wrapped to the
/// window; its place (kept clear, and a click on it hides it).
pub(super) fn intro_note(o: &mut Out<'_>, u: f32, w: f32, above: f32) -> [f32; 4] {
    let pad = 6.0 * u;
    let room = (w - 24.0 * u - 2.0 * pad).max(40.0 * u);
    let rows: Vec<(String, bool)> = INTRO
        .iter()
        .enumerate()
        .flat_map(|(n, s)| {
            super::wrap(o, s, (room, u), 3)
                .into_iter()
                .map(move |row| (row, n + 1 == INTRO.len()))
        })
        .collect();
    let tw = rows
        .iter()
        .map(|(row, _)| o.text_w(row, u))
        .fold(0.0, f32::max);
    let pitch = 10.0 * u;
    let (bw, bh) = (tw + 2.0 * pad, rows.len() as f32 * pitch + 2.0 * u);
    let r = [12.0 * u, (above - 4.0 * u - bh).max(0.0).round(), bw, bh];
    o.rect(r[0], r[1], r[2], r[3], [0.11, 0.1, 0.15, 0.85]);
    for (n, (row, muted)) in rows.iter().enumerate() {
        let tint = if *muted {
            [0.7, 0.72, 0.8, 1.0]
        } else {
            [0.96, 0.94, 1.0, 1.0]
        };
        o.text(r[0] + pad, r[1] + 2.5 * u + n as f32 * pitch, row, u, tint);
    }
    r
}

/// AJ-E3516: the lift on a floor's right edge, vertically centred: the
/// floor above (with its waiting count) over this floor's number over
/// the floor below; the buttons are hidden at the top and the bottom.
/// Their rectangles, as floor chips for clicks.
pub(super) fn lift(
    o: &mut Out<'_>,
    f: usize,
    u: f32,
    (w, h): (f32, f32),
) -> (Vec<Chip>, Option<[f32; 4]>) {
    let floors = o.scene.floors;
    if floors < 2 {
        // one floor: nowhere to ride, and a lone "1" says nothing
        return (Vec::new(), None);
    }
    let k = (u - 1.0).max(1.0);
    let label = |n: usize| {
        let waiting = o.scene.tower_floors.get(n).map_or(0, |t| t.waiting);
        (o.scene.floor_label(n), waiting)
    };
    let broke: Vec<bool> = (0..floors)
        .map(|n| o.scene.tower_floors.get(n).is_some_and(|t| t.broken))
        .collect();
    let mut rows: Vec<(Option<usize>, String, usize, i8)> = Vec::new();
    if f + 1 < floors {
        let (s, n) = label(f + 1);
        rows.push((Some(f + 1), s, n, 1));
    }
    rows.push((None, format!("{}", f + 1), 0, 0));
    if f > 0 {
        let (s, n) = label(f - 1);
        rows.push((Some(f - 1), s, n, -1));
    }
    let row_h = 14.0 * k;
    let gap = 3.0 * k;
    let total = rows.len() as f32 * (row_h + gap) + 6.0 * k;
    let mut y = ((h - total) / 2.0).round();
    let top = y;
    let mut chips = Vec::new();
    // one width for the stack: the widest row's
    let bw = rows
        .iter()
        .map(|(to, s, waiting, _)| {
            let tk = if to.is_none() { k * 1.6 } else { k };
            o.text_w(s, tk)
                + if *waiting > 0 {
                    o.text_w(&format!("!{waiting}"), k) + 4.0 * k
                } else {
                    0.0
                }
                + 22.0 * k
        })
        .fold(0.0f32, f32::max);
    for (to, s, waiting, dir) in rows {
        let count = (waiting > 0).then(|| format!("!{waiting}"));
        let big = to.is_none();
        let tk = if big { k * 1.6 } else { k };
        let bh = if big { row_h + 6.0 * k } else { row_h };
        let r = [(w - bw - 12.0 * u).round(), y, bw, bh];
        o.rect(
            r[0],
            r[1],
            r[2],
            r[3],
            if big {
                [0.36, 0.31, 0.84, 0.95]
            } else {
                [0.08, 0.07, 0.12, 0.9]
            },
        );
        let mut tx = r[0] + 7.0 * k;
        if dir != 0 {
            // an arrow: a little stepped triangle
            let (ax, ay) = (tx, r[1] + bh / 2.0);
            for step in 0..4 {
                let s = step as f32;
                let yy = if dir > 0 {
                    ay - 2.0 * k + s * k
                } else {
                    ay + 2.0 * k - s * k
                };
                o.rect(
                    ax + (3.0 - s) * k,
                    yy,
                    (2.0 * s + 1.0) * k,
                    k,
                    [0.9, 0.88, 0.96, 1.0],
                );
            }
            tx += 10.0 * k;
        }
        let ty = r[1] + (bh - 7.0 * tk) / 2.0;
        if big {
            // this floor's number, centred
            tx = r[0] + (bw - o.text_w(&s, tk)) / 2.0;
        }
        o.text(tx.round(), ty.round(), &s, tk, [0.96, 0.94, 1.0, 1.0]);
        if let Some(c) = &count {
            let tone = count_tone(to.is_some_and(|n| broke[n]), [0.96, 0.94, 1.0, 1.0]);
            o.text(
                (tx + o.text_w(&s, tk) + 4.0 * k).round(),
                (r[1] + (bh - 7.0 * k) / 2.0).round(),
                c,
                k,
                tone,
            );
        }
        if let Some(to) = to {
            chips.push((r, Some(to)));
        }
        y += bh + gap;
    }
    // the whole stack, this floor's number too: kept clear of flags
    let stack = [(w - bw - 12.0 * u).round(), top, bw, y - gap - top];
    (chips, Some(stack))
}

/// AJ-E3616: a floor's count of what needs you in `own` ink (the bell's
/// rule: a count is neutral), red only while something on it broke.
pub(super) const fn count_tone(broken: bool, own: [f32; 4]) -> [f32; 4] {
    if broken { DANGER } else { own }
}
