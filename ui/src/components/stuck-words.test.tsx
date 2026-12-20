/**
 * H36 (0.5.4): one set of words for a stuck session. The rail and Open
 * sessions said "Probably stuck" (AI Juggler's guess, the no-output
 * rule), while a project's row and page said "1 stuck": the notice they
 * read carried no "probably" fact. Now the backend's need carries it
 * (`NoticeFacts.probably`, set on every stuck need it works out), and the
 * rail, a Projects row and a project's page all read it through
 * `stuckWord`: "Probably stuck" for the guess, "Stuck" for one its tool
 * reported (no tool reports one today; the words are ready for it).
 *
 * H37 (0.5.4), its sibling: an ask of another app's session that AI
 * Juggler inferred (its transcript's tail, the conversation's
 * `probably`) read "Probably asks you" on the rail and "1 asks you" on a
 * project's row and page. The backend's need carries the fact now, and
 * every surface says it through `asksWord`.
 */
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InstanceBoard } from "./WorkflowRail";
import { ProjectsScreen } from "../screens/projects/ProjectsScreen";
import { ProjectChips } from "../pages/project/ProjectChips";
import { resetNoticeStandIn, standInNeeds } from "../lib/ipc/notices";
import { resetNotices } from "../lib/notices-store";
import { forgetPaged } from "../lib/paged";
import { asksWord, stuckWord } from "../lib/attention";
import { ConversationsProvider } from "../lib/conversations";
import type { ConversationInfo } from "../lib/ipc/conversations";
import { previewNeedsOf } from "../preview/needs";
import { projectLensEachTest } from "./project-lens.test-kit";
import { instance, project } from "../test/fixtures";
import { itemsOf, needWord } from "../lib/rail-items";
import { needChips, needsByProject } from "../lib/project-summary";
import { floodKind, groupWords } from "../lib/needs-flood";

projectLensEachTest();
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
});

const NOW = 1_728_800_000_000;
const PROJECTS = [project({ id: "proj-1", name: "alpha" })];
const SESSIONS = [
  instance({ id: "working", status: "running", project_id: "proj-1", started_at_ms: NOW - 60_000, last_activity_ms: NOW - 30_000 }),
  instance({ id: "stuck", status: "stuck", needs_attention: "stuck", project_id: "proj-1", started_at_ms: NOW - 60_000, last_activity_ms: NOW - 30_000 }),
];

/** The backend's Needs you for these sessions: the stuck one's state
 * worked out (`probably`, as the backend sets it), or reported (none). */
function needsWith(probably: boolean) {
  const needs = previewNeedsOf({ sessions: SESSIONS });
  const stuck = needs.find((need) => need.kind === "stuck");
  expect(stuck?.probably, "the stand-in sets the fact as the backend does").toBe(true);
  return needs.map((need) => (need.kind === "stuck" && !probably ? { ...need, probably: undefined } : need));
}

describe("a stuck session is said the same on the rail, a Projects row and its page (H36)", () => {
  for (const probably of [true, false]) {
    it(probably ? "worked out: Probably stuck everywhere" : "reported: Stuck everywhere", async () => {
      const word = stuckWord(probably);
      expect(word).toBe(probably ? "Probably stuck" : "Stuck");
      // The backend's first read hasn't answered; then it does (the rail holds till then).
      resetNoticeStandIn();
      resetNotices();
      forgetPaged();
      const rail = render(<InstanceBoard sessions={SESSIONS} loginTerminals={[]} selectedId={null} onSelect={() => {}} density="comfortable" freshness={{}} now={NOW} projects={PROJECTS} snooze={{}} onSnooze={() => {}} />);
      act(() => {
        standInNeeds(needsWith(probably));
      });

      // The rail's Needs you row: its state word and its name.
      const needs = await screen.findByTestId("rail-needs-you");
      const row = within(needs).getByRole("button", { name: new RegExp(`^${word}, `) });
      expect(row.textContent).toContain(word);
      if (!probably) expect(row.textContent).not.toContain(stuckWord(true));
      rail.unmount();

      // A Projects row.
      const list = render(<ProjectsScreen projects={PROJECTS} sessions={SESSIONS} loading={false} now={NOW} onNewProject={() => undefined} />);
      await waitFor(() => expect(list.getByTestId("project-row-needs").textContent).toBe(`1 ${word.toLowerCase()}`));
      list.unmount();

      // The project's page, beside its name.
      const page = render(<ProjectChips projectId="proj-1" sessions={SESSIONS} />);
      await waitFor(() => expect(page.getByTestId("project-needs").textContent).toBe(`1 ${word.toLowerCase()}`));
      // At the one rule's level either way (a stuck need waits: L2).
      expect(page.getByTestId("project-needs").dataset.level).toBe("2");
    });
  }
});

/** Another app's session in project alpha that asks: inferred (from its
 * transcript's tail) or reported (its tool's hooks said so). */
function asking(probably: boolean): ConversationInfo {
  return {
    open: true,
    id: "c-asks", tool: "claude-code", account_id: "acct-1", account_label: "work", project_id: "proj-1", cwd: "/w/alpha", title: "Checkout copy", git_branch: null,
    started_ms: NOW - 60_000, last_activity_ms: NOW - 30_000, tokens: null, live: true, session_id: null, pid: 4_242, state: "asks_you", probably, viewed_ms: null,
    background: false, inactive: false, subtask_count: null,
    places: [{ app: "Claude", shown: "Claude app", app_id: "claude-desktop", profile: "work", instance: null, pid: 4_242, kind: "desktop", app_pid: 4_200, label: "Claude · work" }],
  };
}

describe("an ask of another app's session is said the same on the rail, a Projects row and its page (H37)", () => {
  for (const probably of [true, false]) {
    it(probably ? "inferred: Probably asks you everywhere" : "reported: Asks you everywhere", async () => {
      const word = asksWord(probably);
      expect(word).toBe(probably ? "Probably asks you" : "Asks you");
      const talks = [asking(probably)];
      Object.assign(window, { __AIJ_FIXTURE__: { conversations: talks } });
      const needs = previewNeedsOf({ sessions: [], conversations: talks, projects: PROJECTS });
      const ask = needs.find((need) => need.kind === "asks");
      // The stand-in sets the fact, and hedges the title, as the backend does.
      expect(ask?.probably).toBe(probably ? true : undefined);
      expect(ask?.title).toBe(probably ? "“Checkout copy” probably needs your reply" : "“Checkout copy” needs your reply");
      resetNoticeStandIn();
      resetNotices();
      forgetPaged();
      const rail = render(
        <ConversationsProvider>
          <InstanceBoard sessions={[]} loginTerminals={[]} selectedId={null} onSelect={() => {}} density="comfortable" freshness={{}} now={NOW} projects={PROJECTS} snooze={{}} onSnooze={() => {}} />
        </ConversationsProvider>,
      );
      act(() => {
        standInNeeds(needs);
      });

      // The rail's Needs you row: its state word.
      const box = await screen.findByTestId("rail-needs-you");
      const row = await within(box).findByRole("button", { name: new RegExp(`^${word}, `) });
      expect(row.textContent).toContain(word);
      if (!probably) expect(row.textContent).not.toContain(asksWord(true));
      rail.unmount();

      // A Projects row.
      const list = render(
        <ConversationsProvider>
          <ProjectsScreen projects={PROJECTS} sessions={[]} loading={false} now={NOW} onNewProject={() => undefined} />
        </ConversationsProvider>,
      );
      await waitFor(() => expect(list.getByTestId("project-row-needs").textContent).toBe(`1 ${word.toLowerCase()}`));
      list.unmount();

      // The project's page, beside its name, at the one rule's level (an ask waits: L2).
      const page = render(
        <ConversationsProvider>
          <ProjectChips projectId="proj-1" sessions={[]} />
        </ConversationsProvider>,
      );
      await waitFor(() => expect(page.getByTestId("project-needs").textContent).toBe(`1 ${word.toLowerCase()}`));
      expect(page.getByTestId("project-needs").dataset.level).toBe("2");
    });
  }

  it("the rail follows the backend's fact, not its own row's", () => {
    // An ask the tool reported (no fact) on a row whose tail reads like one.
    const item = itemsOf({ sessions: [], conversations: [asking(true)], projects: PROJECTS, seen: {}, needOf: Object.assign(new Map([["c:acct-1/c-asks", "asks" as const]]), { probably: new Set<string>() }) })[0]!;
    expect(needWord(item)).toBe(asksWord(false));
    const guessed = itemsOf({ sessions: [], conversations: [asking(false)], projects: PROJECTS, seen: {}, needOf: Object.assign(new Map([["c:acct-1/c-asks", "asks" as const]]), { probably: new Set(["c:acct-1/c-asks"]) }) })[0]!;
    expect(needWord(guessed)).toBe(asksWord(true));
  });

  it("a project's counts and the flood heads say both, apart", () => {
    const row = (probably: boolean) => ({ kind: "asks", project_id: "proj-1", meter: null, target: { project_id: "proj-1" }, facts: probably ? { probably: true } : {} });
    const parts = needChips(needsByProject([row(true), row(true), row(false)]).get("proj-1"));
    expect(parts.map((part) => part.words)).toEqual(["1 asks you", "2 probably ask you"]);
    expect(groupWords(floodKind("asks", true), 2)).toEqual({ words: "2 probably ask you", short: "2 probably ask" });
    expect(groupWords(floodKind("asks", false), 4)).toEqual({ words: "4 ask you", short: "4 ask" });
  });
});
