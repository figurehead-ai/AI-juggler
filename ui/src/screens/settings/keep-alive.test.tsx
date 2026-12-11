/**
 * 0.3.3 vitest — the apps and profiles AI Juggler remembers: Settings ›
 * Desktop apps lists each with Start (Open while it runs) and Keep alive;
 * Home has a tile for one kept alive that isn't running; an ended
 * session offers Open in the app it was last open in; and the words for
 * each state.
 */
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { DesktopAppsPane } from "./DesktopAppsPane";
import { ConversationsProvider } from "../../lib/conversations";
import { HomeApps } from "../../components/HomeApps";
import { placeFor, placeWords } from "../../lib/places";
import { PLACES_CHANGED, placesFind } from "../../lib/ipc/places";
import type { KnownPlaceInfo } from "../../lib/ipc/places";
import { resetToasts, toastEntries } from "../../components/Toast";
import { knownPlacesPreview, placesConversations } from "../../preview/places";
import { desktopAppKey } from "../../lib/app-name";
import { itemsOf } from "../../lib/rail-items";

const NOW = Date.UTC(2026, 9, 31, 12);

function place(over: Partial<KnownPlaceInfo>): KnownPlaceInfo {
  return {
    recent: [],
    id: "app:claude-app:/Users/you/Profiles/b-lab",
    app_id: "claude-app",
    app: "Claude",
    instance: "b-lab",
    profile: "b-lab",
    label: "Claude · b-lab",
    app_pid: null,
    lost: false,
    keep_alive: false,
    paused: null,
    account_id: null,
    seen_ms: NOW - 2 * 3_600_000,
    cannot_start: null,
    found: false,
    ...over,
  };
}

type Seams = { __AIJ_PLACES__?: { places: KnownPlaceInfo[]; sessions?: Record<string, string>; offers?: { id: string; label: string }[] } };
const seams = () => window as unknown as Seams;

afterEach(() => {
  cleanup();
  resetToasts();
  delete seams().__AIJ_PLACES__;
});

describe("the words for a place", () => {
  it("says running, down, kept alive or paused, and why", () => {
    expect(placeWords(place({ app_pid: 10 }), NOW)).toBe("Running");
    expect(placeWords(place({ app_pid: 10, keep_alive: true }), NOW)).toBe("Running · kept alive");
    // D-103.5: closed, with when it was last open in the ago-words.
    expect(placeWords(place({}), NOW)).toBe("Closed · last open 2 h ago");
    expect(placeWords(place({ seen_ms: NOW - 12 * 60_000 }), NOW)).toBe("Closed · last open 12 min ago");
    expect(placeWords(place({ seen_ms: NOW - 3 * 86_400_000 }), NOW)).toBe("Closed · last open 3 d ago");
    expect(placeWords(place({ keep_alive: true }), NOW)).toBe("Closed · keep alive starts it");
    expect(placeWords(place({ keep_alive: true, paused: "it stopped 3 times in 10 minutes" }), NOW)).toBe("Keep alive paused: it stopped 3 times in 10 minutes");
    // 0.3.8: running on with no window after macOS restarted its display.
    expect(placeWords(place({ app_pid: 10, lost: true, keep_alive: true }), NOW)).toBe("Running, but its window is gone after the system reset the display. Open offers a restart.");
  });

  it("finds a running app's place by its process, never by a name", () => {
    const rows = [place({ app_pid: 10 }), place({ id: "b", app_pid: null })];
    expect(placeFor(rows, 10)?.label).toBe("Claude · b-lab");
    expect(placeFor(rows, null)).toBeNull();
    expect(placeFor(rows, 11)).toBeNull();
  });
});

describe("Settings › Desktop apps: your apps", () => {
  it("lists each with Start or Open, and Keep alive turns on and off", async () => {
    seams().__AIJ_PLACES__ = { places: [place({}), place({ id: "app:codex-app:", app_id: "codex-app", app: "ChatGPT", instance: null, profile: null, label: "ChatGPT", app_pid: 20 })] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const lab = await screen.findByTestId("desktop-place-claude-app-b-lab");
    expect(within(lab).getByTestId("desktop-place-open").textContent).toContain("Start");
    // Its name opens its App page (the go sitting, finding 4).
    let opened: unknown = null;
    const on = (event: Event) => (opened = event instanceof CustomEvent ? (event.detail as unknown) : null);
    window.addEventListener("aij:open-app", on);
    fireEvent.click(within(lab).getByTestId("desktop-place-name"));
    window.removeEventListener("aij:open-app", on);
    expect(opened).toEqual({ id: place({}).id });
    // Forget is in the row's ⋯ (design review #65).
    fireEvent.click(within(lab).getByTestId("desktop-place-more"));
    expect(screen.getByTestId("desktop-place-forget").textContent).toContain("Forget");
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
    const chat = screen.getByTestId("desktop-place-codex-app");
    expect(within(chat).getByTestId("desktop-place-open").textContent).toContain("Open");
    // Running: Forget greyed, with why (the rerun: it had no ⋯ at all).
    fireEvent.click(within(chat).getByTestId("desktop-place-more"));
    expect(screen.getByTestId("desktop-place-forget").hasAttribute("disabled")).toBe(true);
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
    // The switch is named by its words and the App (D-62).
    const keep = within(lab).getByRole("switch", { name: "Keep alive Claude app · b-lab" });
    fireEvent.click(keep);
    await waitFor(() => expect(seams().__AIJ_PLACES__!.places[0]!.keep_alive).toBe(true));
    await waitFor(() => expect(within(screen.getByTestId("desktop-place-claude-app-b-lab")).getByRole("switch").getAttribute("aria-checked")).toBe("true"));
    // Kept alive: Forget greyed, with why (it would start it again).
    fireEvent.click(within(screen.getByTestId("desktop-place-claude-app-b-lab")).getByTestId("desktop-place-more"));
    expect(screen.getByTestId("desktop-place-forget-why").textContent).toMatch(/Keep alive off first/);
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
  });

  it("a place that can't be started says why and offers neither Start nor Keep alive", async () => {
    seams().__AIJ_PLACES__ = { places: [place({ cannot_start: "Claude isn't where it was" })] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const row = await screen.findByTestId("desktop-place-claude-app-b-lab");
    expect(row.textContent).toContain("Can't be started from here: Claude isn't where it was.");
    expect((within(row).getByTestId("desktop-place-open") as HTMLButtonElement).disabled).toBe(true);
    expect(within(row).getByRole("switch").hasAttribute("disabled")).toBe(true);
  });

  // AJ-E3612 (D-117): paused and can't-start are facts about the row (L1,
  // attentionLevel's "kept alive or paused"): each a note, the quiet info
  // glyph beside ink-2 words, never amber.
  it("says a paused Keep alive and an App that can't start as notes, never amber", async () => {
    seams().__AIJ_PLACES__ = {
      places: [place({ keep_alive: true, paused: "it stopped 3 times in 10 minutes" }), place({ id: "app:claude-app:/Users/you/Profiles/old", instance: "old", profile: "old", label: "Claude · old", cannot_start: "its folder is gone" })],
    };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const notes = [await screen.findByTestId("desktop-place-paused"), await screen.findByTestId("desktop-place-cannot-start")];
    expect(notes.map((note) => note.textContent)).toEqual(["Press Start to start it and turn Keep alive back on.", "Can't be started from here: its folder is gone."]);
    for (const note of notes) {
      expect(note.dataset.tone).toBe("note");
      expect(note.dataset.level).toBe("1");
      expect(note.className).toContain("text-ink-2");
      expect(note.outerHTML).not.toMatch(/text-warning|text-danger/);
    }
  });

  it("says where apps come from before any was seen", async () => {
    seams().__AIJ_PLACES__ = { places: [] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    expect((await screen.findByTestId("desktop-places-empty")).textContent).toContain("Apps you add show here");
  });
});

describe("Home: an app that isn't running", () => {
  it("has a tile with why and Start, which starts it", async () => {
    seams().__AIJ_PLACES__ = { places: [place({ keep_alive: true }), place({ id: "other", label: "Claude · b-off", instance: "b-off", profile: "b-off" })] };
    render(<HomeApps items={[]} />);
    await screen.findAllByTestId("home-app-closed");
    // 0.3.4 (D-64): every remembered app that's closed has a tile, the
    // kept-alive one first.
    const [tile, other] = screen.getAllByTestId("home-app-closed");
    expect(tile!.textContent).toContain("Closed · keep alive starts it");
    expect(other!.textContent).toContain("b-off");
    // D-118's mock: under "Not running", a closed one says only when it was
    // seen, on one line ("seen 2 d ago"); "Closed · last open …" in its tooltip.
    expect(within(other!).getByTestId("home-app-line").textContent).toMatch(/^seen /);
    expect(other!.querySelector("[title*='Closed · last open']")).not.toBeNull();
    expect(within(other!).getByRole("button", { name: "Start Claude app · b-off" })).toBeTruthy();
    fireEvent.click(within(tile!).getByRole("button", { name: "Start Claude app · b-lab" }));
    await waitFor(() => expect(seams().__AIJ_PLACES__!.places[0]!.app_pid).not.toBeNull());
    // Running now, with nothing open in it yet: its tile stays, with Open.
    await waitFor(() => expect(screen.getAllByTestId("home-app-closed")).toHaveLength(1));
    const kept = screen.getByTestId("home-app-kept");
    expect(kept.textContent).toContain("Running · no sessions · kept alive");
    expect(within(kept).getByRole("button", { name: "Go to Claude app · b-lab" })).toBeTruthy();
  });
});

describe("Home: an open App kept alive (D-118's Your apps rows)", () => {
  it("says kept alive after its line, in the line's words, and only on that App", async () => {
    seams().__AIJ_PLACES__ = knownPlacesPreview(NOW);
    const items = itemsOf({ sessions: [], conversations: placesConversations(NOW), projects: [], seen: {}, snoozed: () => false, pins: new Set(), needOf: new Map() });
    render(<HomeApps items={items} />);
    const marks = await screen.findAllByTestId("home-app-kept-mark");
    expect(marks).toHaveLength(1);
    expect(marks[0]!.textContent).toBe("kept alive");
    expect(marks[0]!.title).toBe("Kept alive: AI Juggler starts it again if it stops");
    const row = marks[0]!.closest<HTMLElement>("[data-testid='home-app-tile']")!;
    expect(row.dataset.place).toBe(desktopAppKey("claude-app", "Claude", "Work"));
    expect(row.textContent).toContain("2 sessions · 1 working");
    // The one not kept alive says only what's open.
    const personal = screen.getAllByTestId("home-app-tile").find((one) => one.dataset.place === desktopAppKey("claude-app", "Claude", "Personal"))!;
    expect(within(personal).queryByTestId("home-app-kept-mark")).toBeNull();
  });
});

describe("0.3.8: a profile that lost its window", () => {
  it("says so, Open asks to restart it, and only Restart restarts it", async () => {
    seams().__AIJ_PLACES__ = { places: [place({ app_pid: 10, lost: true })] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const row = await screen.findByTestId("desktop-place-claude-app-b-lab");
    expect(row.textContent).toContain("Running, but its window is gone after the system reset the display. Open offers a restart.");
    fireEvent.click(within(row).getByTestId("desktop-place-open"));
    await waitFor(() => expect(toastEntries()[0]?.options.testId).toBe("go-to-lost"));
    const asked = toastEntries()[0]!.options;
    expect(asked.message).toBe("Claude · b-lab lost its window when the system restarted the display. Restart it?");
    expect(asked.tone).toBe("warning");
    expect(asked.detail).toBe("Restarting stops anything still working in it.");
    // Asking restarts nothing.
    expect(seams().__AIJ_PLACES__!.places[0]!.app_pid).toBe(10);
    expect(asked.action?.label).toBe("Restart");
    asked.action!.run();
    await waitFor(() => expect(toastEntries()[0]?.options.message).toBe("Restarting Claude · b-lab"));
    expect(seams().__AIJ_PLACES__!.places[0]!.lost).toBe(false);
    expect(seams().__AIJ_PLACES__!.places[0]!.app_pid).not.toBe(10);
    await waitFor(() => expect(screen.getByTestId("desktop-place-claude-app-b-lab").textContent).toContain("Running"));
  });
});

describe("an ended session's app", () => {
  it("is the place it was last open in, by its tool and id", async () => {
    seams().__AIJ_PLACES__ = { places: [place({})], sessions: { "claude-code/s-1": "app:claude-app:/Users/you/Profiles/b-lab" } };
    expect((await placesFind("claude-code", "s-1"))?.label).toBe("Claude · b-lab");
    expect(await placesFind("claude-code", "s-2")).toBeNull();
  });
});

describe("D-84 Settings › Desktop apps: found on this computer", () => {
  it("an app seen running but never added is only offered: Add or Not now", async () => {
    seams().__AIJ_PLACES__ = {
      places: [],
      offers: [
        { id: "app:claude-app:/Users/you/ClaudeProfiles/aij-test", label: "Claude app · aij-test" },
        { id: "app:codex-app:", label: "Codex app" },
      ],
    };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const offers = await screen.findAllByTestId("desktop-offer");
    expect(offers.map((row) => row.textContent)).toEqual(["Claude app · aij-testAddNot now", "Codex appAddNot now"]);
    // Not in Your apps until added.
    expect(screen.getByTestId("desktop-places-empty")).toBeTruthy();
    fireEvent.click(within(offers[1]!).getByTestId("desktop-offer-not-now"));
    await waitFor(() => expect(screen.getAllByTestId("desktop-offer")).toHaveLength(1));
    fireEvent.click(screen.getByTestId("desktop-offer-add"));
    await waitFor(() => expect(screen.queryByTestId("desktop-offer")).toBeNull());
  });
});

// The go sitting's rerun (2026-11-07): Forget took the row out, Find
// profiles put it back under Found a moment later, the rows moved under
// the pointer, and the next click opened another App's page.
describe("Settings › Desktop apps: Forget keeps the rows still", () => {
  it("holds a forgotten app in its own place, offers it there, and lets it go once the pointer leaves", async () => {
    const a = place({ id: "app:claude-app:/p/a", instance: "a", profile: "a", label: "Claude · a" });
    const b = place({ id: "app:claude-app:/p/b", instance: "b", profile: "b", label: "Claude · b" });
    const c = place({ id: "app:claude-app:/p/c", instance: "c", profile: "c", label: "Claude · c" });
    seams().__AIJ_PLACES__ = { places: [a, b, c], offers: [] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const order = () => screen.getAllByTestId(/^desktop-place-(claude-app-|forgotten)/).map((row) => row.dataset.testid);
    await waitFor(() => expect(order()).toEqual(["desktop-place-claude-app-a", "desktop-place-claude-app-b", "desktop-place-claude-app-c"]));
    const rowB = screen.getByTestId("desktop-place-claude-app-b");
    fireEvent.click(within(rowB).getByTestId("desktop-place-more"));
    fireEvent.click(screen.getByTestId("desktop-place-forget"));
    await waitFor(() => expect(order()).toEqual(["desktop-place-claude-app-a", "desktop-place-forgotten", "desktop-place-claude-app-c"]));
    // Seen running again: offered in its own row, not under Found.
    seams().__AIJ_PLACES__!.offers = [{ id: b.id, label: "Claude · b" }];
    window.dispatchEvent(new CustomEvent(PLACES_CHANGED));
    await waitFor(() => expect(screen.getByTestId("desktop-place-add-again")).toBeTruthy());
    expect(screen.queryByTestId("desktop-offer")).toBeNull();
    expect(order()).toEqual(["desktop-place-claude-app-a", "desktop-place-forgotten", "desktop-place-claude-app-c"]);
    // The pointer leaves: it settles, and the offer is under Found.
    fireEvent.mouseLeave(screen.getByTestId("desktop-place-forgotten").closest("div.contents")!);
    await waitFor(() => expect(order()).toEqual(["desktop-place-claude-app-a", "desktop-place-claude-app-c"]));
    expect(screen.getByTestId("desktop-offer")).toBeTruthy();
  });
});

// The rerun: Forget wasn't offered on a running app's row at all.
describe("Settings › Desktop apps: Forget on a running app", () => {
  it("is in its ⋯, greyed, and says why", async () => {
    seams().__AIJ_PLACES__ = { places: [place({ app_pid: 10 })], offers: [] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    fireEvent.click(await screen.findByTestId("desktop-place-more"));
    expect(screen.getByTestId("desktop-place-forget").hasAttribute("disabled")).toBe(true);
    expect(screen.getByTestId("desktop-place-forget-why").textContent).toMatch(/Quit it first/);
    // Restart… as on its page (one menu per object).
    expect(screen.getByTestId("desktop-place-restart").textContent).toContain("Restart…");
  });
});

// F19 (0.5.1 PL1 D3): Settings › Desktop apps had no add entry: with
// nothing offered, a removed App could only come back by the file chooser.
describe("F19 Settings › Desktop apps: an add entry, always", () => {
  it("with nothing offered, Add apps has Find my apps…, which opens Find my apps", async () => {
    seams().__AIJ_PLACES__ = { places: [], offers: [] };
    const { FIND_APPS } = await import("../../lib/found-tools");
    let opened = 0;
    const count = () => (opened += 1);
    window.addEventListener(FIND_APPS, count);
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const row = await screen.findByTestId("desktop-find-apps");
    expect(row.closest("section")?.textContent).toContain("Add apps");
    fireEvent.click(within(row).getByRole("button", { name: "Find my apps…" }));
    expect(opened).toBe(1);
    window.removeEventListener(FIND_APPS, count);
  });

  it("with offers, each has Add, and Find my apps… is at their foot", async () => {
    seams().__AIJ_PLACES__ = { places: [], offers: [{ id: "app:claude-app:/Users/you/ClaudeProfiles/work", label: "Claude app · work" }] };
    render(
      <ConversationsProvider>
        <DesktopAppsPane />
      </ConversationsProvider>,
    );
    const offer = await screen.findByTestId("desktop-offer");
    const section = offer.closest("section")!;
    expect(section.textContent).toContain("Found on this computer");
    expect(within(section).getByTestId("desktop-find-apps")).toBeTruthy();
  });
});
