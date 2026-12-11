/**
 * 0.5.6 — the Bot memory screen: tier tiles that filter, where each item
 * came from, a row that opens in place, the map around a node (its nodes
 * reachable by keyboard, the list its text alternative), the upkeep log
 * linked to what it put away, and Forget everything asking first.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BOT_NOW, STATES } from "../../../preview/bot";
import { resetBot } from "../../../lib/bot-store";
import type { BotDreamInfo, BotMemoryItemInfo, BotMemoryMapInfo } from "../../../lib/ipc/bot-memory-screen";
import { toldItem } from "../../../lib/bot-memory-items";
import { BotMemories } from "../BotMemories";
import { SidePanelToggle } from "../../SidePanelToggle";

const HOUR = 3_600_000;

function items(): BotMemoryItemInfo[] {
  const told = STATES.full!.bot.memories!.items.map(toldItem);
  const first = told[0]!;
  return [
    ...told,
    { ...first, key: "memory:n1", source: "noticed", text: "You open the shop project first on Mondays", tier: "short", memory: null, noticed_key: "observed:n1", why: "Seen 4 times this month", permanent: false, kept: ["important", "failed hard"] },
    { ...first, key: "turn:t1", source: "asked", kind: "turn_summary", text: "Which session is over its limit?", tier: "mid", memory: null, permanent: false },
    { ...first, key: "memory:away", text: "an old note", tier: "short", away_ms: BOT_NOW - HOUR, memory: null, permanent: false },
  ];
}

function map(focus: string): BotMemoryMapInfo {
  return {
    focus,
    ready: true,
    more: 3,
    nodes: [
      { key: focus, kind: "memory", name: "the api agent", hop: 0, tier: "long", item: true, away: false, more: 0 },
      { key: "session:s-web", kind: "session", name: "A web session", hop: 1, tier: "short", item: false, away: false, more: 3 },
      { key: "project:shop", kind: "project", name: "shop", hop: 2, tier: "short", item: false, away: false, more: 0 },
    ],
    edges: [
      { from: focus, to: "session:s-web", kind: "about", words: "about" },
      { from: "session:s-web", to: "project:shop", kind: "in_project", words: "in project" },
    ],
  };
}

const DREAMS: BotDreamInfo[] = [
  { id: 2, at_ms: BOT_NOW - HOUR, promoted: 2, decayed: 0, archived: 1, folded: 0, merged: 0, proposed: 0, pruned: 0, stopped: false, put_away: [], put_away_more: 0 },
  { id: 1, at_ms: BOT_NOW - 2 * HOUR, promoted: 0, decayed: 0, archived: 0, folded: 0, merged: 0, proposed: 0, pruned: 0, stopped: false, put_away: [], put_away_more: 0 },
];

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
  const bot = structuredClone(STATES.full!.bot);
  bot.memoryItems = items();
  bot.memoryMap = map(bot.memoryItems[0]!.key);
  bot.dreams = DREAMS.map((d, n) => (n === 0 ? { ...d, put_away: [bot.memoryItems![bot.memoryItems!.length - 1]!] } : d));
  window.__AIJ_BOT__ = bot;
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
});

const rows = () => within(screen.getByTestId("bot-memories")).queryAllByTestId("bot-memory-row");

describe("the memory screen", () => {
  it("counts each tier, and a tier's tile or a source filters the list", async () => {
    render(<BotMemories />);
    const told = STATES.full!.bot.memories!.items.length;
    await waitFor(() => expect(rows()).toHaveLength(told + 2));
    const long = screen.getByTestId("bot-memory-tier-long");
    expect(long.textContent).toContain(String(told));
    expect(screen.getByTestId("bot-memory-tier-away").textContent).toContain("1");
    fireEvent.click(screen.getByTestId("bot-memory-tier-away"));
    expect(screen.getByTestId("bot-memory-tier-away").getAttribute("aria-pressed")).toBe("true");
    await waitFor(() => expect(rows().map((r) => r.textContent)).toEqual([expect.stringContaining("an old note")]));
    fireEvent.click(screen.getByTestId("bot-memory-tier-away"));
    fireEvent.click(within(screen.getByTestId("bot-memory-sources")).getByRole("radio", { name: /Noticed/ }));
    await waitFor(() => expect(rows()).toHaveLength(1));
    expect(rows()[0]!.textContent).toContain("Seen 4 times this month");
    // A page or less: nothing to search through.
    expect(screen.queryByTestId("bot-memory-find")).toBeNull();
  });

  it("marks what the user told Bot as Permanent, with why; what Bot made shows its tier", async () => {
    render(<BotMemories />);
    const told = STATES.full!.bot.memories!.items.length;
    await waitFor(() => expect(rows()).toHaveLength(told + 2));
    const marks = rows().map((r) => within(r).getByTestId("bot-memory-tier"));
    const permanent = marks.filter((m) => m.textContent === "Permanent");
    expect(permanent).toHaveLength(told);
    expect(permanent[0]!.getAttribute("title")).toBe("You told Bot this. It stays until you change or forget it.");
    const noticed = rows().find((r) => r.textContent?.includes("Seen 4 times this month"))!;
    expect(within(noticed).getByTestId("bot-memory-tier").textContent).toBe("Short-term");
    expect(within(noticed).getByTestId("bot-memory-tier").getAttribute("title")).toBeNull();
  });

  it("says first why the memory score keeps an item; what the user told Bot needs no reason", async () => {
    render(<BotMemories />);
    await waitFor(() => expect(rows().length).toBeGreaterThan(2));
    const noticed = rows().find((r) => r.textContent?.includes("Seen 4 times this month"))!;
    const meta = noticed.textContent;
    expect(meta).toContain("important");
    expect(meta.indexOf("important")).toBeLessThan(meta.indexOf("failed hard"));
    expect(meta.indexOf("failed hard")).toBeLessThan(meta.indexOf("Bot noticed"));
    const told = rows().filter((r) => within(r).getByTestId("bot-memory-tier").textContent === "Permanent");
    for (const row of told) expect(row.textContent).not.toContain("important");
  });

  it("past a page, finds by words; a row opens in place with where it came from and what it's connected to", async () => {
    const seam = window.__AIJ_BOT__!;
    const note = seam.memoryItems![0]!;
    seam.memoryItems = [...seam.memoryItems!, ...Array.from({ length: 20 }, (_, n) => ({ ...note, key: `note:${n}`, text: `note ${n}` }))];
    render(<BotMemories />);
    await waitFor(() => expect(rows().length).toBeGreaterThan(2));
    expect(screen.getByTestId("bot-memory-more").textContent).toContain("left");
    fireEvent.change(await screen.findByTestId("bot-memory-find"), { target: { value: "limit" } });
    await waitFor(() => expect(rows()).toHaveLength(1));
    fireEvent.click(within(rows()[0]!).getByRole("button", { name: /Which session is over its limit/ }));
    const detail = await screen.findByTestId("bot-memory-detail");
    expect(detail.textContent).toContain("Where it came from");
    expect(within(detail).getByRole("list", { name: "Connected to" }).textContent).toContain("A web session");
  });

  it("draws the map around a node: each node a button that opens it, and the list holds the same", async () => {
    render(<BotMemories />);
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Map" }));
    const drawn = await screen.findByTestId("bot-memory-map");
    const nodes = await within(drawn).findAllByRole("button", { name: /A web session|shop|the api agent/ });
    expect(nodes.length).toBe(3);
    expect(within(drawn).getByRole("figure").getAttribute("aria-label")).toContain("The list holds the same items");
    const web = within(drawn).getByRole("button", { name: /Session A web session, 3 more links/ });
    act(() => void fireEvent.click(web));
    expect(web.getAttribute("aria-pressed")).toBe("true");
    expect(within(drawn).getByRole("complementary", { name: "The chosen node" }).textContent).toContain("3 more links: Centre here to see them.");
    expect(screen.getByTestId("bot-map-centre")).toBeTruthy();
  });

  it("0.5.8: the chosen node's column hides to its edge and back, remembered for the map", async () => {
    render(
      <>
        <SidePanelToggle page="bot-map" />
        <BotMemories />
      </>,
    );
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Map" }));
    const drawn = await screen.findByTestId("bot-memory-map");
    const toggle = await screen.findByTestId("side-toggle");
    expect(toggle.getAttribute("aria-label")).toBe("Hide the side panel (⌥⌘B)");
    fireEvent.click(toggle);
    expect(within(drawn).queryByRole("complementary", { name: "The chosen node" })).toBeNull();
    expect(screen.getByTestId("bot-map-columns").dataset.side).toBe("collapsed");
    expect(localStorage.getItem("aij.side.bot-map")).toBe("hidden");
    fireEvent.click(screen.getByTestId("side-edge-toggle"));
    expect(within(drawn).getByRole("complementary", { name: "The chosen node" })).toBeTruthy();
    expect(localStorage.getItem("aij.side.bot-map")).toBe("shown");
  });

  it("lists each upkeep pass with what it changed, linked to what it put away", async () => {
    render(<BotMemories />);
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Upkeep" }));
    const log = await screen.findByTestId("bot-dream-log");
    await waitFor(() => expect(within(log).getAllByTestId("bot-dream")).toHaveLength(1));
    const pass = within(log).getByTestId("bot-dream");
    expect(pass.textContent).toContain("2 moved up a tier · 1 put away");
    fireEvent.click(within(pass).getByRole("button", { name: "an old note" }));
    expect(await within(pass).findByTestId("bot-memory-detail")).toBeTruthy();
    fireEvent.click(within(log).getByRole("radio", { name: /Every pass/ }));
    await waitFor(() => expect(within(log).getAllByTestId("bot-dream")).toHaveLength(2));
    expect(within(log).getAllByTestId("bot-dream")[1]!.textContent).toContain("Nothing changed.");
  });

  it("Forget everything asks first, then forgets and says how many", async () => {
    render(<BotMemories />);
    fireEvent.click(await screen.findByTestId("bot-memory-forget-all"));
    const sheet = await screen.findByTestId("bot-forget-all-sheet");
    expect(sheet.textContent).toContain("can’t be undone");
    expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_memory_forget_all")).toBeFalsy();
    fireEvent.click(screen.getByTestId("bot-forget-all-confirm"));
    await waitFor(() => expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_memory_forget_all")).toBe(true));
    await waitFor(() => expect(screen.getByTestId("bot-memory-forgot").textContent).toMatch(/^Forgot \d+ memor/));
    await waitFor(() => expect(rows()).toHaveLength(0));
  });
});
