/**
 * 0.5.6 — the memory map's layout: the focus in the middle, each step out
 * on its own ring, a branch kept together, every node placed apart, and a
 * view that fits them within the zoom's bounds.
 */
import { describe, expect, it } from "vitest";
import type { BotMemoryMapInfo } from "../../../lib/ipc/bot-memory-screen";
import { familyOf, fitMap, fitName, placeNodes } from "./map-layout";

function star(spokes: number, leaves: number): BotMemoryMapInfo {
  const nodes: BotMemoryMapInfo["nodes"] = [{ key: "f", kind: "memory", name: "focus", hop: 0, tier: "long", item: true, away: false, more: 0 }];
  const edges: BotMemoryMapInfo["edges"] = [];
  for (let s = 0; s < spokes; s += 1) {
    nodes.push({ key: `s${s}`, kind: "session", name: `s${s}`, hop: 1, tier: "short", item: false, away: false, more: 0 });
    edges.push({ from: "f", to: `s${s}`, kind: "about", words: "about" });
    for (let l = 0; l < leaves; l += 1) {
      nodes.push({ key: `s${s}l${l}`, kind: "project", name: "p", hop: 2, tier: "short", item: false, away: false, more: 0 });
      edges.push({ from: `s${s}`, to: `s${s}l${l}`, kind: "in", words: "in" });
    }
  }
  return { focus: "f", nodes, edges, more: 0, ready: true };
}

const dist = (p: { x: number; y: number }) => Math.hypot(p.x, p.y);

describe("the memory map's layout", () => {
  it("places the focus in the middle, each step on its ring, every node apart", () => {
    const at = placeNodes(star(6, 3));
    expect(at.size).toBe(1 + 6 + 18);
    expect(at.get("f")).toEqual({ x: 0, y: 0 });
    const first = [...at].filter(([k]) => /^s\d$/.test(k)).map(([, p]) => dist(p));
    const second = [...at].filter(([k]) => k.includes("l")).map(([, p]) => dist(p));
    expect(Math.min(...second)).toBeGreaterThan(Math.max(...first));
    const seen = new Set([...at.values()].map((p) => `${Math.round(p.x)},${Math.round(p.y)}`));
    expect(seen.size).toBe(at.size);
  });

  it("keeps a branch together: a node's leaves sit nearer it than another spoke's", () => {
    const at = placeNodes(star(4, 2));
    const leaf = at.get("s0l0")!;
    const own = at.get("s0")!;
    const other = at.get("s2")!;
    expect(Math.hypot(leaf.x - own.x, leaf.y - own.y)).toBeLessThan(Math.hypot(leaf.x - other.x, leaf.y - other.y));
  });

  it("fits the nodes, never above 100 % nor under 45 %", () => {
    const at = placeNodes(star(12, 4));
    expect(fitMap(at.values(), 300, 200).scale).toBe(0.45);
    expect(fitMap(at.values(), 800, 520).scale).toBeLessThan(1);
    expect(fitMap([{ x: 0, y: 0 }], 800, 520).scale).toBe(1);
    expect(fitMap([], 800, 520)).toEqual({ x: 400, y: 260, scale: 1 });
  });

  it("names families and cuts long names at a word", () => {
    expect(familyOf("turn_summary")).toBe("asked");
    expect(familyOf("rule")).toBe("fact");
    expect(familyOf("session")).toBe("record");
    expect(fitName("the payments agent for the shop")).toBe("the payments agent…");
  });
});
