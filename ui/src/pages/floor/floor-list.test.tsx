/**
 * AJ-E3511, AJ-E3512 (D-78) vitest — Settings › The Floor (each choice a
 * floor.* key, Apps per floor 4–16, Re-create asks first and says what
 * changes and what stays), the Floor button's menu, and the Floor list:
 * grouped by floor in the Floor's order, each state a glyph and a word,
 * a new "waiting on you" said once.
 */
import { act, cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { FloorList, floorColumns, floorRows, GLYPH, groups, summary, waitingFirst } from "./FloorList";
import { waitingCount } from "./floor-list-model";
import { forgetPaged } from "../../lib/paged";
import { FloorPane } from "../../screens/settings/FloorPane";
import { FloorButton } from "../../components/FloorButton";
import type { FloorApp, FloorSnapshot } from "../../lib/ipc/floor";

const w = () => window as unknown as Record<string, unknown>;
afterEach(() => {
  cleanup();
  forgetPaged();
  for (const key of ["__AIJ_FLOOR_SETTINGS__", "__AIJ_FLOOR_PLACES__", "__AIJ_FLOOR_SAID__"]) delete w()[key];
});

const app = (id: string, name: string, sessions: FloorApp["sessions"], extra: Partial<FloorApp> = {}): FloorApp => ({
  id, name, tool: "claude-code", host_app: null, logo: null, kind: "cli", family: "workshop", colour_slot: 0, account_id: "acc", initials: "CC",
  open: sessions.length > 0, last_active_ms: 1_000, cpu_pct: 0, hot_since_ms: null, sessions, ...extra,
} as FloorApp);
/** The level the backend's feed gives each state (AJ-E3616: the one rule's). */
const LEVEL: Record<FloorApp["sessions"][number]["state"], number> = { crashed: 3, asks: 2, stuck: 2, limit: 2, ready: 2, done: 1, working: 0, idle: 0, ended: 0 };
const session = (key: string, title: string, state: FloorApp["sessions"][number]["state"], word: string) => ({ key, title, state, word, subagents: 0, project: "shop", tasks: 0, cpu_pct: 0, started_ms: 0, last_ms: 0, level: LEVEL[state], probably: state === "stuck" });
const SNAPSHOT = {
  at_ms: 10_000,
  apps: [
    app("b", "Codex · Home", [session("s3", "Search index", "working", "Working")]),
    app("a", "Claude Code · Work", [session("s1", "Checkout copy", "asks", "Asks you"), session("s2", "Refund flow", "working", "Working")]),
    app("c", "OpenCode · Lab", [], { open: false }),
  ],
  accounts: [{ id: "acc", label: "Work Max", left_pct: 62, resets_ms: null, last_used_ms: null, out: false }],
  pools: [],
  machine: {},
  notices: 0,
  needs: 0,
} as unknown as FloorSnapshot;
const PLACES = [
  { app_id: "a", floor: 0, order: 0 },
  { app_id: "b", floor: 0, order: 1 },
  { app_id: "c", floor: 1, order: 2 },
];

describe("AJ-E3512 the Floor list", () => {
  it("groups by floor in the Floor's order, and sums it up", () => {
    const list = groups(SNAPSHOT, PLACES);
    expect(list.map((g) => [g.floor, g.apps.map((a) => a.id)])).toEqual([[0, ["a", "b"]], [1, ["c"]]]);
    // AJ-E2502: Needs you's one count, as Home and the bell say it; 0.5.5
    // J10: the sessions waiting are the chip's count, not a second one here.
    expect(summary(list, 0)).toBe("2 floors · 3 Apps");
    expect(summary(list, 4)).toBe("2 floors · 3 Apps · 4 need you");
    expect(summary(list, 1)).toBe("2 floors · 3 Apps · 1 needs you");
    expect(waitingCount(list)).toBe(1);
    expect(GLYPH.asks).toBe("!");
    expect(waitingFirst(SNAPSHOT.apps[1]!.sessions.slice().reverse()).map((s) => s.key)).toEqual(["s1", "s2"]);
  });

  // FL1 (rc31): the list opened on an App of ended rows; what waits on
  // you leads, on each floor and in each App, and ended rows go last.
  it("leads with what waits on you: its Apps first, then live rows, ended last", () => {
    const snapshot = {
      ...SNAPSHOT,
      apps: [
        app("old", "Claude Code · Old", [session("e1", "Old run", "ended", "Ended"), session("e2", "Older run", "ended", "Ended")]),
        app("busy", "Claude Code · Busy", [session("e3", "Gone", "ended", "Ended"), session("w1", "Build", "working", "Working"), session("l1", "Out", "limit", "Limit reached")]),
      ],
    };
    const places = [
      { app_id: "old", floor: 0, order: 0 },
      { app_id: "busy", floor: 0, order: 1 },
    ];
    const [floor] = groups(snapshot, places);
    expect(floor!.apps.map((a) => a.id)).toEqual(["busy", "old"]);
    expect(floorRows(floor!, "", false).map((row) => (row.kind === "app" ? row.app.id : row.session.key))).toEqual(["busy", "l1", "w1", "e3", "old", "e1", "e2"]);
  });

  it("shows each state as a glyph and a word, and says a new wait once", async () => {
    w().__AIJ_FLOOR_PLACES__ = PLACES;
    const view = render(<FloorList />);
    await waitFor(() => expect(view.getByTestId("floor-list-summary").textContent).not.toBe("Reading the office…"));
    act(() => void window.dispatchEvent(new CustomEvent("aij:floor-changed", { detail: SNAPSHOT })));
    await waitFor(() => expect(view.getAllByTestId("floor-list-floor")).toHaveLength(2));
    const asks = view.getAllByTestId("floor-list-row").find((row) => row.dataset.state === "asks")!;
    expect(asks.textContent).toContain("Asks you");
    expect(asks.dataset.level).toBe("2");
    expect(view.getAllByTestId("floor-list-accounts")[0]!.textContent).toBe("Work Max · 62% left");
    expect(view.getAllByTestId("floor-list-app")[2]!.textContent).toContain("Unused");
    const next = { ...SNAPSHOT, apps: [SNAPSHOT.apps[0]!, { ...SNAPSHOT.apps[1]!, sessions: [...SNAPSHOT.apps[1]!.sessions, session("c:acc/s4", "Flaky test", "asks", "Asks you"), session("s:i9", "Run by AI Juggler", "asks", "Asks you")] }, SNAPSHOT.apps[2]!] };
    act(() => void window.dispatchEvent(new CustomEvent("aij:floor-changed", { detail: next })));
    await waitFor(() => expect(view.getByTestId("floor-list-said").textContent).toBe("Flaky test in Claude Code · Work asks you."));
    // A session AI Juggler runs is said by the main window's AttentionAnnouncer, not twice.
    expect(view.getByTestId("floor-list-said").textContent).not.toContain("Run by AI Juggler");
  });
});

async function shown(snapshot: FloorSnapshot) {
  w().__AIJ_FLOOR_PLACES__ = PLACES;
  const view = render(<FloorList />);
  await waitFor(() => expect(view.getByTestId("floor-list-summary").textContent).not.toBe("Reading the office…"));
  act(() => void window.dispatchEvent(new CustomEvent("aij:floor-changed", { detail: snapshot })));
  await waitFor(() => expect(view.getAllByTestId("floor-list-floor")).toHaveLength(2));
  return view;
}
const titles = (view: ReturnType<typeof render>) => view.queryAllByTestId("floor-list-row").map((row) => row.textContent);

describe("the 0.4 review of the Floor list", () => {
  it("one header per floor, the room once, no empty columns, and the App's own mark (43, 81, 67)", async () => {
    const view = await shown(SNAPSHOT);
    // One column header per floor (floor 1 has two Apps), and only the columns with a value on it.
    const heads = view.getAllByTestId("floor-list-columns");
    expect(heads).toHaveLength(2);
    expect(heads[0]!.textContent).toBe("StateSessionProject");
    expect(floorColumns(groups(SNAPSHOT, PLACES)[0]!)).toEqual({ project: true, subagents: false, tasks: false });
    expect(view.getByTestId("floor-list").textContent).not.toContain("—");
    // Both Apps on floor 1 share one Account: its room is said once, on the floor.
    const floor = view.getAllByTestId("floor-list-floor")[0]!;
    expect(floor.textContent!.split("62% left").length - 1).toBe(1);
    for (const app of within(floor).getAllByTestId("floor-list-app")) expect(app.textContent).not.toContain("left");
    // The App's icon and its profile's dot, not initials or a style name.
    const mark = within(floor).getAllByTestId("floor-list-app-mark")[0]!;
    expect(within(mark).getByTestId("app-icon")).toBeTruthy();
    expect(within(mark).getByTestId("profile-badge").getAttribute("title")).toBe("Work");
    expect(floor.textContent).not.toContain("CC");
    expect(floor.textContent).not.toMatch(/workshop/i);
    // Show on the Floor once per App, and each row is the action too.
    expect(within(floor).getAllByRole("button", { name: /^Show on the Floor: / })).toHaveLength(2);
    expect(view.getAllByTestId("floor-list-row")[0]!.getAttribute("title")).toBe("Show on the Floor (↩)");
  });

  it("searches, and the Waiting on you chip leaves what waits (22)", async () => {
    const view = await shown(SNAPSHOT);
    const chip = view.getByTestId("floor-list-waiting");
    expect(chip.textContent).toBe("Waiting on you 1");
    fireEvent.change(view.getByTestId("floor-list-search"), { target: { value: "refund" } });
    await waitFor(() => expect(titles(view)).toEqual(["▸Working, Refund flow, project shop. Show on the Floor"]));
    // An App whose name matches keeps all its sessions.
    fireEvent.change(view.getByTestId("floor-list-search"), { target: { value: "codex" } });
    await waitFor(() => expect(view.getAllByTestId("floor-list-row").map((row) => row.dataset.state)).toEqual(["working"]));
    fireEvent.change(view.getByTestId("floor-list-search"), { target: { value: "" } });
    fireEvent.click(chip);
    expect(chip.getAttribute("aria-pressed")).toBe("true");
    await waitFor(() => expect(view.getAllByTestId("floor-list-row").map((row) => row.dataset.state)).toEqual(["asks"]));
    // Floor 2 holds nothing waiting: it goes.
    expect(view.getAllByTestId("floor-list-floor")).toHaveLength(1);
    fireEvent.change(view.getByTestId("floor-list-search"), { target: { value: "nowhere" } });
    await waitFor(() => expect(view.getByTestId("floor-list-none").textContent).toContain("Nothing on the Floor matches"));
    expect(floorRows(groups(SNAPSHOT, PLACES)[1]!, "", true)).toEqual([]);
  });

  it("a floor is the shared paged list: a page at a time, not every session at once", async () => {
    const many = Array.from({ length: 140 }, (_, i) => session(`m${i}`, `Task ${i}`, "working", "Working"));
    const big = { ...SNAPSHOT, apps: [{ ...SNAPSHOT.apps[0]!, sessions: many }, SNAPSHOT.apps[1]!, SNAPSHOT.apps[2]!] } as FloorSnapshot;
    const view = await shown(big);
    await waitFor(() => expect(view.getByTestId("floor-list-0-more")).toBeTruthy());
    expect(view.getAllByTestId("floor-list-row").length).toBeLessThan(60);
  });
});

describe("AJ-E3517 the list carries the card's words", () => {
  it("resting on a row reads what it asks (or did last) after a moment, and it goes a moment after leaving", async () => {
    w().__AIJ_FLOOR_PLACES__ = PLACES;
    w().__AIJ_FLOOR_SAID__ = { s1: { asks: "Should I also update the snapshot test?", step: null }, s2: { asks: null, step: "ran \"pnpm test\"" } };
    const view = render(<FloorList />);
    await waitFor(() => expect(view.getByTestId("floor-list-summary").textContent).not.toBe("Reading the office…"));
    act(() => void window.dispatchEvent(new CustomEvent("aij:floor-changed", { detail: SNAPSHOT })));
    const rowOf = (title: string) => view.getAllByTestId("floor-list-row").find((r) => r.textContent?.includes(title))!;
    await waitFor(() => expect(rowOf("Checkout copy")).toBeTruthy());
    const asks = rowOf("Checkout copy");
    const bar = () => view.getByTestId("floor-list-row-said");
    expect(bar().getAttribute("aria-live")).toBe("polite");
    act(() => asks.focus());
    expect(document.activeElement).toBe(asks);
    expect(bar().textContent).toBe("");
    await waitFor(() => expect(bar().textContent).toBe("Checkout copy · Asks: Should I also update the snapshot test?"));
    const working = view.getAllByTestId("floor-list-row").find((row) => row.textContent?.includes("Refund flow"))!;
    act(() => asks.blur());
    fireEvent.pointerOver(working);
    await waitFor(() => expect(bar().textContent).toBe('Refund flow · Last: ran "pnpm test"'));
    fireEvent.pointerOut(working);
    await waitFor(() => expect(bar().textContent).toBe(""));
  });
});

describe("AJ-E3511 Settings › The Floor", () => {
  it("each choice is a floor.* key; Apps per floor stays within 4–16", async () => {
    w().__AIJ_FLOOR_SETTINGS__ = { open_at_start: false, on_top: false, apps_per_floor: 15, motion: "system", decay: true, hidden: ["c"] };
    const view = render(<FloorPane />);
    await waitFor(() => expect(view.getByTestId("floor-per-floor-value").textContent).toBe("15"));
    fireEvent.click(view.getByRole("button", { name: "More Apps per floor" }));
    await waitFor(() => expect(view.getByTestId("floor-per-floor-value").textContent).toBe("16"));
    expect(view.getByRole("button", { name: "More Apps per floor" })).toHaveProperty("disabled", true);
    fireEvent.click(within(view.getByTestId("floor-motion")).getByRole("radio", { name: "Calm" }));
    await waitFor(() => expect((w().__AIJ_FLOOR_SETTINGS__ as { motion: string }).motion).toBe("calm"));
    expect(view.getByTestId("floor-hidden").textContent).toContain("Apps hidden from the Floor (1)");
  });

  it("D-80: the Floor's look, Pixel art by default, Full resolution kept as chosen", async () => {
    w().__AIJ_FLOOR_SETTINGS__ = { open_at_start: false, on_top: false, apps_per_floor: 10, motion: "system", detail: "pixel", decay: true, hidden: [] };
    const view = render(<FloorPane />);
    const look = await view.findByTestId("floor-detail");
    await waitFor(() => expect(within(look).getByRole("radio", { name: "Pixel art" }).getAttribute("aria-checked")).toBe("true"));
    expect(look.textContent).toContain("Full resolution:");
    fireEvent.click(within(look).getByRole("radio", { name: "Full resolution" }));
    await waitFor(() => expect((w().__AIJ_FLOOR_SETTINGS__ as { detail: string }).detail).toBe("full"));
  });

  it("Re-create asks first, saying what changes and what stays", async () => {
    const view = render(<FloorPane />);
    fireEvent.click(await view.findByTestId("floor-recreate-open"));
    const sheet = view.getByTestId("floor-recreate-sheet");
    expect(sheet.textContent).toContain("Changes");
    expect(sheet.textContent).toContain("Your Apps, sessions, history, accounts and the main window.");
    expect(sheet.textContent).toContain("How the Floor works");
    fireEvent.click(within(sheet).getByRole("button", { name: "Cancel" }));
    expect(view.queryByTestId("floor-recreate-sheet")).toBeNull();
  });
});

describe("AJ-E3511 the Floor button", () => {
  it("is a split button: its arrow opens the Floor, the list and its settings", () => {
    const view = render(<FloorButton />);
    fireEvent.click(view.getByTestId("floor-menu-button"));
    const menu = view.getByTestId("floor-menu");
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual(["Open the Floor⌘⇧M", "The Floor list", "Floor settings…"]);
    const opened: string[] = [];
    const listen = (event: Event) => opened.push((event as CustomEvent<{ id: string }>).detail.id);
    window.addEventListener("aij:open-screen", listen);
    fireEvent.click(view.getByTestId("floor-menu-list"));
    window.removeEventListener("aij:open-screen", listen);
    expect(opened).toEqual(["floor"]);
  });
});

describe("AJ-E3616 the Floor list, calm", () => {
  const day = (): FloorSnapshot => {
    const parked = { ...session("p1", "Docs site", "limit", "Parked"), level: 0 };
    return {
      ...SNAPSHOT,
      apps: [
        app("a", "Claude Code · Work", [session("d1", "Launch notes", "done", "Done, review it"), session("q1", "Checkout copy", "asks", "Asks you"), session("x1", "Migrations", "crashed", "Stopped with an error"), session("k1", "Flaky test", "stuck", "Probably stuck"), parked, session("w1", "Refund flow", "working", "Working")]),
        SNAPSHOT.apps[0]!,
        SNAPSHOT.apps[2]!,
      ],
    };
  };
  const rowOf = (view: ReturnType<typeof render>, title: string) => view.getAllByTestId("floor-list-row").find((r) => r.textContent?.includes(title))!;

  it("each row is loud at its level only: the rail's marks, the word in its level's colour, a note quiet", async () => {
    const view = await shown(day());
    const mark = (title: string) => within(rowOf(view, title)).getByTestId("floor-list-mark");
    // L3: the red ✕ and its word in red
    expect(rowOf(view, "Migrations").dataset.level).toBe("3");
    expect(mark("Migrations").querySelector(".level-mark")?.getAttribute("data-level")).toBe("3");
    expect(within(rowOf(view, "Migrations")).getByText("Stopped with an error").className).toContain("text-danger");
    // L2: the amber dot; a ring when worked out
    expect(mark("Checkout copy").querySelector(".level-mark")?.getAttribute("data-level")).toBe("2");
    expect(mark("Checkout copy").querySelector(".level-mark")?.getAttribute("data-probably")).toBeNull();
    expect(mark("Flaky test").querySelector(".level-mark")?.getAttribute("data-probably")).toBe("true");
    expect(within(rowOf(view, "Checkout copy")).getByText("Asks you").className).toContain("text-warning");
    // L1: a quiet ✓, its words in ink, never amber
    expect(mark("Launch notes").textContent).toBe("✓");
    expect(mark("Launch notes").className).toContain("text-success");
    expect(rowOf(view, "Launch notes").innerHTML).not.toMatch(/text-warning|text-danger|level-mark/);
    // L0: parked till its reset and working, their glyph muted, no mark
    for (const title of ["Docs site", "Refund flow"]) {
      expect(rowOf(view, title).dataset.level).toBe("0");
      expect(mark(title).className).toContain("text-muted");
      expect(rowOf(view, title).innerHTML).not.toMatch(/text-warning|text-danger|level-mark/);
    }
    // loud once per item: as many marks as L2 and L3 sessions, nothing else amber or red
    const floor = view.getAllByTestId("floor-list-floor")[0]!;
    expect(floor.querySelectorAll(".level-mark")).toHaveLength(3);
    expect(floor.querySelectorAll(".text-warning, .text-danger")).toHaveLength(3);
  });

  it("what broke leads, then what waits, then the note, then the rest", async () => {
    const [floor] = groups(day(), PLACES);
    const order = floorRows(floor!, "", false).flatMap((row) => (row.kind === "session" ? [row.session.key] : []));
    expect(order.slice(0, 6)).toEqual(["x1", "q1", "k1", "d1", "p1", "w1"]);
  });

  it("the count is what waits on you (L2, L3), neutral, red only while something broke", async () => {
    const view = await shown(day());
    const chip = view.getByTestId("floor-list-waiting");
    // the crash, the ask and the stuck one; not the note, not the parked one
    expect(chip.textContent).toBe("Waiting on you 3");
    expect(chip.querySelector("span")!.className).toContain("text-danger");
    // 0.5.5 J10: said once, by the chip; the head keeps Needs you's count.
    expect(view.getByTestId("floor-list-summary").textContent).not.toContain("waiting");
    cleanup();
    forgetPaged();
    const calm = await shown(SNAPSHOT);
    const count = calm.getByTestId("floor-list-waiting").querySelector("span")!;
    expect(count.className).not.toMatch(/text-warning|text-danger/);
  });

  it("a note in a box has no edge round it (containers by tone)", async () => {
    const view = await shown(SNAPSHOT);
    fireEvent.change(view.getByTestId("floor-list-search"), { target: { value: "nowhere" } });
    const none = await view.findByTestId("floor-list-none");
    expect(none.className).not.toMatch(/\bborder\b/);
    expect(none.className).toContain("bg-surface-2");
  });
});
