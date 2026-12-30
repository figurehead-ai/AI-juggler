/**
 * 0.3.4: the Overview's switcher. Beside a session's conversation, on its
 * left: who works for it now (its subagents and the sessions it started)
 * and the latest that finished, from the Subagents tab's own read; one click shows that conversation in place, Esc (or Back)
 * comes back, and the session's own pane is never unmounted meanwhile (a
 * terminal is never rebuilt). Nothing besides the conversation: no list.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as subagents from "../../lib/ipc/subagents";
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";
import type { SessionModel } from "./model";
import { resetConversationStore } from "../../lib/conversation-store";
import { ConversationsProvider } from "../../lib/conversations";
import { ActionHostProvider } from "../../components/ItemMenu";
import { placesConversations } from "../../preview/places";
import { clearSeams, setSeam } from "../../test/fixtures";
import { agent as anAgent, listed, row, section, sessionRow, started as aSession } from "./subagents.test-kit";
import { ConversationSwitcher } from "./ConversationSwitcher";
import { markHasSubagents } from "./useSubagents";

afterEach(() => {
  resetConversationStore();
  cleanup();
  vi.restoreAllMocks();
});

const NOW = Date.now();

const model: SessionModel = {
  tool: "claude-code",
  profileId: "work",
  profileLabel: "Work",
  conversationId: "c1",
  sessionId: "s1",
  title: "Fix the totals",
  live: true,
  places: [],
  state: { words: "Working", tone: "live", asks: false, working: true, since: NOW },
  viewedMs: null,
  cwd: "/w/app",
  model: null,
} as unknown as SessionModel;

const agent = (id: string, status: string, task: string) => anAgent(id, { status, task, kind: "Explore", ended_ms: status === "running" ? null : NOW });

/** What the page's one read answers: these working, these finished. */
function seed(working: SubagentRowInfo[], finished: SubagentRowInfo[], summary: Partial<ReturnType<typeof listed>["summary"]> = {}) {
  const items = [...(working.length > 0 ? [section("working", working.length), ...working] : []), ...(finished.length > 0 ? [section("finished", finished.length), section("day:2026-10-21", finished.length), ...finished] : [])];
  const info = listed(items);
  const list = vi.spyOn(subagents, "subagentsList").mockResolvedValue({ ...info, summary: { ...info.summary, ...summary } });
  vi.spyOn(subagents, "subagentsFollow").mockResolvedValue({ state: "none", subscription: null, generation: 0, revision: 0, layout: "stretches", turns: [], earlier: null, status: null, skipped: 0 });
  return list;
}

const kid = (extra: Partial<StartedSessionInfo> = {}) => sessionRow(aSession("kid", { title: "Nightly: skip docs-only", last_activity_ms: NOW - 60_000, ...extra }));

describe("0.3.4 the Overview's switcher", () => {
  it("shows no list when there's nothing besides the conversation", async () => {
    seed([], []);
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    await act(async () => undefined);
    expect(screen.getByTestId("own")).toBeTruthy();
    expect(screen.queryByTestId("switcher-list")).toBeNull();
  });

  it("AJ-E1551: reserves the tree's column from what's known before its lists are read, a skeleton in the list's place; nothing moves when they arrive", async () => {
    let open: () => void = () => undefined;
    const gate = new Promise<void>((resolve) => (open = resolve));
    seed([], []);
    vi.spyOn(subagents, "subagentsList").mockImplementation(async () => {
      await gate;
      return listed([section("working", 1), row(agent("r1", "running", "Read the tax tables"), [], true)]);
    });
    // The rail said it has subagents; nothing read on this page yet.
    markHasSubagents("work", "c-reserved");
    const other = { ...model, conversationId: "c-reserved" } as SessionModel;
    render(<ConversationSwitcher model={other} visible own={<p data-testid="own">own</p>} />);
    // First frame: the column is there, as a skeleton.
    expect(screen.getByTestId("switcher-skeleton")).toBeTruthy();
    expect(screen.getByTestId("conversation-switcher")).toBeTruthy();
    expect(screen.queryByTestId("switcher-list")).toBeNull();
    await act(async () => open());
    await waitFor(() => expect(screen.getByTestId("switcher-list")).toBeTruthy());
    expect(screen.queryByTestId("switcher-skeleton")).toBeNull();
  });

  it("drills into a running subagent in place, keeps the session's own pane mounted, and Esc comes back", async () => {
    seed([row(agent("a1", "running", "Read the tax tables"))], [row(agent("a2", "done", "Plan the split"))]);
    let mounts = 0;
    const Own = () => {
      // Counts mounts: a terminal must never be rebuilt.
      useState(() => (mounts += 1));
      return <p data-testid="own">own</p>;
    };
    render(<ConversationSwitcher model={model} visible own={<Own />} ownWords="Its terminal" />);
    const list = await screen.findByTestId("switcher-list");
    expect(within(list).getByTestId("switcher-own").textContent).toContain("Its terminal");
    expect(within(screen.getByTestId("switcher-working")).getAllByTestId("switcher-subagent")).toHaveLength(1);
    expect(screen.getByTestId("switcher-done-toggle").textContent).toContain("Finished · 1");
    // 0.3.5: a tree that says what each branch is, the session its root.
    expect(screen.getByTestId("switcher-own").textContent).toContain("This session");
    expect(screen.getByTestId("switcher-working").textContent).toContain("Working now · 1");
    fireEvent.click(within(screen.getByTestId("switcher-working")).getByTestId("switcher-subagent"));
    await waitFor(() => expect(screen.getByTestId("switcher-back")).toBeTruthy());
    expect(screen.getByTestId("switcher-own-pane").hidden).toBe(true);
    expect(screen.getByTestId("own")).toBeTruthy();
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.getByTestId("switcher-own-pane").hidden).toBe(false));
    expect(screen.queryByTestId("switcher-back")).toBeNull();
    expect(mounts).toBe(1);
  });

  it("lists a session it started with its state, and shows it in place, with its page a click away", async () => {
    seed([kid()], [row(agent("a2", "done", "Plan the split"))]);
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    const item = await screen.findByTestId("switcher-session");
    // The tab's words: its kind and its state, not only when it last wrote.
    expect(item.textContent).toBe("Nightly: skip docs-onlySessionWorking");
    fireEvent.click(item);
    // Not in this computer's list of conversations (none in the test): said so.
    expect((await screen.findByTestId("switcher-started-missing")).textContent).toContain("isn't in this computer's list");
  });

  it("one left running has its own heading after what works, in the tab's words", async () => {
    seed([row(agent("a1", "running", "Task a1")), section("left", 1), row(agent("a2", "left", "Task a2"))], [], { working: 1 });
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    expect((await screen.findByTestId("switcher-working")).textContent).toMatch(/^Working now · 1/);
    const left = screen.getByTestId("switcher-left");
    expect(left.textContent).toMatch(/^Left running · 1/);
    expect(left.textContent).toContain("Left running");
    expect(screen.getByTestId("switcher-working").textContent).not.toContain("Task a2");
  });

  it.each([["left", "Left running"], ["waiting", "Waiting for you"], ["paused", "Paused"]])("more %s than it lists: its heading counts them all, as the tab's does, and a last line opens them", async (what, words) => {
    seed([row(agent("a1", "running", "Task a1")), section(what, 42), ...Array.from({ length: 35 }, (_, n) => row(agent(`l${n}`, "left", `Task l${n}`)))], [], { working: 1 });
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    const list = await screen.findByTestId(`switcher-${what}`);
    expect(list.textContent).toMatch(new RegExp(`^${words} · 42`));
    expect(within(list).getAllByTestId("switcher-subagent")).toHaveLength(30);
    expect(screen.getByTestId(`switcher-${what}-all`).textContent).toBe("All 42 in Subagents ›");
  });

  it("with nothing working it opens on what finished, the latest few, the rest on the tab (AJ-E3106 R5)", async () => {
    seed([], Array.from({ length: 23 }, (_, n) => row(agent(`d${n}`, "done", `Task ${n}`))));
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    await waitFor(() => expect(screen.getAllByTestId("switcher-subagent")).toHaveLength(8));
    expect(screen.queryByTestId("switcher-working")).toBeNull();
    expect(screen.getByTestId("switcher-done-toggle").textContent).toContain("Finished · 23");
  });

  it("more working than it lists: a last line opens them all in Subagents (AJ-E3106 R5)", async () => {
    seed([row(agent("r1", "running", "Read the tables")), row(agent("r2", "running", "Run the tests"))], [], { working: 42 });
    const asked: string[] = [];
    const hear = (event: Event) => event instanceof CustomEvent && asked.push(String(event.detail));
    window.addEventListener("aij:page-tab", hear);
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    const all = await screen.findByTestId("switcher-working-all");
    expect(all.textContent).toBe("All 42 working in Subagents ›");
    fireEvent.click(all);
    window.removeEventListener("aij:page-tab", hear);
    expect(asked).toEqual(["subagents"]);
  });

  it("the finished ones' last line opens the Subagents tab (AJ-E3106 R1)", async () => {
    seed([], [row(agent("d1", "done", "Plan the split"))]);
    const asked: string[] = [];
    const hear = (event: Event) => event instanceof CustomEvent && asked.push(String(event.detail));
    window.addEventListener("aij:page-tab", hear);
    render(<ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />);
    fireEvent.click(await screen.findByTestId("switcher-all"));
    window.removeEventListener("aij:page-tab", hear);
    expect(asked).toEqual(["subagents"]);
  });

  it("a started session on this computer's list shows in place and opens its page (AJ-E3106 R2)", async () => {
    const known = placesConversations(NOW)[0]!;
    setSeam("__AIJ_FIXTURE__", { conversations: [known] });
    seed([kid({ tool: known.tool, conversation_id: known.id, account_id: known.account_id })], []);
    const openConversation = vi.fn();
    render(
      <ConversationsProvider>
        <ActionHostProvider host={{ openConversation }}>
          <ConversationSwitcher model={model} visible own={<p data-testid="own">own</p>} />
        </ActionHostProvider>
      </ConversationsProvider>,
    );
    fireEvent.click(await screen.findByTestId("switcher-session"));
    fireEvent.click(await screen.findByTestId("switcher-open-page"));
    expect(openConversation).toHaveBeenCalledWith(expect.objectContaining({ id: known.id, tool: known.tool }));
    clearSeams("__AIJ_FIXTURE__");
  });
});
