/**
 * 0.5 (D-117) — the calm-attention tokens, measured from styles.css in
 * both themes (the source; ui/tests/visual/contrast.spec.ts measures the
 * running app's computed values too). Every meaning-bearing text token
 * clears WCAG AA (4.5:1) on all five surfaces; the count badges' ink
 * clears it on the badge; danger clears it on its own L3 tint; and in
 * dark the alarm colours keep their APCA floors (warning Lc 60, danger
 * Lc 52), so the alarm is never the quietest status colour again.
 */
import { describe, expect, it } from "vitest";
import styles from "../styles.css?raw";
import { contrast, hexLuminance } from "./oklch";

const SURFACES = ["canvas", "canvas-hi", "surface", "surface-2", "surface-3"] as const;
const TEXT = ["ink", "ink-2", "section-label", "muted", "faint", "warning", "danger", "success", "live"] as const;

/** A theme's own block: the first `@theme {`, or `[data-theme="light"] {`. */
function block(theme: "dark" | "light"): string {
  const start = theme === "dark" ? styles.indexOf("@theme {") : styles.indexOf('[data-theme="light"] {');
  return styles.slice(start, styles.indexOf("\n}", start));
}

function token(theme: "dark" | "light", name: string): string {
  const own = block(theme).match(new RegExp(`--color-${name}:\\s*(#[0-9a-fA-F]{6,8})\\b`))?.[1];
  // The light theme keeps a dark value it doesn't redefine.
  const hex = own ?? block("dark").match(new RegExp(`--color-${name}:\\s*(#[0-9a-fA-F]{6,8})\\b`))?.[1];
  if (!hex) throw new Error(`--color-${name} is not in styles.css (${theme})`);
  return hex;
}

const rgb = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
const toHex = (channels: number[]) => `#${channels.map((c) => Math.round(c).toString(16).padStart(2, "0")).join("")}`;

/** A translucent tint (#rrggbbaa) laid over a surface. */
function over(tint: string, surface: string): string {
  const alpha = parseInt(tint.slice(7, 9), 16) / 255;
  const [a, b] = [rgb(tint), rgb(surface)];
  return toHex(a.map((c, i) => c * alpha + b[i]! * (1 - alpha)));
}

const ratio = (a: string, b: string) => contrast(hexLuminance(a), hexLuminance(b));

/** APCA 0.0.98G (W3C Silver draft), |Lc| of text on a background. */
function apca(text: string, background: string): number {
  const y = (hex: string) => {
    const [r, g, b] = rgb(hex).map((c) => (c / 255) ** 2.4);
    const lum = 0.2126729 * r! + 0.7151522 * g! + 0.072175 * b!;
    return lum > 0.022 ? lum : lum + (0.022 - lum) ** 1.414;
  };
  const [txt, bg] = [y(text), y(background)];
  const sapc = bg > txt ? (bg ** 0.56 - txt ** 0.57) * 1.14 : (bg ** 0.65 - txt ** 0.62) * 1.14;
  const lc = Math.abs(sapc) < 0.1 ? 0 : sapc > 0 ? sapc - 0.027 : sapc + 0.027;
  return Math.abs(lc * 100);
}

describe.each(["dark", "light"] as const)("the calm-attention tokens (%s)", (theme) => {
  it("every text token is 4.5:1 or more on every surface", () => {
    for (const name of TEXT) {
      for (const surface of SURFACES) {
        expect(ratio(token(theme, name), token(theme, surface)), `${name} on ${surface}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("the feed's words are AA on the filled controls' --color-fill too, where a quote or chip sits (AJ-E3707 R5)", () => {
    for (const name of ["ink", "ink-2", "muted", "faint"]) {
      expect(ratio(token(theme, name), token(theme, "fill")), `${name} on fill`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("a section label sits between ink-2 and muted", () => {
    for (const surface of SURFACES) {
      const bg = token(theme, surface);
      expect(ratio(token(theme, "section-label"), bg), `section-label vs ink-2 on ${surface}`).toBeLessThan(ratio(token(theme, "ink-2"), bg));
      expect(ratio(token(theme, "section-label"), bg), `section-label vs muted on ${surface}`).toBeGreaterThan(ratio(token(theme, "muted"), bg));
    }
  });

  it("each count badge's ink is AA on the badge", () => {
    expect(ratio(token(theme, "count-ink"), token(theme, "count"))).toBeGreaterThanOrEqual(4.5);
    expect(ratio(token(theme, "count-alarm-ink"), token(theme, "count-alarm"))).toBeGreaterThanOrEqual(4.5);
  });

  it("danger and ink stay AA on the L3 tint over every surface", () => {
    const tint = token(theme, "danger-soft");
    expect(tint).toHaveLength(9);
    for (const surface of SURFACES) {
      const tinted = over(tint, token(theme, surface));
      expect(ratio(token(theme, "danger"), tinted), `danger on the tint over ${surface}`).toBeGreaterThanOrEqual(4.5);
      expect(ratio(token(theme, "ink"), tinted), `ink on the tint over ${surface}`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("a filled control is a visible step off the page, never a border's job", () => {
    expect(token(theme, "fill")).not.toBe(token(theme, "canvas"));
    expect(ratio(token(theme, "fill"), token(theme, "canvas"))).toBeGreaterThan(1.05);
  });

  // D-117 (selection): what is selected stands ≥ 3:1 off the unselected
  // items around it (WCAG 1.4.11) on every surface and on a filled control,
  // and its words are AA on its fill; never the accent (focus's colour).
  it("a selected item's edge is 3:1 off everything unselected around it, its words AA", () => {
    for (const around of [...SURFACES, "fill"] as const) {
      expect(ratio(token(theme, "selected-ring"), token(theme, around)), `selected-ring vs ${around}`).toBeGreaterThanOrEqual(3);
    }
    expect(ratio(token(theme, "selected-ink"), token(theme, "selected"))).toBeGreaterThanOrEqual(4.5);
    // A chosen card's own lines (its count, its hint) sit on the fill too
    // (0.5.1: faint was 4.42:1 on light's fill, axe's color-contrast).
    for (const name of ["ink-2", "muted", "faint"] as const) {
      expect(ratio(token(theme, name), token(theme, "selected")), `${name} on selected`).toBeGreaterThanOrEqual(4.5);
    }
    expect(token(theme, "selected-ring")).not.toBe(token(theme, "accent"));
  });

  // 0.5.1 F53 (WCAG 1.4.11): a chosen segment's fill is its state, so it
  // stands 3:1 off the track its unselected siblings sit on (the control
  // tint over every surface), and its words are AA on it; never the accent.
  // The soft selected fill was 1.02:1 off light's track.
  it("a chosen segment's fill is 3:1 off its track on every surface, its words AA", () => {
    for (const surface of SURFACES) {
      const track = over(token(theme, "control"), token(theme, surface));
      expect(ratio(token(theme, "selected-strong"), track), `selected-strong vs the track over ${surface}`).toBeGreaterThanOrEqual(3);
    }
    expect(ratio(token(theme, "selected-strong-ink"), token(theme, "selected-strong"))).toBeGreaterThanOrEqual(4.5);
    expect(token(theme, "selected-strong")).not.toBe(token(theme, "accent"));
    expect(token(theme, "selected-strong")).not.toBe(token(theme, "accent-fill"));
  });
});

describe("the dark alarm ladder (APCA)", () => {
  it("warning reads Lc 60 or more and danger Lc 52 or more on every surface", () => {
    for (const surface of SURFACES) {
      expect(apca(token("dark", "warning"), token("dark", surface)), `warning on ${surface}`).toBeGreaterThanOrEqual(60);
      expect(apca(token("dark", "danger"), token("dark", surface)), `danger on ${surface}`).toBeGreaterThanOrEqual(52);
    }
  });

  it("the calm L1 colours are no louder than the alarm (chroma ladder)", () => {
    // Danger was the quietest status colour in dark (Lc 45–49 against
    // live's 66–69); now live and success sit below warning.
    for (const surface of SURFACES) {
      const bg = token("dark", surface);
      expect(apca(token("dark", "live"), bg)).toBeLessThan(apca(token("dark", "warning"), bg));
      expect(apca(token("dark", "success"), bg)).toBeLessThan(apca(token("dark", "warning"), bg));
    }
  });
});

describe("the level aliases and App tone", () => {
  it("name the status tokens, once", () => {
    expect(styles).toMatch(/--level-3:\s*var\(--color-danger\)/);
    expect(styles).toMatch(/--level-2:\s*var\(--color-warning\)/);
    expect(styles).toMatch(/--level-1-done:\s*var\(--color-success\)/);
    expect(styles).toMatch(/--level-1-live:\s*var\(--color-live\)/);
    // AJ-E1550 req 5 (PAT-COLOR): App icons are never desaturated or faded.
    expect(styles).not.toMatch(/--tone-saturate|saturate\(|grayscale\(/);
  });

  it("honour Increase Contrast", () => {
    expect(styles).toMatch(/@media \(prefers-contrast: more\)/);
  });

  it("no animation loops for ever (0.4.5's rule: a live dot breathes three times)", () => {
    expect(styles).not.toMatch(/animation:[^;]*\binfinite\b/);
    expect(styles).toMatch(/\.dot-live \{\s*animation: breathe 2\.4s var\(--ease-out-soft\) 3;/);
  });
});

/** Every `@media (<query>) { … }` block's body, braces matched. */
function mediaBlocks(query: string): string[] {
  const bodies: string[] = [];
  const head = `@media (${query})`;
  for (let at = styles.indexOf(head); at >= 0; at = styles.indexOf(head, at + head.length)) {
    const open = styles.indexOf("{", at);
    let depth = 0;
    for (let i = open; i < styles.length; i++) {
      if (styles[i] === "{") depth++;
      else if (styles[i] === "}" && --depth === 0) {
        bodies.push(styles.slice(open + 1, i));
        break;
      }
    }
  }
  return bodies;
}

/** The declarations of `selector { … }` inside a block (first match). */
function rule(body: string, selector: RegExp): string {
  const match = body.match(new RegExp(`${selector.source}\\s*\\{([^}]*)\\}`));
  return match?.[1] ?? "";
}

// AJ-E3601 R4 (rewritten 2026-11-28): macOS Increase Contrast raises the
// lines and borders ghost buttons, and App icons stay in full colour
// (PAT-COLOR-4: the old `saturate(.5)` is gone, the lint bans it).
describe("Increase Contrast (prefers-contrast: more), AJ-E3601 R4", () => {
  const blocks = mediaBlocks("prefers-contrast: more");
  const all = blocks.join("\n");

  it("raises the divider and the hairline to faint, so a line is a 3:1 edge on every surface", () => {
    expect(blocks.length).toBeGreaterThanOrEqual(2);
    expect(rule(all, /:root/)).toMatch(/--color-divider:\s*var\(--color-faint\)/);
    expect(all).toMatch(/--color-hairline:\s*var\(--color-faint\)/);
    expect(all).toMatch(/--color-border-subtle:\s*var\(--color-faint\)/);
    for (const theme of ["dark", "light"] as const) {
      for (const surface of SURFACES) {
        // WCAG 1.4.11: a line that carries a boundary is 3:1 off its surface.
        expect(ratio(token(theme, "faint"), token(theme, surface)), `${theme} faint on ${surface}`).toBeGreaterThanOrEqual(3);
      }
    }
  });

  it("turns a ghost button into a bordered one, and keeps a filled control's outline", () => {
    expect(rule(all, /\.btn-ghost/)).toMatch(/border-color:\s*var\(--color-faint\)/);
    expect(rule(all, /\.seg-fill/)).toMatch(/box-shadow:\s*inset 0 0 0 1px var\(--color-hairline\)/);
    // At rest (outside the query) a ghost button has no visible border.
    expect(styles).toMatch(/\.btn-ghost \{\s*border: 1px solid transparent;/);
  });

  it("leaves App icons in full colour: no filter, fade or tone on any icon under it", () => {
    expect(all).not.toMatch(/saturate|grayscale|filter\s*:/);
    expect(all).not.toMatch(/\.app-tone|--tone-/);
    expect(all).not.toMatch(/opacity\s*:/);
  });

  it("Reduce Motion stops the feed's 600 ms entry fade", () => {
    const motion = mediaBlocks("prefers-reduced-motion: reduce").join("\n");
    expect(motion).toMatch(/\.feed-fresh[^{]*\{\s*animation:\s*none !important;/);
  });
});
