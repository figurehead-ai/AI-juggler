/**
 * 0.3 vitest (redesign §5) — the pool canvas and the Pools screen.
 *
 * - Geometry: the automatic layout is deterministic, the lead on top, the
 *   user's places kept and never landed on; fitting, zooming, the arrow
 *   keys' neighbour, an edge's curve.
 * - The Pools screen's words: a new pool's name, the cards' order (empty
 *   project pools wait), a card's line.
 * - The page: members as nodes, an agent's ask answered on its node, a
 *   member taken out with Undo, rename in the header (a project's pool
 *   keeps its name), the pool's settings in the inspector (level, hop
 *   limit, stop-all, a rule taken back, delete says what it does first),
 *   deep links into Messages, Tasks and Agent access.
 */
import { flushHeld } from "../../components/Toast";
import { act, cleanup, fireEvent, render, renderHook, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MOCK_PROJECTS, MOCK_SESSIONS } from "../../preview/fixtures";
import { scopeOf } from "../../lib/ipc/pools";
import { resetPreviewTasks } from "../../lib/ipc/tasks";
import { onPoolsChanged, refreshPools, defaultPoolIdOf, openPoolSheet, usePoolSheet } from "../../lib/pools";
import { ConversationsProvider } from "../../lib/conversations";
import { ActionHostProvider } from "../../components/ItemMenu";
import { pick } from "../../test/pick";
import { rememberTab, rememberedTabId } from "../registry";
import { PoolPage, poolCountWords } from "../PoolPage";
import { first, openPage, resetCanvasTests, second, seams, seedTeam, third } from "./canvas.test-kit";
import { cardOrder, cardWords, newPoolName, PoolsScreen } from "../../screens/pools/PoolsScreen";
import { deliveryWords } from "./PoolAccessFolds";
import { CanvasEdges, pendingWords } from "./CanvasEdges";
import { CompactNode } from "./CompactNode";
import { CanvasNode } from "./CanvasNode";
import type { MemberNode } from "./useCanvas";
import type { ContextCard } from "../../types/generated/ContextCard";
import { curvePoint, edgeCurve, fitView, nodeMiddle, layout, neighbour, NODE_H, NODE_W, nodeForm, zoomAt } from "./layout";


beforeEach(resetCanvasTests);
afterEach(() => {
  cleanup();
  localStorage.clear();
});

describe("the canvas's geometry", () => {
  const nodes = [
    { id: "b", role: "member" },
    { id: "lead", role: "lead" },
    { id: "a", role: "member" },
    { id: "o", role: "observer" },
  ];
  it("lays out the same members the same way, the lead on top", () => {
    const one = layout(nodes, new Map());
    const two = layout([...nodes].reverse(), new Map());
    expect([...one.entries()].sort()).toEqual([...two.entries()].sort());
    const lead = one.get("lead")!;
    for (const id of ["a", "b", "o"]) expect(one.get(id)!.y).toBeGreaterThan(lead.y + NODE_H);
    // Members before observers, then by id: a, b, o left to right.
    expect(one.get("a")!.x).toBeLessThan(one.get("b")!.x);
    expect(one.get("b")!.x).toBeLessThan(one.get("o")!.x);
  });

  it("keeps the user's places, and never lands a node on one", () => {
    const auto = layout(nodes, new Map());
    const taken = new Map([["b", auto.get("a")!]]);
    const out = layout(nodes, taken);
    expect(out.get("b")).toEqual(auto.get("a"));
    const a = out.get("a")!;
    const b = out.get("b")!;
    expect(Math.abs(a.x - b.x) >= NODE_W || Math.abs(a.y - b.y) >= NODE_H).toBe(true);
  });

  it("fits every node in the window, never past 100 %, and zooms around a point", () => {
    const points = layout(nodes, new Map());
    const view = fitView(points.values(), 1000, 600);
    expect(view.scale).toBeLessThanOrEqual(1);
    const zoomed = zoomAt(view, 2, { x: 300, y: 200 });
    // The point under the pointer stays where it was.
    expect((300 - zoomed.x) / zoomed.scale).toBeCloseTo((300 - view.x) / view.scale);
  });

  it("keeps every node out from under the group column at the right, and lets a folding palette give way first (the L3 canvas walk)", () => {
    const points = layout(nodes, new Map());
    const rightEdge = (view: ReturnType<typeof fitView>) => Math.max(...[...points.values()].map((at) => view.x + (at.x + NODE_W) * view.scale));
    const leftEdge = (view: ReturnType<typeof fitView>) => Math.min(...[...points.values()].map((at) => view.x + at.x * view.scale));
    // Room for both: nothing under the palette (260) or the column (240).
    const wide = fitView(points.values(), 1400, 700, 48, 260, 0, 0, 240);
    expect(rightEdge(wide)).toBeLessThanOrEqual(1400 - 240);
    expect(leftEdge(wide)).toBeGreaterThanOrEqual(260);
    // Too narrow for both: the column stays clear; the open palette folds.
    const narrow = fitView(points.values(), 640, 600, 48, 260, 0, 0, 240);
    expect(rightEdge(narrow)).toBeLessThanOrEqual(640 - 240 + 1);
  });

  it("starts a grid too wide to fit at its first column, beside the palette (rc4 walk, 50 members)", () => {
    const wideGrid = new Map(Array.from({ length: 50 }, (_, i) => [`m${i}`, { x: (i % 8) * (NODE_W + 40), y: Math.floor(i / 8) * (NODE_H + 60) }] as const));
    // No column over the right: the readable floor, the first node just past the palette.
    const opened = fitView(wideGrid.values(), 1280, 800, 48, 260, 0, 0, 0);
    expect(opened.scale).toBeCloseTo(0.45);
    expect(opened.x).toBeGreaterThanOrEqual(260);
    expect(opened.x).toBeLessThanOrEqual(260 + 48 + 1);
  });

  it("keeps every member clear of the right-hand column, below the readable floor if it must (rc5 walk)", () => {
    const grid = (columns: number) => new Map(Array.from({ length: 49 }, (_, i) => [`m${i}`, { x: (i % columns) * (NODE_W + 40), y: Math.floor(i / columns) * (NODE_H + 60) }] as const));
    const right = (view: ReturnType<typeof fitView>, points: Map<string, { x: number; y: number }>) => Math.max(...[...points.values()].map((at) => view.x + (at.x + NODE_W) * view.scale));
    const seven = grid(7);
    const fitted = fitView(seven.values(), 1280, 800, 48, 260, 0, 0, 240);
    expect(fitted.scale).toBeLessThan(0.45);
    expect(right(fitted, seven)).toBeLessThanOrEqual(1280 - 240 + 1);
    expect(fitted.x).toBeGreaterThanOrEqual(260);
    // Too wide even at the least scale: the first column beside the palette, the rest a pan away.
    const many = grid(20);
    const panned = fitView(many.values(), 1280, 800, 48, 260, 0, 0, 240);
    expect(panned.scale).toBeCloseTo(0.3);
    expect(panned.x).toBeGreaterThanOrEqual(260);
    // AJ-E3011 round 3: the lead, centred above a grid too wide to fit,
    // stays clear of the column (at 1024 px a group card took its clicks).
    const led = new Map([["lead", { x: 9 * (NODE_W + 40), y: -(NODE_H + 60) }], ...many]);
    const leadView = fitView(led.values(), 600, 700, 48, 0, 0, 0, 240);
    expect(leadView.x + (9 * (NODE_W + 40) + NODE_W) * leadView.scale).toBeLessThanOrEqual(600 - 240);
  });

  it("moves to the nearest node the arrow points at", () => {
    const points = new Map([
      ["mid", { x: 0, y: 0 }],
      ["right", { x: 300, y: 10 }],
      ["below", { x: 20, y: 250 }],
      ["far", { x: 900, y: 0 }],
    ]);
    expect(neighbour(points, "mid", "ArrowRight")).toBe("right");
    expect(neighbour(points, "mid", "ArrowDown")).toBe("below");
    expect(neighbour(points, "mid", "ArrowUp")).toBeNull();
  });

  it("bends the two directions of a pair apart", () => {
    const a = { x: 0, y: 0 };
    const b = { x: 600, y: 0 };
    const there = edgeCurve(a, b, true);
    const back = edgeCurve(b, a, true);
    const line = NODE_H / 2;
    expect(Math.sign(there.mid.y - line)).toBe(-Math.sign(back.mid.y - line));
    expect(there.d.startsWith("M ")).toBe(true);
  });
});

describe("an edge never runs behind a node (the 0.3 review: Fix → Review behind Checkout copy pass)", () => {
  const a = { x: 0, y: 0 };
  const between = { x: 300, y: 0 };
  const b = { x: 600, y: 0 };
  const inside = (p: { x: number; y: number }, box: { x: number; y: number }) => p.x > box.x && p.x < box.x + NODE_W && p.y > box.y && p.y < box.y + NODE_H;
  const runsThrough = (curve: ReturnType<typeof edgeCurve>, box: { x: number; y: number }) =>
    Array.from({ length: 49 }, (_, n) => curvePoint(curve.start, curve.control, curve.end, n / 48)).some((p) => inside(p, box));

  it("bends round a node in its way, and its middle (its label) is off that node", () => {
    expect(runsThrough(edgeCurve(a, b, false), between)).toBe(true);
    const routed = edgeCurve(a, b, false, [between]);
    expect(runsThrough(routed, between)).toBe(false);
    expect(inside(routed.mid, between)).toBe(false);
  });

  it("keeps its gentle arc when nothing is in the way", () => {
    expect(edgeCurve(a, b, false, [{ x: 300, y: 600 }]).d).toBe(edgeCurve(a, b, false).d);
  });

  it("at fit, a chosen line's label sits on its own line, not where another edge's line runs", () => {
    // The review's row: A, M and B side by side, C under M. A → B goes
    // round M on the side M → C leaves free, so its label (chosen: the
    // rc3 critique keeps a line quiet at rest), on its own line, is off
    // M → C's.
    const row = { a: { x: 0, y: 0 }, m: { x: 268, y: 0 }, b: { x: 536, y: 0 }, c: { x: 268, y: 212 } };
    const points = new Map(Object.entries(row));
    const at = Date.now();
    const waiting = [{ message_id: "m-1", thread_id: "thr", subject: "Totals", recipient: "session:b", kind: "waiting" as const, ask_id: null, at_ms: at }];
    const edges = [
      { from_session_id: "a", to_session_id: "b", messages: 1, tasks: 0, last_at_ms: at, thread_id: "thr", pending: waiting },
      { from_session_id: "m", to_session_id: "c", messages: 1, tasks: 0, last_at_ms: at, thread_id: "thr2", pending: [] },
    ];
    const view = render(<CanvasEdges edges={edges} points={points} names={new Map()} selected="a>b" pulses={new Map()} reducedMotion scale={0.6} onSelect={() => {}} />);
    const label = view.getAllByTestId("edge-label").find((one) => one.dataset.edge === "a>b")!;
    const [x, y] = label.style.transform.match(/translate\(([-\d.]+)px, ([-\d.]+)px\)/)!.slice(1).map(Number) as [number, number];
    const own = edgeCurve(row.a, row.b, false, [row.m, row.c], [[nodeMiddle(row.m), nodeMiddle(row.c)]]);
    // It goes round M on the side M → C doesn't use (above).
    expect(own.mid.y).toBeLessThan(row.m.y);
    expect(runsThrough(own, row.m)).toBe(false);
    const onOwn = Array.from({ length: 101 }, (_, n) => curvePoint(own.start, own.control, own.end, n / 100)).some((p) => Math.hypot(p.x - x, p.y - y) < 4);
    expect(onOwn).toBe(true);
    // Clear of M → C's line: no point of it under the badge (110 × 26 at
    // screen size, so 183 × 43 canvas units at 60 %).
    const other = edgeCurve(row.m, row.c, false, [row.a, row.b]);
    const under = Array.from({ length: 49 }, (_, n) => curvePoint(other.start, other.control, other.end, n / 48)).filter((p) => Math.abs(p.x - x) < 110 / 0.6 / 2 && Math.abs(p.y - y) < 26 / 0.6 / 2);
    expect(under).toEqual([]);
  });
});

describe("the Pools screen's words", () => {
  it("names a new pool so it's never taken", () => {
    expect(newPoolName(["Docs"])).toBe("New pool");
    expect(newPoolName(["new pool", "New pool 2"])).toBe("New pool 3");
  });
  it("puts yours first, then projects' pools with open sessions; an empty project pool waits", () => {
    const pool = (id: string, kind: string, members: number) => ({ id, listed: kind === "user" || members > 0, name: id, kind, project_id: kind === "default" ? id : null, access: { level: "work_together", actions: [], hop_limit: 5, delivery_stopped: false }, rules: [], spans_macs: false, scopes: 1, members, ...scopeOf(kind, kind === "default" ? id : null) });
    const order = cardOrder([pool("quiet", "default", 3), pool("busy", "default", 1), pool("empty", "default", 0), pool("mine", "user", 0)], new Map([["busy", 1]]));
    expect(order.map((row) => row.id)).toEqual(["mine", "busy", "quiet"]);
  });
  it("says a card's line in words: it counts sessions, as the pool's header does (rc33 P5: \"0 members\" beside an Account member)", () => {
    expect(cardWords(3, 1, 2)).toBe("3 sessions · 1 needs you · 2 tasks moving");
    expect(cardWords(1, 0, 0)).toBe("1 session · quiet");
    expect(cardWords(0, 0, 0)).toBe("0 sessions");
    // The card and the header count the same thing, in the same word.
    expect(cardWords(2, 0, 0).split(" ")[1]).toBe(poolCountWords(2, 2).split(" ")[1]);
  });
});

/** The pool sheet's target now (read through its hook). */
function sheetTarget(): unknown {
  const probe = renderHook(() => usePoolSheet());
  const seen = probe.result.current;
  probe.unmount();
  return seen;
}

describe("one count of what needs you", () => {
  it("the pool's header says what its Pools card says (the 0.3 review: \"1 asks you\" beside \"4 need you\")", async () => {
    seedTeam();
    const page = await openPage();
    await waitFor(() => expect(page.getByTestId("pool-page-count").textContent).toMatch(/\d+ needs? you/));
    const header = page.getByTestId("pool-page-count").textContent!.match(/(\d+ needs? you)/)![1];
    page.unmount();
    const screen = render(
      <ActionHostProvider host={{}}>
        <PoolsScreen sessions={MOCK_SESSIONS} projects={MOCK_PROJECTS} accounts={[]} />
      </ActionHostProvider>,
    );
    await waitFor(() => expect(screen.getAllByTestId("pool-card-words").some((line) => line.textContent!.includes(header!))).toBe(true));
  });
});

describe("SK-14: the header's \"need you\" is a door", () => {
  it("opens the pool's Tasks, where an agent's held change is answered", async () => {
    seedTeam();
    resetPreviewTasks();
    seams().__AIJ_TASKS__ = {
      needs: [{ id: "tneed-1", kind: "ask", pool_id: "pool-team", pool_name: "Team", task_id: null, task_title: null, title: "“B” wants to add “Docs”", detail: "", offer_always: false, project_id: null, at_ms: Date.now() }],
    };
    try {
      const page = await openPage();
      fireEvent.click(await page.findByTestId("pool-header-needs"));
      const panel = await page.findByTestId("pool-panel-tasks-open");
      const asks = await within(panel).findByTestId("pool-task-asks");
      expect(within(asks).getByTestId("ask-card").textContent).toContain("wants to add “Docs”");
    } finally {
      delete seams().__AIJ_TASKS__;
      resetPreviewTasks();
    }
  });
});

describe("a pool's page: its canvas", () => {
  it("a member's App opens its page from the node (design review #14)", async () => {
    seedTeam();
    const opened: string[] = [];
    await act(async () => {
      await refreshPools();
    });
    const view = render(
      <ConversationsProvider want={null}>
        <ActionHostProvider host={{ openAccountById: (id) => opened.push(id) }}>
          <PoolPage poolId="pool-team" sessions={MOCK_SESSIONS} projects={MOCK_PROJECTS} accounts={[]} now={Date.now()} />
        </ActionHostProvider>
      </ConversationsProvider>,
    );
    await waitFor(() => expect(view.getAllByTestId("canvas-node").length).toBeGreaterThan(0));
    const node = view.container.querySelector(`[data-node="${first.id}"]`) as HTMLElement;
    fireEvent.click(within(node).getByTestId("node-app"));
    expect(opened).toEqual([first.account_id]);
  });

  it("says where it sits, Pools › its name, and Pools goes back (AJ-E2803 R3)", async () => {
    seedTeam();
    const view = await openPage();
    const crumbs = view.getByTestId("page-crumbs");
    expect(crumbs.textContent).toMatch(/^Pools›/);
    const screens: string[] = [];
    const on = (event: Event) => {
      if (event instanceof CustomEvent) screens.push(JSON.stringify(event.detail));
    };
    window.addEventListener("aij:open-screen", on);
    fireEvent.click(within(crumbs).getByTestId("crumb-pools"));
    window.removeEventListener("aij:open-screen", on);
    expect(screens).toEqual([JSON.stringify({ id: "pools" })]);
  });

  it("moves a node 8 px with Option and an arrow, 32 with Option Shift (AJ-E2808 R7)", async () => {
    seedTeam();
    const view = await openPage();
    const name = view.container.querySelector<HTMLButtonElement>(`[data-node-name="${first.id}"]`)!;
    const places = (): string[] => {
      const calls: unknown = seams().__AIJ_POOL_CANVAS_CALLS__;
      return Array.isArray(calls) ? calls.map(String).filter((call) => call.startsWith("place:")) : [];
    };
    fireEvent.keyDown(name, { key: "ArrowRight", altKey: true });
    await waitFor(() => expect(places().length).toBeGreaterThan(0));
    const at = (call: string) => Number(new RegExp(`${first.id}@(-?\\d+),`).exec(call)?.[1]);
    const before = places().length;
    const x0 = at(places().at(-1)!);
    fireEvent.keyDown(name, { key: "ArrowRight", altKey: true });
    await waitFor(() => expect(places().length).toBe(before + 1));
    expect(at(places().at(-1)!) - x0).toBe(8);
    fireEvent.keyDown(name, { key: "ArrowRight", altKey: true, shiftKey: true });
    await waitFor(() => expect(places().length).toBe(before + 2));
    expect(at(places().at(-1)!) - x0).toBe(40);
  });

  it("a node's menu moves it to another pool through the pool sheet, never starting it (AJ-E2808 R3)", async () => {
    seedTeam();
    const view = await openPage();
    const name = view.container.querySelector<HTMLButtonElement>(`[data-node-name="${first.id}"]`)!;
    fireEvent.keyDown(name, { key: "F10", shiftKey: true });
    const move = await view.findByTestId("node-menu-move");
    expect(move.textContent).toContain("Move to pool…");
    fireEvent.click(move);
    expect(sheetTarget()).toEqual({ mode: "move", sessionId: first.id });
    openPoolSheet(null);
  });

  it("draws its members as nodes, the lead marked, and answers an ask on its node", async () => {
    seedTeam();
    const view = await openPage();
    expect(view.getAllByTestId("canvas-node")).toHaveLength(2);
    expect(within(view.container.querySelector(`[data-node="${first.id}"]`)!).getByTestId("node-lead")).toBeTruthy();
    const asker = view.container.querySelector(`[data-node="${second.id}"]`) as HTMLElement;
    await waitFor(() => expect(within(asker).getByTestId("node-ask").textContent).toContain("B wants to message A"));
    fireEvent.click(within(asker).getByTestId("node-ask-once"));
    await waitFor(() => expect(seams().__AIJ_MESSAGES_CALLS__).toContain("answer:ask-1:once"));
  });

  it("takes a member out with Delete through the held action: Undo in time keeps it, letting it run takes it out (round 4)", async () => {
    seedTeam();
    const view = await openPage();
    const name = view.container.querySelector(`[data-node-name="${second.id}"]`) as HTMLElement;
    const moved = `move:${second.id}:${defaultPoolIdOf(second.project_id)}`;
    fireEvent.keyDown(name, { key: "Delete" });
    // Held: nothing is sent yet; Undo keeps it.
    fireEvent.click(await view.findByTestId("canvas-removed"));
    await flushHeld();
    expect(seams().__AIJ_POOL_CALLS__ ?? []).not.toContain(moved);
    // Again, and let it run: it's taken out.
    fireEvent.keyDown(name, { key: "Delete" });
    await view.findByTestId("canvas-removed");
    await act(async () => flushHeld());
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain(moved));
  });

  it("renames your pool in its header; a project's own pool keeps its name", async () => {
    seedTeam();
    const view = await openPage();
    fireEvent.click(view.getByTestId("pool-name"));
    const input = view.getByTestId("pool-name-input") as HTMLInputElement;
    fireEvent.change(input, { target: { value: "Checkout team" } });
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("rename:pool-team:Checkout team"));
    cleanup();
    const project = await openPage(defaultPoolIdOf(third.project_id));
    expect(project.queryByTestId("pool-name")).toBeNull();
    fireEvent.click(project.getByTestId("inspect-open-settings"));
    expect(project.queryByTestId("pool-delete")).toBeNull();
  });

  it("changes what its sessions may do on their own in the inspector, and says what deleting does first", async () => {
    seedTeam();
    const view = await openPage();
    fireEvent.click(view.getByTestId("inspect-open-settings"));
    // AJ-E3011: the labelled choice, in plain words (the setup's own control).
    fireEvent.click(view.getByTestId("pool-own-choice-full"));
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("access:pool-team:full:"));
    pick(view.getByTestId("pool-hop-limit"), "3");
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("delivery:pool-team:3:false"));
    fireEvent.click(view.getByTestId("pool-stop-all"));
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("delivery:pool-team:3:true"));
    fireEvent.click(view.getByTestId("pool-rule-revoke"));
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("revoke:7"));
    fireEvent.click(view.getByTestId("pool-delete"));
    expect(view.getByRole("group", { name: "Delete this pool?" }).textContent).toContain("Its sessions go back to their projects' own pools");
    expect(seams().__AIJ_POOL_CALLS__).not.toContain("delete:pool-team");
  });

  it("AJ-E1548 #27: while setup is open its checklist owns the rules (no header choice, no lead card); both come back once setup is done", async () => {
    seedTeam();
    const pools: unknown = seams().__AIJ_POOLS__;
    if (pools && typeof pools === "object" && "members" in pools && Array.isArray(pools.members)) for (const member of pools.members) Object.assign(member, { role: "member" });
    const view = await openPage();
    expect(view.getByTestId("pool-header-setup")).toBeTruthy();
    expect(view.queryByTestId("pool-header-level")).toBeNull();
    expect(view.queryByTestId("canvas-lead-card")).toBeNull();
    fireEvent.click(view.getByTestId("pool-setup-hide"));
    expect(view.queryByTestId("pool-header-setup")).toBeNull();
    expect(view.getByTestId("pool-header-level")).toBeTruthy();
    expect(view.getByTestId("canvas-lead-card")).toBeTruthy();
  });

  it("SK-1: Delete is one obvious step: the header's ⋯, with Rename (a project's own pool has none)", async () => {
    seedTeam();
    const view = await openPage();
    // At its title row's right end, as a session page has it: the header's
    // last control, after the view's (the 0.4.7 nightly walk: it sat after
    // the name's chips, mid-header); never read as part of the agents' "On
    // their own" choice (the visual review): a rule of its own between.
    const header = view.getByTestId("pool-header");
    const door = view.getByTestId("pool-header-menu");
    expect(door.title).toBe("Rename or delete");
    // The title row's right end holds it, the header's last control (the
    // inspector's toggle is inside the inspector, 0.5.10).
    const end = door.parentElement!;
    expect(end.parentElement).toBe(header);
    expect(end.className).toContain("ml-auto");
    const button = within(door).getByRole("button", { name: "Actions for Team" });
    const last = [...header.querySelectorAll("button")];
    expect(last.at(-1)).toBe(button);
    expect(within(header).queryByTestId("side-toggle")).toBeNull();
    // AJ-E1548 #27: while setup is open the checklist owns the agents' choice.
    expect(view.queryByTestId("pool-header-level")).toBeNull();
    expect(door.querySelector('[aria-hidden="true"].w-px')).not.toBeNull();
    expect(view.getByTestId("page-name").closest("div")?.contains(door)).toBe(false);
    fireEvent.click(button);
    const menu = view.getByRole("menu");
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual(["Rename…", "Delete…"]);
    fireEvent.click(within(menu).getByRole("menuitem", { name: "Delete…" }));
    expect(view.getByTestId("pool-delete-words").textContent).toContain("Its 2 sessions go back to their projects' own pools");
    fireEvent.click(view.getByTestId("pool-delete-confirm"));
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("delete:pool-team"));
    await waitFor(() => expect(view.getByRole("status").textContent ?? "").toContain("Deleted Team"));
    cleanup();
    const project = await openPage(defaultPoolIdOf(third.project_id));
    expect(within(project.getByTestId("pool-header")).queryByTestId("header-menu")).toBeNull();
  });

  it("SK-1: the side panel is stretched to the page, never a percentage of it, and the List fills its cell (so each scrolls by wheel)", async () => {
    seedTeam();
    const view = await openPage();
    expect(view.getByTestId("pool-inspector").className).not.toMatch(/\bh-full\b/);
    expect(view.getByTestId("pool-inspector").className).toContain("self-stretch");
    fireEvent.click(within(view.getByTestId("pool-mode")).getByRole("radio", { name: "List" }));
    expect((await view.findByTestId("pool-list")).className).toContain("absolute inset-0 overflow-y-auto");
  });

  it("deleting a pool updates the pools everywhere, so it leaves the list (the P11 walk)", async () => {
    seedTeam();
    const view = await openPage();
    const changed = vi.fn();
    const stop = onPoolsChanged(changed);
    fireEvent.click(view.getByTestId("inspect-open-settings"));
    fireEvent.click(view.getByTestId("pool-delete"));
    fireEvent.click(view.getByTestId("pool-delete-confirm"));
    await waitFor(() => expect(seams().__AIJ_POOL_CALLS__).toContain("delete:pool-team"));
    await waitFor(() => expect(changed).toHaveBeenCalled());
    stop();
  });

  it("lands where a link meant: Messages, Tasks, Agent access", async () => {
    seedTeam();
    rememberTab("pool", "messages");
    let view = await openPage();
    expect(view.getByTestId("pool-panel-messages-open")).toBeTruthy();
    // Open, Messages takes the page's width: the inspector steps aside.
    expect(view.getByTestId("pool-inspector-slot").className).toBe("hidden");
    fireEvent.click(view.getByTestId("pool-panel-close"));
    expect(view.getByTestId("pool-inspector-slot").className).toBe("contents");
    cleanup();
    rememberTab("pool", "access");
    view = await openPage();
    expect(view.getByTestId("inspect-pool")).toBeTruthy();
    expect(view.queryByTestId("pool-panel-messages-open")).toBeNull();
  });

  it("a landing is used once: a panel opened here doesn't open the next pool on it (the P11 walk)", async () => {
    seedTeam();
    rememberTab("pool", "tasks");
    let view = await openPage();
    expect(view.getByTestId("pool-panel-tasks-open")).toBeTruthy();
    expect(rememberedTabId("pool")).toBe("members");
    cleanup();
    view = await openPage();
    expect(view.queryByTestId("pool-panel-tasks-open")).toBeNull();
  });

  it("says how a message gets into a session", () => {
    const pool = { id: "p", name: "p", kind: "user", project_id: null, access: { level: "work_together", actions: [], hop_limit: 5, delivery_stopped: false }, rules: [], spans_macs: false, scopes: 1, members: 0, listed: true, ...scopeOf("user", null) };
    // AJ-E3011 round 3 (#2): in plain words, not "When you click Deliver".
    expect(deliveryWords(pool)).toBe("Each one waits for your OK in Needs you, then goes into the session.");
    expect(deliveryWords({ ...pool, access: { ...pool.access, level: "full" } })).toBe("They go into the session by themselves, between its turns.");
    expect(deliveryWords({ ...pool, access: { ...pool.access, delivery_stopped: true } })).toBe("Stopped: messages stay in the inboxes, and none goes into a session.");
  });

  it("fits members above the zoom bar, not under it (design review #10)", () => {
    const points = [{ x: 0, y: 0 }, { x: 0, y: 600 }];
    const view = fitView(points, 800, 700, 48, 0, 0, 52);
    // Under 100 %: the lowest card's foot (its point, a card and its
    // title's second line; its asks open in a panel beside it) ends above
    // the bar.
    expect(nodeForm(view.scale).full).toBe(false);
    expect(view.y + (600 + NODE_H * 1.25) * view.scale).toBeLessThanOrEqual(700 - 52);
    // At 100 %: a card and what waits on it (an ask's answers on it).
    const whole = fitView([{ x: 0, y: 0 }, { x: 0, y: 200 }], 800, 700, 48, 0, 0, 52);
    expect(whole.scale).toBe(1);
    expect(whole.y + (200 + NODE_H * 2) * whole.scale).toBeLessThanOrEqual(700 - 52);
  });

  it("a paused chain says the pool's own number", () => {
    const edge = { from_session_id: "a", to_session_id: "b", messages: 6, tasks: 0, last_at_ms: 0, thread_id: "t", pending: [{ message_id: "m", thread_id: "t", subject: "s", recipient: "r", kind: "hop_limit", ask_id: "k", at_ms: 0 }] } as never;
    expect(pendingWords(edge, 5)?.label).toBe("Paused after 5 in a row");
    expect(pendingWords(edge)?.short).toBe("Paused");
  });
});

describe("semantic zoom (the 0.3 review: 9–10 px words at fit)", () => {
  it("draws full cards from 100 %, and below it as many screen-size lines as the box holds", () => {
    expect(nodeForm(1)).toEqual({ full: true });
    expect(nodeForm(1.4)).toEqual({ full: true });
    // A zoom's rounding a hair under 100 % is still 100 %.
    expect(nodeForm(0.999).full).toBe(true);
    expect(nodeForm(0.9)).toMatchObject({ full: false, lines: 3 });
    expect(nodeForm(0.6)).toMatchObject({ full: false, lines: 2 });
    expect(nodeForm(0.3)).toMatchObject({ full: false, lines: 1 });
    // Fit's floor leaves a node room for its name and its state.
    expect(nodeForm(0.45)).toMatchObject({ full: false, lines: 2 });
  });

  const zoomOut = (view: ReturnType<typeof render>, times: number) => {
    for (let i = 0; i < times; i += 1) fireEvent.click(view.getByRole("button", { name: "Zoom out" }));
  };

  it("below 100 % keeps the node's name, keys and description, and its one mark opens the ask to answer in place", async () => {
    seedTeam();
    const view = await openPage();
    const asker = () => view.container.querySelector(`[data-node="${second.id}"]`) as HTMLElement;
    await waitFor(() => expect(within(asker()).getByTestId("node-ask")).toBeTruthy());
    expect(asker().dataset.form).toBe("full");
    zoomOut(view, 3);
    expect(asker().dataset.form).toBe("compact");
    // No inline answers on the small node; the same tab stop and words.
    expect(within(asker()).queryByTestId("node-ask")).toBeNull();
    const name = asker().querySelector(`[data-node-name="${second.id}"]`) as HTMLElement;
    expect(name.getAttribute("aria-keyshortcuts")).toBe("Enter Delete ArrowUp ArrowDown ArrowLeft ArrowRight");
    // Its description, by reference (P5: a button carries no aria-description).
    expect(document.getElementById(name.getAttribute("aria-describedby")!)!.textContent).toContain("waiting on you");
    // The rc3 critique: one mark, its word in place of its state, no badge.
    expect(within(asker()).queryByTestId("node-badge")).toBeNull();
    const badge = within(asker()).getByTestId("node-need");
    expect(badge.tagName).toBe("BUTTON");
    expect(badge.textContent).toBe("Asks you");
    expect(badge.getAttribute("aria-label")).toMatch(/^Asks you: 1 waiting on you about /);
    fireEvent.click(badge);
    const panel = within(asker()).getByTestId("node-popover");
    expect(panel.getAttribute("role")).toBe("dialog");
    expect(within(panel).getByTestId("node-ask").textContent).toContain("B wants to message A");
    fireEvent.click(within(panel).getByTestId("node-ask-once"));
    await waitFor(() => expect(seams().__AIJ_MESSAGES_CALLS__).toContain("answer:ask-1:once"));
  });

  it("Esc closes the mark's panel and gives the keyboard back to the mark", async () => {
    seedTeam();
    const view = await openPage();
    const asker = () => view.container.querySelector(`[data-node="${second.id}"]`) as HTMLElement;
    await waitFor(() => expect(within(asker()).getByTestId("node-ask")).toBeTruthy());
    zoomOut(view, 2);
    fireEvent.click(within(asker()).getByTestId("node-need"));
    const panel = within(asker()).getByTestId("node-popover");
    fireEvent.keyDown(panel, { key: "Escape" });
    expect(within(asker()).queryByTestId("node-popover")).toBeNull();
    expect(document.activeElement).toBe(within(asker()).getByTestId("node-need"));
  });

  it("a message waiting on a line says nothing at rest; chosen, the line says so quietly and its inspector has Deliver (the rc3 critique)", async () => {
    seedTeam();
    seams().__AIJ_POOL_CANVAS__ = {
      "pool-team": {
        edges: [
          {
            from_session_id: first.id,
            to_session_id: second.id,
            messages: 2,
            tasks: 0,
            last_at_ms: Date.now() - 1000,
            thread_id: "thr-1",
            pending: [{ message_id: "m-9", thread_id: "thr-1", subject: "Totals", recipient: `session:${second.id}`, kind: "waiting", ask_id: null, at_ms: Date.now() - 1000 }],
          },
        ],
      },
    };
    const view = await openPage();
    const key = `${first.id}>${second.id}`;
    await waitFor(() => expect(view.container.querySelector(`g[data-edge="${key}"]`)).toBeTruthy());
    for (const scale of ["full", "compact"]) {
      if (scale === "compact") zoomOut(view, 2);
      // At rest: no chip, no badge, no label; the line in its quiet tone.
      expect(view.queryAllByTestId("edge-label")).toEqual([]);
      expect(view.queryByTestId("edge-pending")).toBeNull();
      expect(view.queryByTestId("edge-badge")).toBeNull();
      const line = [...view.container.querySelectorAll(`g[data-edge="${key}"] path`)].find((path) => path.getAttribute("marker-end"))!;
      expect(line.getAttribute("class")).toContain("stroke-muted");
      expect(line.getAttribute("stroke-dasharray")).toBeNull();
    }
    // Chosen: its words, quiet, and its Deliver in the inspector.
    fireEvent.click(view.container.querySelector(`g[data-edge="${key}"] path`)!);
    const label = view.getAllByTestId("edge-label").find((one) => one.dataset.edge === key)!;
    expect(label.textContent).toBe("2 messages · 1 waiting");
    expect(label.querySelector("button")!.className).not.toMatch(/warning/);
    expect(within(view.getByTestId("pool-inspector")).getByTestId("edge-deliver").textContent).toBe("Deliver");
  });

  it("a pair is one line: chosen, its inspector offers the other way, one click (round 2)", async () => {
    seedTeam();
    const way = (from: string, to: string, messages: number) => ({ from_session_id: from, to_session_id: to, messages, tasks: 0, last_at_ms: Date.now() - 1000, thread_id: "thr-1", pending: [] });
    seams().__AIJ_POOL_CANVAS__ = { "pool-team": { edges: [way(first.id, second.id, 3), way(second.id, first.id, 1)] } };
    const view = await openPage();
    const key = `${first.id}>${second.id}`;
    await waitFor(() => expect(view.container.querySelector(`g[data-edge="${key}"]`)).toBeTruthy());
    expect(view.container.querySelectorAll("g[data-edge]")).toHaveLength(1);
    fireEvent.click(view.container.querySelector(`g[data-edge="${key}"] path`)!);
    const inspector = within(view.getByTestId("pool-inspector"));
    const other = inspector.getByTestId("inspect-edge-other");
    expect(other.textContent).toMatch(/^The other way: .+ → .+ · 1 message$/);
    fireEvent.click(other);
    const label = view.getAllByTestId("edge-label").find((one) => one.dataset.edge === `${second.id}>${first.id}`);
    expect(label?.textContent).toBe("1 message");
    expect(within(view.getByTestId("pool-inspector")).getByTestId("inspect-edge-other").textContent).toMatch(/· 3 messages$/);
  });

  it("AJ-E3008 R4: a line paused at the hop limit offers Let it continue and Don't deliver", async () => {
    seedTeam();
    seams().__AIJ_POOL_CANVAS__ = {
      "pool-team": {
        edges: [
          {
            from_session_id: first.id,
            to_session_id: second.id,
            messages: 6,
            tasks: 0,
            last_at_ms: Date.now() - 1000,
            thread_id: "thr-1",
            pending: [{ message_id: "m-hop", thread_id: "thr-1", subject: "Totals", recipient: `session:${second.id}`, kind: "hop_limit", ask_id: null, at_ms: Date.now() - 1000 }],
          },
        ],
      },
    };
    const view = await openPage();
    // The rc3 critique: on the node it was going to, its one mark; its
    // line says nothing at rest.
    const node = () => view.container.querySelector<HTMLElement>(`[data-node="${second.id}"]`)!;
    const held = await waitFor(() => within(node()).getByTestId("node-paused"));
    expect(held.textContent).toContain(": Paused after 5 in a row");
    expect(within(held).getByTestId("edge-deliver").textContent).toBe("Let it continue");
    expect(within(held).getByTestId("edge-dont-deliver").textContent).toBe("Don't deliver");
    expect(view.queryAllByTestId("edge-label")).toEqual([]);
    expect(within(node()).queryByTestId("node-badge")).toBeNull();
    // Below 100 %: its mark says so, and opens the same answers.
    zoomOut(view, 2);
    const mark = within(node()).getByTestId("node-need");
    expect(mark.textContent).toBe("Asks you +1");
    fireEvent.click(mark);
    expect(within(within(node()).getByTestId("node-popover")).getByTestId("node-paused").textContent).toContain("Paused after 5 in a row");
  });

  // The rc19 walk: a node showed Lead and Observer but not Member; its
  // role read only in the List view's expanded row.
  it("a node always shows its role, in the List view's words", () => {
    const card: ContextCard = {
      session_id: first.id,
      name: "A",
      place: "shop · Work Max",
      tool: "Claude Code",
      account: "Work Max",
      state: "running",
      role: "member",
      task: { value: "None", unavailable: null },
      said: { value: null, unavailable: "Unavailable" },
      last_activity_ms: null,
      files: [],
      files_unavailable: null,
    };
    const member = (role: string): MemberNode => ({ id: first.id, session: first, card: { ...card, role }, role, name: "A" });
    const roleOf = (role: string, scale: number) => {
      const view = render(
        <CanvasNode member={member(role)} at={{ x: 0, y: 0 }} asks={[]} paused={[]} selected={false} tabStop dragging={false} scale={scale} onSelect={() => {}} onMenu={() => {}} onPointerDown={() => {}} onKey={() => {}} />,
      );
      const node = view.getByTestId("canvas-node");
      const words = [node.dataset.form, view.queryByTestId("node-role")?.textContent ?? null, view.queryByTestId("node-lead") ? "Lead" : null];
      view.unmount();
      return words;
    };
    // The full card, and the compact one with room for its place line.
    for (const scale of [1, 0.9]) {
      const form = scale === 1 ? "full" : "compact";
      expect(roleOf("member", scale)).toEqual([form, "Member", null]);
      expect(roleOf("reviewer", scale)).toEqual([form, "Reviewer", null]);
      expect(roleOf("observer", scale)).toEqual([form, "Observer", null]);
      expect(roleOf("lead", scale)).toEqual([form, null, "Lead"]);
    }
  });

  it("a narrow box at fit draws a two-line name at 12 px, so a long one reads whole", () => {
    const member = {
      id: first.id,
      session: { ...first, label: "Spike: payment sandbox" },
      card: { account: "Work Max", tool: "Claude Code", task: { value: "None" } } as unknown as ContextCard,
      role: "member",
      name: "A",
    };
    const node = (scale: number) => {
      const view = render(
        <CompactNode member={member} at={{ x: 0, y: 0 }} asks={[]} paused={[]} selected={false} tabStop dragging={false} scale={scale} onSelect={() => {}} onMenu={() => {}} onPointerDown={() => {}} onKey={() => {}} />,
      );
      const name = view.container.querySelector(`[data-node-name="${first.id}"]`) as HTMLElement;
      // A wrapped name's clamp is on its inner span (WebKit doesn't clamp a
      // button's own content); its size stays on the button.
      const text = name.querySelector<HTMLElement>("[data-node-name-text]");
      const classes = [...name.className.split(" "), ...(text ? text.className.split(" ") : [])];
      if (text) expect(name.className.split(" ")).not.toContain("line-clamp-2");
      view.unmount();
      return classes;
    };
    // Fit in a 1024 px window (56 %, a box about 130 px wide): 12 px, two lines.
    expect(node(0.56)).toEqual(expect.arrayContaining(["text-label", "line-clamp-2"]));
    // A wider box (69 %, about 160 px): 13 px, two lines.
    expect(node(0.69)).toEqual(expect.arrayContaining(["text-meta", "line-clamp-2"]));
    expect(node(0.69)).not.toContain("text-label");
    // rc7 walk: the 30 % floor (a box about 70 × 34 px) read "we…". A name
    // whose words fit wraps on two lines there; AJ-E3012: one word wider
    // than the room ("payment") never breaks mid-word: the name is one
    // line with an ellipsis, whole in the inspector's title.
    member.name = "Spike: payment sandbox";
    expect(node(0.3)).toEqual(expect.arrayContaining(["text-label", "truncate"]));
    expect(node(0.3)).not.toContain("line-clamp-2");
    member.name = "Fix the cart";
    expect(node(0.3)).toEqual(expect.arrayContaining(["text-label", "line-clamp-2"]));
  });

  it("a Lead's state line ends in an ellipsis, not mid-letter: the state is its own truncating box", () => {
    // 0.4.6 after-walk: "Lead · Worki" at 45 %, cut with no "…".
    const card: ContextCard = {
      session_id: first.id,
      name: "Planner",
      place: "shop · Work Max",
      tool: "Claude Code",
      account: "Work Max",
      state: "running",
      role: "lead",
      task: { value: "None", unavailable: null },
      said: { value: null, unavailable: "Unavailable" },
      last_activity_ms: null,
      files: [],
      files_unavailable: null,
    };
    const lead: MemberNode = { id: first.id, session: first, card, role: "lead", name: "Planner" };
    const view = render(
      <CompactNode member={lead} at={{ x: 0, y: 0 }} asks={[]} paused={[]} selected={false} tabStop dragging={false} scale={0.45} onSelect={() => {}} onMenu={() => {}} onPointerDown={() => {}} onKey={() => {}} />,
    );
    const state = view.getByTestId("node-state");
    expect(within(state).getByTestId("node-lead").textContent).toContain("Lead");
    const word = state.lastElementChild;
    expect(word?.getAttribute("data-testid")).toBeNull();
    expect(word?.className.split(" ")).toEqual(expect.arrayContaining(["min-w-0", "truncate"]));
    view.unmount();
  });

  it("a narrow node's ⋯ never takes its name's room on hover; a wide one's shows on hover (AJ-E3011 round 3)", () => {
    const card: ContextCard = { session_id: first.id, name: "Planner", place: "shop · Work Max", tool: "Claude Code", account: "Work Max", state: "running", role: "member", task: { value: "None", unavailable: null }, said: { value: null, unavailable: "Unavailable" }, last_activity_ms: null, files: [], files_unavailable: null };
    const member: MemberNode = { id: first.id, session: first, card, role: "member", name: "Planner" };
    const more = (scale: number) => {
      const view = render(<CompactNode member={member} at={{ x: 0, y: 0 }} asks={[]} paused={[]} selected={false} tabStop dragging={false} scale={scale} onSelect={() => {}} onMenu={() => {}} onPointerDown={() => {}} onKey={() => {}} />);
      const classes = view.getByTestId("node-more").className.split(" ");
      view.unmount();
      return classes;
    };
    expect(more(0.3)).not.toContain("group-hover/node:w-5");
    expect(more(0.69)).toContain("group-hover/node:w-5");
  });

  it("an ask's edge takes no label's room: the other way's label stays on its own line, and none shows at rest", () => {
    // A pair: A → B carries a waiting message, B → A an agent's ask
    // (answered on B's node, so its edge has no label). The ask's edge
    // once reserved a label's room and pushed A → B's badge off its line.
    // The rc3 critique: at rest neither says anything; chosen, A → B its
    // words, quiet.
    const points = new Map([
      ["a", { x: 0, y: 0 }],
      ["b", { x: 0, y: 400 }],
    ]);
    const at = Date.now();
    const pending = (kind: "waiting" | "asked") => [{ message_id: `m-${kind}`, thread_id: "thr", subject: "Totals", recipient: "session:x", kind, ask_id: kind === "asked" ? "ask-1" : null, at_ms: at }];
    const edges = [
      { from_session_id: "a", to_session_id: "b", messages: 1, tasks: 0, last_at_ms: at, thread_id: "thr", pending: pending("waiting") },
      { from_session_id: "b", to_session_id: "a", messages: 1, tasks: 0, last_at_ms: at, thread_id: "thr", pending: pending("asked") },
    ];
    const names = new Map([["a", "A"], ["b", "B"]]);
    const view = render(<CanvasEdges edges={edges} points={points} names={names} selected={null} pulses={new Map()} reducedMotion scale={0.6} onSelect={() => {}} />);
    expect(view.queryAllByTestId("edge-label")).toEqual([]);
    view.rerender(<CanvasEdges edges={edges} points={points} names={names} selected="a>b" pulses={new Map()} reducedMotion scale={0.6} onSelect={() => {}} />);
    const labels = view.getAllByTestId("edge-label");
    expect(labels.map((label) => label.dataset.edge)).toEqual(["a>b"]);
    // The pair is one line (round 2): its label at that line's middle.
    const mid = edgeCurve(points.get("a")!, points.get("b")!, false, [], [], undefined, 10).mid;
    expect(labels[0]!.style.transform.startsWith(`translate(${mid.x}px, ${mid.y}px)`)).toBe(true);
    expect(labels[0]!.textContent).toBe("1 message · 1 waiting");
    expect(view.queryByTestId("edge-badge")).toBeNull();
  });

  it("back at 100 % the cards are whole again", async () => {
    seedTeam();
    const view = await openPage();
    zoomOut(view, 2);
    expect(view.container.querySelector("[data-form='compact']")).toBeTruthy();
    fireEvent.click(view.getByTestId("canvas-zoom"));
    expect(view.container.querySelector("[data-form='compact']")).toBeNull();
    expect(view.getByTestId("canvas-zoom").textContent).toBe("100%");
  });
});

describe("the List view under 1100 px", () => {
  it("a narrow window opens a pool as rows; the view you choose is kept for that pool", async () => {
    window.innerWidth = 1024;
    seedTeam();
    await act(async () => {
      await refreshPools();
    });
    const page = () => (
      <ConversationsProvider want={null}>
        <ActionHostProvider host={{}}>
          <PoolPage poolId="pool-team" sessions={MOCK_SESSIONS} projects={MOCK_PROJECTS} accounts={[]} now={Date.now()} />
        </ActionHostProvider>
      </ConversationsProvider>
    );
    let view = render(page());
    await waitFor(() => expect(view.getAllByTestId("pool-card").length).toBeGreaterThan(0));
    expect(view.queryByTestId("pool-canvas")).toBeNull();
    fireEvent.click(view.getByTestId("pool-mode-canvas"));
    await waitFor(() => expect(view.getAllByTestId("canvas-node").length).toBeGreaterThan(0));
    cleanup();
    view = render(page());
    await waitFor(() => expect(view.getAllByTestId("canvas-node").length).toBeGreaterThan(0));
    // A wide window with nothing chosen: the canvas.
    cleanup();
    localStorage.clear();
    window.innerWidth = 1280;
    view = render(page());
    await waitFor(() => expect(view.getAllByTestId("canvas-node").length).toBeGreaterThan(0));
  });
});

describe("AJ-E2114: the pool's inspector is its side column", () => {
  it("too narrow for it beside the canvas: a slim edge (its mark: something waits on you); choosing a member floats it; Esc puts it back", async () => {
    const room = vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(820);
    seedTeam();
    const view = await openPage();
    await waitFor(() => expect(view.getAllByTestId("canvas-node").length).toBeGreaterThan(0));
    await waitFor(() => expect(view.getByTestId("pool-side-edge")).toBeTruthy());
    expect(view.queryByTestId("pool-inspector")).toBeNull();
    expect(view.queryByTestId("side-toggle")).toBeNull();
    expect(view.getByTestId("side-edge-toggle").getAttribute("aria-expanded")).toBe("false");
    const node = view.container.querySelector<HTMLElement>(`[data-node="${first.id}"]`)!;
    fireEvent.click(node.querySelector("button:not([data-testid='node-app'])")!);
    const float = await view.findByTestId("side-float");
    expect(within(float).getByTestId("pool-inspector")).toBeTruthy();
    expect(view.getByTestId("side-edge-toggle").getAttribute("aria-expanded")).toBe("true");
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(view.queryByTestId("side-float")).toBeNull());
    room.mockRestore();
  });

  it("wide: its own toggle, inside it, hides it for every pool, remembered, and brings it back", async () => {
    seedTeam();
    const view = await openPage();
    await waitFor(() => expect(view.getByTestId("pool-inspector")).toBeTruthy());
    // 0.5.10: inside the inspector, never in the page's header.
    const toggle = view.getByTestId("side-toggle");
    expect(view.getByTestId("pool-inspector").contains(toggle)).toBe(true);
    expect(toggle.closest("[data-side-panel='pool']")).toBe(view.getByTestId("pool-inspector-slot"));
    expect(view.getAllByTestId("side-toggle")).toHaveLength(1);
    fireEvent.click(toggle);
    expect(view.queryByTestId("pool-inspector")).toBeNull();
    expect(view.getByTestId("pool-side-edge")).toBeTruthy();
    expect(localStorage.getItem("aij.side.pool")).toBe("hidden");
    expect(view.queryByTestId("side-toggle")).toBeNull();
    // Folded, the edge left in its place carries the toggle at its top.
    const edge = view.getByTestId("side-edge-toggle");
    expect(view.getByTestId("side-edge").firstElementChild).toBe(edge);
    fireEvent.click(edge);
    expect(view.getByTestId("pool-inspector")).toBeTruthy();
    localStorage.removeItem("aij.side.pool");
  });
});
