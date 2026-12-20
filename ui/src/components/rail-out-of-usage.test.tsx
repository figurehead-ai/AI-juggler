/**
 * 0.5.10 (the maintainer: an App out of usage is seen at a glance in the
 * left navigation) — the quiet red tint, piece by piece: an App's header
 * (Open now) and an Inactive app's row, Desktop and CLI alike, take it
 * exactly when their Account's mark is Out (never low, never with room),
 * on their words only (the icon keeps its colour, PAT-COLOR-4), and the
 * Out mark stays beside them; a session row takes it when told its App
 * is out, its words ("Paused: out of usage, …") unchanged, and selected
 * it keeps its weight. The board's wiring is rail-out-of-usage-board.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { RoomMark } from "../lib/room-mark";
import type { RailItem } from "../lib/rail-items";
import type { ConversationInfo } from "../types/generated/ConversationInfo";
import { placesConversations } from "../preview/places";
import { served } from "../test/fixtures";

const OUT: RoomMark = { kind: "out", label: "Out · resets Sun 6:00 AM", short: "Out", title: "Out of room until Sun 6:00 AM", about: false, resetsAtMs: null };
const LOW: RoomMark = { kind: "low", label: "Low · 12% left", short: "Low", title: "Low on room: 12% left", about: false, resetsAtMs: null, left: 12 };

vi.mock("./RoomChip", async (actual) => {
  const real = await actual<typeof import("./RoomChip")>();
  const mark = (folder: string | null | undefined) => (folder === "out-folder" ? OUT : folder === "low-folder" ? LOW : null);
  return { ...real, useRoomMark: mark };
});

const { PlaceHeader } = await import("./PlaceHeader");
const { RailIdleApp } = await import("./RailIdleApp");
const { SessionRow } = await import("./row/SessionRow");

afterEach(cleanup);

const DESKTOP = { key: "app|claude-app|South", app: "Claude app", appId: "claude-app", kind: "desktop" as const, profile: "South", appPid: 7, host: null };
const CLI = { key: "cli|claude-code|north", app: "Claude Code", appId: "claude-code", kind: "terminal" as const, profile: "North", appPid: 8, host: "Terminal" };

function header(place: typeof DESKTOP | typeof CLI, roomOf: string, current = false) {
  return render(<PlaceHeader place={place} label={place.app} count={2} needs={0} folded={null} onToggle={() => {}} roomOf={roomOf} current={current} />);
}

describe("an App's header in Open now", () => {
  it.each([
    ["Desktop", DESKTOP],
    ["CLI", CLI],
  ] as const)("a %s App on an out Account: its name and app word tinted, the Out mark beside them", (_kind, place) => {
    header(place, "out-folder");
    const head = screen.getByTestId("place-header");
    expect(head.dataset.outOfUsage).toBe("true");
    expect(screen.getByTestId("place-profile").className).toContain("text-out-of-usage");
    expect(screen.getByTestId("place-profile").className).not.toContain("text-ink");
    expect(screen.getByTestId("place-app-word").className).toContain("text-out-of-usage-muted");
    expect(screen.getByTestId("place-room").dataset.kind).toBe("out");
    // Said in its name, not by colour alone.
    expect(screen.getByRole("button", { name: /Out of room until Sun 6:00 AM/ })).toBeTruthy();
  });

  it.each([
    ["with room", "ok-folder"],
    ["low", "low-folder"],
  ])("%s: no tint", (_case, roomOf) => {
    header(DESKTOP, roomOf);
    header(CLI, roomOf);
    for (const head of screen.getAllByTestId("place-header")) expect(head.dataset.outOfUsage).toBe("false");
    for (const name of screen.getAllByTestId("place-profile")) expect(name.className).toContain("text-ink");
    for (const word of screen.getAllByTestId("place-app-word")) {
      expect(word.className).toContain("text-muted");
      expect(word.className).not.toContain("out-of-usage");
    }
  });

  it("current (its page shown): keeps the selected look, its words still tinted", () => {
    header(DESKTOP, "out-folder", true);
    const head = screen.getByTestId("place-header");
    expect(head.dataset.railSelected).toBe("true");
    expect(head.className).toContain("bg-selected");
    expect(screen.getByTestId("place-profile").className).toContain("font-semibold");
    expect(screen.getByTestId("place-profile").className).toContain("text-out-of-usage");
  });
});

describe("an Inactive app's row", () => {
  const base = { app: "Claude app", profile: "South", appId: "claude-app", lastMs: 0, appPid: null, cannotStart: null, tool: null, sessions: [] };
  const desktop = (folder: string) => ({ ...base, name: "Claude app · South", key: `app|claude-app|${folder}`, kind: "desktop" as const, placeId: `app:claude-app:/p/${folder}`, accountId: null, folder });
  const cli = (folder: string) => ({ ...base, name: "Claude Code CLI · South", app: "Claude Code", key: `cli|claude-code|${folder}`, kind: "cli" as const, placeId: null, accountId: folder, folder, tool: "claude-code" });

  it("Desktop and CLI on an out Account: tinted; with room or low: not", () => {
    for (const app of [desktop("out-folder"), cli("out-folder"), desktop("ok-folder"), cli("low-folder")]) render(<RailIdleApp app={app} open={false} onToggle={() => {}} now={0} />);
    const rows = screen.getAllByTestId("rail-idle-app");
    expect(rows.map((row) => row.dataset.outOfUsage === "true")).toEqual([true, true, false, false]);
    const names = screen.getAllByTestId("rail-idle-name");
    expect(names.map((name) => name.className.includes("text-out-of-usage"))).toEqual([true, true, false, false]);
    expect(screen.getAllByTestId("rail-idle-when").map((when) => when.className.includes("text-out-of-usage-muted"))).toEqual([true, true, false, false]);
  });
});

describe("a session row under its App", () => {
  const NOW = 1_728_800_000_000;
  const conversation: ConversationInfo = { ...placesConversations(NOW)[0]!, id: "c1", account_id: "out-folder", account_label: "South", paused: { at_ms: NOW - 3_600_000, resets_at_ms: NOW + 3_600_000 } };
  const item = (over: Partial<RailItem> = {}): RailItem =>
    (served({
      key: "c:out-folder/c1", session: null, conversation, title: "Tidy the photo exports", projectId: null, project: null, place: { ...DESKTOP, appPid: null }, alsoIn: [], accountId: "out-folder", accountLabel: "South",
      tool: "claude-code", state: "idle", probably: false, need: null, lastMs: NOW - 3_600_000, viewedMs: null, live: true, background: false, inactive: false, archived: false,
      subagents: 0, pinned: false, startMs: NOW - 7_200_000, parentKey: null, paused: conversation.paused, ...over,
    }));

  it("its App out of usage: its title and its state word tinted, the words unchanged", () => {
    render(<SessionRow item={item()} density="cozy" now={NOW} onSelect={() => {}} within={{ app: true }} outOfUsage />);
    const row = document.querySelector<HTMLElement>("[data-rail-row]")!;
    expect(row.dataset.outOfUsage).toBe("true");
    expect(screen.getByTestId("row-title").className).toContain("text-out-of-usage");
    const word = screen.getByTestId("state-word");
    expect(word.className).toContain("text-out-of-usage-muted");
    expect(word.textContent).toMatch(/^Paused: out of usage/);
  });

  it("compact too, and selected it keeps its weight", () => {
    render(<SessionRow item={item()} density="compact" now={NOW} onSelect={() => {}} within={{ app: true }} selected outOfUsage />);
    const title = screen.getByTestId("row-title");
    expect(title.className).toContain("font-semibold");
    expect(title.className).toContain("text-out-of-usage");
    expect(title.className).not.toContain("text-ink");
  });

  it("not out: as before, no tint", () => {
    render(<SessionRow item={item({ paused: null })} density="cozy" now={NOW} onSelect={() => {}} within={{ app: true }} />);
    expect(document.querySelector<HTMLElement>("[data-rail-row]")!.dataset.outOfUsage).toBeUndefined();
    expect(screen.getByTestId("row-title").className).toContain("text-ink-2");
    expect(screen.getByTestId("row-title").className).not.toContain("out-of-usage");
    expect(screen.getByTestId("state-word").className).toContain("text-muted");
  });
});
