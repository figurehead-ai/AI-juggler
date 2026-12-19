/**
 * AJ-E2105 — Home: one sentence about what needs you with the other
 * counts as links; "Your apps", one tile per running app and profile (at
 * most six, then "+n"); Needs you holding every kind, each with its own
 * primary; each App with its Account's runway, or the way to measure it
 * (0.5.8: Runway by account folded into Your apps).
 */
import { act, cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeScreen } from "./Home";
import { ActionHostProvider } from "../components/ItemMenu";
import { ConversationsProvider } from "../lib/conversations";
import { DEFAULT_VIEW, railView, resetRailViewCache, setRailView } from "../lib/rail-view";
import { resetSeen } from "../lib/seen";
import { placesConversations, PREVIEW_PLACES } from "../preview/places";
import { mockMachineHealth } from "../preview/machine";
import { mockThisMac } from "../preview/this-mac";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import { chooseApp } from "../lib/new-session-choice";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { needsFor } from "../test/needs-kit";
import * as quick from "../lib/quick-reply";
import { keptShape, NEEDS_PLACE } from "../lib/needs-place";
import { feedItem } from "../preview/feed";
import { served } from "../test/fixtures";

const NOW = new Date(2026, 9, 24, 15, 0, 0).getTime();
const seams = () => window as unknown as Record<string, unknown>;
const ACCOUNTS = [
  { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in" },
  { id: "claude-personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in" },
] as AccountInfo[];

beforeEach(() => {
  resetRailViewCache();
  setRailView(DEFAULT_VIEW);
  resetSeen();
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  for (const key of Object.keys(seams()).filter((key) => key.startsWith("__AIJ_"))) delete seams()[key];
  resetRailViewCache();
});

function own(id: string, over: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id, launch_recipe_id: "p", adopted: false, provider: "claude-code", account_id: "claude-work", account_label: "Work Max", model: null, launch_model: null,
    running_model: null, model_source: "launch", status: "running", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
    subtask_count: null, git_branch: "main", git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: NOW - 60_000,
    last_activity_ms: NOW - 30_000, machine_id: "this-mac", cwd: "/Users/you/Dev/ai-juggler", kind: "terminal", isolation_label: null, project_id: null, conversation_id: null, ...over,
  }) as InstanceInfo;
}

function home(sessions: InstanceInfo[], conversations: ConversationInfo[], props: Partial<Parameters<typeof HomeScreen>[0]> = {}) {
  seams().__AIJ_FIXTURE__ = { conversations };
  needsFor({ sessions, conversations, accounts: ACCOUNTS, thisMac: props.thisMac ?? null });
  return render(
    <ConversationsProvider>
      <HomeScreen sessions={sessions} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} {...props} />
    </ConversationsProvider>,
  );
}

describe("Home, desktop first", () => {
  it("one sentence about what needs you, the other counts as links that turn the rail's views on", async () => {
    const view = home([], placesConversations(NOW));
    // D-117: the two that ask are counted; the one done, to review, is
    // listed and named in the counts line, never counted.
    await waitFor(() => expect(view.getByTestId("home-heading").textContent).toBe("2 need you: 2 sessions"));
    const counts = view.getByTestId("home-counts");
    // D-47: open counts every open session, the ones that need you too
    // (they stay in their places in Open now); Needs you counts them once.
    // D-118's mock order: open, finished today, to review; then what is
    // set aside. "Ended today" is the rail's own view (its Also line).
    expect(counts.textContent).toMatch(/^7 sessions.*1 to review.*1 inactive session$/);
    expect(counts.textContent).not.toContain("ended today");
    fireEvent.click(within(counts).getByRole("button", { name: "1 inactive session" }));
    expect(railView().show.inactive).toBe(true);
  });

  it("Your apps (D-118): a compact row per running app and profile, most recently used first, with its count, needs mark and Open; eight, then Show all", async () => {
    const view = home([], placesConversations(NOW));
    const rows = await view.findAllByTestId("home-app-tile");
    expect(new Set(rows.map((row) => row.dataset.place))).toEqual(new Set(["app|codex-app|", "app|claude-app|Personal", "app|claude-app|Work", "cli|claude-code|claude-work"]));
    const work = rows.find((row) => row.dataset.place === "app|claude-app|Work")!;
    // The mock's two lines: the name, then the profile and what's open;
    // the needs mark on the right by Open.
    expect(within(work).getByTestId("home-app-profile").textContent).toBe("Work Max");
    expect(within(work).getByTestId("home-app-line").textContent).toBe("2 sessions · 1 working");
    expect(within(work).getByTestId("home-app-line").parentElement!.title).toBe("Work Max · 2 sessions · 1 working · 1 needs you");
    expect(within(work).getByTestId("home-app-needs").textContent).toBe("1 needs you");
    expect(within(work).getByRole("button", { name: /^Go to Claude/ })).toBeTruthy();
    // The rows sit in the right column, under its own head.
    expect(view.getByTestId("home-side").contains(work)).toBe(true);
    // A CLI App with nothing open is under Not running, its page by its
    // name, Start opening New session on it (D-100, the mock's Start).
    const idle = await view.findByTestId("home-app-cli");
    expect(idle.dataset.place).toBe("cli|claude-code|claude-personal");
    expect(within(idle).getByTestId("home-app-line").textContent).toBe("No sessions");
    expect(within(idle).getByRole("button", { name: /Claude Code CLI · Personal's page/ })).toBeTruthy();
    const asked = vi.fn();
    window.addEventListener("aij:new-session", asked);
    fireEvent.click(within(idle).getByRole("button", { name: "Start a new session in Claude Code CLI · Personal" }));
    window.removeEventListener("aij:new-session", asked);
    expect(asked).toHaveBeenCalledTimes(1);
    // AJ-E2314 L6 (the 0.5.0 re-walk, DW1): it opened the sheet on Work.
    // Home sent the Account its folder was last read as; the sheet picks an
    // App by its folder, so no App matched and it suggested Work. It sends
    // the App's own folder, as the rail's idle App does, and the sheet's
    // pick is Personal's, though Work has more room.
    const event: unknown = asked.mock.calls[0]![0];
    const sent: string | null = event instanceof CustomEvent ? event.detail.accountId : null;
    expect(sent).toBe("claude-personal");
    const cli = (id: string, label: string): LaunchRecipeInfo => ({ id: `r-${id}`, name: "Main", account_id: id, account_label: label, provider: "claude-code", model: null, default_cwd: null, restart_on_crash: null });
    const folder = (id: string): AccountInfo => ({ id, provider: "claude-code", label: id, plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false });
    const roomOf = (id: string) => ({ left: id === "claude-work" ? 90 : 40, resetsAtMs: null, credits: false });
    const pick = chooseApp({ recipes: [cli("claude-work", "Work"), cli("claude-personal", "Personal")], folders: [folder("claude-work"), folder("claude-personal")], roomOf, project: null, chosen: sent });
    expect(pick).toMatchObject({ recipe: { account_id: "claude-personal" }, why: "chosen" });
    expect(view.getByTestId("home-apps-down").compareDocumentPosition(idle) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    cleanup();
    // Ten places and the two CLI Apps: eight rows, then "Show all 12".
    const places = (count: number) => [...Array(count)].map((_, n) => ({ ...placesConversations(NOW)[0]!, id: `p${n}`, places: [{ ...PREVIEW_PLACES[0]!, instance: `P${n}`, profile: `Profile ${n}`, pid: 900 + n }] }));
    const again = home([], places(10));
    await waitFor(() => expect(again.getAllByTestId("home-app-tile")).toHaveLength(8));
    expect(again.getByTestId("home-apps-more").textContent).toBe("Show all 12");
    fireEvent.click(again.getByTestId("home-apps-more"));
    expect(again.getAllByTestId("home-app-tile")).toHaveLength(10);
    expect(again.getAllByTestId("home-app-cli")).toHaveLength(2);
    expect(again.getByTestId("home-apps-more").textContent).toBe("Show fewer");
    cleanup();
    // Nine: all nine, never one behind a "Show all" (the 0.2 walk, F18).
    const nine = home([], places(7));
    await waitFor(() => expect(nine.getAllByTestId("home-app-tile")).toHaveLength(7));
    expect(nine.getAllByTestId("home-app-cli")).toHaveLength(2);
    expect(nine.queryByTestId("home-apps-more")).toBeNull();
  });

  it("Your apps is never empty for someone with an Account: sessions in AI Juggler's own terminal are their CLI App's, running; the rest not running (D-118)", async () => {
    // Every session in AI Juggler, nothing outside: the old Home had no
    // Your apps at all here.
    const view = home([own("w1"), own("w2", { status: "waiting_user", needs_attention: "waiting_user" })], []);
    const running = await view.findByTestId("home-app-tile");
    expect(running.dataset.place).toBe("cli|claude-code|claude-work");
    expect(within(running).getByTestId("home-app-line").textContent).toBe("2 sessions · 1 working");
    expect(within(running).getByTestId("home-app-needs").textContent).toBe("1 needs you");
    // You're in it: nothing to bring forward, so Open (the mock's Open on
    // every running row) is its page, as its name is.
    expect(within(running).getByTestId("home-app-open-page").getAttribute("aria-label")).toBe("Go to Claude Code CLI · Work Max's page");
    expect(within(running).getAllByRole("button", { name: /Claude Code CLI · Work Max's page/ })).toHaveLength(2);
    expect((await view.findByTestId("home-app-cli")).dataset.place).toBe("cli|claude-code|claude-personal");
    expect(view.getByTestId("home-apps-section").textContent).toMatch(/^Your apps 2/);
  });

  it("Needs you holds every kind, each with its own primary", async () => {
    const onLimit = vi.fn();
    const onOpenCleanup = vi.fn();
    const thisMac = { ...mockThisMac([], mockMachineHealth("plenty", NOW), [], [0, 0], []), leftover_processes: 2 };
    const view = home([own("lim", { status: "quota_blocked", needs_attention: "quota_blocked" })], placesConversations(NOW), { onLimit, onOpenCleanup, thisMac });
    const needs = await view.findByTestId("home-needs");
    await waitFor(() => expect(needs.querySelector("[data-first='true']")?.textContent).toContain("Migrate the billing webhooks"));
    const first = needs.querySelector<HTMLElement>("[data-first='true']")!;
    // D-118's card: who and where first ("Claude app · Work Max  payments-api").
    expect(first.textContent).toContain("Claude app · Work Max");
    expect(first.textContent).toContain("payments-api");
    // AJ-E3405: it waits on you with no open ask: its primary replies.
    expect(within(first).getByRole("button", { name: /^Reply to/ })).toBeTruthy();
    expect(within(first).getByRole("button", { name: /^Switch account/ })).toBeTruthy();
    const limit = view.getByTestId("home-need-limit");
    fireEvent.click(within(limit).getByRole("button", { name: /^Switch account/ }));
    expect(onLimit).toHaveBeenCalledWith("lim");
    // D-118: the pinned zone holds L2 and L3 only: the review is the
    // feed's Finished filter, the leftovers the top bar's Clean up.
    expect(view.queryByTestId("home-need-leftovers")).toBeNull();
    expect(onOpenCleanup).not.toHaveBeenCalled();
    expect(view.getByTestId("home-heading").textContent).toBe("3 need you: 3 sessions");
    expect(within(view.getByTestId("home-needs-now-section")).getByTestId("section-count").textContent).toBe("3");
    expect(view.getByTestId("home-counts").textContent).toContain("2 to review");
  });

  it("a session's need opens its quick reply (AJ-E3405); its ↗ (and ⌘↩) goes to its app, and only while it's open", async () => {
    const reply = vi.spyOn(quick, "openQuickReply").mockImplementation(() => undefined);
    const goToConversation = vi.fn();
    const openConversation = vi.fn();
    seams().__AIJ_FIXTURE__ = { conversations: placesConversations(NOW) };
    needsFor({ sessions: [own("aj", { status: "waiting_user", needs_attention: "waiting_user" })], conversations: placesConversations(NOW), accounts: ACCOUNTS });
    const view = render(
      <ConversationsProvider>
        <ActionHostProvider host={{ goToConversation, openConversation }}>
          <HomeScreen sessions={[own("aj", { status: "waiting_user", needs_attention: "waiting_user" })]} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} />
        </ActionHostProvider>
      </ConversationsProvider>,
    );
    const needs = await view.findByTestId("home-needs");
    await waitFor(() => expect(needs.querySelector("[data-first='true']")?.textContent).toContain("Migrate the billing webhooks"));
    const first = needs.querySelector<HTMLElement>("[data-first='true']")!;
    fireEvent.click(within(first).getByRole("button", { name: /^Reply to/ }));
    expect(reply).toHaveBeenCalledWith(expect.objectContaining({ kind: "conversation", id: "outside-3" }));
    expect(openConversation).not.toHaveBeenCalled();
    expect(goToConversation).not.toHaveBeenCalled();
    // Always shown on a need, named for where it goes.
    const arrow = within(first).getByRole("button", { name: "Go to it in Claude app · Work Max" });
    fireEvent.click(arrow);
    expect(goToConversation).toHaveBeenCalledTimes(1);
    expect(openConversation).not.toHaveBeenCalled();
    fireEvent.keyDown(within(first).getByRole("button", { name: /^Reply to/ }), { key: "Enter", metaKey: true });
    expect(goToConversation).toHaveBeenCalledTimes(2);
    // AI Juggler's own session: its page is where it runs, so no ↗.
    // Named by the shared short name (never "main", the rc12 walk; D-96:
    // by its facts, folder · when it started; D-103.8: never its Account).
    const own_ = [...needs.querySelectorAll<HTMLElement>("[data-home-item]")].find((item) => /ai-juggler · started /.test(item.textContent ?? ""))!;
    expect(own_).toBeTruthy();
    expect(within(own_).queryByRole("button", { name: /^Go to it/ })).toBeNull();
    reply.mockRestore();
  });

  it("each App carries its Account's runway; the way to measure one that isn't (0.5.8: no Runway by account card)", async () => {
    // 0.4.4: Measure its limits asks the tool here (D-39), when it's on.
    seams().__AIJ_PROBE__ = { "claude-work": { offered: true, state: "on", last_run_ms: null, last_outcome: null } };
    const view = home([], []);
    const card = await view.findByTestId("home-apps");
    expect(view.queryByTestId("home-runway")).toBeNull();
    expect(view.queryByText("Runway by account")).toBeNull();
    await waitFor(() => expect(within(card).getAllByTestId("home-app-runway").length).toBeGreaterThanOrEqual(2));
    const work = within(card).getAllByTestId("home-app-cli").find((row) => row.textContent?.includes("Work Max"))!;
    expect(within(work).getByTestId("home-app-runway").textContent).toContain("Limits not measured yet");
    await waitFor(() => expect(within(work).getByRole("button", { name: /^Measure its limits/ })).toBeTruthy());
    // The preview's Personal isn't signed in: it says so, with Sign in, never a figure.
    const personal = within(card).getAllByTestId("home-app-cli").find((row) => row.textContent?.includes("Personal"))!;
    expect(within(personal).getByTestId("home-app-runway").textContent).toMatch(/^Not signed in/);
  });

  it("the pinned zone and the feed share the left column; Your apps (with each App's runway) the right (D-118 R1)", async () => {
    const ended = own("done", { status: "finished", last_activity_ms: NOW - 60_000 });
    const view = home([own("f1", { status: "failed" }), ended], []);
    const main = await view.findByTestId("home-main");
    expect(main.contains(await view.findByTestId("home-needs-now-section"))).toBe(true);
    expect(main.contains(view.getByTestId("home-feed"))).toBe(true);
    const side = view.getByTestId("home-side");
    expect(side.tagName).toBe("ASIDE");
    expect(side.getAttribute("aria-label")).toBe("Apps and runway");
    expect(side.contains(await view.findByTestId("home-apps"))).toBe(true);
    expect(view.queryByTestId("home-recent")).toBeNull();
  });

  it("0.5.10: the right column's toggle is inside it, starting Your apps' heading row; hidden, its edge carries it at its top; never in Home's header", async () => {
    const view = home([own("f1", { status: "failed" })], []);
    const side = await view.findByTestId("home-side");
    const toggle = await within(side).findByTestId("side-toggle");
    expect(toggle.closest("[data-side-panel='home']")).toBe(side);
    // The first thing in the heading row of the column's first section.
    const row = view.getByTestId("home-apps-section").firstElementChild!;
    expect(row.firstElementChild).toBe(toggle);
    expect(view.getAllByTestId("side-toggle")).toHaveLength(1);
    expect(view.getByTestId("home-head").querySelector("[data-side-toggle]")).toBeNull();
    fireEvent.click(toggle);
    const edge = await view.findByTestId("side-edge");
    expect(edge.firstElementChild).toBe(within(edge).getByTestId("side-edge-toggle"));
    expect(view.queryByTestId("side-toggle")).toBeNull();
    fireEvent.click(within(edge).getByTestId("side-edge-toggle"));
    expect(await within(await view.findByTestId("home-side")).findByTestId("side-toggle")).toBeTruthy();
  });

  it("lays the two columns out as AJ-E3701 R1 sizes them: the feed minmax(480px, 1fr) read at 720 px at most, the right clamp(320px, 30%, 400px), each its own scroller with the scroll-edge line; the title inside the edge-to-edge reading column (J33)", async () => {
    const spy = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 1016, height: 800, top: 0, left: 0, right: 1016, bottom: 800, x: 0, y: 0, toJSON: () => ({}) });
    const view = home([], placesConversations(NOW));
    expect((await view.findByTestId("home")).dataset.layout).toBe("columns");
    const columns = view.getByTestId("home-columns");
    const classes = (node: Element) => (node.getAttribute("class") ?? "").split(/\s+/);
    expect(classes(columns)).toEqual(expect.arrayContaining(["grid", "grid-cols-[minmax(480px,1fr)_clamp(320px,30%,400px)]"]));
    const main = view.getByTestId("home-main");
    const side = view.getByTestId("home-side-scroll");
    for (const column of [main, side]) expect(classes(column)).toEqual(expect.arrayContaining(["overflow-y-auto", "overscroll-contain", "scroll-edge", "min-h-0"]));
    expect(classes(main.firstElementChild!)).toContain("max-w-[720px]");
    // J33 (the approved mock): the reading column holds the title over the
    // feed, at the same measure; Home asks for the work area's whole room.
    const reading = view.getByTestId("home-reading");
    expect(classes(reading).filter((name) => name === "reading" || name.startsWith("rounded"))).toEqual(["reading"]);
    expect(reading.contains(view.getByTestId("home-heading")) && reading.contains(main)).toBe(true);
    expect(classes(view.getByTestId("home-head").firstElementChild!)).toContain("max-w-[720px]");
    expect(side.contains(view.getByTestId("home-side"))).toBe(true);
    spy.mockRestore();
  });

  it("under 860 px of main area the right column folds to its edge beside the feed, never stacked under it, keeping Your apps' icons; the edge floats the column (AJ-E2114 R2, H17)", async () => {
    const spy = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 816, height: 800, top: 0, left: 0, right: 816, bottom: 800, x: 0, y: 0, toJSON: () => ({}) });
    const view = home([], placesConversations(NOW));
    const root = await view.findByTestId("home");
    expect(root.dataset.layout).toBe("narrow");
    expect(view.getByTestId("home-columns").dataset.side).toBe("collapsed");
    expect(view.queryByTestId("home-side-link")).toBeNull();
    // The column isn't drawn under the feed: only its edge, beside it.
    expect(view.queryByTestId("home-side")).toBeNull();
    const edge = view.getByTestId("side-edge");
    expect(edge.dataset.page).toBe("home");
    // Its App icons stay one click away, upright, every one in full colour (PAT-COLOR-4).
    const icons = await within(edge).findByTestId("home-apps-strip");
    expect(await within(icons).findAllByTestId("home-app-tile")).not.toHaveLength(0);
    expect(Array.from(icons.querySelectorAll("*")).filter((element) => /\bopacity-/.test(element.getAttribute("class") ?? ""))).toEqual([]);
    // Folded, the edge's toggle is the one control (no header toggle beside it).
    const toggle = within(edge).getByTestId("side-edge-toggle");
    expect(view.queryByTestId("side-toggle")).toBeNull();
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(toggle);
    const float = await view.findByTestId("side-float");
    expect(await within(float).findByTestId("home-apps")).toBeTruthy();
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    // Floated, its own × closes it, inside it; no second toggle anywhere.
    expect(float.contains(within(float).getByTestId("side-float-close"))).toBe(true);
    expect(view.queryByTestId("side-toggle")).toBeNull();
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(view.queryByTestId("side-float")).toBeNull());
    spy.mockRestore();
  });

  it("the edge's icons keep the list's order: a running App with nothing open among the running, then after a divider what isn't running, every icon in full colour (PAT-COLOR-4)", async () => {
    const place = (id: string, instance: string, pid: number | null) => ({ id, app_id: "claude-app", app: "Claude", instance, profile: instance, label: `Claude · ${instance}`, app_pid: pid, lost: false, keep_alive: false, paused: null, account_id: null, seen_ms: NOW, cannot_start: null, recent: [], found: false });
    seams().__AIJ_PLACES__ = { places: [place("app:claude-app:/p/Down", "Down", null), place("app:claude-app:/p/Up", "Up", 4242)] };
    const narrow = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 600, height: 800, top: 0, left: 0, right: 600, bottom: 800, x: 0, y: 0, toJSON: () => ({}) });
    const view = home([], []);
    const icons = await view.findByTestId("home-apps-strip");
    await waitFor(() => expect(within(icons).getByRole("button", { name: /Start Claude.*Down/ })).toBeTruthy());
    const up = within(icons).getByRole("button", { name: /Go to Claude.*Up/ }).closest("li")!;
    const down = within(icons).getByRole("button", { name: /Start Claude.*Down/ }).closest("li")!;
    expect(up.getAttribute("data-group")).toBeNull();
    expect(down.getAttribute("data-group")).toBe("not-running");
    expect(up.compareDocumentPosition(down) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(down.className).toContain("border-t");
    expect(up.className).not.toContain("border-t");
    expect(Array.from(icons.querySelectorAll("*")).filter((element) => /\bopacity-/.test(element.getAttribute("class") ?? ""))).toEqual([]);
    narrow.mockRestore();
  });

  it("nothing needs you: the title says so, with no empty zone or card", async () => {
    const view = home([own("r")], []);
    await waitFor(() => expect(view.getByTestId("home-heading").textContent).toBe("All clear — nothing needs you"));
    expect(view.queryByTestId("home-needs")).toBeNull();
    // 2026-11-16: no "Needs you now" zone at all; the title said it.
    expect(view.queryByTestId("home-needs-now-section")).toBeNull();
    expect(view.queryByRole("region", { name: /Needs you now/ })).toBeNull();
    expect(view.queryByText("Nothing needs you")).toBeNull();
    expect(view.queryByTestId("home-this-mac")).toBeNull();
    // Kept so the next look's skeleton doesn't hold an empty place (D-103.6).
    expect(keptShape(NEEDS_PLACE)).toEqual({ rows: 0, height: 0 });
  });

  it("the feed's filters never hide the pinned zone (AJ-E3702 R2): every tab and state chip leaves Needs you now as it was", async () => {
    Reflect.set(window, "__AIJ_FEED__", [feedItem({ id: "l:done", at_ms: NOW - 60_000, kind: "finished", category: "finished", level: 1, coalesce: "s:done", subject: "Done one", target: { session_id: "done" } })]);
    const view = home([own("ask", { status: "waiting_user", needs_attention: "waiting_user" })], []);
    const zone = await view.findByRole("region", { name: /Needs you now/ });
    await waitFor(() => expect(within(zone).getByTestId("home-needs").textContent).not.toBe(""));
    const needs = () => within(zone).getByTestId("home-needs").textContent;
    const before = needs();
    const filters = await view.findByTestId("feed-filters");
    for (const name of ["Tasks", "This Mac", "Sessions"]) {
      fireEvent.click(within(filters).getByRole("button", { name }));
      expect(within(filters).getByRole("button", { name }).getAttribute("aria-pressed")).toBe("true");
      expect(view.getByRole("region", { name: /Needs you now/ })).toBe(zone);
      expect(needs()).toBe(before);
    }
    fireEvent.click(within(filters).getByTestId("feed-state-failed"));
    expect(view.getByRole("region", { name: /Needs you now/ })).toBe(zone);
    expect(needs()).toBe(before);
  });

  it("a resolved need leaves the zone, and the feed keeps its quiet history line (AJ-E3702 R2)", async () => {
    const asking = own("ask", { status: "waiting_user", needs_attention: "waiting_user", title: "Cart endpoints" });
    Reflect.set(window, "__AIJ_FEED__", [feedItem({ id: "n:answered", at_ms: NOW - 30_000, kind: "answered", category: "sessions", level: 0, coalesce: "s:ask", subject: "Cart endpoints", facts: { need: "asks" }, target: { session_id: "ask" } })]);
    const view = home([asking], []);
    const zone = await view.findByRole("region", { name: /Needs you now/ });
    expect(within(zone).getByTestId("home-needs").textContent).not.toBe("");
    // Answered: the backend's Needs you no longer holds it.
    const { refreshPaged } = await import("../lib/paged");
    needsFor({ sessions: [own("ask")], conversations: [], accounts: ACCOUNTS, thisMac: null });
    view.rerender(
      <ConversationsProvider>
        <HomeScreen sessions={[own("ask")]} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} />
      </ConversationsProvider>,
    );
    await act(async () => refreshPaged("notices:needs"));
    await waitFor(() => expect(view.queryByRole("region", { name: /Needs you now/ })).toBeNull());
    // The history line stays, calm (level 0), in the stream.
    const card = (await view.findAllByTestId("feed-card")).find((one) => one.getAttribute("data-kind") === "answered");
    expect(card?.getAttribute("data-level")).toBe("0");
    // Its session named as Home names it (the rail's one rule), the story what came of it.
    expect(within(card!).getByTestId("feed-sentence").textContent).toMatch(/^You answered .+ — it's moving again\.$/);
    expect(card!.querySelector(".level-mark")).toBeNull();
  });

  it("a need keeps the zone in its place, over the feed", async () => {
    const view = home([own("ask", { status: "waiting_user", needs_attention: "waiting_user" })], []);
    const zone = await view.findByRole("region", { name: /Needs you now/ });
    expect(view.getByTestId("home-main").firstElementChild!.firstElementChild).toBe(zone);
    expect(zone.contains(await view.findByTestId("home-needs"))).toBe(true);
  });
});
