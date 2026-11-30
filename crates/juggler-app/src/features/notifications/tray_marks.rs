//! AJ-E3615 (D-117) — the menu-bar item's level marks, drawn at run time
//! as plain RGBA (nothing baked into assets): a need's row carries the
//! rail's mark (an amber dot at L2, a hollow amber ring when AI Juggler
//! only infers it, a red ✕ at L3; `ui/src/styles.css` `.level-mark`), and
//! the icon wears the alert mark (red while something is broken, amber
//! while something waits that the user asked to be told about).
//!
//! The system draws the menu in light or dark, so each hue holds 3:1
//! (WCAG 1.4.11) on both menus (white to `#323232`); the shape, not the
//! hue alone, tells L3 from L2 (PAT-COLOR-5), and the words carry the
//! level for the screen reader (the row's text, the item's label).

/// The amber mark: 3.0–3.7:1 on light and dark menus.
pub const AMBER: [u8; 3] = [0xb8, 0x77, 0x0f];
/// The red mark: 3.2–4.0:1 on light and dark menus.
pub const RED: [u8; 3] = [0xe5, 0x48, 0x4d];
/// A row mark's side, in pixels: the system shows a menu image 18 pt
/// tall, so 36 px is sharp on a Retina screen.
pub const MARK_PX: u32 = 36;

/// How much of a pixel a shape covers, from its signed distance inside
/// the edge (half a pixel of anti-aliasing each side).
fn cover(inside: f32) -> f32 {
    (inside + 0.5).clamp(0.0, 1.0)
}

/// The distance from `p` to the segment `a`–`b`.
fn to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

fn put(rgba: &mut [u8], index: usize, hue: [u8; 3], alpha: f32) {
    if let Some(pixel) = rgba.get_mut(index * 4..index * 4 + 4) {
        pixel[..3].copy_from_slice(&hue);
        // `alpha` is a coverage in 0..=1; the cast keeps 0..=255.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0..=255"
        )]
        let a = (alpha * 255.0).round() as u8;
        pixel[3] = a;
    }
}

/// A need's row mark at `level` (2 or 3), [`MARK_PX`] square: a 6 pt
/// amber dot (a 1.5 pt ring when `probably`), or a 7 pt red ✕ at 3.
#[must_use]
pub fn mark_rgba(level: u8, probably: bool) -> Vec<u8> {
    let side = MARK_PX as usize;
    let mut rgba = vec![0_u8; side * side * 4];
    let centre = 18.0_f32;
    for y in 0..side {
        for x in 0..side {
            #[expect(clippy::cast_precision_loss, reason = "a 36 px square")]
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let d = ((p.0 - centre).powi(2) + (p.1 - centre).powi(2)).sqrt();
            let (hue, alpha) = if level >= 3 {
                let one = to_segment(p, (12.0, 12.0), (24.0, 24.0));
                let two = to_segment(p, (24.0, 12.0), (12.0, 24.0));
                (RED, cover(1.8 - one.min(two)))
            } else if probably {
                (AMBER, cover(6.0 - d).min(cover(d - 3.0)))
            } else {
                (AMBER, cover(6.0 - d))
            };
            if alpha > 0.0 {
                put(&mut rgba, y * side + x, hue, alpha);
            }
        }
    }
    rgba
}

/// The icon (`rgba`, `width` × `height`) with the alert mark at its
/// bottom right in `hue`: a dot a fifth of the icon wide, cut out of the
/// icon by a thin clear ring so it reads on any icon colour.
#[must_use]
pub fn with_alert(rgba: &[u8], width: u32, height: u32, hue: [u8; 3]) -> Vec<u8> {
    let mut out = rgba.to_vec();
    #[expect(clippy::cast_precision_loss, reason = "an icon's side")]
    let side = width.min(height) as f32;
    let radius = side * 0.21;
    let gap = side * 0.07;
    #[expect(clippy::cast_precision_loss, reason = "an icon's side")]
    let centre = (
        width as f32 - radius - side * 0.02,
        height as f32 - radius - side * 0.02,
    );
    let (w, h) = (width as usize, height as usize);
    for y in 0..h {
        for x in 0..w {
            #[expect(clippy::cast_precision_loss, reason = "an icon's side")]
            let d =
                ((x as f32 + 0.5 - centre.0).powi(2) + (y as f32 + 0.5 - centre.1).powi(2)).sqrt();
            let dot = cover(radius - d);
            let ring = cover(radius + gap - d);
            if ring <= 0.0 {
                continue;
            }
            let index = y * w + x;
            let Some(pixel) = out.get_mut(index * 4..index * 4 + 4) else {
                continue;
            };
            if dot > 0.0 {
                // The dot over a clear ring: its hue, its own coverage.
                pixel[..3].copy_from_slice(&hue);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "0..=255"
                )]
                let a = (dot * 255.0).round() as u8;
                pixel[3] = a;
            } else {
                // The ring: the icon cleared under it.
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "0..=255"
                )]
                let kept = (f32::from(pixel[3]) * (1.0 - ring)).round() as u8;
                pixel[3] = kept;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(rgba: &[u8], side: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * side + x) * 4;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    fn luminance(hue: [u8; 3]) -> f64 {
        let lin = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(hue[0]) + 0.7152 * lin(hue[1]) + 0.0722 * lin(hue[2])
    }

    fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn the_marks_hold_three_to_one_on_light_and_dark_menus() {
        // White, the light menu's tint, the dark menus' greys.
        for menu in [
            [0xff; 3],
            [0xf0; 3],
            [0x2c, 0x2c, 0x30],
            [0x1e; 3],
            [0x32; 3],
        ] {
            for hue in [AMBER, RED] {
                assert!(contrast(hue, menu) >= 3.0, "{hue:?} on {menu:?}");
            }
        }
    }

    #[test]
    fn l2_is_an_amber_dot_a_ring_when_inferred_and_l3_a_red_cross() {
        let side = MARK_PX as usize;
        let dot = mark_rgba(2, false);
        assert_eq!(at(&dot, side, 18, 18), [AMBER[0], AMBER[1], AMBER[2], 255]);
        assert_eq!(at(&dot, side, 1, 1)[3], 0, "clear around it");
        let ring = mark_rgba(2, true);
        assert_eq!(at(&ring, side, 18, 18)[3], 0, "hollow");
        assert_eq!(at(&ring, side, 22, 18), [AMBER[0], AMBER[1], AMBER[2], 255]);
        let cross = mark_rgba(3, false);
        assert_eq!(at(&cross, side, 18, 18), [RED[0], RED[1], RED[2], 255]);
        assert_eq!(at(&cross, side, 18, 12)[3], 0, "a cross, not a dot");
        assert_eq!(at(&cross, side, 12, 12)[3], 255, "its arms");
    }

    #[test]
    fn the_alert_marks_the_icons_corner_and_leaves_the_rest() {
        let side = 64_usize;
        let icon = vec![200_u8; side * side * 4];
        let marked = with_alert(&icon, 64, 64, RED);
        assert_eq!(at(&marked, side, 4, 4), [200; 4], "the icon untouched");
        let c = 64 - 13 - 1;
        assert_eq!(at(&marked, side, c, c), [RED[0], RED[1], RED[2], 255]);
        // The clear ring between the dot and the icon.
        let ring = at(&marked, side, c - 16, c);
        assert!(ring[3] < 100, "cut out: {ring:?}");
    }
}
