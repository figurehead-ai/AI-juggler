/**
 * 0.5.16: a session whose turn ended while something it started still
 * runs. Its rail row and its page's header, drawn from one conversation,
 * say the same word, before and after it is looked at, and what still runs
 * is beside "Done, review it" and "Idle", never hidden.
 */
import { cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { ConversationInfo } from "../lib/ipc/conversations";
import { markSeen, resetSeen, seenAt } from "../lib/seen";
import { conversationItem, itemsOf } from "../lib/rail-items";
import { sessionsWords } from "../lib/session-count-words";
import { headCounts } from "../lib/rail-counts";
import { conversationLevel } from "../pages/session/head-level";
import { fromConversation } from "../pages/session/model";
import { SessionChips } from "../pages/session/SessionHead";
import { cliApp, open } from "../lib/rail-matrix.test-kit";
import type { StillRunningInfo } from "../types/generated/StillRunningInfo";
import { restartCounts, restartWords } from "./RestartApp";
import { SessionRow } from "./row/SessionRow";

const NOW = new Date(2026, 11, 24, 12, 0, 0).getTime();
const CLI = cliApp("claude-code", "a1", "Work");
const COMMAND: StillRunningInfo = { at_work: true, subagents: 0, commands: 1, servers: 0, short: "1 running", note: "1 command still running", hint: "It finished its reply, and 1 command it started is still running." };
const AGENTS: StillRunningInfo = { at_work: true, subagents: 3, commands: 0, servers: 0, short: "3 running", note: "3 subagents still running", hint: "It finished its reply, and 3 subagents it started are still running." };
const LEFT: StillRunningInfo = { at_work: false, subagents: 0, commands: 0, servers: 1, short: null, note: "1 subagent left running", hint: "It finished its reply. 1 subagent it started has shown no activity for more than 12 hours." };
const SERVER: StillRunningInfo = { at_work: false, subagents: 0, commands: 0, servers: 1, short: "server on", note: "server running", hint: "It finished its reply. A server it started is still running." };

function talk(state: string, still: StillRunningInfo | undefined): ConversationInfo {
  return open("c", CLI, { title: "Talk", started_ms: NOW - 600_000, last_activity_ms: NOW - 60_000, state, still_running: still });
}

/** The rail row's and the header's words for one conversation. */
function both(c: ConversationInfo) {
  const rail = render(<SessionRow item={conversationItem(c, () => null, seenAt(c))} density="cozy" now={NOW} onSelect={() => undefined} />);
  const head = render(<SessionChips model={fromConversation(c)} account={undefined} now={NOW} head={conversationLevel(c)} />);
  const text = (view: typeof rail, id: string) => view.container.querySelector(`[data-testid="${id}"]`)?.textContent ?? null;
  return { row: text(rail, "state-word"), beside: text(rail, "row-still"), tip: rail.container.querySelector('[data-testid="state-word"]')?.getAttribute("title"), header: text(head, "session-state-chip"), note: text(head, "session-still"), hint: head.container.querySelector('[data-testid="session-state-chip"]')?.getAttribute("title"), name: rail.container.innerHTML };
}

beforeEach(resetSeen);
afterEach(cleanup);

describe("the rail and the header, together", () => {
  it("say Working in background when idle with a command still running, and why", () => {
    const said = both(talk("working_background", COMMAND));
    expect(said).toMatchObject({ row: "In background", header: "Working in background", note: "1 command still running", hint: COMMAND.hint, tip: COMMAND.hint });
    // The row's name says the state whole.
    expect(said.name).toContain("Working in background, Talk");
  });

  it("say Done, review it first, with what still runs beside it; looked at, Working in background", () => {
    const c = talk("done_review", COMMAND);
    expect(both(c)).toMatchObject({ row: "Done, review it", beside: "1", header: "✓Done, review it · 1 min", note: "1 command still running" });
    cleanup();
    markSeen("a1", "c", NOW);
    expect(both(c)).toMatchObject({ row: "In background", beside: null, header: "Working in background", note: "1 command still running" });
  });

  // The maintainer's case: "Idle" with "3" beside it.
  it("say Working in background with only its subagents running; beside Done, its agents' own mark counts them", () => {
    const c = { ...talk("working_background", AGENTS), subtask_count: 3 };
    expect(both(c)).toMatchObject({ row: "In background", beside: null, header: "Working in background", note: "3 subagents still running", hint: AGENTS.hint });
    cleanup();
    const done = both({ ...c, state: "done_review" });
    expect(done).toMatchObject({ row: "Done, review it", beside: null, note: "3 subagents still running" });
    expect(done.name).toContain('data-testid="row-subagents"');
  });

  it("say Idle, looked at, with nothing running", () => {
    const c = talk("done_review", undefined);
    markSeen("a1", "c", NOW);
    expect(both(c)).toMatchObject({ row: "Idle", beside: null, header: "Idle", note: null });
  });

  it("say Idle with a server left on, and that it runs", () => {
    expect(both(talk("idle", SERVER))).toMatchObject({ row: "Idle · server on", beside: " · server on", header: "Idle", note: "server running" });
  });

  it("say plain Idle on the rail with a subagent left running, which the header and the hover say", () => {
    const said = both({ ...talk("idle", LEFT), subtask_count: 0 });
    expect(said).toMatchObject({ row: "Idle", beside: null, header: "Idle", note: "1 subagent left running", hint: LEFT.hint });
    expect(said.name).not.toContain('data-testid="row-subagents"');
  });

  it("say Asks you first, whatever still runs", () => {
    const said = both(talk("asks_you", COMMAND));
    expect(said).toMatchObject({ row: "Asks you", beside: null, note: null });
    expect(said.header).toContain("Asks you");
  });
});

describe("the counts", () => {
  it("count one at work in the background as working, a server left on as idle", () => {
    const items = itemsOf({ sessions: [], conversations: [talk("working_background", COMMAND), { ...talk("idle", SERVER), id: "d" }], projects: [], seen: {} });
    expect(sessionsWords(items)).toBe("2 sessions · 1 working");
    expect(headCounts(items).map((count) => [count.kind, count.n])).toEqual([["working", 1]]);
    expect(restartCounts(items)).toEqual({ open: 2, working: 1 });
    expect(restartWords(2, 1)).toContain("Its work stops now");
  });
});
