/**
 * 0.5.6 — where the memory map draws its nodes: the focus in the middle,
 * each step out on a ring round it, a node's own neighbours in its part
 * of the next ring (so a branch stays together), and the view that fits
 * them. The zoom, the pan and the arrow keys' neighbour are the pool
 * canvas's own (`pages/pool/layout`).
 */
import { MARK_COLOURS } from "../../../lib/mark-hues";
import type { BotMemoryMapInfo } from "../../../lib/ipc/bot-memory-screen";
import type { Point, View } from "../../../pages/pool/layout";

/** A node's box on the map. */
export const BOX_W = 156;
export const BOX_H = 36;
/** Each ring's distance from the focus. */
const RING = [0, 210, 400, 580];

/** The kinds' families, coloured as data (categorical, COL-10): what the
 * user or Bot keeps, questions, facts and rules, AI Juggler's records. */
export type Family = "memory" | "asked" | "fact" | "record";

export function familyOf(kind: string): Family {
  if (kind === "memory" || kind === "preference" || kind === "behaviour") return "memory";
  if (kind === "turn_summary" || kind === "topic" || kind === "conversation" || kind === "question") return "asked";
  if (kind === "fact" || kind === "rule") return "fact";
  return "record";
}

const css = (i: number) => {
  const c = MARK_COLOURS[i] ?? MARK_COLOURS[0]!;
  return `oklch(${c.l} ${c.c} ${c.h})`;
};

/** Each family's hue (the marks' measured set: clear of every state's
 * colour); records stay neutral. */
export const FAMILY_HUE: Record<Family, string> = { memory: css(4), asked: css(0), fact: css(3), record: "var(--color-faint)" };

/** The family's soft fill, a step off the map's surface. */
export function familyFill(family: Family): string {
  return family === "record" ? "var(--color-surface-3)" : `color-mix(in oklch, ${FAMILY_HUE[family]} 18%, var(--color-surface))`;
}

/** The middle of each node, by key. */
export function placeNodes(map: BotMemoryMapInfo): Map<string, Point> {
  const at = new Map<string, Point>();
  const focus = map.nodes[0];
  if (!focus) return at;
  at.set(focus.key, { x: 0, y: 0 });
  // Each node's parent: the first node a step nearer it is linked to.
  const hop = new Map(map.nodes.map((n) => [n.key, n.hop]));
  const parent = new Map<string, string>();
  for (const e of map.edges) {
    for (const [a, b] of [
      [e.from, e.to],
      [e.to, e.from],
    ] as const) {
      if (!parent.has(b) && (hop.get(a) ?? -1) + 1 === hop.get(b)) parent.set(b, a);
    }
  }
  // Each node's share of its ring: the angle it starts at and its width.
  const share = new Map<string, { start: number; width: number }>([[focus.key, { start: -Math.PI / 2, width: Math.PI * 2 }]]);
  const deepest = Math.max(0, ...map.nodes.map((n) => n.hop));
  for (let step = 1; step <= deepest; step += 1) {
    const ring = map.nodes.filter((n) => n.hop === step);
    const byParent = new Map<string, string[]>();
    for (const n of ring) {
      const p = parent.get(n.key) ?? focus.key;
      byParent.set(p, [...(byParent.get(p) ?? []), n.key]);
    }
    for (const [p, children] of byParent) {
      const room = share.get(p) ?? { start: 0, width: Math.PI * 2 };
      const width = room.width / children.length;
      children.forEach((key, i) => {
        const start = room.start + width * i;
        share.set(key, { start, width });
        const angle = start + width / 2;
        const r = RING[Math.min(step, RING.length - 1)] ?? 580;
        at.set(key, { x: Math.cos(angle) * r, y: Math.sin(angle) * r });
      });
    }
  }
  return at;
}

/** The view that shows every node in a `width` × `height` window, never
 * larger than 100 %, never under 45 % (past it you pan). */
export function fitMap(points: Iterable<Point>, width: number, height: number, pad = 32): View {
  let [minX, minY, maxX, maxY] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of points) {
    minX = Math.min(minX, p.x - BOX_W / 2);
    maxX = Math.max(maxX, p.x + BOX_W / 2);
    minY = Math.min(minY, p.y - BOX_H / 2);
    maxY = Math.max(maxY, p.y + BOX_H / 2);
  }
  if (minX === Infinity || width <= 0 || height <= 0) return { x: width / 2, y: height / 2, scale: 1 };
  const scale = Math.max(0.45, Math.min(1, (width - pad * 2) / (maxX - minX), (height - pad * 2) / (maxY - minY)));
  return { scale, x: width / 2 - ((minX + maxX) / 2) * scale, y: height / 2 - ((minY + maxY) / 2) * scale };
}

/** A name cut to fit its box, whole words where it can. */
export function fitName(name: string, max = 20): string {
  if (name.length <= max) return name;
  const cut = name.slice(0, max - 1);
  const space = cut.lastIndexOf(" ");
  return `${space > max / 2 ? cut.slice(0, space) : cut}…`;
}
