/**
 * AJ-E1520 vitest — a session page's Subagents tab (0.2: shown only when
 * it started some subagents or sessions). The one line of counts, what
 * works now first and what finished by day, the search, type, order and
 * Needs attention sent as the query, a skeleton at once, a subagent's own page (and
 * Esc back), its conversation, the Usage tab's line, and the session's
 * quiet line to the tab.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/subagents";
import type { SubagentDetailInfo, SubagentsInfo } from "../../lib/ipc/subagents";
import { forgetPaged } from "../../lib/paged";
import { pageTabs } from "../registry";
import { SubagentsTab } from "./SubagentsTab";
import { useHasSubagents, useHeardSubagentCounts } from "./useSubagents";
import { ConversationSubagents, SessionNotes } from "../../components/SessionNotes";
import { ActionHostProvider } from "../../components/ItemMenu";
import { countWords } from "../../lib/subagents";
import { MOCK_SESSIONS } from "../../preview/fixtures";
import { pick } from "../../test/pick";
import { seedTurn } from "../../preview/conversation-feed";
import { resetConversationStore } from "../../lib/conversation-store";
import { NOW, TREE, agent, listed, model, row, section, sessionRow, started } from "./subagents.test-kit";
import { BASE, FOLLOW_MS } from "../subagents/useSubagentRows";
import { ResultBox } from "../subagents/DetailBoxes";

afterEach(() => {
  resetConversationStore();
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  forgetPaged();
});


describe("AJ-E1520 the Subagents tab", () => {
  it("shows only when the session started some, for any session page", () => {
    expect(pageTabs("session", { hasSubagents: true }).map((tab) => tab.id)).toContain("subagents");
    expect(pageTabs("session", {}).map((tab) => tab.id)).not.toContain("subagents");
    expect(pageTabs("conversation", { hasSubagents: true }).map((tab) => tab.id)).toEqual(["overview", "subagents"]);
  });

  it("the page asks once whether there are any (the summary's count), and a tool that keeps none hides it", async () => {
    const list = vi.spyOn(ipc, "subagentsList").mockResolvedValueOnce(listed(TREE)).mockResolvedValueOnce({ ...listed([]), state: "unsupported", reason: "No record." });
    const Probe = ({ id }: { id: string }) => <span data-testid="has">{String(useHasSubagents("work", id, false))}</span>;
    const view = render(<Probe id="c1" />);
    await waitFor(() => expect(screen.getByTestId("has").textContent).toBe("true"));
    expect(list).toHaveBeenCalledWith("work", "c1", { cursor: null, limit: 100 }, BASE);
    view.rerender(<Probe id="c2" />);
    await waitFor(() => expect(list).toHaveBeenCalledTimes(2));
    expect(screen.getByTestId("has").textContent).toBe("false");
  });

  it("says who works first: the session at the root, what works now, then what finished by day, with lines for who started whom", async () => {
    let answer: (info: SubagentsInfo) => void = () => undefined;
    vi.spyOn(ipc, "subagentsList").mockImplementation(() => new Promise((resolve) => (answer = resolve)));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect(screen.getByTestId("subagents-loading")).toBeTruthy();
    await act(async () => answer(listed(TREE)));
    expect(screen.getByTestId("subagents-summary").textContent).toBe("1 working now·3 subagents");
    expect(screen.getByTestId("subagents-share").textContent).toBe("Its subagents used 41% of this session's tokens.");
    const root = screen.getByTestId("tree-root");
    expect(root.textContent).toBe("This sessionMain agentWorking");
    expect(screen.getAllByTestId("tree-heading").map((h) => h.textContent)).toEqual(["Working now1", "Finished43"]);
    const days = screen.getAllByTestId("tree-day");
    expect(days.map((day) => day.getAttribute("data-open"))).toEqual(["true", "false"]);
    expect(days[0]!.textContent).toContain("Today");
    // Only the failures are red.
    expect(within(days[0]!).getByText("1 failed").className).toContain("text-danger");
    expect(within(days[0]!).getByTestId("tree-day-counts").textContent).toBe("1 failed of 2");
    expect(within(days[1]!).getByTestId("tree-day-counts").textContent?.trim()).toBe("41 done");
    const rows = screen.getAllByTestId("subagent-row");
    expect(rows.map((r) => r.getAttribute("data-status"))).toEqual(["running", "failed", "done"]);
    // One whose parent still works says who started it.
    expect(within(rows[1]!).getByTestId("row-started-by").textContent).toBe("started by Audit the cart store");
    expect(within(rows[0]!).getByTestId("subagent-status").textContent).toBe("Working");
    expect(rows[0]!.textContent).toContain("412k");
    expect(rows[0]!.textContent).toContain("Haiku 4.5");
    // The tag is the type its tool names, else "Subagent".
    expect(within(rows[0]!).getByTestId("row-kind").textContent).toBe("General purpose");
    expect(within(rows[1]!).getByTestId("row-kind").textContent).toBe("Explore");
    expect(screen.getByRole("treegrid", { name: "Subagents and sessions" })).toBeTruthy();
    // The user asked none of them.
    expect(screen.getByTestId("subagents-view").textContent).not.toContain("You asked");
  });

  it("tags a row with the type its tool names, and one with no type as Subagent", async () => {
    const typed = row(agent("t1", { kind: "frontend-worker", status: "running", ended_ms: null }));
    const plain = row(agent("t2", { kind: null, status: "running", ended_ms: null }));
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([section("working", 2), typed, plain]));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    const rows = await screen.findAllByTestId("subagent-row");
    expect(rows.map((r) => within(r).getByTestId("row-kind").textContent)).toEqual(["Frontend worker", "Subagent"]);
  });

  it("a started session shows with its own subagents under it, and opens its own page; its subagent opens in its session", async () => {
    const kid = started("kid", { title: "Finish the batch", tokens: 900_000 });
    const inner = agent("k1", { status: "running", ended_ms: null, task: "Check the build", session: { account_id: "work", conversation_id: "kid", title: "Finish the batch" } });
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([section("working", 2), sessionRow(kid, true), row(inner, [false], true)]));
    const read = vi.spyOn(ipc, "subagentsDetail");
    const openConversationById = vi.fn();
    render(
      <ActionHostProvider host={{ openConversationById }}>
        <SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />
      </ActionHostProvider>,
    );
    const session = await screen.findByTestId("session-row");
    expect(session.textContent).toContain("Finish the batch");
    expect(within(session).getByTestId("row-kind").textContent).toBe("Session");
    expect(within(session).getByTestId("session-state").textContent).toBe("Working");
    const under = screen.getByTestId("subagent-row");
    expect(Number(under.getAttribute("data-depth"))).toBe(Number(session.getAttribute("data-depth")) + 1);
    expect(screen.getByTestId("subagents-summary").textContent).toBe("2 working now·1 session");
    fireEvent.click(within(session).getByTestId("session-open"));
    expect(openConversationById).toHaveBeenCalledWith("work", "kid", null);
    fireEvent.click(under);
    await waitFor(() => expect(read).toHaveBeenCalledWith("work", "kid", "k1"));
  });

  it("Time is how long each row has run, a session's as a subagent's; when it was last active is in its hint", async () => {
    const kid = started("kid", { duration_ms: 3 * 3_600_000, last_activity_ms: NOW - 60_000 });
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([section("working", 2), sessionRow(kid), row(agent("n1", { status: "running", ended_ms: null, duration_ms: 120_000 }), [], true)]));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    const session = await screen.findByTestId("session-row");
    const time = within(session).getByTestId("row-time");
    expect(time.textContent).toBe("3h00m");
    expect(time.getAttribute("title")).toContain("Last active 1 min ago");
    expect(within(screen.getByTestId("subagent-row")).getByTestId("row-time").textContent).toBe("2m");
    cleanup();
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([section("finished", 1), sessionRow(started("old", { duration_ms: null, last_activity_ms: null, state: null, live: false }))]));
    forgetPaged();
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect(within(await screen.findByTestId("session-row")).getByTestId("row-time").textContent).toBe("—");
  });

  it("one whose parent isn't on record says so, never a guess", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([section("working", 1), row(agent("d2", { status: "running", ended_ms: null, depth: 2, parent_unrecorded: true }), [], true)]));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect((await screen.findByTestId("row-started-by")).textContent).toBe("started by a subagent, which one isn't recorded");
  });

  it("sends Needs attention, the search, type, order and opened days as the query", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const list = vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    await screen.findAllByTestId("subagent-row");
    const last = () => list.mock.calls[list.mock.calls.length - 1]![3]!;
    fireEvent.click(screen.getByRole("radio", { name: "Needs attention 1" }));
    await waitFor(() => expect(last().view).toBe("attention"));
    fireEvent.click(screen.getByRole("radio", { name: "All" }));
    fireEvent.change(screen.getByTestId("subagents-search"), { target: { value: "file:tax.ts" } });
    await act(async () => vi.advanceTimersByTime(250));
    await waitFor(() => expect(last().search).toBe("file:tax.ts"));
    pick(screen.getByTestId("subagents-sort"), "Most tokens");
    await waitFor(() => expect(last().sort).toBe("tokens"));
    pick(screen.getByTestId("subagents-type"), "Explore");
    await waitFor(() => expect(last().kind).toBe("Explore"));
    fireEvent.click(screen.getAllByTestId("tree-day")[1]!);
    await waitFor(() => expect(last().open).toEqual(["day:2026-10-19"]));
  });

  it("never an empty list while something works or has: the last one ending with the tab open leaves what finished", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const ended = [section("finished", 1), section("day:2026-10-21", 1), row(agent("a1", { task: "Audit the cart store" }), [], true)];
    vi.spyOn(ipc, "subagentsList").mockResolvedValueOnce(listed([section("working", 1), row(agent("a1", { status: "running", ended_ms: null, task: "Audit the cart store" }), [], true)])).mockResolvedValue(listed(ended));
    render(<SubagentsTab model={{ ...model, conversationId: "c-run" }} title="Fix the cart totals" visible now={NOW} />);
    expect((await screen.findByTestId("subagents-summary")).textContent).toBe("1 working now·1 subagent");
    await act(async () => vi.advanceTimersByTime(FOLLOW_MS + 100));
    await waitFor(() => expect(screen.getByTestId("subagents-summary").textContent).toBe("1 subagent"));
    expect(screen.queryByTestId("subagents-none-match")).toBeNull();
    expect(screen.getByTestId("subagent-row").textContent).toContain("Audit the cart store");
    expect(screen.getByRole("radio", { name: "All" }).getAttribute("aria-checked")).toBe("true");
  });

  it("0.3.4: Needs attention's parts are each said, and it says plainly when nothing needs any", async () => {
    const summary = { ...listed(TREE).summary, failed: 18, stopped: 1, unknown: 1, attention: 20 };
    vi.spyOn(ipc, "subagentsList").mockImplementation((_a, _c, _p, query) => Promise.resolve({ ...listed(query?.view === "attention" ? [] : TREE), summary }));
    render(<SubagentsTab model={{ ...model, conversationId: "c-done" }} title="Fix the cart totals" visible now={NOW} />);
    const toggle = await screen.findByRole("radio", { name: "Needs attention 20" });
    expect(toggle.getAttribute("title")).toBe("18 failed, 1 stopped, 1 with no recorded end");
    fireEvent.click(toggle);
    expect((await screen.findByTestId("subagents-none-match")).textContent).toContain("Nothing needs your attention.");
  });

  it("a subagent's page: its task, result, work, usage, processes and how to stop it; Esc goes back", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    const detail: SubagentDetailInfo = {
      state: "shown",
      reason: null,
      agent: agent("n1", { parent: "a1", status: "running", ended_ms: null, duration_ms: 60_000 }),
      chain: [{ id: "a1", title: "Audit the cart store" }],
      prompt: "Find every place the cart reads tax rates.",
      result: null,
      failure: null,
      messages_off: false,
      asked: "fix the totals",
      tools: { total: 38, reads: 12, searches: 9, commands: 6, edits: 4, other: 7 },
      lines: { added: 120, removed: 34 },
      files: ["/w/app/tax.ts", "/w/app/cart/store.ts", "/w/app/a.ts", "/w/app/b.ts", "/w/app/c.ts", "/w/app/d.ts"],
      files_total: 6,
      children: [],
      children_total: 0,
      tokens: { input: 1_000, output: 2_000, cache_read: 18_000, cache_write: 1_000, reasoning: 0 },
      counted: "in_session",
      cost_usd: 0.04,
      share_pct: 0.6,
      processes: [{ key: "p:9:1", pid: 9, name: "node (vite)", command: "", rss_bytes: 212_000_000, cpu_pct: 3, alive: true }],
      process_session: "c1",
      commands: 6,
      stop_hint: "In Claude Code: /tasks, select it, press x.",
      worktree: null,
      branch: null,
      stopped_by_user: null,
      tool: "Claude Code",
    };
    const read = vi.spyOn(ipc, "subagentsDetail").mockResolvedValue(detail);
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    fireEvent.click((await screen.findAllByTestId("subagent-row"))[1]!);
    expect((await screen.findByTestId("subagent-title")).textContent).toBe("Task n1");
    expect(read).toHaveBeenCalledWith("work", "c1", "n1");
    // The breadcrumb starts at the session, by its own title.
    expect(screen.getByRole("navigation", { name: "Where you are" }).textContent).toMatch(/^Fix the cart totals›Subagents›/);
    expect(screen.getByTestId("subagent-detail-status").textContent).toBe("Working · 1m");
    expect(screen.getByTestId("subagent-prompt").textContent).toBe("Find every place the cart reads tax rates.");
    // What the main agent was doing: never as if the user asked it.
    expect(screen.getByTestId("subagent-main-task").textContent).toBe("What the main agent was working on: fix the totals");
    expect(screen.getByTestId("subagent-result-box").textContent).toContain("It's still running.");
    const work = screen.getByTestId("subagent-work-box").textContent!;
    expect(work).toContain("38 · 12 reads · 9 searches · 6 commands · 4 edits · 7 other");
    expect(work).toContain("+120 −34");
    expect(work).toContain("tax.ts, store.ts, a.ts, b.ts, c.ts, +1 more");
    expect(screen.getByTestId("subagent-usage-box").textContent).toContain("~$0.04");
    expect(screen.getByTestId("subagent-usage-box").textContent).toContain("0.6%");
    expect(screen.getByTestId("subagent-stop-box").textContent).toContain("/tasks, select it, press x");
    const asked: string[] = [];
    const hear = (event: Event) => asked.push(String((event as CustomEvent<string>).detail));
    window.addEventListener("aij:page-tab", hear);
    fireEvent.click(screen.getByTestId("subagent-process"));
    window.removeEventListener("aij:page-tab", hear);
    expect(asked).toEqual(["processes"]);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(await screen.findByTestId("session-subagents")).toBeTruthy();
  });

  it("from a subagent's page, its conversation, and back", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    vi.spyOn(ipc, "subagentsDetail").mockResolvedValue({ ...(await ipc.subagentsDetail("x", "y", "z")), state: "shown", agent: agent("a2") });
    const read = vi.spyOn(ipc, "subagentsFollow").mockResolvedValue({
      state: "shown",
      subscription: 4,
      generation: 1,
      revision: 1,
      layout: "stretches",
      earlier: null,
      status: null,
      skipped: 0,
      turns: [seedTurn({ speaker: "you", text: "Review it" }, 0)],
    });
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    fireEvent.click((await screen.findAllByTestId("subagent-row"))[2]!);
    fireEvent.click(await screen.findByTestId("subagent-open-conversation"));
    await waitFor(() => expect(screen.getAllByTestId("last-turn")).toHaveLength(1));
    expect(read.mock.calls[0]!.slice(0, 4)).toEqual(["work", "c1", "a2", 30]);
    fireEvent.click(screen.getByTestId("subagent-back"));
    expect(await screen.findByTestId("subagent-detail")).toBeTruthy();
  });

  it("a tool that keeps none says why, and a long session says it is still reading", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValueOnce({ ...listed([]), state: "unsupported", reason: "This tool keeps no record of its subagents." });
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect((await screen.findByTestId("subagents-unlisted")).textContent).toBe("This tool keeps no record of its subagents.");
    cleanup();
    forgetPaged();
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE, { reading: true, conversations_note: "Kimi Code keeps it as a journal." }));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect(await screen.findByTestId("subagents-reading")).toBeTruthy();
    expect(screen.getByTestId("subagents-note").textContent).toContain("journal");
  });

  it("with none, says so in the session's words, with no bar of dead controls", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed([]));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    expect((await screen.findByTestId("subagents-empty")).textContent).toBe("This session hasn't started any subagents or sessions.");
    expect(screen.queryByTestId("subagents-toolbar")).toBeNull();
  });
});

describe("AJ-E1520 the session's line to its Subagents tab", () => {
  const Page = ({ conversation }: { conversation: string }) => {
    const session = { ...MOCK_SESSIONS[0]!, conversation_id: conversation };
    useHasSubagents(session.account_id, conversation, false);
    return <SessionNotes session={session} live now={NOW} />;
  };

  it("says the tab's own counts from its one read, and opens the tab", async () => {
    const list = vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    const shown: string[] = [];
    const hear = (event: Event) => shown.push(String((event as CustomEvent<string>).detail));
    window.addEventListener("aij:page-tab", hear);
    render(<Page conversation="c-line-1" />);
    const line = await screen.findByTestId("session-subagents-line");
    expect(line.textContent).toBe("1 working now · 3 subagents› Subagents");
    expect(list).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByRole("button", { name: "Open its subagents: 1 working now · 3 subagents" }));
    window.removeEventListener("aij:page-tab", hear);
    expect(shown).toEqual(["subagents"]);
  });

  it("is quiet when there are none, or before they are read", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue({ ...listed([]), summary: { ...listed([]).summary, share_pct: null } });
    const Counts = () => <span data-testid="heard">{JSON.stringify(useHeardSubagentCounts(MOCK_SESSIONS[0]!.account_id, "c-line-2"))}</span>;
    render(
      <>
        <Counts />
        <Page conversation="c-line-2" />
      </>,
    );
    expect(screen.getByTestId("heard").textContent).toBe("null");
    await waitFor(() => expect(screen.getByTestId("heard").textContent).not.toBe("null"));
    expect(countWords(listed([]).summary)).toBe("");
    expect(screen.queryByTestId("session-subagents-line")).toBeNull();
  });

  it("0.3.4 (D-48): another app's session page says it too, inline, and the line opens the tab", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    const Outside = () => {
      useHasSubagents("work", "c-outside", true);
      return <ConversationSubagents accountId="work" conversationId="c-outside" />;
    };
    render(<Outside />);
    const line = await screen.findByTestId("session-subagents-line");
    expect(line.tagName).toBe("SPAN");
    expect(line.textContent).toContain("1 working now · 3 subagents");
    expect(within(line).getByRole("button", { name: "Open its subagents: 1 working now · 3 subagents" })).toBeTruthy();
  });
});

// 0.5.1 F85 (PAT-COLOR-2, PAT-SURF-1, as F59/F66): a failed subagent's
// reason is a tone card with a red mark and its words in ink: no red fill
// behind the words, no red outline.
describe("a failed subagent's Result (F85)", () => {
  it("is a tone card with a red mark, words in ink, no fill or outline of red", () => {
    const detail: SubagentDetailInfo = {
      state: "shown",
      reason: null,
      agent: agent("n1", { status: "failed" }),
      chain: [],
      prompt: null,
      result: null,
      failure: "The diff it was asked to review no longer exists.",
      messages_off: false,
      asked: null,
      tools: { total: 0, reads: 0, searches: 0, commands: 0, edits: 0, other: 0 },
      lines: { added: 0, removed: 0 },
      files: [],
      files_total: 0,
      children: [],
      children_total: 0,
      tokens: { input: 0, output: 0, cache_read: 0, cache_write: 0, reasoning: 0 },
      counted: "in_session",
      cost_usd: null,
      share_pct: null,
      processes: [],
      process_session: null,
      commands: 0,
      stop_hint: null,
      worktree: null,
      branch: null,
      stopped_by_user: null,
      tool: "Claude Code",
    };
    render(<ResultBox detail={detail} />);
    const card = screen.getByTestId("subagent-failure");
    expect(card.textContent).toBe("The diff it was asked to review no longer exists.");
    expect(card.className).toContain("bg-surface-2");
    expect(card.className).toContain("text-ink");
    expect(card.className).not.toMatch(/danger|border/);
    const mark = screen.getByTestId("subagent-failure-mark");
    expect(mark.getAttribute("data-level")).toBe("3");
    expect(mark.getAttribute("aria-hidden")).toBe("true");
  });
});
