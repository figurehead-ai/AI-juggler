/**
 * D-117 (AJ-E3604, Projects, calm): a Projects row is loud only for what
 * needs you there, once, at the one rule's level (`noticeLevel`); work
 * to review alone is a note; working is a still dot; the list has no
 * rules; a folder that moved is a note on its row.
 */
import { cleanup, render, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { MOCK_PROJECTS, MOCK_SESSIONS } from "../../preview/fixtures";
import { needChips, needsByProject, type ProjectNeeds } from "../../lib/project-summary";
import { attentionLevel } from "../../lib/attention";
import { NeedsLine, WorkingWords } from "../../pages/project/ProjectChips";
import { ProjectRow, ProjectRowsHead } from "./ProjectRow";
import { ProjectsScreen } from "./ProjectsScreen";

const NOW = Date.now();
afterEach(cleanup);

const needs = (kinds: [string, number][]): ProjectNeeds => ({ count: kinds.reduce((n, [, k]) => n + k, 0), kinds: new Map(kinds) });
const notice = (kind: string, project: string) => ({ kind, project_id: project, target: { project_id: project }, meter: null, facts: null });

describe("a project's needs at their levels", () => {
  it("orders by level first, each kind at the one rule's level", () => {
    const parts = needChips(needs([["review", 1], ["stuck", 1], ["failed", 2], ["asks", 1]]));
    expect(parts.map((p) => [p.words, p.level])).toEqual([
      ["2 failed", 3],
      ["1 asks you", 2],
      ["1 probably stuck", 2],
      ["1 to review", 1],
    ]);
    for (const part of parts) expect(part.level).toBe(attentionLevel({ need: part.key }));
  });

  it("reads each notice's own level: a limit with room is L2, never red", () => {
    const by = needsByProject([notice("limit", "p"), notice("asks", "p"), notice("failed", "q")]);
    expect(needChips(by.get("p")).map((p) => p.level)).toEqual([2, 2]);
    expect(needChips(by.get("q"))[0]!.level).toBe(3);
  });
});

describe("NeedsLine: loud once, the rest quiet", () => {
  it("L3 first: the red ✕ and red words once; the others muted", () => {
    const view = render(<NeedsLine needs={needs([["stuck", 1], ["failed", 1], ["review", 1]])} testId="line" />);
    const line = view.getByTestId("line");
    expect(line.dataset.level).toBe("3");
    expect(within(line).getByTestId("needs-mark").dataset.level).toBe("3");
    const loud = [...line.querySelectorAll(".text-danger, .text-warning")].map((el) => el.textContent);
    expect(loud).toEqual(["1 failed"]);
    expect(line.textContent).toBe("1 failed· 1 probably stuck· 1 to review");
    expect(line.outerHTML).not.toMatch(/bg-(warning|danger|accent|live)/);
  });

  it("L2: the amber dot and words once", () => {
    const view = render(<NeedsLine needs={needs([["asks", 2]])} testId="line" />);
    const line = view.getByTestId("line");
    expect(line.dataset.level).toBe("2");
    expect(line.querySelector(".level-mark")?.getAttribute("data-level")).toBe("2");
    expect([...line.querySelectorAll(".text-warning")].map((el) => el.textContent)).toEqual(["2 ask you"]);
  });

  it("only to review: a note, a quiet ✓ and muted words, nothing amber or red", () => {
    const view = render(<NeedsLine needs={needs([["review", 1]])} testId="line" />);
    const line = view.getByTestId("line");
    expect(line.dataset.level).toBe("1");
    expect(line.querySelector(".level-mark")).toBeNull();
    expect(line.outerHTML).not.toMatch(/text-(warning|danger)/);
  });

  it("working is a still teal dot beside neutral words", () => {
    const view = render(<WorkingWords working={2} />);
    const words = view.getByTestId("project-working");
    expect(words.textContent).toBe("2 working");
    expect(words.className).toContain("text-muted");
    expect(words.outerHTML).not.toMatch(/animate-|bg-live-soft/);
  });
});

describe("a Projects row, calm", () => {
  const project = MOCK_PROJECTS[0]!;
  const row = (props: Partial<Parameters<typeof ProjectRow>[0]> = {}) =>
    render(
      <ul>
        <ProjectRow project={project} now={NOW} needs={undefined} open={undefined} total={3} tasks={null} tokens={0} onOpen={() => undefined} {...props} />
      </ul>,
    );

  it("carries its highest level; a quiet row says Nothing waiting", () => {
    expect(row().getByTestId("project-row-item").dataset.level).toBe("0");
    cleanup();
    const loud = row({ needs: needs([["stuck", 1]]) });
    expect(loud.getByTestId("project-row-item").dataset.level).toBe("2");
    expect(loud.getByTestId("project-row-needs").textContent).toBe("1 probably stuck");
  });

  it("something working: a still dot, never a pulse", () => {
    const view = row({ open: { open: 2, working: 1, apps: 1 } });
    expect(view.getByTestId("project-row-working").className).not.toMatch(/animate/);
  });

  it("a folder that moved is a note on its row, never red", () => {
    const view = row({ project: { ...project, missing: true } });
    const missing = view.getByTestId("project-row-missing");
    expect(missing.dataset.level).toBe("1");
    expect(missing.className).not.toContain("text-danger");
  });

  it("the heads and the list have no rules; the empty line no box", () => {
    expect(render(<ProjectRowsHead />).container.innerHTML).not.toMatch(/border-b/);
    cleanup();
    const list = render(<ProjectsScreen projects={MOCK_PROJECTS} sessions={MOCK_SESSIONS} loading={false} now={NOW} onNewProject={() => undefined} />);
    expect(list.getByTestId("projects-list").className).not.toMatch(/divide/);
    cleanup();
    const empty = render(<ProjectsScreen projects={[]} sessions={[]} loading={false} now={NOW} onNewProject={() => undefined} />);
    expect(empty.getByTestId("projects-empty").className).not.toMatch(/border/);
  });
});
