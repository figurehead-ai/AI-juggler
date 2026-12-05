/**
 * AJ-E3404 vitest — where the input would be, for a session AI Juggler
 * can't send to: one line on why (the app's own line from its adapter's
 * data, never a branch per app), Go to (the page's own, anything typed
 * copied first) and Continue here… (the page's own Switch account…, CLI
 * Apps first), each shown only when it can be used (D-127); a route the
 * caps name, whatever it is, gets the composer instead.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as reply from "../../lib/ipc/reply";
import * as places from "../../lib/places";
import * as subscriptions from "../../lib/subscriptions";
import * as handover from "../../lib/handover-focus";
import { cliAppsFirst } from "../../lib/room-targets";
import type { KnownPlaceInfo } from "../../types/generated/KnownPlaceInfo";
import type { PlaceInfo } from "../../types/generated/PlaceInfo";
import type { SubscriptionInfo } from "../../lib/subscriptions";
import { NO_ROUTE, type ReplyCapsInfo } from "../../lib/ipc/reply";
import * as conversations from "../../lib/ipc/conversations";
import { resetConversationStore } from "../../lib/conversation-store";
import { blockOf } from "../../preview/conversation-feed";
import { LastMessages } from "./LastMessages";
import { ReplyArea } from "./ReplyArea";
import { hasCliApp } from "./ReplyHeld";
import { heldOf } from "./reply-held";
import type { SessionModel } from "./model";

afterEach(() => {
  cleanup();
  resetConversationStore();
  vi.restoreAllMocks();
});

const CLAUDE_LINE = "The Claude app has no way for another app to answer its sessions, so open the session and answer it there.";

const model = (over: Partial<SessionModel> = {}): SessionModel => ({
  tool: "claude-code",
  profileId: "work",
  profileLabel: "Work",
  conversationId: "c1",
  sessionId: null,
  switchSource: "conversation:work:c1",
  live: true,
  state: { words: "Idle", tone: "neutral", asks: false, working: false, since: 0 },
  places: [{ app: "Claude", shown: "Claude app", app_id: "claude-app", profile: "Work", instance: "Work", pid: 42, kind: "desktop", app_pid: 41, label: "Claude app · Work" }],
  viewedMs: null,
  cwd: "/w/app",
  model: null,
  ...over,
});

const terminalPlace: PlaceInfo = { app: "Terminal", shown: "Terminal", app_id: null, profile: null, instance: null, pid: 7, kind: "terminal", app_pid: 6, label: "Terminal" };

const place = (line: string | null): KnownPlaceInfo => ({
  id: "claude-app:Work",
  app_id: "claude-app",
  app: "Claude",
  instance: "Work",
  profile: "Work",
  label: "Claude app · Work",
  app_pid: 41,
  lost: false,
  keep_alive: false,
  paused: null,
  account_id: "work",
  seen_ms: 0,
  cannot_start: null,
  recent: [],
  found: false,
  reach: { seen: "installed", open_here: [], routes: [], track_only: line ? [{ part: "reply", why: line }] : [] },
});

const account = (apps: string[] | undefined): SubscriptionInfo => ({
  key: "k",
  display_name: "Personal",
  tool: "claude-code",
  state: "signed_in",
  email: null,
  organisation: null,
  reason: null,
  profiles: [{ id: "work", label: "Work", folder: "/f/work", plan: null, renewal_date: null, fee_usd: null }],
  plan: null,
  renewal_date: null,
  fee_usd: null,
  differs: [],
  choices: [],
  ...(apps ? { apps } : {}),
});

function seed({ apps = ["cli:lab"], reach = CLAUDE_LINE }: { apps?: string[]; reach?: string | null } = {}) {
  vi.spyOn(places, "useKnownPlaces").mockReturnValue([place(reach)]);
  vi.spyOn(subscriptions, "useSubscriptions").mockReturnValue([account(apps)]);
}

describe("AJ-E3404 why it can't be answered here", () => {
  it("says the desktop app's own line from its adapter's data, else a plain one", () => {
    expect(heldOf(model(), "Claude app", place(CLAUDE_LINE))).toMatchObject({ kind: "desktop", why: CLAUDE_LINE });
    // J32: Go to it's hint is in its tips (the gallery's place picks in the
    // sidebar), never a line of its own above the choice.
    expect(heldOf(model(), "Claude app", place(CLAUDE_LINE)).tips[1]).toMatch(/^For example: Go to it copies what you typed and brings Claude app forward/);
    // An app whose data declares a reply route has no such line: no
    // promise, no per-app branch.
    expect(heldOf(model(), "Hermes Desktop", place(null)).why).toBe("AI Juggler can't send to Hermes Desktop yet, so answer it there.");
    // An ended one the app keeps is still the app's (it can open it again).
    expect(heldOf(model({ live: false }), "Claude app", place(CLAUDE_LINE)).kind).toBe("desktop");
  });

  it("reads a Claude app window's session as the app's, as its header does (the place has no kind)", () => {
    // The gallery's "Fix the flaky checkout test": "Running in the Claude
    // app", Window "Claude · Work"; its place names the tool's own app
    // with no `kind`, and nothing else says desktop.
    const window = model({ places: [{ ...model().places[0]!, kind: null }], desktop: false, startedIn: null, owner: null });
    expect(heldOf(window, "Claude app", place(CLAUDE_LINE))).toMatchObject({ kind: "desktop", why: CLAUDE_LINE });
    // A terminal it runs in is never the app's.
    expect(heldOf({ ...window, places: [terminalPlace] }, "Claude Code", undefined).kind).toBe("terminal");
  });

  it("tells another terminal and an ended session apart", () => {
    const outside = model({ places: [terminalPlace], owner: null });
    expect(heldOf(outside, "Claude Code", undefined)).toMatchObject({ kind: "terminal", why: "It runs in a terminal AI Juggler didn't start, so answer it there." });
    expect(heldOf({ ...outside, sessionId: "s1" }, "Claude Code", undefined).why).toBe("Its terminal doesn't take a reply from here, so answer it there.");
    expect(heldOf({ ...outside, live: false, places: [] }, "Claude Code", undefined)).toMatchObject({ kind: "ended", why: "It ended outside AI Juggler, so nothing here can send to it." });
    expect(heldOf({ ...outside, live: false, places: [], sessionId: "s1" }, "Claude Code", undefined).why).toBe("It ended, and its tool can't go on with it from here.");
    // Each says its consequence, an example and the way on (PAT-SER).
    for (const held of [heldOf(model(), "Claude app", undefined), heldOf(outside, "Claude Code", undefined)]) expect(held.tips).toHaveLength(3);
  });

  it("counts a CLI App to continue in, never the one it is in", () => {
    expect(hasCliApp(null, null)).toBe(false);
    expect(hasCliApp([account(["app:claude-app:Work"])], null)).toBe(false);
    expect(hasCliApp([account(["cli:work"])], "cli:work")).toBe(false);
    expect(hasCliApp([account(["cli:work", "cli:lab"])], "cli:work")).toBe(true);
    // The preview lists no Apps: each profile's folder counts.
    expect(hasCliApp([account(undefined)], null)).toBe(true);
  });

  it("orders the CLI Apps first for Continue here…, each side by room", () => {
    const rows = [{ id: 1, place_id: "claude-app:Work" }, { id: 2, place_id: null }, { id: 3, place_id: "codex-app" }, { id: 4 }];
    expect(cliAppsFirst(rows).map((row) => row.id)).toEqual([2, 4, 1, 3]);
  });
});

describe("AJ-E3404 the reply area's choice", () => {
  it("shows why, Go to and Continue here… in the composer's spot for a Claude app session", async () => {
    seed();
    const goTo = vi.fn();
    const ask = vi.spyOn(handover, "focusHandover").mockReturnValue(true);
    render(<ReplyArea sessionId={null} model={model()} onGoTo={goTo} speaker="Claude" stateKey="a" />);
    expect(screen.getByTestId("reply-area").dataset.route).toBe("none");
    expect(screen.getByTestId("reply-held").dataset.held).toBe("desktop");
    expect(screen.getByTestId("reply-held-why").textContent).toBe(CLAUDE_LINE);
    fireEvent.click(screen.getByTestId("reply-held-go-to"));
    expect(goTo).toHaveBeenCalledTimes(1);
    // The page's own Switch account…, by its switch key, CLI Apps first.
    fireEvent.click(screen.getByTestId("reply-held-continue"));
    expect(ask).toHaveBeenCalledWith("conversation:work:c1", { cliFirst: true });
    expect(screen.getByTestId("reply-held-explain")).toBeTruthy();
    // No box: nothing here sends.
    expect(screen.queryByTestId("composer-input")).toBeNull();
  });

  it("hides what can't be used (D-127)", () => {
    seed({ apps: ["app:claude-app:Work"] });
    vi.spyOn(places, "useKnownPlaces").mockReturnValue([]);
    // Not running and no App known for it: no Go to; no CLI App: no Continue here.
    render(<ReplyArea sessionId={null} model={model({ live: false, places: [], startedIn: null, desktop: false, owner: null })} onGoTo={vi.fn()} speaker="Claude" stateKey="a" />);
    expect(screen.queryByTestId("reply-held-go-to")).toBeNull();
    expect(screen.queryByTestId("reply-held-continue")).toBeNull();
    expect(screen.getByTestId("reply-held-why").textContent).toBe("It ended outside AI Juggler, so nothing here can send to it.");
  });

  it("gives the composer for any route the caps name, with no per-app branch", async () => {
    seed();
    const routed: ReplyCapsInfo = { ...NO_ROUTE, route: "desktop_app", voice: "Sends as your message" };
    vi.spyOn(reply, "replyCaps").mockResolvedValue(routed);
    render(<ReplyArea sessionId="s1" model={model({ sessionId: "s1", switchSource: "s1" })} onGoTo={vi.fn()} speaker="Claude" stateKey="a" />);
    await waitFor(() => expect(screen.getByTestId("reply-area").dataset.route).toBe("desktop_app"));
    expect(screen.getByTestId("composer-input")).toBeTruthy();
    expect(screen.queryByTestId("reply-held")).toBeNull();
  });

  it("copies what was typed when its route went away, on Go to", async () => {
    seed();
    const write = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", { value: { writeText: write }, configurable: true });
    let caps: ReplyCapsInfo = { ...NO_ROUTE, route: "terminal", voice: "Typed into its terminal as your message" };
    vi.spyOn(reply, "replyCaps").mockImplementation(async () => caps);
    const goTo = vi.fn();
    const own = model({ sessionId: "s1", switchSource: "s1", places: [terminalPlace], owner: null });
    const { rerender } = render(<ReplyArea sessionId="s1" model={own} onGoTo={goTo} speaker="Claude" stateKey="a" />);
    const box = await screen.findByTestId<HTMLTextAreaElement>("composer-input");
    fireEvent.change(box, { target: { value: "ship it" } });
    caps = NO_ROUTE;
    rerender(<ReplyArea sessionId="s1" model={own} onGoTo={goTo} speaker="Claude" stateKey="b" />);
    await screen.findByTestId("reply-held");
    expect(screen.getByTestId("reply-held-copied").textContent).toBe("Go to it copies what you typed, to paste there.");
    await act(async () => {
      fireEvent.click(screen.getByTestId("reply-held-go-to"));
    });
    expect(write).toHaveBeenCalledWith("ship it");
    expect(goTo).toHaveBeenCalledTimes(1);
    expect(screen.getByTestId("reply-held-copied").textContent).toBe("What you typed is copied: paste it there with ⌘V.");
    // The route back: the words are still in the box.
    caps = { ...NO_ROUTE, route: "terminal", voice: "Typed into its terminal as your message" };
    rerender(<ReplyArea sessionId="s1" model={own} onGoTo={goTo} speaker="Claude" stateKey="c" />);
    expect((await screen.findByTestId<HTMLTextAreaElement>("composer-input")).value).toBe("ship it");
  });
});

describe("AJ-E3404 one place says where to answer it", () => {
  const asking = model({ places: [{ ...model().places[0]!, kind: null }], state: { words: "Asks you", tone: "warning", asks: true, working: false, since: 0 } });
  const question = { id: "7:1", revision: 1, offset: 1, open: false, speaker: "assistant", blocks: [blockOf({ kind: "text", text: "Rebase first?" })], blocks_hidden: 0, at_ms: 1, model: null, redacted: 0 };
  function follow() {
    vi.spyOn(conversations, "conversationsFollow").mockResolvedValue({ state: "shown", subscription: 1, generation: 1, revision: 1, layout: "stretches", turns: [question], earlier: null, status: null, skipped: 0 });
    vi.spyOn(conversations, "conversationsUnfollow").mockResolvedValue(undefined);
  }

  it("while its question card shows, the choice keeps only Continue here…", async () => {
    seed();
    follow();
    const ask = vi.spyOn(handover, "focusHandover").mockReturnValue(true);
    render(<LastMessages model={asking} visible onGoTo={vi.fn()} />);
    expect((await screen.findByTestId("last-messages-answer")).textContent).toContain("Answer it in the Claude app");
    expect(screen.getAllByTestId("last-messages-go-to")).toHaveLength(1);
    const held = screen.getByTestId("reply-held");
    expect(held.dataset.folded).toBe("true");
    expect(held.dataset.held).toBe("desktop");
    // No second why, Go to or explanation under the card.
    expect(screen.queryByTestId("reply-held-why")).toBeNull();
    expect(screen.queryByTestId("reply-held-go-to")).toBeNull();
    expect(screen.queryByTestId("reply-held-explain")).toBeNull();
    fireEvent.click(screen.getByTestId("reply-held-continue"));
    expect(ask).toHaveBeenCalledWith("conversation:work:c1", { cliFirst: true });
  });

  it("with no CLI App to continue in, nothing under the card at all", async () => {
    seed({ apps: ["app:claude-app:Work"] });
    follow();
    render(<LastMessages model={asking} visible onGoTo={vi.fn()} />);
    await screen.findByTestId("last-messages-answer");
    expect(screen.queryByTestId("reply-held")).toBeNull();
    expect(screen.getByTestId("reply-area").className).toContain("empty:hidden");
    expect(screen.getByTestId("reply-area").childElementCount).toBe(0);
  });

  it("keeps the whole choice when it isn't asking, or something typed needs Go to's copy", async () => {
    seed();
    follow();
    const idle = model({ places: asking.places });
    render(<LastMessages model={idle} visible onGoTo={vi.fn()} />);
    expect((await screen.findByTestId("reply-held-why")).textContent).toBe(CLAUDE_LINE);
    // J32: the header's words for the same action, and no hint line above.
    expect(screen.getByTestId("reply-held-go-to").textContent).toBe("Go to it");
    expect(screen.queryByTestId("last-messages-answer")).toBeNull();
    cleanup();
    // Typed while it had a route, then the route went away: Go to's copy stays.
    let caps: ReplyCapsInfo = { ...NO_ROUTE, route: "terminal", voice: "Typed into its terminal as your message" };
    vi.spyOn(reply, "replyCaps").mockImplementation(async () => caps);
    const own = { ...asking, sessionId: "s1", switchSource: "s1" };
    const { rerender } = render(<ReplyArea sessionId="s1" model={own} onGoTo={vi.fn()} answeredAbove speaker="Claude" stateKey="a" />);
    fireEvent.change(await screen.findByTestId("composer-input"), { target: { value: "ship it" } });
    caps = NO_ROUTE;
    rerender(<ReplyArea sessionId="s1" model={own} onGoTo={vi.fn()} answeredAbove speaker="Claude" stateKey="b" />);
    expect((await screen.findByTestId("reply-held")).dataset.folded).toBeUndefined();
    expect(screen.getByTestId("reply-held-go-to")).toBeTruthy();
    expect(screen.getByTestId("reply-held-copied").textContent).toBe("Go to it copies what you typed, to paste there.");
  });
});
