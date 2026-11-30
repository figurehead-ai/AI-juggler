/**
 * H36 (0.5.4): one set of words for a stuck session. The rail and Open
 * sessions said "Probably stuck" (AI Juggler's guess, the no-output
 * rule), while a project's row and page said "1 stuck": the notice they
 * read carried no "probably" fact. Now the backend's need carries it
 * (`NoticeFacts.probably`, set on every stuck need it works out), and the
 * rail, a Projects row and a project's page all read it through
 * `stuckWord`: "Probably stuck" for the guess, "Stuck" for one its tool
 * reported (no tool reports one today; the words are ready for it).
 */
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InstanceBoard } from "./WorkflowRail";
import { ProjectsScreen } from "../screens/projects/ProjectsScreen";
import { ProjectChips } from "../pages/project/ProjectChips";
import { resetNoticeStandIn, standInNeeds } from "../lib/ipc/notices";
import { resetNotices } from "../lib/notices-store";
import { forgetPaged } from "../lib/paged";
import { stuckWord } from "../lib/attention";
import { previewNeedsOf } from "../preview/needs";
import { projectLensEachTest } from "./project-lens.test-kit";
import { instance, project } from "../test/fixtures";

projectLensEachTest();
afterEach(cleanup);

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
