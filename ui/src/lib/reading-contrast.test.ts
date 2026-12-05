/**
 * 0.5.5 (D-169, ADR-0042's amendment) — the reading surface, measured
 * from styles.css in both themes (WCAG 2 relative luminance): where big
 * chunks of text are read (the feed column, Bot's thread, a conversation
 * page), body text is 7:1 or more and secondary text 4.5:1 or more, on
 * the reading tone and on its inset step, so a later change to a token
 * can't drop under the bar. DESIGN-SYSTEM §3.1 has the measured table.
 */
import { describe, expect, it } from "vitest";
import styles from "../styles.css?raw";
import { contrast, hexLuminance } from "./oklch";

/** A theme's own block: the first `@theme {`, or `[data-theme="light"] {`. */
function block(theme: "dark" | "light"): string {
  const start = theme === "dark" ? styles.indexOf("@theme {") : styles.indexOf('[data-theme="light"] {');
  return styles.slice(start, styles.indexOf("\n}", start));
}

function token(theme: "dark" | "light", name: string): string {
  const pattern = new RegExp(`--color-${name}:\\s*(#[0-9a-fA-F]{6,8})\\b`);
  const hex = block(theme).match(pattern)?.[1] ?? block("dark").match(pattern)?.[1];
  if (!hex) throw new Error(`--color-${name} is not in styles.css (${theme})`);
  return hex;
}

const ratio = (a: string, b: string) => contrast(hexLuminance(a), hexLuminance(b));

const BACKGROUNDS = ["reading", "reading-2"] as const;

describe.each(["dark", "light"] as const)("the reading surface (%s)", (theme) => {
  it("its body and names are 7:1 or more on both reading steps", () => {
    for (const bg of BACKGROUNDS) {
      for (const name of ["reading-ink", "reading-ink-2"]) {
        expect(ratio(token(theme, name), token(theme, bg)), `${name} on ${bg}`).toBeGreaterThanOrEqual(7);
      }
    }
  });

  it("its secondary words are 4.5:1 or more, and muted keeps COL-8's 7:1", () => {
    for (const bg of BACKGROUNDS) {
      expect(ratio(token(theme, "reading-faint"), token(theme, bg)), `faint on ${bg}`).toBeGreaterThanOrEqual(4.5);
      expect(ratio(token(theme, "reading-muted"), token(theme, bg)), `muted on ${bg}`).toBeGreaterThanOrEqual(7);
    }
  });

  it("is a step more contrast than the card it replaces for a post's body (D-169)", () => {
    expect(ratio(token(theme, "reading-ink-2"), token(theme, "reading"))).toBeGreaterThan(ratio(token(theme, "ink-2"), token(theme, "surface")));
    expect(ratio(token(theme, "reading-muted"), token(theme, "reading"))).toBeGreaterThan(ratio(token(theme, "muted"), token(theme, "surface")));
  });

  it("keeps the four levels apart: ink, body, muted, faint, each quieter", () => {
    const bg = token(theme, "reading");
    const levels = ["reading-ink", "reading-ink-2", "reading-muted", "reading-faint"].map((name) => ratio(token(theme, name), bg));
    expect([...levels].sort((a, b) => b - a)).toEqual(levels);
  });

  it("every other word that sits on it (links, labels, status) is 4.5:1 or more", () => {
    for (const bg of BACKGROUNDS) {
      for (const name of ["accent-hi", "section-label", "warning", "danger", "success", "live"]) {
        expect(ratio(token(theme, name), token(theme, bg)), `${name} on ${bg}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("its rule is a quiet line: the reading ink at 10 % or less (0x1a)", () => {
    const rule = token(theme, "reading-rule");
    expect(rule.slice(0, 7).toLowerCase()).toBe(token(theme, "reading-ink").toLowerCase());
    expect(parseInt(rule.slice(7, 9), 16) / 255).toBeLessThanOrEqual(0x1a / 255);
  });
});

describe("the .reading scope", () => {
  const scope = styles.slice(styles.indexOf("  .reading {"), styles.indexOf("}", styles.indexOf("  .reading {")));

  it("lays the reading tone down and re-points the text, inset and rule tokens to the reading ones", () => {
    expect(scope).toContain("background-color: var(--color-reading);");
    for (const [from, to] of [["surface", "reading"], ["surface-2", "reading-2"], ["ink", "reading-ink"], ["ink-2", "reading-ink-2"], ["muted", "reading-muted"], ["faint", "reading-faint"], ["border-subtle", "reading-rule"]]) {
      expect(scope, `--color-${from}`).toContain(`--color-${from}: var(--color-${to});`);
    }
  });
});
