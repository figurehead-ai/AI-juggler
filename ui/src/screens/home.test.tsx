/**
 * D-25 vitest — Home: what needs you (one sentence, one action), what's
 * running, each Account's runway (measured, or a session's own reading,
 * or "Not measured yet"), and the plain next step when nothing is set up.
 * AJ-E1021 (D-25 amendment): Home is also the morning triage — parked
 * sessions, what ended and isn't reviewed, J/K/Enter/A (from AJ-E1005).
 */
import { act, cleanup, fireEvent, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeScreen, needOf, needWords, placeOf, toReview } from "./Home";
import { renderWithNeeds } from "../test/needs-kit";
import { endingItem } from "../preview/feed";
import { EMPTY_FEED } from "../lib/feed-words";
import { feedLeans, forgetFeedLeans } from "../lib/feed-leans";
import { runwayOf } from "../components/AccountRunway";
import { quotaDisplay } from "../lib/wire";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import { loadSubscriptions, staleSubscriptions, type SubscriptionInfo } from "../lib/subscriptions";
import * as subs from "../lib/ipc/subscriptions";
import { cpuTimed } from "../test/cpuTime";
import { account as folderFixture, seamCalls, served } from "../test/fixtures";
import type { ActionHost } from "../lib/actions";
import * as quick from "../lib/quick-reply";

const NOW = 1_728_800_000_000;

/** D-118: the feed's items for these sessions' endings (the stand-in's). */
function seedFeed(sessions: InstanceInfo[]): void {
  Reflect.set(window, "__AIJ_FEED__", sessions.map(endingItem).filter((item) => item !== null));
}
const w = () => window as unknown as Record<string, unknown>;

function mk(id: string, overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id,
    launch_recipe_id: "p-1",
    adopted: false,
    provider: "claude-code",
    account_id: "work",
    account_label: "Work Max",
    model: "opus",
    launch_model: "opus",
    running_model: null,
    model_source: "launch",
    status: "running",
    quota: null,
    tokens: null,
    cpu_pct: null,
    rss_bytes: null,
    child_count: null,
    subtask_count: null,
    git_branch: "main",
    git_dirty_count: null,
    needs_attention: null,
    attention: null,
    started_at_ms: NOW - 3_600_000,
    last_activity_ms: NOW - 60_000,
    machine_id: "this-mac",
    cwd: "/Users/dev/ai-juggler",
    kind: "terminal",
    isolation_label: null,
    project_id: "proj-1",
    conversation_id: null,
    ...overrides,
  });
}

const ACCOUNTS: AccountInfo[] = [
  { id: "work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in" },
  { id: "personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in" },
] as AccountInfo[];
const PROJECTS: ProjectInfo[] = [
  { id: "proj-1", root: "/w/ai-juggler", name: "ai-juggler", last_activity_ms: null, active_instance: null, accounts_used: [], instance_count: 0, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false },
];

afterEach(cleanup);
beforeEach(() => {
  for (const key of Object.keys(w()).filter((key) => key.startsWith("__AIJ_"))) delete w()[key];
  // D-118: the feed starts empty; a test seeds it (`seedFeed`).
  seedFeed([]);
});

describe("D-25 Home — the rules", () => {
  it("a need comes from the status, or from the attention flag", () => {
    expect(needOf(mk("a", { status: "failed" }))).toBe("failed");
    expect(needOf(mk("b", { status: "running", needs_attention: "waiting_user" }))).toBe("waiting_user");
    expect(needOf(mk("c"))).toBeNull();
  });

  it("each need is one sentence and one action", () => {
    expect(needWords("waiting_user", mk("a"))).toEqual({ what: "Waiting for your reply", action: "Open" });
    expect(needWords("quota_blocked", mk("a")).what).toBe("Work Max hit its limit");
    expect(needWords("quota_blocked", mk("a")).action).toBe("Switch account…");
  });

  it("D-62: a limit is named by the Account its folder is signed in to; a folder in none keeps its own name", () => {
    const row = (folder: string, account_id: string | null, display_name: string): SubscriptionInfo => ({
      key: `k-${folder}`, account_id, name: null, display_name, tool: "claude-code", state: account_id ? "signed_in" : "signed_out",
      email: null, organisation: null, reason: null, plan: null, renewal_date: null, fee_usd: null, differs: [], choices: [],
      profiles: [{ id: folder, label: folder, folder: `~/.claude-${folder}`, plan: null, renewal_date: null, fee_usd: null }],
    });
    const accounts = [row("work", "acct:anthropic:work", "Claude Max 20x"), row("spare", null, "Not signed in")];
    expect(needWords("quota_blocked", mk("a"), accounts).what).toBe("Claude Max 20x hit its limit");
    expect(needWords("quota_blocked", mk("b", { account_id: "spare", account_label: "Spare" }), accounts).what).toBe("Spare hit its limit");
    expect(needWords("quota_blocked", mk("c", { account_id: "elsewhere", account_label: "Lab" }), accounts).what).toBe("Lab hit its limit");
  });

  it("a place is the project's name and the branch with the account", () => {
    expect(placeOf(mk("a"), PROJECTS)).toEqual({ title: "ai-juggler", detail: "main · Work Max" });
    expect(placeOf(mk("a", { project_id: null, cwd: undefined as never }), []).title).toBe("Work Max");
  });

  it("runway: the tighter measured window wins", () => {
    const display = {
      account: "work",
      five_hour: { percentage: 30, state: "measured", resets_at_ms: null },
      weekly: { percentage: 80, state: "measured", resets_at_ms: null },
    } as unknown as QuotaDisplayData;
    expect(runwayOf(display)).toMatchObject({ left: 20, words: "20% left this week" });
  });

  it("runway: no account reading → the newest session's own reading, then 'Not measured yet'", () => {
    const older = mk("o", { quota: { used_percentage: 10, resets_at_ms: null, confidence: "computed" }, last_activity_ms: NOW - 9_000_000 });
    const newer = mk("n", { quota: { used_percentage: 75, resets_at_ms: null, confidence: "computed" } });
    expect(runwayOf(undefined, [older, newer])).toMatchObject({ left: 25, words: "25% left, from its latest session" });
    expect(runwayOf(undefined, [mk("x")])).toMatchObject({ left: null, words: "Not measured yet" });
  });
});

describe("D-25 Home — the screen", () => {
  const renderHome = (sessions: InstanceInfo[], accounts = ACCOUNTS, props: { onOpenSession?: (id: string) => void; onAddAccounts?: () => void } = {}) =>
    renderWithNeeds(
      { sessions, accounts, projects: PROJECTS },
      <HomeScreen
        sessions={sessions}
        accounts={accounts}
        projects={PROJECTS}
        now={NOW}
        onOpenSession={props.onOpenSession ?? (() => null)}
        onNewSession={() => null}
        onAddAccounts={props.onAddAccounts ?? (() => null)}
      />,
    );

  it("leads with how many need you, and each one's action opens it", () => {
    const onOpenSession = vi.fn();
    const { getByTestId } = renderHome(
      [mk("w", { status: "waiting_user" }), mk("f", { status: "failed" }), mk("r")],
      ACCOUNTS,
      { onOpenSession },
    );
    const home = getByTestId("home");
    // AJ-E2105: one sentence; the other counts are links under it.
    expect(getByTestId("home-heading").textContent).toBe("2 need you: 2 sessions");
    // D-47: the one asking is open too (the failed one has ended).
    expect(getByTestId("home-counts").textContent).toContain("2 sessions");
    // AJ-E3405: the asking one with no open ask replies in a sheet here
    // (the maintainer's review of 0.1.4: a click never leaves).
    const reply = vi.spyOn(quick, "openQuickReply").mockImplementation(() => undefined);
    fireEvent.click(within(home).getByRole("button", { name: /^Reply to/ }));
    expect(reply).toHaveBeenCalledWith(expect.objectContaining({ kind: "session", id: "w" }));
    reply.mockRestore();
    fireEvent.click(within(home).getByRole("button", { name: /^See what happened/ }));
    expect(onOpenSession).toHaveBeenCalledWith("f");
  });

  it("its heading counts the rows under it, even while the count it was told is behind (the 0.2 walk, F4)", async () => {
    const view = renderHome([mk("w", { status: "waiting_user" }), mk("f", { status: "failed" }), mk("r")], [...ACCOUNTS, { id: "out", provider: "claude-code", label: "Spare", plan: null, login_state: "signed_out" } as AccountInfo]);
    await waitFor(() => expect(view.getAllByTestId(/^home-need-/)).toHaveLength(3));
    // The summary behind the rows (an event missed): the same version, so
    // nothing reads the list again, and a count one short.
    const { applySummary } = await import("../lib/notices-store");
    const { notificationsSummary } = await import("../lib/ipc/notices");
    const now = await notificationsSummary();
    act(() => applySummary({ ...now, count: now.count - 1 }));
    expect(view.getByTestId("home-heading").textContent).toBe("3 need you: 2 sessions, Claude Code CLI · Spare needs its sign-in");
  });

  it("one count in sight, its parts in its spoken name (D-118's mock: \"2 need you\"; D-96 B's names)", async () => {
    const view = renderHome([mk("w", { status: "waiting_user" }), mk("r")], [...ACCOUNTS, folderFixture({ id: "out", label: "Spare", login_state: "signed_out" })]);
    await waitFor(() => expect(view.getByTestId("home-heading").textContent).toBe("2 need you: 1 session, Claude Code CLI · Spare needs its sign-in"));
    // The parts are said, not shown: the visible line is the count alone.
    expect(view.getByTestId("home-heading-parts").className).toContain("sr-only");
    expect(view.queryByTestId("home-extras")).toBeNull();
  });

  it("all clear while something runs; ready when nothing does", () => {
    expect(renderHome([mk("r")]).getByTestId("home").textContent).toContain("All clear — nothing needs you");
    cleanup();
    expect(renderHome([]).getByTestId("home").textContent).toContain("Ready when you are");
  });

  it("an Account with nothing yet: the quiet feed, with New session and Open an app (D-118 R12)", async () => {
    const view = renderHome([]);
    const empty = await view.findByTestId("feed-empty");
    expect(empty.textContent).toContain(EMPTY_FEED);
    expect(within(empty).getByRole("button", { name: "New session" })).toBeTruthy();
    expect(within(empty).getByRole("button", { name: "Open an app" })).toBeTruthy();
    expect(view.queryByTestId("home-first-session")).toBeNull();
  });

  it("never 'all clear' while an account has run out (QA batch 9)", async () => {
    w().__AIJ_QUOTA_DISPLAY__ = [
      { account: "work", five_hour: { percentage: 100, state: "measured", resets_at_ms: null }, weekly: { percentage: 40, state: "measured", resets_at_ms: null } },
    ];
    const { getByTestId } = renderHome([mk("r")]);
    await waitFor(() => expect(getByTestId("home").textContent).toMatch(/has run out/));
    expect(getByTestId("home").textContent).not.toContain("All clear");
    delete w().__AIJ_QUOTA_DISPLAY__;
  });

  it("D-62: two folders on one Account that has run out: the Account, named once", async () => {
    const spy = vi.spyOn(subs, "subscriptionsList").mockResolvedValue([
      {
        key: "k-work", account_id: "acct:anthropic:work", name: null, display_name: "Claude Max 20x", tool: "claude-code", state: "signed_in",
        email: null, organisation: null, reason: null, plan: "max-20x", renewal_date: null, fee_usd: null, differs: [], choices: [],
        profiles: ["work", "personal"].map((id) => ({ id, label: id, folder: `~/.claude-${id}`, plan: null, renewal_date: null, fee_usd: null })),
      },
    ]);
    await loadSubscriptions(true);
    w().__AIJ_QUOTA_DISPLAY__ = ["work", "personal"].map((account) => ({ account, five_hour: { percentage: 100, state: "measured", resets_at_ms: null }, weekly: { percentage: 40, state: "measured", resets_at_ms: null } }));
    const { getByTestId } = renderHome([mk("r")]);
    await waitFor(() => expect(getByTestId("home-heading").textContent).toBe("Claude Max 20x has run out"));
    delete w().__AIJ_QUOTA_DISPLAY__;
    spy.mockRestore();
    staleSubscriptions();
  });

  it("runway reads each account's measured window", async () => {
    w().__AIJ_QUOTA_DISPLAY__ = [
      { account: "work", five_hour: { percentage: 90, state: "measured", resets_at_ms: null }, weekly: { percentage: 20, state: "measured", resets_at_ms: null } },
    ];
    const { getByTestId } = renderHome([mk("r")]);
    // 0.5.8: under each App, its Account's room in one line under the bar.
    await waitFor(() => expect(getByTestId("home").textContent).toContain("Low · 10% left"));
    expect(getByTestId("home").textContent).toContain("Limits not measured yet");
  });

  it("before the first reading each App's runway keeps its bar's place; opened again, the last reading shows at once (0.3.4)", async () => {
    w().__AIJ_QUOTA_DISPLAY__ = [
      { account: "work", five_hour: { percentage: 90, state: "measured", resets_at_ms: null }, weekly: { percentage: 20, state: "measured", resets_at_ms: null } },
    ];
    const first = renderHome([mk("r")]);
    // The first frame: no reading yet; the card's place (its skeleton, or
    // each row's bar track) holds, and no figure shows.
    expect(first.queryAllByTestId("home-app-figure")).toHaveLength(0);
    expect(first.queryAllByTestId("home-apps-pending").length + first.queryAllByTestId("home-app-runway-pending").length).toBeGreaterThan(0);
    await waitFor(() => expect(first.getByTestId("home").textContent).toContain("Low · 10% left"));
    expect(first.queryAllByTestId("home-app-runway-pending")).toHaveLength(0);
    first.unmount();
    const again = renderHome([mk("r")]);
    expect(again.getByTestId("home").textContent).toContain("Low · 10% left");
    expect(again.queryAllByTestId("home-app-runway-pending")).toHaveLength(0);
    delete w().__AIJ_QUOTA_DISPLAY__;
  });

  it("a tool without a limits feed says so under its App, from the backend's capability (0.0.11 walk, Q3)", async () => {
    // The backend reads the adapter's capability and sends the reason on
    // the account's display; the one runway shows it (Home and the cards).
    w().__AIJ_QUOTA_DISPLAY__ = [quotaDisplay("cx", { unavailable_reason: "Codex doesn't report its limits to AI Juggler yet" })];
    const accounts = [...ACCOUNTS, { id: "cx", provider: "codex", label: "Codex", plan: null, login_state: "logged_in" }] as AccountInfo[];
    const { getAllByTestId } = renderHome([mk("r")], accounts);
    const reason = "Codex doesn't report its limits to AI Juggler yet";
    await waitFor(() => expect(getAllByTestId("home-app-runway").some((row) => row.textContent?.includes(reason))).toBe(true));
    const rows = getAllByTestId("home-app-runway");
    expect(rows).toHaveLength(3);
    const codex = rows.find((row) => row.textContent?.includes(reason))!;
    expect(codex.textContent).not.toContain("not measured yet");
    expect(codex.textContent).not.toMatch(/\d+\s*% left/);
    expect(rows.filter((row) => row.textContent?.includes("Limits not measured yet"))).toHaveLength(2);
    delete w().__AIJ_QUOTA_DISPLAY__;
  });

  it("an account that needs its sign-in is a Needs you item; Sign in opens the login terminal", async () => {
    const opened: string[] = [];
    const accounts = [{ ...ACCOUNTS[0]!, login_state: "logged_out" }, ACCOUNTS[1]!] as AccountInfo[];
    const { getByTestId } = renderWithNeeds(
      { sessions: [], accounts, projects: PROJECTS },
      <HomeScreen
        sessions={[]}
        accounts={accounts}
        projects={PROJECTS}
        now={NOW}
        onOpenSession={() => null}
        onNewSession={() => null}
        onAddAccounts={() => null}
        openLoginTerminal={(_id, title) => opened.push(title)}
      />,
    );
    expect(getByTestId("home").textContent).toContain("Work Max needs its sign-in");
    const item = getByTestId("home-need-signin");
    fireEvent.click(within(item).getByRole("button", { name: /^Sign in/ }));
    await waitFor(() => expect(opened).toEqual(["Sign in · Work Max"]));
    expect(getByTestId("home-needs").textContent).toContain("Finish signing in in the terminal that opened");
  });

  it("a Codex account's sign-in names Codex's own sign-in (OpenAI)", () => {
    const accounts = [{ ...ACCOUNTS[0]!, provider: "codex", login_state: "logged_out" }] as AccountInfo[];
    const { getByTestId } = renderWithNeeds(
      { sessions: [], accounts, projects: PROJECTS },
      <HomeScreen
        sessions={[]}
        accounts={accounts}
        projects={PROJECTS}
        now={NOW}
        onOpenSession={() => null}
        onNewSession={() => null}
        onAddAccounts={() => null}
        openLoginTerminal={() => null}
      />,
    );
    const item = getByTestId("home-need-signin");
    expect(item.textContent).toContain("Codex's own sign-in (OpenAI)");
    expect(item.textContent).not.toContain("Claude's own sign-in");
  });

  // AJ-E1524: no accounts is the welcome (welcome.test.tsx holds its own
  // tests); Find my accounts still opens first run.
  it("no accounts: the welcome, with Get started first (AJ-E1545)", () => {
    const onAddAccounts = vi.fn();
    const { getByTestId, getByRole } = renderHome([], [], { onAddAccounts });
    expect(getByRole("heading", { level: 1 }).textContent).toBe("Let's get you set up");
    // In place is the default, and not only Claude Code (0.0.11 walk).
    expect(getByTestId("home-empty-accounts").textContent).toContain("used where they are");
    fireEvent.click(getByRole("button", { name: "Get started" }));
    expect(onAddAccounts).toHaveBeenCalledOnce();
  });
});

describe("AJ-E1021 Home as the morning triage (from AJ-E1005)", () => {
  const calls = () => [
    ...((w().__AIJ_TRIAGE_CALLS__ as string[] | undefined) ?? []),
    ...((w().__AIJ_PARK_CALLS__ as string[] | undefined) ?? []),
  ];
  const renderHome = (sessions: InstanceInfo[], props: { onOpenSession?: (id: string) => void; onChanged?: () => void } = {}) =>
    renderWithNeeds(
      { sessions, accounts: ACCOUNTS, projects: PROJECTS },
      <HomeScreen
        sessions={sessions}
        accounts={ACCOUNTS}
        projects={PROJECTS}
        now={NOW}
        onOpenSession={props.onOpenSession ?? (() => null)}
        onNewSession={() => null}
        onAddAccounts={() => null}
        onChanged={props.onChanged}
      />,
    );

  it("to review: ended this week and not reviewed or archived", () => {
    expect(toReview(mk("a", { status: "finished" }), NOW)).toBe(true);
    expect(toReview(mk("b", { status: "stopped" }), NOW)).toBe(true);
    expect(toReview(mk("c", { status: "finished", lifecycle: "reviewed" }), NOW)).toBe(false);
    expect(toReview(mk("d", { status: "stopped", lifecycle: "archived" }), NOW)).toBe(false);
    expect(toReview(mk("e", { status: "finished", last_activity_ms: NOW - 8 * 24 * 3_600_000 }), NOW)).toBe(false);
    expect(toReview(mk("f", { status: "running" }), NOW)).toBe(false);
    // It goes on in another session; that one is what to pick up.
    expect(toReview(mk("g", { status: "handed_over" }), NOW)).toBe(false);
  });

  it("a parked session waits in its own section, not under Needs you; at the reset it offers Resume", async () => {
    let changed = 0;
    const { getByTestId, queryByTestId, getByRole } = renderHome(
      [
        mk("p-later", { status: "quota_blocked", parked: "measured", parked_resets_at_ms: NOW + 2 * 3_600_000 + 13 * 60_000 }),
        mk("p-due", { status: "quota_blocked", parked: "measured", parked_resets_at_ms: NOW - 1 }),
      ],
      { onChanged: () => changed++ },
    );
    expect(queryByTestId("home-needs")).toBeNull();
    const parked = getByTestId("home-parked");
    expect(parked.textContent).toContain("Parked until a reset");
    expect(parked.textContent).toContain("resets in 2h 13m");
    expect(parked.textContent).toContain("reset reached");
    await act(async () => {
      fireEvent.click(getByRole("button", { name: /^Resume/ }));
    });
    expect(calls()).toEqual(["resume:p-due"]);
    expect(changed).toBe(1);
  });

  it("what to pick up is in the feed (D-118 point 3): a finished card's Mark reviewed, and Mark all reviewed under the Finished filter", async () => {
    let changed = 0;
    // Three hours apart: each its own card (one App and project's finishes
    // within 2 h roll up into one).
    const ended = Array.from({ length: 5 }, (_, n) => mk(`e-${n}`, { status: "finished", last_activity_ms: NOW - (n + 1) * 3 * 3_600_000 }));
    seedFeed(ended);
    const { findAllByTestId, getAllByRole, getByTestId, findByTestId } = renderHome([...ended, mk("old", { status: "finished", lifecycle: "reviewed" })], { onChanged: () => changed++ });
    await waitFor(async () => expect(await findAllByTestId("feed-card")).toHaveLength(5));
    await act(async () => {
      fireEvent.click(getAllByRole("button", { name: /^Mark reviewed/ })[0]!);
    });
    expect(calls()).toEqual(["reviewed:e-0"]);
    expect(changed).toBe(1);
    // The Finished filter's ⋯ marks every one still to review at once.
    fireEvent.click(getByTestId("feed-state-finished"));
    fireEvent.click(getByTestId("feed-more"));
    expect((await findByTestId("feed-review-all-label")).textContent).toBe("Mark all 5 reviewed");
  });

  it("is keyboard operable: J/K or arrows move, A runs the row's action, Enter opens", async () => {
    const user = userEvent.setup();
    const opened: string[] = [];
    // The parent refreshes after an action: a reviewed session leaves the list.
    function Stateful() {
      const [rows, setRows] = useState([
        mk("w", { status: "waiting_user" }),
        mk("r"),
        mk("d1", { status: "finished", last_activity_ms: NOW - 60_000 }),
        mk("d2", { status: "finished", last_activity_ms: NOW - 120_000 }),
      ]);
      return (
        <HomeScreen
          sessions={rows}
          accounts={ACCOUNTS}
          projects={PROJECTS}
          now={NOW}
          onOpenSession={(id) => opened.push(id)}
          onNewSession={() => null}
          onAddAccounts={() => null}
          onChanged={() => setRows((current) => current.filter((row) => !calls().some((call) => call === `reviewed:${row.id}`)))}
        />
      );
    }
    seedFeed([mk("d1", { status: "finished", last_activity_ms: NOW - 60_000 }), mk("d2", { status: "finished", last_activity_ms: NOW - 3 * 3_600_000 })]);
    const { container } = renderWithNeeds({ sessions: [mk("w", { status: "waiting_user" })], accounts: ACCOUNTS, projects: PROJECTS }, <Stateful />);
    const rows = () => Array.from(container.querySelectorAll<HTMLElement>("[data-home-row]"));
    // Needs you now's Open its page, then the feed's two finished cards
    // (what runs is in the list and under Your apps).
    await waitFor(() => expect(rows()).toHaveLength(3));
    rows()[0]!.focus();
    await user.keyboard("{ArrowDown}");
    expect(document.activeElement).toBe(rows()[1]);
    // A marks d1 reviewed; the feed keeps its line (it's history) and the
    // keys go on working from where focus is.
    await user.keyboard("a");
    await waitFor(() => expect(calls()).toEqual(["reviewed:d1"]));
    rows()[1]!.focus();
    await user.keyboard("k");
    expect(document.activeElement).toBe(rows()[0]);
    const reply = vi.spyOn(quick, "openQuickReply").mockImplementation(() => undefined);
    await user.keyboard("{Enter}");
    // AJ-E3405: its primary, Reply…, opens the quick-reply sheet.
    expect(reply).toHaveBeenCalledWith(expect.objectContaining({ kind: "session", id: "w" }));
    reply.mockRestore();
    expect(container.querySelector("[data-testid='home-keys']")!.textContent).toContain("run the row's action");
  });

  it("A on a row's own Mark reviewed button acts on that row; J moves on from it", async () => {
    const user = userEvent.setup();
    const done = [mk("d1", { status: "finished" }), mk("d2", { status: "finished", last_activity_ms: NOW - 3 * 3_600_000 })];
    seedFeed(done);
    const { container, findAllByRole } = renderHome(done);
    const markFirst = (await findAllByRole("button", { name: /^Mark reviewed/ }))[0]!;
    markFirst.focus();
    await user.keyboard("a");
    await waitFor(() => expect(calls()).toEqual(["reviewed:d1"]));
    markFirst.focus();
    await user.keyboard("j");
    expect(document.activeElement).toBe(container.querySelectorAll<HTMLElement>("[data-home-row]")[1]);
  });

  it("AJ-E3713 R7: l and m lean the focused post (More / Less like this), J/K moving between posts", async () => {
    const user = userEvent.setup();
    forgetFeedLeans();
    const done = [mk("d1", { status: "finished" }), mk("d2", { status: "finished", last_activity_ms: NOW - 3 * 3_600_000 })];
    seedFeed(done);
    const { container, findAllByTestId } = renderHome(done);
    await findAllByTestId("feed-card");
    const rows = () => Array.from(container.querySelectorAll<HTMLElement>("[data-home-row]"));
    rows()[0]!.focus();
    await user.keyboard("m");
    await waitFor(async () => expect((await feedLeans()).map((one) => one.lean)).toEqual(["less"]));
    const card = rows()[0]!.closest<HTMLElement>("[data-testid='feed-card']")!;
    expect(within(card).getByTestId("feed-less-like").getAttribute("aria-pressed")).toBe("true");
    await user.keyboard("l");
    await waitFor(async () => expect((await feedLeans()).map((one) => one.lean)).toEqual(["more"]));
    await user.keyboard("j");
    expect(document.activeElement).toBe(rows()[1]);
    forgetFeedLeans();
  });

  it("keys still work after focus fell to <body> while Home is shown", async () => {
    const user = userEvent.setup();
    const { container } = renderHome([mk("w", { status: "waiting_user" }), mk("r")]);
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    await user.keyboard("j");
    expect(document.activeElement).toBe(container.querySelectorAll<HTMLElement>("[data-home-row]")[0]);
  });

  it("a dialog over Home owns the keys, even with focus on <body>", async () => {
    const user = userEvent.setup();
    const done = [mk("d1", { status: "finished" }), mk("d2", { status: "finished", last_activity_ms: NOW - 3 * 3_600_000 })];
    seedFeed(done);
    const { container } = renderHome(done);
    await waitFor(() => expect(container.querySelectorAll("[data-home-row]").length).toBeGreaterThan(0));
    const modal = document.createElement("div");
    modal.setAttribute("role", "dialog");
    modal.setAttribute("aria-modal", "true");
    document.body.appendChild(modal);
    try {
      (document.activeElement as HTMLElement | null)?.blur();
      await user.keyboard("j");
      expect(document.activeElement).toBe(document.body);
      // A reaches no row behind the dialog either.
      container.querySelectorAll<HTMLElement>("[data-home-row]")[0]!.focus();
      (document.activeElement as HTMLElement).blur();
      await user.keyboard("a");
      expect(calls()).toEqual([]);
    } finally {
      modal.remove();
    }
    // Gone, the keys work again.
    await user.keyboard("j");
    expect(document.activeElement).toBe(container.querySelectorAll<HTMLElement>("[data-home-row]")[0]);
  });

  it("a key another handler already took isn't run again from <body>", () => {
    const { container } = renderHome([mk("w", { status: "waiting_user" })]);
    (document.activeElement as HTMLElement | null)?.blur();
    const event = new KeyboardEvent("keydown", { key: "j", bubbles: true, cancelable: true });
    event.preventDefault();
    window.dispatchEvent(event);
    expect(document.activeElement).toBe(document.body);
    expect(container.querySelectorAll("[data-home-row]").length).toBe(1);
  });

  it("renders 50 sessions well inside 300 ms", () => {
    const statuses = ["waiting_user", "stuck", "running", "finished", "quota_blocked"];
    const sessions = Array.from({ length: 50 }, (_, n) => mk(`s-${n}`, { status: statuses[n % 5]! }));
    // CPU time, so a busy machine's other programs don't count against it.
    const { cpuMs, wallMs } = cpuTimed(() => renderHome(sessions));
    expect(cpuMs, `${cpuMs.toFixed(0)} ms CPU (wall ${wallMs.toFixed(0)} ms)`).toBeLessThan(300);
  });
});

describe("AJ-E2910 R4 — r, h, s and e on the focused row", () => {
  const history = () => seamCalls("__AIJ_HISTORY_CALLS__");
  async function renderKeys(sessions: InstanceInfo[]) {
    const { ActionHostProvider } = await import("../components/ItemMenu");
    const { ToastHost, resetToasts } = await import("../components/Toast");
    resetToasts();
    const opened: string[] = [];
    const host: ActionHost = { snoozeSession: vi.fn(), isSnoozed: () => false, continueSession: vi.fn(), openSession: vi.fn() };
    const view = renderWithNeeds(
      { sessions, accounts: ACCOUNTS, projects: PROJECTS },
      <ActionHostProvider host={host}>
        <HomeScreen sessions={sessions} accounts={ACCOUNTS} projects={PROJECTS} now={NOW} onOpenSession={(id) => opened.push(id)} onNewSession={() => null} onAddAccounts={() => null} />
        <ToastHost />
      </ActionHostProvider>,
    );
    const rowOf = (id: string) => view.container.querySelector<HTMLElement>(`[data-home-item][data-session-id="${id}"] [data-home-row]`)!;
    return { view, opened, host, rowOf };
  }

  it("r replies to the asking row (AJ-E3405: its quick-reply sheet)", async () => {
    const user = userEvent.setup();
    const reply = vi.spyOn(quick, "openQuickReply").mockImplementation(() => undefined);
    const { opened, rowOf } = await renderKeys([mk("w", { status: "waiting_user" })]);
    await waitFor(() => expect(rowOf("w")).toBeTruthy());
    rowOf("w").focus();
    await user.keyboard("r");
    expect(reply).toHaveBeenCalledWith(expect.objectContaining({ kind: "session", id: "w" }));
    expect(opened).toEqual([]);
    reply.mockRestore();
  });

  it("h opens its page at Switch account… only with a conversation; without one it does nothing and the ⋯ says why", async () => {
    const user = userEvent.setup();
    const { view, opened, rowOf } = await renderKeys([mk("w", { status: "waiting_user", conversation_id: "conv-w" }), mk("x", { status: "waiting_user", last_activity_ms: NOW - 120_000 })]);
    await waitFor(() => expect(rowOf("x")).toBeTruthy());
    rowOf("w").focus();
    await user.keyboard("h");
    expect(opened).toEqual(["w"]);
    rowOf("x").focus();
    await user.keyboard("h");
    expect(opened).toEqual(["w"]);
    // Its ⋯ (s opens it) says why Continue can't run.
    await user.keyboard("s");
    const menu = await view.findByRole("menu");
    const go = within(menu).getAllByRole("menuitem").find((item) => item.textContent?.includes("Switch account…"))!;
    expect(go instanceof HTMLButtonElement ? go.disabled : go.getAttribute("aria-disabled") === "true").toBe(true);
    expect(go.getAttribute("title")).toBe("It has no conversation to carry over yet");
    expect(menu.textContent).toContain("It has no conversation to carry over yet");
  });

  it("s opens the row's snooze choices", async () => {
    const user = userEvent.setup();
    const { view, host, rowOf } = await renderKeys([mk("w", { status: "waiting_user" })]);
    await waitFor(() => expect(rowOf("w")).toBeTruthy());
    rowOf("w").focus();
    await user.keyboard("s");
    const menu = await view.findByRole("menu");
    const snooze = within(menu).getAllByRole("menuitem").find((item) => item.textContent?.includes("Snooze for an hour"))!;
    expect(snooze).toBeTruthy();
    fireEvent.click(snooze);
    expect(host.snoozeSession).toHaveBeenCalledWith(expect.objectContaining({ id: "w" }), 60 * 60_000);
  });

  it("e archives an ended row with Undo; on a live row it does nothing", async () => {
    const user = userEvent.setup();
    seedFeed([mk("d1", { status: "finished", last_activity_ms: NOW - 60_000 })]);
    const { view, rowOf } = await renderKeys([mk("w", { status: "waiting_user" }), mk("d1", { status: "finished", last_activity_ms: NOW - 60_000 })]);
    await waitFor(() => expect(rowOf("d1")).toBeTruthy());
    rowOf("w").focus();
    await user.keyboard("e");
    expect(history()).toEqual([]);
    rowOf("d1").focus();
    await user.keyboard("e");
    await waitFor(() => expect(history()).toEqual(["archive:d1"]));
    const toast = await view.findByTestId("toast");
    expect(toast.textContent).toContain("archived — nothing deleted.");
    await act(async () => {
      fireEvent.click(within(toast).getByRole("button", { name: /Undo/ }));
    });
    await waitFor(() => expect(history()).toEqual(["archive:d1", "unarchive:d1"]));
    (await import("../components/Toast")).resetToasts();
  });
});
