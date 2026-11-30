//! The overlay over the scene: the first-open line (AJ-E1548 #23) and
//! the Mac alert's chip (0.4.2), each kept clear and calm.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test (QUALITY.md §2): its fixtures unwrap and panic on a broken setup"
)]

use super::Live;
use super::Target;
use super::tests::{build, calm_inputs, one_session};
use crate::state::FloorState;

/// AJ-E1548 #23: the first open says what the Floor's pieces are, in one
/// line over the hint line (the window's left, inside it, clear of the
/// hint, every glyph drawable), and the flags keep clear of it; without
/// it nothing is drawn there.
#[test]
fn the_first_open_line_says_what_the_floor_is_and_keeps_clear() {
    use crate::camera::View;
    use crate::overlay::{INTRO, Inputs as Over, build_placed, unit};
    let scene = build(&one_session(FloorState::Asks));
    let frame = scene.frame_size();
    for (size, focus) in [
        ((1600, 1000), Some(0)),
        ((800, 600), Some(0)),
        ((1600, 1000), None),
    ] {
        let view = View {
            focus,
            cam: frame.home(focus, size.0 as f32 / size.1 as f32),
        };
        let vp = view.cam.vp(size.0 as f32 / size.1 as f32);
        let mut out = Vec::new();
        let drawn = scene.frame(&Live::default(), &view.floors(&frame), &mut out);
        let over = Over {
            intro: true,
            ..calm_inputs(&view, &vp, size, &drawn.marks)
        };
        let (with, _, placed) = build_placed(&scene, &over);
        let r = placed.intro.expect("the first-open line");
        let (w, h) = (size.0 as f32, size.1 as f32);
        let hk = (unit(2.0) - 1.0).max(1.0);
        assert!(
            r[0] > 0.0 && r[1] > 0.0 && r[0] + r[2] < w,
            "{r:?} in {size:?}"
        );
        assert!(r[1] + r[3] <= h - 16.0 * hk, "{r:?} over the hint line");
        assert!(placed.kept_clear.contains(&r));
        for chip in &placed.chips {
            let apart = chip[0] >= r[0] + r[2]
                || chip[0] + chip[2] <= r[0]
                || chip[1] >= r[1] + r[3]
                || chip[1] + chip[3] <= r[1];
            assert!(apart, "a flag {chip:?} on the line {r:?}");
        }
        let (without, _, placed) = build_placed(
            &scene,
            &Over {
                intro: false,
                ..over
            },
        );
        assert!(placed.intro.is_none());
        assert!(with.len() > without.len());
    }
    // what it says: the area, the floor, a person's state, and how it goes
    let words = INTRO.join(" ");
    for part in [
        "AREA IS ONE APP",
        "FLOOR",
        "PERSON IS A SESSION",
        "WAVING NEEDS YOU",
        "HIDE",
    ] {
        assert!(words.contains(part), "{part}");
    }
    assert!(
        words.chars().all(|c| crate::tex::GLYPHS.contains(c)),
        "{words}"
    );
}

/// 0.4.2 (the maintainer: "we shouldn't overtake the whole screen in red
/// … why are all of the offices flashing red"): a Mac alert is one still
/// chip under View, amber or red by level, that opens This Mac; the rooms
/// draw exactly what they draw without it, and nothing ticks for it.
#[test]
fn a_mac_alert_is_one_calm_chip_never_a_change_in_the_rooms() {
    use crate::camera::View;
    use crate::overlay::{Inputs as Over, MacAlert, build_placed, mac_chip_words};
    let scene = build(&one_session(FloorState::Working));
    let frame = scene.frame_size();
    let view = View {
        focus: Some(0),
        cam: frame.home(Some(0), 1.6),
    };
    let vp = view.cam.vp(1.6);
    let mut out = Vec::new();
    let drawn = scene.frame(&Live::default(), &view.floors(&frame), &mut out);
    let calm = calm_inputs(&view, &vp, (1600, 1000), &drawn.marks);
    let (without, _, placed) = build_placed(&scene, &calm);
    assert!(placed.banner.is_none());
    for critical in [false, true] {
        let alert = MacAlert {
            kind: "memory_pressure",
            critical,
        };
        let (with, _, placed) = build_placed(
            &scene,
            &Over {
                alert: Some(alert),
                ..calm
            },
        );
        let chip = placed.banner.expect("the Mac chip");
        // small, in the controls' row under View, on screen
        let view_r = placed.view.unwrap();
        assert!(chip[2] < 1600.0 / 3.0 && chip[3] <= view_r[3], "{chip:?}");
        assert!(
            chip[1] > view_r[1] && chip[0] + chip[2] <= 1600.0,
            "{chip:?}"
        );
        // it opens This Mac
        let mac = scene.pick_of_mac().unwrap();
        assert!(placed.doors.contains(&(chip, mac)));
        assert!(matches!(
            scene.pick_of(mac).map(|p| &p.target),
            Some(Target::ThisMac)
        ));
        // amber at warning, red only when critical
        let tone = if critical {
            crate::flags::DANGER
        } else {
            crate::flags::WARNING
        };
        let same = |a: [f32; 4]| a.iter().zip(tone).all(|(x, y)| (x - y).abs() < 1e-6);
        assert!(with.iter().any(|q| same(q.tint)));
        let words = mac_chip_words(alert);
        assert_eq!(words.0, "MAC MEMORY");
        assert_eq!(words.1, if critical { "CRITICAL" } else { "HIGH" });
        // nothing else in the overlay changed size or tint: only the
        // chip's quads were added, all inside it
        let extra: Vec<_> = with.iter().filter(|q| !without.contains(q)).collect();
        assert_ne!(extra.len(), 0);
        for q in extra {
            let d = q.dst;
            assert!(
                d[0] >= chip[0] - 0.01
                    && d[1] >= chip[1] - 0.01
                    && d[0] + d[2] <= chip[0] + chip[2] + 0.01
                    && d[1] + d[3] <= chip[1] + chip[3] + crate::overlay::unit(2.0) + 0.01, // its underline
                "{d:?} outside the chip {chip:?}"
            );
        }
    }
    // every kind has short words, and only the levels that mean danger
    // are red
    for kind in [
        "memory_pressure",
        "swap",
        "cpu",
        "thermal",
        "disk",
        "heavy",
        "new",
    ] {
        let (what, state, _) = mac_chip_words(MacAlert {
            kind,
            critical: false,
        });
        assert!(
            what.starts_with("MAC") && what.len() + state.len() <= 22,
            "{kind}"
        );
    }
}

/// One App with one session in `state` at the feed's `level`.
fn at_level(state: FloorState, level: u8) -> crate::snapshot::FloorSnapshot {
    let mut snap = one_session(state);
    snap.apps[0].sessions[0].level = level;
    snap
}

/// The overlay over `scene` on its first floor at `band`: its quads and
/// where its flags went.
fn hud(
    scene: &super::Scene,
    band: crate::flags::Band,
) -> (Vec<crate::overlay::Quad>, crate::overlay::Placed) {
    use crate::camera::View;
    use crate::overlay::{Inputs as Over, build_placed};
    let frame = scene.frame_size();
    let view = View {
        focus: Some(0),
        cam: frame.home(Some(0), 1.6),
    };
    let vp = view.cam.vp(1.6);
    let mut out = Vec::new();
    let drawn = scene.frame(&Live::default(), &view.floors(&frame), &mut out);
    let (q, _, placed) = build_placed(
        scene,
        &Over {
            band,
            ..calm_inputs(&view, &vp, (1600, 1000), &drawn.marks)
        },
    );
    (q, placed)
}

fn tinted(q: &[crate::overlay::Quad], c: [f32; 4]) -> bool {
    q.iter()
        .any(|q| q.tint.iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-6))
}

/// AJ-E3616 (D-117), the HUD's signal table: what the renderer is given
/// is the feed's level, and the colours it draws are that level's only:
/// red only for L3, amber only for L2, neither for a note (L1) or calm
/// (L0); a session at L0 (parked till its reset) has no flag; every
/// drawn flag says the level of what it stands for. Up close (a desk's
/// flag) and far out (its App's).
#[test]
fn the_huds_colours_are_the_feeds_levels() {
    use crate::flags::{Band, DANGER, WARNING};
    for (state, level) in [
        (FloorState::Crashed, 3),
        (FloorState::Asks, 2),
        (FloorState::Stuck, 2),
        (FloorState::Limit, 2),
        (FloorState::Ready, 2),
        (FloorState::Done, 1),
        (FloorState::Limit, 0),
        (FloorState::Working, 0),
    ] {
        let scene = build(&at_level(state, level));
        for band in [Band::Middle, Band::Far] {
            let (q, placed) = hud(&scene, band);
            let what = format!("{state:?} at L{level}, {band:?}");
            // a session ready again has no balloon (its flag is its App's);
            // far out, one asleep at its limit is told by its Account's OUT
            // (`an_accounts_room_flag_is_its_room_level`)
            let shows = !matches!(
                (band, state),
                (Band::Middle, FloorState::Ready) | (Band::Far, FloorState::Limit)
            ) && level > 0;
            let loud = if shows { level } else { 0 };
            assert_eq!(tinted(&q, DANGER), loud == 3, "red: {what}");
            assert_eq!(tinted(&q, WARNING), loud == 2, "amber: {what}");
            // the flags for what needs you say its level; none for L0
            // (but the Account's low room, a note, far out)
            let top = placed.levels.iter().copied().max().unwrap_or(0);
            if shows {
                assert_eq!(top, level, "{what}: {:?}", placed.levels);
            } else {
                assert!(top <= 1, "{what}: {:?}", placed.levels);
            }
            // no count lost: what needs you (L2, L3) is all on flags
            assert_eq!(placed.left_out_urgent, 0, "{what}");
        }
    }
}

/// AJ-E3616: OUT and LOW take their Account's room level from the feed:
/// out with nothing running on it is a note in plain words; out under
/// live work red; low at 10 % or less under live work amber.
#[test]
fn an_accounts_room_flag_is_its_room_level() {
    use crate::flags::{Band, DANGER, WARNING};
    for (left, out, level) in [
        (Some(0.0), true, 1),
        (Some(0.0), true, 3),
        (Some(8.0), false, 2),
        (Some(20.0), false, 1),
    ] {
        let mut snap = at_level(FloorState::Idle, 0);
        snap.accounts[0].left_pct = left;
        snap.accounts[0].out = out;
        snap.accounts[0].level = level;
        let scene = build(&snap);
        let (q, placed) = hud(&scene, Band::Far);
        let what = format!("{left:?} out {out} at L{level}");
        assert_eq!(placed.levels, vec![level], "{what}");
        assert_eq!(tinted(&q, DANGER), level == 3, "{what}");
        assert_eq!(tinted(&q, WARNING), level == 2, "{what}");
        // the board's gauge in the same level: red, amber, else the accent
        assert_eq!(
            super::frame::gauge(level),
            match level {
                3 => crate::colour::hex("#ff8578"),
                2 => crate::colour::hex("#e8b25a"),
                _ => crate::colour::hex("#8787f6"),
            }
        );
    }
}

/// AJ-E3616: a floor's count is its sessions at L2 and L3 (a crash too, a
/// parked one never), in the tab's own ink, red only while one on it
/// broke; the building's line puts what broke first and its edge takes
/// the highest level.
#[test]
fn a_floors_count_is_neutral_and_red_only_when_something_broke() {
    use super::tests::{app, session, snapshot};
    use crate::flags::{Band, DANGER};
    let with = |crash: bool| {
        let mut sessions = vec![
            session("s:1", FloorState::Asks, 0),
            session("s:2", FloorState::Done, 0),
            session("s:3", FloorState::Limit, 0),
        ];
        sessions[2].level = 0; // parked till its reset
        if crash {
            sessions.push(session("s:4", FloorState::Crashed, 0));
        }
        build(&snapshot(vec![app("cli:a", "workshop", sessions)]))
    };
    let calm = with(false);
    assert_eq!(
        (calm.tower_floors[0].waiting, calm.tower_floors[0].broken),
        (1, false)
    );
    let (q, _) = hud(&calm, Band::Middle);
    assert!(!tinted(&q, DANGER), "nothing broke: no red");
    let broke = with(true);
    assert_eq!(
        (broke.tower_floors[0].waiting, broke.tower_floors[0].broken),
        (2, true)
    );
    let summary = broke.floor_summary(0);
    assert_eq!(summary[0].2, 3, "what broke first: {summary:?}");
    assert!(summary.windows(2).all(|w| w[0].2 >= w[1].2), "{summary:?}");
}

/// AJ-E3616: HOT's level is the one table's `heavy`
/// (`ui/src/lib/fixtures/attention-levels.json`, which the window's
/// `attentionLevel()` and the backend's `attention_level()` both hold).
#[test]
fn hot_is_the_one_tables_heavy() {
    let table: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../ui/src/lib/fixtures/attention-levels.json"
    ))
    .unwrap();
    let heavy = table["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["need"] == "heavy")
        .expect("the table has heavy");
    assert_eq!(
        heavy["level"].as_u64(),
        Some(u64::from(crate::flags::HOT_LEVEL))
    );
}

/// WCAG relative luminance of an sRGB colour.
fn luminance(c: [f32; 4]) -> f32 {
    let lin = |v: f32| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `top` (with its alpha) over `under`.
fn over(top: [f32; 4], under: [f32; 4]) -> [f32; 4] {
    let a = top[3];
    let mix = |k: usize| top[k].mul_add(a, under[k] * (1.0 - a));
    [mix(0), mix(1), mix(2), 1.0]
}

/// AJ-E3616 R4: the HUD's words hold 4.5:1 over the scene by day and by
/// night: each level's ink on a flag's dark chip, the chip composited
/// over a white day sky and a black night; and on the hover card's
/// paper, each level's ink.
#[test]
fn the_huds_words_hold_their_contrast_day_and_night() {
    use crate::flags::{ink, paper_ink};
    let chip = [0.11, 0.1, 0.15, 0.92];
    for under in [
        [1.0, 1.0, 1.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [0.53, 0.75, 0.95, 1.0],
    ] {
        let face = over(chip, under);
        for level in 0..=3 {
            let c = contrast(ink(level), face);
            assert!(c >= 4.5, "L{level} on the chip over {under:?}: {c:.2}");
        }
    }
    let paper = [1.0, 0.99, 0.96, 1.0];
    for level in 0..=3 {
        let c = contrast(paper_ink(level), paper);
        assert!(c >= 4.5, "L{level} on the card: {c:.2}");
    }
}
