/**
 * A started session says the rail's word, from the rail's own rules, and
 * stands where that word belongs: one at its limit read "Idle" under
 * Finished while its rail row said "Limit reached". The Overview, the
 * Subagents tab and the project page, over the same rows.
 */
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/subagents";
import * as needsYou from "../../lib/needs-you";
import { forgetPaged } from "../../lib/paged";
import type { Need } from "../../lib/rail-items";
import { itemsOf } from "../../lib/rail-items";
import { rowState } from "../../components/row/SessionRow";
import { ProjectSubagentsView as ProjectSubagents } from "../subagents/ProjectSubagentsView";
import { placesConversations } from "../../preview/places";
import type { ConversationInfo } from "../../types/generated/ConversationInfo";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";
import { ConversationSwitcher } from "./ConversationSwitcher";
import { SubagentsTab } from "./SubagentsTab";
import type { SessionModel } from "./model";
import { model as aModel } from "./subagents.test-kit";
import { clearSeams, instance, setSeam } from "../../test/fixtures";

const NOW = Date.now();
const model: SessionModel = { ...aModel, conversationId: "main", switchSource: "conversation:work:main", live: true };

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  forgetPaged();
  clearSeams("__AIJ_FIXTURE__");
});

const seeded = { last_activity_ms: NOW - 60_000, duration_ms: 60_000, live: true, state: "idle" };
const own = (id: string, over: Parameters<typeof instance>[0]) => instance({ id: `s-${id}`, conversation_id: id, title: id, ...over });
const theirs = (id: string, over: Partial<ConversationInfo>): ConversationInfo => ({ ...placesConversations(NOW)[0]!, id, title: id, session_id: null, live: true, state: "idle", ...over });

/** What each is, where it must stand and the rail's word for it. */
const CASES: { id: string; what: string; under: string; word: string; row: Partial<Omit<StartedSessionInfo, "need">> & { need?: Need } }[] = [
  { id: "at-its-limit", what: "at its limit", under: "Waiting for you", word: "Limit reached", row: { standing: "waiting", need: "limit", instance: own("at-its-limit", { status: "quota_blocked", needs_attention: "quota_blocked" }) } },
  { id: "looks-stuck", what: "probably stuck", under: "Waiting for you", word: "Probably stuck", row: { standing: "waiting", need: "stuck", need_probably: true, instance: own("looks-stuck", { status: "running", needs_attention: "stuck" }) } },
  { id: "broke", what: "stopped with an error", under: "Waiting for you", word: "Stopped with an error", row: { standing: "waiting", need: "failed", live: false, state: null, instance: own("broke", { status: "failed", needs_attention: "failed" }) } },
  { id: "paused", what: "paused, out of usage", under: "Paused", word: "Paused: out of usage", row: { standing: "paused", conversation: theirs("paused", { state: "done_review", paused: { at_ms: NOW - 60_000, resets_at_ms: null } }) } },
  { id: "to-review", what: "done, to review", under: "Finished", word: "Done, review it", row: { standing: "finished", need: "review", conversation: theirs("to-review", { state: "done_review", viewed_ms: 0 }) } },
  { id: "snoozed", what: "at its limit, snoozed", under: "Waiting for you", word: "Limit reached", row: { standing: "waiting", need: "limit", snoozed: true, instance: own("snoozed", { status: "quota_blocked", needs_attention: "quota_blocked" }) } },
];

const started = CASES.map(({ id, row }) => ({ conversation_id: id, title: id, ...seeded, ...row }));

function seed(): void {
  setSeam("__AIJ_FIXTURE__", { subagents: { main: { live: true, items: [], started } }, projectSubagents: { p1: ["main"] } });
}

/** Each session's state word by its title, and the heading it is under. */
function readTree(tree: HTMLElement): Record<string, [string, string]> {
  const out: Record<string, [string, string]> = {};
  let heading = "";
  for (const node of tree.querySelectorAll<HTMLElement>("[data-testid=tree-heading],[data-testid=session-row]")) {
    if (node.dataset.testid === "tree-heading") heading = node.firstElementChild!.textContent!;
    else out[within(node).getByTestId("subagent-task").textContent] = [heading, within(node).getByTestId("session-state").textContent];
  }
  return out;
}

const wanted = (all: typeof CASES) => Object.fromEntries(all.map(({ id, under, word }) => [id, [under, word]]));

describe("a started session stands and reads as its rail row", () => {
  it("the words here are the rail's own", () => {
    for (const { id, word, row } of CASES) {
      const key = row.instance ? `s:${row.instance.id}` : `c:${row.conversation!.account_id}/${id}`;
      const needOf = Object.assign(new Map(row.need && !row.snoozed ? [[key, row.need]] : []), { probably: new Set(row.need_probably ? [key] : []), snoozed: new Map(row.snoozed ? [[key, row.need!]] : []) });
      const [item] = itemsOf({ sessions: row.instance ? [row.instance] : [], conversations: row.conversation ? [row.conversation] : [], projects: [], seen: {}, needOf });
      expect(rowState(item!, NOW).word, id).toBe(word);
    }
  });

  it("in the Subagents tab, and the attention count takes the waiting ones only", async () => {
    seed();
    render(<SubagentsTab model={model} title="Plan the release" visible now={NOW} />);
    await screen.findAllByTestId("session-row");
    expect(readTree(screen.getByTestId("subagent-tree"))).toEqual(wanted(CASES));
    const headings = screen.getAllByTestId("tree-heading").map((node) => node.dataset.what);
    expect(headings).toEqual(["waiting", "paused", "finished"]);
    expect(screen.getByRole("radio", { name: /Needs attention/ }).textContent).toContain("3");
  });

  it("on the project page", async () => {
    seed();
    render(<ProjectSubagents projectId="p1" now={NOW} />);
    await screen.findAllByTestId("session-row");
    expect(readTree(screen.getByTestId("subagent-tree"))).toMatchObject(wanted(CASES));
  });

  it("in the Overview's list", async () => {
    seed();
    render(<ConversationSwitcher model={model} visible own={<p>own</p>} />);
    const wait = await screen.findByTestId("switcher-waiting");
    const words = (inside: HTMLElement) => within(inside).getAllByTestId("switcher-session").map((node) => within(node).getByTestId("row-state").textContent);
    expect(wait.textContent).toContain("Waiting for you · 4");
    expect(words(wait).sort()).toEqual(["Limit reached", "Limit reached", "Probably stuck", "Stopped with an error"]);
    const paused = screen.getByTestId("switcher-paused");
    expect(paused.textContent).toContain("Paused · 1");
    expect(words(paused)).toEqual(["Paused: out of usage"]);
    expect(screen.getByTestId("switcher-done").textContent).toContain("Finished · 1");
  });

  it("is read again at once when Needs you moves for one it lists, never for another's", async () => {
    seed();
    const none = needsYou.useBackendNeeds;
    const asRead = new Map(CASES.flatMap(({ row }) => (row.need && !row.snoozed ? [[row.instance ? `s:${row.instance.id}` : `c:${row.conversation!.account_id}/${row.conversation!.id}`, row.need] as const] : [])));
    let of = asRead;
    vi.spyOn(needsYou, "useBackendNeeds").mockImplementation(() => ({ ...none(), loading: false, needOf: Object.assign(of, { probably: new Set<string>() }) }));
    const read = vi.spyOn(ipc, "subagentsList");
    const tab = () => <SubagentsTab model={{ ...model }} title="Plan the release" visible now={NOW} />;
    const view = render(tab());
    await screen.findAllByTestId("session-row");
    const before = read.mock.calls.length;
    expect(before).toBe(1);
    of = new Map([...asRead, ["s:someone-else", "asks" as Need]]);
    view.rerender(tab());
    expect(read.mock.calls.length).toBe(before);
    of = new Map([...asRead, ["s:s-snoozed", "limit" as Need]]);
    view.rerender(tab());
    await waitFor(() => expect(read.mock.calls.length).toBe(before + 1));
  });
});
