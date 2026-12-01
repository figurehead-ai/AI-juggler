/**
 * D-117 (AJ-E3606, Tasks, calm): only a need of yours on a task is loud.
 * A held change or a request for a session puts the L2 dot and "Asks you"
 * on its card, once; in review is a note (✓ To review) whose answers are
 * quiet; blocked and a priority are calm words; a status is one neutral
 * tag with its quiet mark; the open task keeps one filled button (the held
 * change's, when one waits).
 */
import { cleanup, render, waitFor, within, fireEvent } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { ActionHostProvider } from "../../components/ItemMenu";
import { MOCK_PROJECTS, MOCK_SESSIONS } from "../../preview/fixtures";
import { resetPreviewTasks, type TaskInfo, type TaskNeedInfo } from "../../lib/ipc/tasks";
import { forgetPaged } from "../../lib/paged";
import { resetPools } from "../../lib/pools";
import { TaskStatus } from "../../pages/tasks/TaskRow";
import { taskLevel } from "../../pages/tasks/words";
import { TasksScreen } from "./TasksScreen";

const NOW = 1_792_600_000_000;
const SHOP = MOCK_PROJECTS[0]!;
const POOL = `pool-default:${SHOP.id}`;

const task = (over: Partial<TaskInfo>): TaskInfo => ({
  id: "aj-0001",
  pool_id: POOL,
  kind: "task",
  parent_id: null,
  title: "Round tax per line",
  status: "ready",
  stored_status: null,
  priority: "normal",
  holder: null,
  holder_session_id: null,
  blocked_by: [],
  waits_on: [],
  items: 0,
  items_done: 0,
  written_by: "Planner",
  by_agent: true,
  updated_at_ms: NOW - 60_000,
  issue_label: null,
  ...over,
});

const need = (over: Partial<TaskNeedInfo>): TaskNeedInfo => ({
  id: "need-1",
  kind: "ask",
  pool_id: POOL,
  pool_name: "shop · all sessions",
  task_id: "aj-0003",
  task_title: "Checkout copy pass",
  title: "Writer wants to change a task",
  detail: "Move it back to In progress",
  offer_always: false,
  project_id: SHOP.id,
  at_ms: NOW - 60_000,
  ...over,
});

beforeEach(() => {
  resetPreviewTasks();
  resetPools();
  Object.assign(window, {
    __AIJ_TASKS_CALLS__: [],
    __AIJ_TASKS__: {
      tasks: [
        task({ id: "aj-0001", title: "Split the read model", priority: "high" }),
        task({ id: "aj-0002", title: "Fix the cart totals", status: "in_progress", holder: "Builder" }),
        task({ id: "aj-0003", title: "Checkout copy pass", status: "in_review", holder: "Writer" }),
        task({ id: "aj-0004", title: "Proofread the install page", status: "in_review", holder: "Reviewer" }),
        task({ id: "aj-0005", title: "Rotate signing keys", status: "blocked", blocked_by: ["aj-0002"] }),
      ],
      needs: [need({}), need({ id: "need-2", kind: "launch", task_id: "aj-0001", task_title: "Split the read model", title: "Planner asks for a session for a task" })],
    },
  });
});
afterEach(() => {
  cleanup();
  forgetPaged();
  localStorage.clear();
});

const screen = () =>
  render(
    <ActionHostProvider host={{}}>
      <TasksScreen projects={MOCK_PROJECTS} sessions={MOCK_SESSIONS} now={NOW} />
    </ActionHostProvider>,
  );

const card = (view: ReturnType<typeof screen>, title: string) => view.getAllByTestId("task-card").find((li) => li.textContent?.includes(title))!;

/** The words in amber or red inside an element (class-wise: the budget
 * spec reads the computed colours in the gate). */
const loud = (root: Element) => [...root.querySelectorAll<HTMLElement>("[class*='text-warning'], [class*='text-danger'], [class*='text-accent-hi']")].map((el) => el.textContent);

describe("the board, calm (AJ-E3606)", () => {
  it("a need of yours is the card's one loud mark: the L2 dot and Asks you", async () => {
    const view = screen();
    await waitFor(() => expect(view.getAllByTestId("task-card-need")).toHaveLength(2));
    const asked = card(view, "Checkout copy pass");
    expect(asked.dataset.level).toBe("2");
    expect(within(asked).getByTestId("task-card-need").dataset.need).toBe("ask");
    expect(within(asked).getByTestId("task-card-need").querySelector(".level-mark[data-level='2']")).toBeTruthy();
    expect(loud(asked)).toEqual(["Asks you"]);
    const launch = card(view, "Split the read model");
    expect(launch.dataset.level).toBe("2");
    expect(within(launch).getByTestId("task-card-need").dataset.need).toBe("launch");
  });

  it("in review and blocked are notes; nothing else on the board is amber, red or accent", async () => {
    const view = screen();
    await waitFor(() => expect(view.getAllByTestId("task-card")).toHaveLength(5));
    const review = card(view, "Proofread the install page");
    expect(review.dataset.level).toBe("1");
    expect(within(review).getByTestId("task-card-to-review").textContent).toContain("To review");
    const blocked = card(view, "Rotate signing keys");
    expect(blocked.dataset.level).toBe("1");
    expect(within(blocked).getByTestId("task-card-waits-on").textContent).toBe("Fix the cart totals");
    expect(card(view, "Fix the cart totals").dataset.level).toBe("0");
    // Only the two needs' words are loud, and the priority is a plain fact.
    expect(loud(view.getByTestId("tasks-board"))).toEqual(["Asks you", "Asks you"]);
    expect(within(card(view, "Split the read model")).getByTestId("task-priority").textContent).toBe("↑ High");
  });

  it("no card carries a filled button: Approve is secondary, Send back… a ghost", async () => {
    const view = screen();
    await waitFor(() => expect(view.getAllByTestId("task-card-approve")).toHaveLength(2));
    expect(view.getByTestId("tasks-board").querySelectorAll("[data-primary]")).toHaveLength(0);
    for (const button of view.getAllByTestId("task-card-send-back")) expect(button.className).not.toMatch(/bg-control|bg-accent/);
  });

  it("the open task keeps one filled button: the held change's, when one waits", async () => {
    const view = screen();
    const asked = await waitFor(() => card(view, "Checkout copy pass"));
    fireEvent.click(within(asked).getByTestId("task-card-open"));
    const open = await view.findByTestId("tasks-open");
    await waitFor(() => expect(within(open).getByTestId("task-approve")).toBeTruthy());
    await waitFor(() => expect(within(open).getByTestId("task-asks")).toBeTruthy());
    expect(within(open).getByTestId("task-approve").hasAttribute("data-primary")).toBe(false);
    expect(view.container.querySelectorAll("[data-primary]")).toHaveLength(1);
  });

  it("without a held change the open task's Approve is the one fill", async () => {
    const view = screen();
    const review = await waitFor(() => card(view, "Proofread the install page"));
    fireEvent.click(within(review).getByTestId("task-card-open"));
    const open = await view.findByTestId("tasks-open");
    await waitFor(() => expect(within(open).getByTestId("task-approve").hasAttribute("data-primary")).toBe(true));
    expect(view.container.querySelectorAll("[data-primary]")).toHaveLength(1);
  });
});

describe("a status, calm (AJ-E3606)", () => {
  it("is one neutral tag with its quiet mark, never a tint", () => {
    const marks: Record<string, string | null> = { ready: null, in_progress: "live", in_review: "review", blocked: "waits", todo: null, done: null, cancelled: null };
    for (const [status, mark] of Object.entries(marks)) {
      const view = render(<TaskStatus status={status} />);
      const tag = view.getByTestId("task-status");
      expect(tag.className).toContain("bg-surface-2");
      expect(tag.className).not.toMatch(/soft|text-warning|text-danger|text-accent|text-live|text-success/);
      expect(view.queryByTestId("task-status-mark")?.dataset.mark ?? null).toBe(mark);
      cleanup();
    }
  });

  it("its level is attentionLevel()'s: a need L2, in review and blocked L1, the rest L0", () => {
    expect(taskLevel("ready", true)).toBe(2);
    expect(taskLevel("in_review", false)).toBe(1);
    expect(taskLevel("blocked", false)).toBe(1);
    for (const status of ["ready", "in_progress", "todo", "done", "cancelled"]) expect(taskLevel(status, false)).toBe(0);
  });
});
