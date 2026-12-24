/**
 * One view of who is working (the maintainer, 2026-12-24): the Overview's
 * list, the Subagents tab, the page's header line and the rail's row show
 * the same tree and the same counts, whoever started what. A session with
 * no subagents running and one started session at work said "Nothing is
 * running now" on its tab while its Overview listed that session.
 */
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { forgetPaged } from "../../lib/paged";
import type { Seeded } from "../../preview/subagents";
import { ConversationSubagents } from "../../components/SessionNotes";
import { ConversationSwitcher } from "./ConversationSwitcher";
import { SubagentsTab } from "./SubagentsTab";
import type { SessionModel } from "./model";
import { useHasSubagents } from "./useSubagents";
import { clearSeams, setSeam } from "../../test/fixtures";

const NOW = Date.now();
const MIN = 60_000;

const model = {
  tool: "claude-code", profileId: "work", profileLabel: "Work", conversationId: "main", switchSource: "conversation:work:main", sessionId: null, live: true,
  state: { words: "Idle", tone: "neutral", asks: false, working: false, since: NOW }, places: [], viewedMs: null, cwd: "/w/app", model: null,
} as unknown as SessionModel;

afterEach(() => {
  cleanup();
  forgetPaged();
  clearSeams("__AIJ_FIXTURE__");
  clearSeams("__AIJ_STARTED__");
});

/** The session's two places side by side, as its page mounts them. */
function Page() {
  const has = useHasSubagents("work", "main", true);
  return (
    <>
      <span data-testid="has-tab">{String(has)}</span>
      <ConversationSubagents accountId="work" conversationId="main" />
      <section data-testid="overview">
        <ConversationSwitcher model={model} visible own={<p>own</p>} />
      </section>
      <section data-testid="tab">
        <SubagentsTab model={model} title="Plan the release" visible now={NOW} />
      </section>
    </>
  );
}

describe("a started session at work, and no subagent of its own running", () => {
  it("shows in the tab as in the Overview, with the same count (it said nothing was running)", async () => {
    const started = [{ tool: "claude-code", conversation_id: "kid", title: "Finish the batch", last_activity_ms: NOW - 4 * MIN, state: "working", live: true }];
    setSeam("__AIJ_STARTED__", { main: started });
    const seeded = { live: true, items: [{ id: "d1", task: "Plan the split", status: "done", started_ms: NOW - 20 * MIN, ended_ms: NOW - 10 * MIN }], started } as unknown as Seeded;
    setSeam("__AIJ_FIXTURE__", { subagents: { main: seeded } });
    render(<Page />);
    const tab = screen.getByTestId("tab");
    const overview = screen.getByTestId("overview");
    await waitFor(() => expect(within(overview).getByText("Finish the batch")).toBeTruthy());
    await waitFor(() => expect(within(tab).getByText("Finish the batch")).toBeTruthy());
    expect(tab.textContent).toContain("1 working now");
    expect(within(overview).getByTestId("switcher-list").textContent).toContain("Working now · 1");
    expect(screen.getByTestId("session-subagents-line").textContent).toContain("1 working now");
    expect(tab.textContent).not.toContain("Nothing is running now");
  });
});
