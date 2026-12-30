/**
 * AJ-E3404 vitest — where the input would be, for a session AI Juggler
 * can't send to: one line on why (the app's own line from its adapter's
 * data, never a branch per app) and Go to it (the page's own, anything
 * typed copied first), shown only when it can be used (D-127), and never
 * a way to switch account (the page has its own); a route the caps name,
 * whatever it is, gets the composer instead.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as reply from "../../lib/ipc/reply";
import * as places from "../../lib/places";
import type { KnownPlaceInfo } from "../../types/generated/KnownPlaceInfo";
import type { PlaceInfo } from "../../types/generated/PlaceInfo";
import { NO_ROUTE, type ReplyCapsInfo } from "../../lib/ipc/reply";
import * as conversations from "../../lib/ipc/conversations";
import { resetConversationStore } from "../../lib/conversation-store";
import { blockOf } from "../../preview/conversation-feed";
import { LastMessages } from "./LastMessages";
import { ReplyArea } from "./ReplyArea";
import { heldOf } from "./reply-held";
import { fromInstance, type SessionModel } from "./model";
import { instance } from "../../test/fixtures";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";

const RESUME_LINE = "It ended. Resume carries on this conversation.";
const SWITCH_LINE = "It ended. Switch account… can carry it on in another app.";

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

function seed() {
  vi.spyOn(places, "useKnownPlaces").mockReturnValue([place(CLAUDE_LINE)]);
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

  it("tells a terminal and an ended session apart", () => {
    const outside = model({ places: [terminalPlace], owner: null });
    expect(heldOf(outside, "Claude Code", undefined)).toMatchObject({ kind: "terminal", why: "Its terminal doesn't take a reply from here, so answer it there." });
    expect(heldOf({ ...outside, sessionId: "s1" }, "Claude Code", undefined).why).toBe("Its terminal doesn't take a reply from here, so answer it there.");
    expect(heldOf({ ...outside, live: false, places: [] }, "Claude Code", undefined)).toMatchObject({ kind: "ended", why: SWITCH_LINE });
    expect(heldOf({ ...outside, live: false, places: [], sessionId: "s1" }, "Claude Code", undefined).why).toBe(SWITCH_LINE);
    expect(heldOf({ ...outside, live: false, places: [], sessionId: "s1", resume: true }, "Claude Code", undefined)).toMatchObject({ kind: "ended", why: RESUME_LINE });
    // Each says its consequence, an example and the way on (PAT-SER): in
    // another App, that's the page's own Switch account….
    for (const held of [heldOf(model(), "Claude app", undefined), heldOf(outside, "Claude Code", undefined), heldOf({ ...outside, live: false, places: [] }, "Claude Code", undefined), heldOf({ ...outside, live: false, places: [], resume: true }, "Claude Code", undefined)]) {
      expect(held.tips).toHaveLength(3);
      expect(held.tips[2]).toBe("To go on in another App instead, use Switch account… on this page. In a CLI App, AI Juggler can send your messages.");
      expect(held.tips.join(" ")).not.toContain("Continue here");
    }
  });
});

describe("AJ-E3404 the reply area's choice", () => {
  it("shows why and Go to it in the composer's spot for a session in the Claude app, and no way to switch account", async () => {
    seed();
    const goTo = vi.fn();
    render(<ReplyArea sessionId={null} model={model()} onGoTo={goTo} speaker="Claude" stateKey="a" />);
    expect(screen.getByTestId("reply-area").dataset.route).toBe("none");
    expect(screen.getByTestId("reply-held").dataset.held).toBe("desktop");
    expect(screen.getByTestId("reply-held-why").textContent).toBe(CLAUDE_LINE);
    fireEvent.click(screen.getByTestId("reply-held-go-to"));
    expect(goTo).toHaveBeenCalledTimes(1);
    expect(screen.getByTestId("reply-held-explain")).toBeTruthy();
    // "Continue here…" read as a way to answer and switched accounts.
    expect(screen.queryByRole("button", { name: /Continue here|Switch account/ })).toBeNull();
    // No box: nothing here sends.
    expect(screen.queryByTestId("composer-input")).toBeNull();
  });

  it("hides what can't be used (D-127)", () => {
    vi.spyOn(places, "useKnownPlaces").mockReturnValue([]);
    // Not running and no App known for it: no Go to.
    render(<ReplyArea sessionId={null} model={model({ live: false, places: [], startedIn: null, desktop: false, owner: null })} onGoTo={vi.fn()} speaker="Claude" stateKey="a" />);
    expect(screen.queryByTestId("reply-held-go-to")).toBeNull();
    expect(screen.getByTestId("reply-held-why").textContent).toBe(SWITCH_LINE);
  });

  it("says Resume carries it on only where its page offers Resume, else Switch account…", () => {
    vi.spyOn(places, "useKnownPlaces").mockReturnValue([]);
    const ended = (over: Partial<InstanceInfo>) => fromInstance(instance({ status: "finished", provider: "claude-code", conversation_id: "c-1", kind: "terminal", ...over }));
    const said = (m: SessionModel) => {
      const view = render(<ReplyArea sessionId={null} model={m} speaker="Claude" stateKey="a" />);
      const why = screen.getByTestId("reply-held-why").textContent;
      view.unmount();
      return why;
    };
    // Its tool resumes it, and it has a conversation: Resume is offered.
    expect(said(ended({}))).toBe(RESUME_LINE);
    // No conversation yet, its tool refuses it, or its tool can't resume: no Resume.
    expect(said(ended({ conversation_id: null }))).toBe(SWITCH_LINE);
    expect(said(ended({ resume_refusal: { why: "Its tool won't open this copy by its id", find: null, moving: false } }))).toBe(SWITCH_LINE);
    expect(said({ ...ended({}), resume: false })).toBe(SWITCH_LINE);
    // A conversation's page has no Resume.
    expect(said(model({ live: false, places: [], startedIn: null, desktop: false, owner: null, sessionId: null }))).toBe(SWITCH_LINE);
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

  it("while its question card shows, nothing shows under it", async () => {
    seed();
    follow();
    render(<LastMessages model={asking} visible onGoTo={vi.fn()} />);
    expect((await screen.findByTestId("last-messages-answer")).textContent).toContain("Answer it in the Claude app");
    expect(screen.getAllByTestId("last-messages-go-to")).toHaveLength(1);
    // No second why, Go to or explanation, and no way to switch account.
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
    await screen.findByTestId("reply-held");
    expect(screen.getByTestId("reply-held-go-to")).toBeTruthy();
    expect(screen.getByTestId("reply-held-copied").textContent).toBe("Go to it copies what you typed, to paste there.");
  });
});
