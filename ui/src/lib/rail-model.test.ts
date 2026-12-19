/**
 * AJ-E2104, AJ-E2107 — the rail's model, rule by rule: one state
 * vocabulary, "probably" for what's worked out, Done clears once seen,
 * places in a stable order, quiet places fold, rows hold still under the
 * pointer, the View is read guarded, and search and ⌘K take its words.
 */
import { describe, expect, it } from "vitest";
import { conversationItem, endedToday, goToWhere, itemsOf, needsYou, needWord, openNow, sessionItem, placeWords, stateWord } from "./rail-items";
import { buildLines, foldSections } from "./rail-lines";
import { runningNow } from "./home-counts";
import { foldGroup, frozenOrder, groupItems, isQuiet, quietWords } from "./rail-places";
import { DEFAULT_VIEW, isDefaultView, matches, paletteMatches, parseQuery, parseView } from "./rail-view";
import { parseSeen } from "./seen";
import { contrast, deltaE, hexOklch, luminance } from "./oklch";
import styles from "../styles.css?raw";

import { MARK_COLOURS, STATUS_HUE_GAPS, STATUS_MIN_DELTA_E, markInk } from "./marks";
import type { ConversationInfo, PlaceInfo } from "./ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { served } from "../test/fixtures";

const NOW = new Date(2026, 9, 24, 15, 0, 0).getTime();
const none = () => null;

function place(app: string, profile: string, pid = 10): PlaceInfo {
  // Terminal is where a CLI session's window is; the Claude app runs its own.
  const terminal = app === "Terminal";
  return { app, shown: app === "Claude" ? "Claude app" : app, app_id: app.toLowerCase(), profile, instance: terminal ? null : profile, pid, kind: terminal ? "terminal" : "desktop", app_pid: pid + 1, label: `${app} · ${profile}` };
}

function talk(id: string, over: Partial<ConversationInfo> = {}): ConversationInfo {
  return served({
    id, tool: "claude-code", account_id: "a1", account_label: "Work Max", project_id: null, cwd: "/w/app", title: `Talk ${id}`, git_branch: "main",
    started_ms: NOW - 3_600_000, last_activity_ms: NOW - 60_000, tokens: null, live: true, session_id: null, places: [place("Claude", "Work")],
    pid: 10, state: "idle", probably: false, viewed_ms: null, background: false, inactive: false, subtask_count: null, ...over,
  });
}

function own(id: string, over: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id, launch_recipe_id: "p", adopted: false, provider: "claude-code", account_id: "a1", account_label: "Work Max", model: null, launch_model: null,
    running_model: null, model_source: "launch", status: "running", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
    subtask_count: null, git_branch: "main", git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: NOW - 60_000,
    last_activity_ms: NOW - 30_000, machine_id: "this-mac", cwd: "/w/app", kind: "terminal", isolation_label: null, project_id: null, conversation_id: null, ...over,
  }) as InstanceInfo;
}

describe("one state vocabulary (AJ-E2104 Req.3, AJ-E2107)", () => {
  it("a payload without viewed_ms reads as never viewed, not NaN", () => {
    // The 0.2.0 re-render: an older reader's rows said "viewed NaN d ago".
    const { viewed_ms: _drop, ...older } = talk("old", { state: "working" });
    expect(conversationItem(older as ConversationInfo, none, null).viewedMs).toBeNull();
  });

  it("every app's status maps onto Asks you, Working, Idle, Done (review it), Ended", () => {
    expect(conversationItem(talk("a", { state: "asks_you" }), none, null).state).toBe("asks_you");
    expect(conversationItem(talk("w", { state: "working" }), none, null).state).toBe("working");
    expect(conversationItem(talk("i", { state: "idle" }), none, null).state).toBe("idle");
    expect(conversationItem(talk("d", { state: "done_review" }), none, null).state).toBe("done_review");
    expect(conversationItem(talk("e", { live: false, places: [] }), none, null).state).toBe("ended");
    // A tool that doesn't say: Idle, never a guess at Working.
    expect(conversationItem(talk("n", { state: null }), none, null).state).toBe("idle");
    expect(sessionItem(own("s"), none, false).state).toBe("working");
    expect(sessionItem(own("q", { status: "waiting_user" }), none, false)).toMatchObject({ state: "asks_you", need: "asks" });
    expect(sessionItem(own("l", { status: "quota_blocked", needs_attention: "quota_blocked" }), none, false).need).toBe("limit");
    expect(sessionItem(own("f", { status: "failed" }), none, false)).toMatchObject({ state: "ended", need: "failed" });
    // AJ-E2310 (the runtime lab 3): a turn AI Juggler's stop cut off waits
    // for Resume; nothing asks, so it never reads "Asks you".
    const cut = sessionItem(own("c", { status: "waiting_user", needs_attention: "waiting_user", attention: { rule: "turn_cut_off", inputs: [], since_ms: 0 } }), none, false);
    expect(cut).toMatchObject({ state: "asks_you", need: "cut_off" });
    expect(needWord(cut)).toBe("Cut off: Resume it");
    expect(sessionItem(own("x", { status: "finished" }), none, false).state).toBe("ended");
    // AJ-E2302/E2306: a runtime that says (its protocol or its hooks) is
    // the state, exactly: idle while running, not "working".
    const exact = (state: string) => own("r", { runtime: { kind: "driven", label: null, beta: false, state, asks: [], can_steer: false, fell_back: null, error: null, limits: [], cut_off: null } });
    expect(sessionItem(exact("idle"), none, false)).toMatchObject({ state: "idle", probably: false });
    expect(sessionItem(exact("working"), none, false).state).toBe("working");
    expect(sessionItem(exact("nonsense"), none, false).state).toBe("working");
    // 0.5.2 G73 (RW1 Part T, T4): Home's Running chip counts by the same
    // rule: a stored "running" session whose turn ended (Idle) isn't.
    expect(runningNow([exact("idle"), exact("working"), own("s"), own("q", { status: "waiting_user" }), exact("done_review")])).toBe(2);
  });

  it("a row's state follows the backend's need: one word on Home, in the centre and on the rail (the 0.2 walk, F4)", () => {
    const needOf = new Map([["c:a1/w", "review" as const], ["s:s", "asks" as const]]);
    const items = itemsOf({ sessions: [own("s")], conversations: [talk("w", { state: "working" })], projects: [], seen: {}, needOf });
    expect(items.find((item) => item.key === "c:a1/w")).toMatchObject({ need: "review", state: "done_review" });
    expect(items.find((item) => item.key === "s:s")).toMatchObject({ need: "asks", state: "asks_you" });
    // A failure keeps the state it has.
    const failed = itemsOf({ sessions: [own("f")], conversations: [], projects: [], seen: {}, needOf: new Map([["s:f", "failed" as const]]) });
    expect(failed[0]).toMatchObject({ need: "failed", state: "working" });
  });

  it("anything worked out says probably", () => {
    const tail = conversationItem(talk("t", { state: "asks_you", probably: true }), none, null);
    expect(stateWord(tail.state, tail.probably)).toBe("Probably asks you");
    expect(stateWord("asks_you")).toBe("Asks you");
    expect(sessionItem(own("st", { status: "stuck", needs_attention: "stuck" }), none, false).probably).toBe(true);
  });

  it("Done, review it clears once the user looked: AI Juggler's seen mark, or the app's own view", () => {
    const done = talk("d", { state: "done_review", last_activity_ms: NOW - 60_000 });
    expect(conversationItem(done, none, null)).toMatchObject({ state: "done_review", need: "review" });
    expect(conversationItem(done, none, NOW).state).toBe("idle");
    expect(conversationItem({ ...done, viewed_ms: NOW }, none, null).state).toBe("idle");
    // Something new since: to review again.
    expect(conversationItem({ ...done, last_activity_ms: NOW + 1 }, none, NOW).state).toBe("done_review");
  });

  it("Needs you counts sessions other apps run, asks first, the longest waiting first", () => {
    const items = itemsOf({
      sessions: [own("mine", { status: "waiting_user", last_activity_ms: NOW - 1000 }), own("lim", { status: "quota_blocked" })],
      conversations: [talk("theirs", { state: "asks_you", last_activity_ms: NOW - 5000 }), talk("rev", { state: "done_review" }), talk("calm")],
      projects: [],
      seen: {},
    });
    expect(needsYou(items).map((item) => item.key)).toEqual(["c:a1/theirs", "s:mine", "s:lim", "c:a1/rev"]);
    // D-47 (it was "not in Needs you"): what needs you stays open in its
    // place too; Needs you is a shortcut to it.
    expect(items.filter(openNow).map((item) => item.key)).toEqual(["s:mine", "s:lim", "c:a1/theirs", "c:a1/rev", "c:a1/calm"]);
  });

  it("AI Juggler's own sessions are their CLI App, their window AI Juggler's (D-62); a snoozed one waits in it", () => {
    const item = sessionItem(own("s", { status: "waiting_user" }), none, true);
    expect([item.place.app, item.place.profile, item.place.kind, item.place.host]).toEqual(["Claude Code CLI", "Work Max", "own", "AI Juggler"]);
    expect(placeWords(item.place)).toEqual(["Claude Code CLI", "Work Max"]);
    expect(item.need).toBeNull();
  });

  it("ended today, not before, and archived only when asked", () => {
    const today = conversationItem(talk("e", { live: false, places: [], last_activity_ms: NOW - 3_600_000 }), none, null);
    const old = conversationItem(talk("o", { live: false, places: [], last_activity_ms: NOW - 30 * 3_600_000 }), none, null);
    expect(endedToday(today, NOW)).toBe(true);
    expect(endedToday(old, NOW)).toBe(false);
    const archived = { ...sessionItem(own("x", { status: "finished", last_activity_ms: NOW - 1000 }), none, false), archived: true };
    expect(endedToday(archived, NOW)).toBe(false);
    expect(endedToday(archived, NOW, true)).toBe(true);
  });
});

describe("places (AJ-E2104 Req.1, Req.4, Req.6)", () => {
  const items = () =>
    itemsOf({
      sessions: [own("aj")],
      conversations: [
        talk("t1", { places: [place("Terminal", "Work")], state: "working" }),
        talk("c1", { places: [place("Claude", "Work")] }),
        talk("c2", { places: [place("Claude", "Personal")], state: "working" }),
        talk("both", { places: [place("Claude", "Work"), place("Terminal", "Work", 30)] }),
      ],
      projects: [],
      seen: {},
    });

  it("groups by App in a stable order: the Apps AI Juggler runs sessions in first, then by app and profile (D-62)", () => {
    const groups = groupItems(items(), "place");
    // A CLI App is its tool and folder: AI Juggler's session and the one
    // in Terminal on the same folder are one App; the Claude app's
    // profiles are Apps of their own.
    expect(groups.map((group) => `${group.label}|${group.place?.profile ?? ""}`)).toEqual(["Claude Code CLI|Work Max", "Claude app|Personal", "Claude app|Work"]);
    expect(groups[0]!.items.map((item) => item.key)).toEqual(["s:aj", "c:a1/t1"]);
    const terminal = groups[0]!.items[1]!;
    expect(placeWords(terminal.place)).toEqual(["Claude Code CLI", "Work Max", "in Terminal"]);
    // A row's state changing never moves its place.
    const again = groupItems(items().map((item) => ({ ...item, state: "idle" as const })), "place");
    expect(again.map((group) => group.key)).toEqual(groups.map((group) => group.key));
  });

  it("by account: profiles on one subscription share a group (AJ-E2109)", () => {
    const work = talk("w1", { account_id: "p-work", account_label: "Work" });
    const side = talk("w2", { account_id: "p-side", account_label: "Side" });
    const other = talk("w3", { account_id: "p-own", account_label: "Own" });
    const all = itemsOf({ sessions: [], conversations: [work, side, other], projects: [], seen: {} });
    const sub = { key: "acct-1", label: "Claude Max" };
    const groups = groupItems(all, "account", (id) => (id === "p-work" || id === "p-side" ? sub : null));
    expect(groups.map((group) => [group.label, group.items.length])).toEqual([["Claude Max", 2], ["Own", 1]]);
  });

  it("by pool (AJ-E1702): your pools by name, a session another app runs in no pool, last", () => {
    const all = itemsOf({ sessions: [own("s1"), own("s2")], conversations: [talk("c1")], projects: [], seen: {} });
    const poolOf = (item: { session: InstanceInfo | null }) =>
      item.session === null ? null : item.session.id === "s1" ? { id: "p-team", label: "Team" } : { id: "p-default", label: "app · all sessions" };
    const groups = groupItems(all, "pool", none, poolOf);
    expect(groups.map((group) => [group.label, group.poolId, group.items.length])).toEqual([
      ["app · all sessions", "p-default", 1],
      ["Team", "p-team", 1],
      ["Not in a pool", null, 1],
    ]);
    // A pool's header is the pool, never a place to bring forward.
    expect(groups.every((group) => group.place === null)).toBe(true);
  });

  it("open in two places is one row that says so", () => {
    const both = items().find((item) => item.key === "c:a1/both")!;
    expect(both.alsoIn).toEqual(["Terminal · Work"]);
  });

  it("a quiet place folds to one header; a place shows working rows and the last 3, then +n quiet", () => {
    const quiet = groupItems(items(), "place").find((group) => group.label === "Claude app" && group.place?.profile === "Work")!;
    expect(isQuiet(quiet)).toBe(true);
    expect(quietWords(quiet)).toBe("Work · 2 idle");
    const many = { ...quiet, items: [...Array(6)].map((_, n) => ({ ...quiet.items[0]!, key: `k${n}`, lastMs: NOW - n, state: n === 5 ? ("working" as const) : ("idle" as const) })) };
    const fold = foldGroup(many, false);
    expect(fold.shown.map((item) => item.key)).toEqual(["k5", "k0", "k1", "k2"]);
    expect(fold.quiet).toBe(2);
    expect(foldGroup(many, true).quiet).toBe(0);
  });

  it("a pinned session keeps its place: under its App once ended, leading it, never folded away (AJ-E1502), but never open (ADR-0032)", () => {
    const pin = sessionItem(own("pin", { status: "finished", pinned: true, last_activity_ms: NOW - 9_000_000 }), none, false);
    // ADR-0032 (D-100): pins never mean open.
    expect(openNow(pin)).toBe(false);
    expect(endedToday(pin, NOW)).toBe(false);
    // D-47: a pinned one that asks stays in its place, and Needs you lists it.
    const asks = sessionItem(own("ask", { status: "waiting_user", pinned: true }), none, false);
    expect(openNow(asks)).toBe(true);
    expect(needsYou([asks])).toHaveLength(1);
    const quiet = [...Array(5)].map((_, n) => sessionItem(own(`q${n}`, { status: "stopped", last_activity_ms: NOW - n }), none, false));
    const group = groupItems([...quiet, pin], "place")[0]!;
    expect(isQuiet(group)).toBe(false);
    const fold = foldGroup(group, false);
    expect(fold.shown[0]!.key).toBe("s:pin");
    expect(fold.shown).toHaveLength(4);
    expect(fold.quiet).toBe(2);
  });

  it("rows hold still under the pointer: known ones keep their places, new ones join at the end", () => {
    const next = ["c", "a", "new", "b"].map((key) => ({ key }));
    expect(frozenOrder(next, ["a", "b", "c"], (item) => item.key).map((item) => item.key)).toEqual(["a", "b", "c", "new"]);
  });
});

describe("the View and its words (AJ-E2104 Req.5)", () => {
  it("is read guarded: junk or a wrong shape is the defaults; Pool is kept as picked", () => {
    expect(parseView(null)).toEqual(DEFAULT_VIEW);
    expect(parseView("{not json")).toEqual(DEFAULT_VIEW);
    expect(parseView(JSON.stringify({ group: "lanes" })).group).toBe("place");
    // AJ-E1702: the rail shows places until a pool of yours exists.
    expect(parseView(JSON.stringify({ group: "pool" })).group).toBe("pool");
    expect(parseView(JSON.stringify({ group: "project", show: { ended: true, quiet: "yes" }, only: { app: "Claude", mac: 3 } }))).toEqual({
      group: "project",
      show: { ...DEFAULT_VIEW.show, ended: true },
      only: { app: "Claude" },
    });
    expect(isDefaultView(DEFAULT_VIEW)).toBe(true);
    expect(isDefaultView({ ...DEFAULT_VIEW, only: { app: "Claude" } })).toBe(false);
  });

  it("search takes is: and the Only words, then free text", () => {
    const query = parseQuery("is:ended app:cla Profile:work fix login");
    expect([...query.is]).toEqual(["ended"]);
    expect(query.only).toEqual({ app: "cla", profile: "work" });
    expect(query.text).toBe("fix login");
    const item = conversationItem(talk("x", { title: "Fix the login test", places: [place("Claude", "Work Max")] }), none, null);
    expect(matches(item, {}, query)).toBe(true);
    expect(matches(item, {}, parseQuery("app:terminal"))).toBe(false);
    expect(matches(item, { app: "Terminal" }, parseQuery(""))).toBe(false);
    expect(matches(item, {}, parseQuery("is:asks"))).toBe(false);
  });

  it("⌘K takes the same words: is:ended brings the ended ones in", () => {
    const all = [talk("open"), talk("gone", { live: false, places: [] })];
    expect(paletteMatches([], all, [], parseQuery("")).conversations.map((c) => c.id)).toEqual(["open"]);
    expect(paletteMatches([], all, [], parseQuery("is:ended")).conversations.map((c) => c.id)).toEqual(["open", "gone"]);
  });

  it("rc7 walk: typed words find a session that isn't open (a closed profile's), a background one only when asked", () => {
    const all = [talk("open", { title: "Move live: parent" }), talk("gone", { title: "Move live: child", live: false, places: [] }), talk("bg", { title: "Move live: run", background: true })];
    expect(paletteMatches([], all, [], parseQuery("Move live")).conversations.map((c) => c.id)).toEqual(["open", "gone"]);
    expect(paletteMatches([], all, [], parseQuery("Move live is:background")).conversations.map((c) => c.id)).toEqual(["open", "gone", "bg"]);
  });
});

describe("the seen mark is read guarded (AJ-E2107)", () => {
  it("keeps only key → time", () => {
    expect(parseSeen('{"c:a/1": 5, "c:a/2": "x"}')).toEqual({ "c:a/1": 5 });
    expect(parseSeen("[1,2]")).toEqual({});
    expect(parseSeen("nope")).toEqual({});
  });
});

describe("profile badges (AJ-E2104 Req.2, AJ-E3206)", () => {
  // Every theme's colours, as styles.css defines them.
  const tokens = (names: string) => [...styles.matchAll(new RegExp(`--color-(${names}):\\s*(#[0-9a-fA-F]{6})`, "g"))].map(([, name, hex]) => ({ name: name!, colour: hexOklch(hex!) }));
  const status = tokens("live|success|warning|danger");
  const surfaces = tokens("canvas|surface|surface-2");
  const apart = (a: number, b: number) => Math.min(Math.abs(a - b), 360 - Math.abs(a - b));
  it("letters AA on each, and each 3:1 or more from every surface in both themes", () => {
    expect(surfaces.length).toBeGreaterThanOrEqual(6);
    MARK_COLOURS.forEach((mark, slot) => {
      expect(contrast(luminance(mark), luminance(hexOklch(markInk(slot)))), `slot ${slot} letters`).toBeGreaterThanOrEqual(4.5);
      for (const { name, colour } of surfaces) expect(contrast(luminance(mark), luminance(colour)), `slot ${slot} on ${name}`).toBeGreaterThanOrEqual(3);
    });
  });
  it("each clear of every state: its hue apart from theirs, and measurably apart in both themes", () => {
    expect(status.length).toBe(8);
    MARK_COLOURS.forEach((mark, slot) => {
      for (const { name, colour } of status) {
        expect(deltaE(mark, colour), `slot ${slot} vs ${name}`).toBeGreaterThanOrEqual(STATUS_MIN_DELTA_E);
        expect(apart(mark.h, colour.h), `slot ${slot}'s hue vs ${name}`).toBeGreaterThanOrEqual(STATUS_HUE_GAPS[name as keyof typeof STATUS_HUE_GAPS]);
      }
    });
  });
  it("the first Apps, and the first App and first Account, the most distinct", () => {
    const [first, second, third] = MARK_COLOURS;
    expect(deltaE(first!, second!)).toBeGreaterThanOrEqual(0.2);
    expect(Math.min(deltaE(first!, third!), deltaE(second!, third!))).toBeGreaterThanOrEqual(0.08);
    expect(deltaE(first!, MARK_COLOURS[MARK_COLOURS.length / 2]!)).toBeGreaterThanOrEqual(0.08);
    // The first three Apps, and the first three Accounts, are three colour
    // families: a lighter and a darker of one hue read as one colour.
    for (const start of [0, MARK_COLOURS.length / 2]) {
      const three = MARK_COLOURS.slice(start, start + 3);
      for (const [i, a] of three.entries()) for (const b of three.slice(i + 1)) expect(apart(a.h, b.h), `slots from ${start}: ${a.h} vs ${b.h}`).toBeGreaterThanOrEqual(40);
    }
  });
});

describe("the maintainer's review of 0.1.4: the way out, and folding in place", () => {
  it("Go to it names the desktop App, or the terminal a CLI session is in; AI Juggler's own terminal session has none (its page is where it runs)", () => {
    expect(goToWhere(conversationItem(talk("c"), none, null))).toBe("Claude app · Work");
    expect(goToWhere(conversationItem(talk("t", { places: [place("Terminal", "Work")] }), none, null))).toBe("Terminal");
    expect(goToWhere(conversationItem(talk("bare", { places: [] }), none, null))).toBe("Claude Code CLI · Work Max");
    const row = { id: "s", status: "running", needs_attention: null, account_id: "a1", account_label: "Work Max", project_id: null, kind: "terminal", started_at_ms: NOW, last_activity_ms: NOW } as unknown as InstanceInfo;
    expect(goToWhere(sessionItem(row, none, false))).toBeNull();
    expect(goToWhere(sessionItem({ ...row, kind: "desktop" }, none, false))).toBe("its app · Work Max");
  });

  it("a folded section keeps its head and drops its lines, up to the Also line", () => {
    const items = [conversationItem(talk("asks", { state: "asks_you" }), none, null), conversationItem(talk("busy", { state: "working" }), none, null)];
    const { lines } = buildLines({ items, view: DEFAULT_VIEW, query: parseQuery(""), now: NOW, toggled: new Set(), frozen: null });
    const kinds = (folded: ("needs" | "open")[]) => foldSections(lines, new Set(folded)).map((line) => line.kind);
    // D-47: the one asking is a Needs you row and a row in its place.
    expect(kinds([])).toEqual(["section", "need", "section", "header", "row", "row", "also"]);
    expect(kinds(["needs"])).toEqual(["section", "section", "header", "row", "row", "also"]);
    expect(kinds(["open"])).toEqual(["section", "need", "section", "also"]);
  });
});

describe("a row's sub-agents come from one source (AJ-E1520, 0.2)", () => {
  it("is the subagent count its tab reads, never its child processes", () => {
    expect(sessionItem(own("s1", { subtask_count: 3, child_count: 5 }), none, false).subagents).toBe(3);
    expect(sessionItem(own("s2", { subtask_count: null, child_count: 2 }), none, false).subagents).toBe(0);
  });

  it("a session another app runs has its count too, whatever its tool", () => {
    for (const tool of ["codex", "opencode", "grok-build", "kimi-code", "claude-code"]) {
      expect(conversationItem(talk(`t-${tool}`, { tool, subtask_count: 2 }), none, null).subagents).toBe(2);
    }
    // Not read yet: no count, never a guessed one.
    expect(conversationItem(talk("unread", { tool: "codex", subtask_count: null }), none, null).subagents).toBe(0);
  });

  it("AI Juggler's own session of a tool without hooks is one row once linked, carrying the count", () => {
    for (const tool of ["opencode", "grok-build", "kimi-code"]) {
      const session = own(`s-${tool}`, { subtask_count: 2 });
      // Its conversation, linked to it by the backend (features/sessions/linking.rs),
      // open in AI Juggler's own terminal (AJ-E2326: one a desktop app holds too is shown there as well).
      const linked = talk(`c-${tool}`, { tool, session_id: session.id, subtask_count: null, places: [place("Terminal", "Work")] });
      const items = itemsOf({ sessions: [session], conversations: [linked], projects: [], seen: {} });
      expect(items).toHaveLength(1);
      expect(items[0]!.session?.id).toBe(session.id);
      expect(items[0]!.subagents).toBe(2);
      // Not linked (more than one could be its own): both rows, as before.
      const unlinked = talk(`c-${tool}`, { tool, session_id: null });
      expect(itemsOf({ sessions: [session], conversations: [unlinked], projects: [], seen: {} })).toHaveLength(2);
    }
  });
});

describe("archived sessions of other apps (0.4.1)", () => {
  it("one archived here or in its app is left out as AI Juggler's archived ones are", () => {
    expect(conversationItem(talk("a", { live: false, places: [], archived_here: true }), none, null).archived).toBe(true);
    expect(conversationItem(talk("b", { live: false, places: [], app_archived: true }), none, null).archived).toBe(true);
    expect(conversationItem(talk("c", { live: false, places: [] }), none, null).archived).toBe(false);
  });
});

describe("a session's name in the rail (the rc12 walk)", () => {
  it("is its title's first words, else never a branch that names no work", () => {
    expect(sessionItem(own("t", { title: "write the word lab to lab.txt and then list the folder so I can see it" }), none, false).title).toBe("write the word lab to lab.txt and then list the folder so I…");
    const plain = sessionItem(own("m", { title: undefined, label: undefined, git_branch: "main", cwd: "/w/web" }), none, false).title;
    expect(plain).not.toContain("main");
    expect(plain).toContain("web");
    expect(sessionItem(own("f", { title: undefined, label: undefined, git_branch: "fix/limits" }), none, false).title).toContain("fix/limits");
  });
});

// AJ-E2311 item 1 (rc3h item 8): during Open in terminal the rail showed
// the session twice, its driven run and the terminal it went on in.
describe("a hand-over to its terminal is one row", () => {
  it("leaves out the run whose conversation went on in a later session", () => {
    const sessions = [
      own("h-b-driven", { status: "handed_over", conversation_id: "c", went_on_in: "h-b-terminal" }),
      own("h-b-terminal", { conversation_id: "c" }),
      own("other", { status: "handed_over", conversation_id: "d" }),
    ];
    const keys = itemsOf({ sessions, conversations: [], projects: [], seen: {} }).map((item) => item.key);
    expect(keys).toEqual(["s:h-b-terminal", "s:other"]);
  });
});
