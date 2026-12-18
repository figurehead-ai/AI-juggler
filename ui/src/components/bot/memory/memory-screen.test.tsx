/**
 * 0.5.6, 0.5.10 (Bot memory v2 §9) — the Bot memory screen: rows are
 * memories, never things, each a named sentence with its count and date,
 * grouped by what it is about, with sort filters; the subjects' side
 * column filters and collapses; a row opens with the dated events it rests
 * on; Correct, Forget (each its own way, or disabled with why) and Open;
 * the map around a node (its nodes reachable by keyboard, the list its
 * text alternative); the upkeep log with what each pass moved; Forget
 * everything asking first.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BOT_NOW, STATES } from "../../../preview/bot";
import { memoryWorld } from "../../../preview/bot-memory";
import { botState, resetBot } from "../../../lib/bot-store";
import { BotMemories } from "../BotMemories";
import { BotNavContext, type BotNav } from "../bot-nav";
import type { BotRowInfo } from "../../../types/generated/BotRowInfo";

const told = () => STATES.full!.bot.memories!.items.length;

beforeEach(() => {
  resetBot();
  localStorage.clear();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
  const bot = structuredClone(STATES.full!.bot);
  Object.assign(bot, memoryWorld(bot.memories!.items, BOT_NOW));
  window.__AIJ_BOT__ = bot;
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
});

const list = () => screen.getByTestId("bot-memory-columns");
const rows = () => within(list()).queryAllByTestId("bot-memory-row");
const rowOf = (words: string) => rows().find((r) => r.textContent?.includes(words))!;
/** Every row but the put-away one (the list's default: every tier). */
const KEPT = () => told() + 7;

describe("the memory screen", () => {
  it("lists memories, never things: each says who, what, how often and since when", async () => {
    render(<BotMemories />);
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    for (const row of rows()) {
      const text = within(row).getByTestId("bot-memory-text").textContent ?? "";
      expect(text).not.toMatch(/^An? [a-z]/);
      expect(text).not.toMatch(/went (very )?well|failed hard|important/);
    }
    const limit = rowOf("hit its usage limit");
    expect(within(limit).getByTestId("bot-memory-text").textContent).toBe("Account “Work Max” hit its usage limit 7 times on 5 days since 3 Nov, mostly Thursday afternoon");
    expect(within(limit).getByTestId("bot-memory-sort").textContent).toBe("Pattern");
    expect(limit.textContent).toContain("from 7 events");
    expect(within(limit).getByTestId("bot-memory-chip").textContent).toBe("Project acme-shop");
    expect(within(limit).getByTestId("bot-memory-tier").textContent).toBe("Mid-term");
    // What Bot noticed says its subject first; its sort says who noticed.
    const noticed = rowOf("runs out on the days");
    expect(within(noticed).getByTestId("bot-memory-text").textContent).toBe("Account “Work Max” runs out on the days acme-shop’s agents run overnight");
    expect(within(noticed).getByTestId("bot-memory-sort").textContent).toBe("Bot noticed");
  });

  it("groups rows by what they are about, one header per thing, You among them", async () => {
    render(<BotMemories />);
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    const heads = within(list()).getAllByTestId("bot-memory-group").map((h) => h.textContent);
    expect(heads).toEqual(expect.arrayContaining(["Account Work Max", "Session api", "Project web-app", "Project acme-shop", "You"]));
    expect(new Set(heads).size).toBe(heads.length);
    // The told memories are under You, marked Permanent with why.
    const permanent = rows().filter((r) => within(r).getByTestId("bot-memory-tier").textContent === "Permanent");
    expect(permanent.length).toBeGreaterThanOrEqual(told());
    expect(within(permanent[0]!).getByTestId("bot-memory-tier").getAttribute("title")).toBe("You told Bot this. It stays until you change or forget it.");
  });

  it("filters by tier, by sort (with its count) and by the thing a chip names", async () => {
    render(<BotMemories />);
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    fireEvent.click(screen.getByTestId("bot-memory-tier-away"));
    await waitFor(() => expect(rows().map((r) => r.textContent)).toEqual([expect.stringContaining("was signed out twice")]));
    fireEvent.click(screen.getByTestId("bot-memory-tier-away"));
    const pattern = within(screen.getByTestId("bot-memory-sorts")).getByRole("radio", { name: /Pattern/ });
    expect(pattern.textContent).toContain("4");
    fireEvent.click(pattern);
    await waitFor(() => expect(rows()).toHaveLength(4));
    fireEvent.click(within(screen.getByTestId("bot-memory-sorts")).getByRole("radio", { name: /^All/ }));
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    fireEvent.click(within(rowOf("hit its usage limit")).getByTestId("bot-memory-chip"));
    await waitFor(() => expect(rows().map((r) => within(r).getByTestId("bot-memory-text").textContent)).toEqual(["Project “acme-shop” usually runs on Account “Work Max”"]));
    // A page or less: nothing to search through.
    expect(screen.queryByTestId("bot-memory-find")).toBeNull();
  });

  it("the subjects' column filters the list, and hides to its edge and back, remembered", async () => {
    render(<BotMemories />);
    const side = await screen.findByTestId("bot-memory-side");
    const subjects = await within(side).findAllByTestId("bot-memory-subject");
    expect(subjects[0]!.textContent).toMatch(/^YouYou?\d+$|^You\d+$/);
    const work = subjects.find((s) => s.textContent?.includes("Work Max"))!;
    expect(work.textContent).toBe("AccountWork Max2");
    fireEvent.click(work);
    expect(work.getAttribute("aria-pressed")).toBe("true");
    await waitFor(() => expect(rows()).toHaveLength(2));
    fireEvent.click(within(side).getByRole("button", { name: "Everything" }));
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    // 0.5.10: its toggle is inside the column, at its heading's left.
    const toggle = await screen.findByTestId("side-toggle");
    expect(toggle.closest("[data-side-panel='bot-memory']")).toBe(side);
    fireEvent.click(toggle);
    expect(screen.queryByTestId("bot-memory-side")).toBeNull();
    expect(list().dataset.side).toBe("collapsed");
    expect(localStorage.getItem("aij.side.bot-memory")).toBe("hidden");
    fireEvent.click(screen.getByTestId("side-edge-toggle"));
    expect(await screen.findByTestId("bot-memory-side")).toBeTruthy();
  });

  it("past a page, finds by words; a row opens in place with the dated events it rests on", async () => {
    const seam = window.__AIJ_BOT__!;
    const note = seam.memoryItems!.find((i) => i.permanent)!;
    seam.memoryItems = [...seam.memoryItems!, ...Array.from({ length: 20 }, (_, n) => ({ ...note, key: `note:${n}`, text: `note ${n}` }))];
    render(<BotMemories />);
    await waitFor(() => expect(rows().length).toBeGreaterThan(2));
    expect(screen.getByTestId("bot-memory-more").textContent).toContain("left");
    fireEvent.change(await screen.findByTestId("bot-memory-find"), { target: { value: "usage limit" } });
    await waitFor(() => expect(rows()).toHaveLength(1));
    fireEvent.click(within(rows()[0]!).getByTestId("bot-memory-text"));
    const detail = await screen.findByTestId("bot-memory-detail");
    expect(detail.textContent).toContain("Where it came from");
    expect(detail.textContent).toContain("Bot keeps how often this happens");
    const events = within(detail).getByTestId("bot-memory-evidence");
    expect(within(events).getAllByRole("listitem")).toHaveLength(7);
    expect(events.textContent).toContain("Work Max hit its weekly limit");
    expect(events.textContent).toContain("its record is no longer kept");
    // Each line opens what its record is from, while that has a page.
    expect(within(events).getAllByTestId("bot-memory-evidence-source").map((b) => b.getAttribute("aria-label"))).toEqual(["Open Session web", "Open Session api", "Open Session api", "Open Session web", "Open Session api", "Open Session api"]);
  });

  it("Correct starts a note in the user's words; Forget asks or says why it can't; Open opens the thing's page", async () => {
    const opened: BotRowInfo[] = [];
    const nav: BotNav = { openRow: (row) => opened.push(row), goTo: null, openShortcut: () => undefined, openSettings: () => undefined, openPlace: () => undefined };
    render(
      <BotNavContext.Provider value={nav}>
        <BotMemories />
      </BotNavContext.Provider>,
    );
    await waitFor(() => expect(rows()).toHaveLength(KEPT()));
    const limit = rowOf("hit its usage limit");
    fireEvent.click(within(limit).getByTestId("bot-memory-correct"));
    expect(botState().draft).toBe("Remember: Account “Work Max” hit its usage limit 7 times on 5 days since 3 Nov, mostly Thursday afternoon");
    fireEvent.click(within(limit).getByTestId("bot-memory-open"));
    expect(opened.map((r) => [r.kind, r.id, r.account_key])).toEqual([["account", "sub-work-max", "sub-work-max"]]);
    // A watch is forgotten on the Watches page: the button says why.
    const watch = within(rowOf("You asked to be told")).getByTestId("bot-memory-forget");
    expect(watch.hasAttribute("disabled")).toBe(true);
    expect(watch.getAttribute("title")).toContain("Watches page");
    // You have no page of your own: no Open on what's about you.
    expect(within(rowOf("You asked to be told")).queryByTestId("bot-memory-open")).toBeNull();
    fireEvent.click(within(rowOf("stopped with an error")).getByTestId("bot-memory-forget"));
    const sheet = await screen.findByTestId("bot-forget-item-sheet");
    expect(sheet.textContent).toContain("Session “api” stopped with an error");
    expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_memory_forget_item")).toBeFalsy();
    fireEvent.click(screen.getByTestId("bot-forget-item-confirm"));
    await waitFor(() => expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_memory_forget_item")).toBe(true));
    await waitFor(() => expect(rows()).toHaveLength(KEPT() - 1));
  });

  it("draws the map around a node: each node a button that opens it, and the list holds the same", async () => {
    render(<BotMemories />);
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Map" }));
    const drawn = await screen.findByTestId("bot-memory-map");
    const nodes = await within(drawn).findAllByRole("button", { name: /^(Pattern|Account|Project|Fact|Bot noticed|State) / });
    expect(nodes.length).toBeGreaterThanOrEqual(3);
    expect(within(drawn).getByRole("figure").getAttribute("aria-label")).toContain("The list holds the same items");
    const work = within(drawn).getByRole("button", { name: /Account Work Max, 3 more links/ });
    act(() => void fireEvent.click(work));
    expect(work.getAttribute("aria-pressed")).toBe("true");
    expect(within(drawn).getByRole("complementary", { name: "The chosen node" }).textContent).toContain("3 more links: Centre here to see them.");
  });

  it("0.5.8: the chosen node's column hides to its edge and back, remembered for the map", async () => {
    render(<BotMemories />);
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Map" }));
    const drawn = await screen.findByTestId("bot-memory-map");
    const toggle = await within(drawn).findByTestId("side-toggle");
    expect(toggle.getAttribute("aria-label")).toBe("Hide the side panel (⌥⌘B)");
    // 0.5.10: inside the column it hides, never in the page's header.
    expect(toggle.closest("[data-side-panel='bot-map']")).toBe(within(drawn).getByTestId("bot-map-side"));
    fireEvent.click(toggle);
    expect(within(drawn).queryByRole("complementary", { name: "The chosen node" })).toBeNull();
    expect(screen.getByTestId("bot-map-columns").dataset.side).toBe("collapsed");
    expect(localStorage.getItem("aij.side.bot-map")).toBe("hidden");
    fireEvent.click(screen.getByTestId("side-edge-toggle"));
    expect(within(drawn).getByRole("complementary", { name: "The chosen node" })).toBeTruthy();
    expect(localStorage.getItem("aij.side.bot-map")).toBe("shown");
  });

  it("lists each upkeep pass with what it did and the memories it moved, linked to them", async () => {
    render(<BotMemories />);
    fireEvent.click(within(screen.getByTestId("bot-memory-view")).getByRole("radio", { name: "Upkeep" }));
    const log = await screen.findByTestId("bot-dream-log");
    await waitFor(() => expect(within(log).getAllByTestId("bot-dream")).toHaveLength(2));
    const pass = within(log).getAllByTestId("bot-dream")[0]!;
    expect(pass.textContent).toContain("9 things that happened counted · 4 old events rolled up into their patterns");
    expect(pass.textContent).toContain("Bot noticed 1 new thing · 1 left out: a name or number didn’t match what it cites");
    const moved = within(pass).getByTestId("bot-dream-moved");
    expect(moved.textContent).toContain("Rolled up");
    expect(moved.textContent).toContain("Confirmed");
    fireEvent.click(within(moved).getByRole("button", { name: /hit its usage limit/ }));
    expect(await within(pass).findByTestId("bot-memory-detail")).toBeTruthy();
    fireEvent.click(within(log).getByRole("radio", { name: /Every pass/ }));
    await waitFor(() => expect(within(log).getAllByTestId("bot-dream")).toHaveLength(3));
    expect(within(log).getAllByTestId("bot-dream")[2]!.textContent).toContain("Nothing changed.");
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
