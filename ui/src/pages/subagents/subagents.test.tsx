/**
 * AJ-E1520 (0.3) vitest — the Subagents views' words, the Usage tab's
 * line to them, a Processes row's "started by subagent", a project's
 * view, and the preview's rows (the backend's order and tree lines).
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/subagents";
import { countWords, workingWords } from "../../lib/subagents";
import { forgetPaged } from "../../lib/paged";
import type { SubagentsInfo, SubagentsQuery } from "../../lib/ipc/subagents";
import { previewList, type Seeded } from "../../preview/subagents";
import { takeSubagentsAsk } from "../../lib/subagent-links";
import { NameCell } from "../../screens/processes/cells";
import type { ProcessGraphRowInfo } from "../../lib/ipc/processes";
import { useHasSubagents } from "../session/useSubagents";
import { ProjectSubagentsView as ProjectSubagents } from "./ProjectSubagentsView";
import { SubagentsShareLine } from "./ShareLine";
import { setSeam } from "../../test/fixtures";
import { kindWords, modelWords, shareWords, tokenWords, dayCounts } from "./words";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  forgetPaged();
  delete (window as unknown as { __AIJ_FIXTURE__?: unknown }).__AIJ_FIXTURE__;
});

const T0 = 1_792_600_000_000;
const MIN = 60_000;

const SEEDED: Seeded = {
  live: true,
  session_tokens: 1_000,
  items: [
    { id: "a1", task: "Audit the cart", status: "running", started_ms: T0 - 4 * MIN, own_tokens: 400, asked: "fix the totals", asked_ms: T0 - 5 * MIN, kind: "general-purpose" },
    { id: "n1", task: "Read the tax tables", parent: "a1", depth: 2, status: "done", started_ms: T0 - 3 * MIN, own_tokens: 100, kind: "Explore", files: ["/p/tax.ts"] },
    { id: "a2", task: "Write tests", status: "failed", started_ms: T0 - 2 * MIN, own_tokens: 300, asked: "fix the totals", asked_ms: T0 - 5 * MIN },
    { id: "a0", task: "Plan the epic", status: "done", started_ms: T0 - 60 * MIN, own_tokens: 50, asked: "plan it", asked_ms: T0 - 61 * MIN },
  ],
};

describe("AJ-E1520 (0.3) the Subagents words", () => {
  it("says types, models, counts, shares and a day plainly", () => {
    expect(kindWords("general-purpose")).toBe("General purpose");
    expect(kindWords("Explore")).toBe("Explore");
    expect(modelWords("claude-opus-4-1-20250805")).toBe("Opus 4.1");
    expect(modelWords("claude-haiku-4-5")).toBe("Haiku 4.5");
    // Any family, a new one too: never the raw id.
    expect(modelWords("claude-fable-5-2")).toBe("Fable 5.2");
    expect(modelWords("claude-fable-5")).toBe("Fable 5");
    expect(modelWords("gpt-5-codex")).toBe("GPT-5 Codex");
    expect(modelWords("kimi-k2")).toBe("kimi-k2");
    expect(tokenWords(412_000)).toBe("412k");
    expect(tokenWords(null)).toBe("—");
    expect(shareWords(41.2)).toBe("41%");
    expect(shareWords(0.62)).toBe("0.6%");
    expect(shareWords(0.01)).toBe("<0.1%");
    expect(dayCounts({ count: 11, sessions: 0, done: 11, failed: 0 })).toEqual({ failed: null, rest: "11 done" });
    expect(dayCounts({ count: 2, sessions: 0, done: 1, failed: 1 })).toEqual({ failed: "1 failed", rest: "of 2" });
    // Neither done nor failed (stopped, no recorded end): said as a part.
    expect(dayCounts({ count: 4, sessions: 1, done: 2, failed: 0 })).toEqual({ failed: null, rest: "2 of 3 done · 1 session" });
    expect(dayCounts({ count: 1, sessions: 1, done: 0, failed: 0 })).toEqual({ failed: null, rest: "1 session" });
  });

  it("every place counts in one set of words, zeros left out", () => {
    expect(countWords({ working: 3, total: 374, sessions: 1, sessions_further: 0 })).toBe("3 working now · 374 subagents · 1 session");
    expect(countWords({ working: 0, total: 1, sessions: 0, sessions_further: 0 })).toBe("1 subagent");
    expect(countWords({ working: 0, total: 0, sessions: 2, sessions_further: 3 })).toBe("5 sessions");
    expect(countWords({ working: 0, total: 0, sessions: 0, sessions_further: 0 })).toBe("");
    expect(workingWords({ subagents: 3, sessions: 0 })).toBe("3 subagents working");
    expect(workingWords({ subagents: 2, sessions: 1 })).toBe("3 working now: 2 subagents, 1 session");
    expect(workingWords({ subagents: 0, sessions: 0 })).toBe("");
  });

  it("the preview answers as the backend: working first, then the days, the newest open, a filter keeps who started a match", () => {
    const ask = (query: Partial<SubagentsQuery> = {}) => previewList("c", { view: null, search: null, kind: null, sort: null, open: [], closed: [], ...query }, { cursor: null, limit: 50 });
    expect(ask().page.items).toEqual([]);
    (window as unknown as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = { subagents: { c: SEEDED } };
    const keys = (info: SubagentsInfo) => info.page.items.map((r) => r.key.replace(/day:\d{4}-\d\d-\d\d/, "day"));
    const all = ask();
    // The finished one whose parent still works is under Finished, and
    // says who started it; under what works there is only what works.
    expect(keys(all)).toEqual(["g:working", "a:a1", "g:finished", "g:day", "a:a2", "a:n1", "a:a0"]);
    expect(all.page.items[5]!.by).toBe("Audit the cart");
    expect(all.summary.share_pct).toBeCloseTo(45.95, 1);
    expect(all.page.items[1]!.agent?.tokens).toBe(500);
    expect(keys(ask({ search: "file:tax" }))).toEqual(["g:finished", "g:day", "a:n1"]);
    expect(keys(ask({ view: "attention" }))).toEqual(["g:finished", "g:day", "a:a2"]);
  });
});

describe("AJ-E1520 (0.3) the links to the Subagents tab", () => {
  it("the Usage tab says the subagents' share and opens them sorted by most tokens", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue({
      state: "listed",
      reason: null,
      page: { items: [], next_cursor: null, total: 0 },
      summary: { total: 437, running: 3, failed: 2, stopped: 0, unknown: 0, attention: 2, tokens: 9_000_000, share_pct: 41, counted: "in_session", working: 3, sessions: 0, sessions_further: 0, sessions_working: 0, sessions_waiting: 0 },
      kinds: [],
      matched: 0,
      running: 3,
      reading: false,
      live: true,
      conversations_note: null,
      tool: "Claude Code",
    });
    const Page = () => {
      useHasSubagents("work", "u-share", false);
      return <SubagentsShareLine profileId="work" conversationId="u-share" />;
    };
    render(<Page />);
    const line = await screen.findByTestId("usage-subagents-line");
    expect(line.textContent).toBe("Subagents: 41% of this session's tokens·see which ›");
    const shown: string[] = [];
    const hear = (event: Event) => shown.push(String((event as CustomEvent<string>).detail));
    window.addEventListener("aij:page-tab", hear);
    fireEvent.click(screen.getByTestId("usage-subagents-open"));
    window.removeEventListener("aij:page-tab", hear);
    expect(shown).toEqual(["subagents"]);
    expect(takeSubagentsAsk()).toEqual({ sort: "tokens" });
  });

  it("the Usage tab names the three that used most, each opening its own page (AJ-E2812 R1)", async () => {
    Object.assign(window, { __AIJ_FIXTURE__: { subagents: { c: SEEDED } } });
    const Page = () => {
      useHasSubagents("work", "c", false);
      return <SubagentsShareLine profileId="work" conversationId="c" />;
    };
    render(<Page />);
    const most = await screen.findByTestId("usage-subagents-most");
    // by their own tokens: 400, 300, 100 (Plan the epic's 50 left out)
    expect(screen.getAllByTestId("usage-subagents-most-open").map((link) => link.textContent)).toEqual(["Audit the cart", "Write tests", "Read the tax tables"]);
    expect(most.textContent).toContain("400");
    fireEvent.click(screen.getAllByTestId("usage-subagents-most-open")[1]!);
    expect(takeSubagentsAsk()).toEqual({ subagent: "a2" });
    Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
  });

  it("a process a subagent probably started says so, and in a session's tab opens it", () => {
    const row = {
      key: "p:9:1",
      kind: "process",
      depth: 2,
      parent_key: "s:1",
      has_children: false,
      state: "idle",
      origin: "theirs",
      owner_words: "",
      cpu_pct: 1,
      rss_bytes: 1,
      ports: [],
      app: null,
      session: null,
      rollup: null,
      session_key: "s:1",
      process: { pid: 9, start_time: 1, name: "node (vite)", role: "dev_server", role_words: "dev server", role_sure: false, label: "Started by Bash: npm run dev", subagent_id: "a1", subagent_title: "Audit the cart", spark: [], peak_rss: 1, age_ms: 1, cpu_time_ms: 1, waits_for_pid: null, waits_for_name: null, stop: "observed", stop_reason: null, mark: null, mark_until_ms: null, heavy: false, failed: null, internal: false },
    } as unknown as ProcessGraphRowInfo;
    const open = vi.fn();
    const view = render(<NameCell row={row} open onToggle={() => undefined} onSubagent={open} />);
    const link = screen.getByTestId("process-subagent");
    expect(link.textContent).toBe("probably started by subagent ‘Audit the cart’ ›");
    fireEvent.click(link);
    expect(open).toHaveBeenCalledWith("a1");
    view.rerender(<NameCell row={row} open onToggle={() => undefined} />);
    expect(screen.getByTestId("process-subagent").tagName).toBe("SPAN");
  });
});

describe("AJ-E1520 (0.3) a project's subagents", () => {
  it("is the same view over its sessions: each a row, what it started under it, one started by another nested once", async () => {
    (window as unknown as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = {
      subagents: {
        c: { ...SEEDED, title: "Fix the cart totals", started: [{ conversation_id: "d", title: "Split the checkout", state: "working", last_activity_ms: T0 }] },
        d: { live: true, title: "Split the checkout", items: [{ id: "x1", task: "Move the summary", status: "running", started_ms: T0 - MIN }] },
      },
      projectSubagents: { p1: ["c", "d"] },
    };
    const project = vi.spyOn(ipc, "subagentsProject");
    render(<ProjectSubagents projectId="p1" now={T0} />);
    const rows = await screen.findAllByTestId("session-row");
    expect(project).toHaveBeenCalled();
    // "Split the checkout" is one of the project's own, once, under the
    // one that started it.
    expect(rows.filter((row) => row.textContent?.includes("Split the checkout"))).toHaveLength(1);
    expect(rows[0]!.textContent).toContain("Fix the cart totals");
    expect(screen.getByTestId("subagents-summary").textContent).toBe("3 working now·5 subagents·1 session");
    expect(screen.getByTestId("subagents-share").textContent).toContain("of these sessions' tokens");
    expect(screen.queryByTestId("tree-root")).toBeNull();
  });

  it("the header's numbers add up to its headings', three levels deep", async () => {
    const working = (id: string) => ({ id, task: `Task ${id}`, status: "running", started_ms: T0 - MIN });
    const done = (id: string) => ({ id, task: `Task ${id}`, status: "done", started_ms: T0 - 3 * MIN, ended_ms: T0 - 2 * MIN });
    setSeam("__AIJ_FIXTURE__", {
      subagents: {
        c: { live: true, title: "Plan the release", items: [working("c1"), done("c2")], started: [{ conversation_id: "d", title: "Split the checkout", state: "working", last_activity_ms: T0 }] },
        d: { live: true, items: [working("d1"), working("d2"), done("d3")], started: [{ conversation_id: "e", title: "Port the parser", state: "working", last_activity_ms: T0 }] },
        e: { live: true, items: [working("e1"), done("e2")] },
      },
      projectSubagents: { p1: ["c"] },
    });
    render(<ProjectSubagents projectId="p1" now={T0} />);
    await screen.findAllByTestId("session-row");
    const said = screen.getByTestId("subagents-summary").textContent;
    const number = (noun: RegExp) => Number(said.match(noun)?.[1] ?? 0);
    const headings = screen.getAllByTestId("tree-heading").map((h) => Number(h.textContent.match(/(\d+)$/)?.[1] ?? Number.NaN));
    expect(said).toBe("6 working now·5 subagents·2 sessions");
    expect(number(/(\d+) subagents?/) + number(/(\d+) sessions?/)).toBe(headings.reduce((a, b) => a + b, 0));
  });

  it("a read that fails says so with Try again, never an empty table (the E28 walk)", async () => {
    const project = vi.spyOn(ipc, "subagentsProject").mockRejectedValue(new Error("the service didn't answer"));
    render(<ProjectSubagents projectId="p1" now={T0} />);
    expect((await screen.findByTestId("subagents-unread")).textContent).toContain("Its subagents couldn't be read: the service didn't answer");
    expect(screen.queryByTestId("subagent-tree")).toBeNull();
    const calls = project.mock.calls.length;
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    await vi.waitFor(() => expect(project.mock.calls.length).toBeGreaterThan(calls));
  });
});
