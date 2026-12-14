/**
 * 0.5.10 — the quiet red tint on an App out of usage in the rail
 * (`--color-out-of-usage`, `-muted`; components/out-of-usage.ts),
 * measured from styles.css in both themes (WCAG 2 relative luminance):
 * 4.5:1 or more on every tone a rail row can sit on, so a later change to
 * a token can't drop it under AA. The rail is the surface at 30 % over
 * the window (canvas, canvas-hi at its top); a hovered row lays the
 * surface at 60 % over that; the hover token is the ink at 5 %; the
 * selected row is the selected fill. DESIGN-SYSTEM §3.1 has the table.
 */
import { describe, expect, it } from "vitest";
import styles from "../styles.css?raw";
import { contrast, hexLuminance } from "./oklch";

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

/** `top` (#rrggbb, or #rrggbbaa with its own alpha) at `alpha` over `under`, as #rrggbb. */
function over(top: string, under: string, alpha?: number): string {
  const a = alpha ?? (top.length === 9 ? parseInt(top.slice(7, 9), 16) / 255 : 1);
  const channel = (hex: string, at: number) => parseInt(hex.slice(at, at + 2), 16);
  const mixed = [1, 3, 5].map((at) => Math.round(channel(top, at) * a + channel(under, at) * (1 - a)));
  return `#${mixed.map((value) => value.toString(16).padStart(2, "0")).join("")}`;
}

const ratio = (a: string, b: string) => contrast(hexLuminance(a), hexLuminance(b));

/** Every tone a rail row's words sit on, by name. */
function railTones(theme: "dark" | "light"): { rail: string } & Record<string, string> {
  const surface = token(theme, "surface");
  const rail = over(surface, token(theme, "canvas"), 0.3);
  const railTop = over(surface, token(theme, "canvas-hi"), 0.3);
  return {
    rail,
    "rail (top)": railTop,
    "row hover": over(surface, railTop, 0.6),
    "hover fill": over(token(theme, "hover"), railTop),
    surface,
    selected: token(theme, "selected"),
  };
}

describe.each(["dark", "light"] as const)("an App out of usage in the rail (%s)", (theme) => {
  it("its names and its other words are 4.5:1 or more on every rail tone", () => {
    for (const name of ["out-of-usage", "out-of-usage-muted"]) {
      for (const [where, bg] of Object.entries(railTones(theme))) {
        expect(ratio(token(theme, name), bg), `${name} on ${where}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("keeps the row's hierarchy: the name a step louder than the words beside it", () => {
    const bg = railTones(theme).rail;
    expect(ratio(token(theme, "out-of-usage"), bg)).toBeGreaterThan(ratio(token(theme, "out-of-usage-muted"), bg));
  });

  it("is red's hue, quieter than the danger word (a tint, never the alarm)", () => {
    for (const name of ["out-of-usage", "out-of-usage-muted"]) {
      const hex = token(theme, name);
      const [r, g, b] = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
      expect(r! > g! && r! > b!, `${name} leans red`).toBe(true);
    }
    // Less saturated than danger: its channels closer together.
    const spread = (hex: string) => {
      const values = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
      return Math.max(...values) - Math.min(...values);
    };
    expect(spread(token(theme, "out-of-usage-muted"))).toBeLessThan(spread(token(theme, "danger")));
  });
});
