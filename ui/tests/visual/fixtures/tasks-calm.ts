/**
 * D-117 (AJ-E3606, Tasks, calm): the Tasks screen's reference board,
 * shared by the attention budget (`attention-budget.spec.ts`) and the
 * review page's captures (`calm-captures.spec.ts`). Generic names only.
 *
 * Thirteen tasks over three projects' pools: three ready (one high), two
 * in progress, two in review (each would offer Approve on its card), one
 * blocked on another, two done; an epic with two stories for the plan.
 * One held change waits on you (an agent asks to take the blocked task's
 * blocker: L2, the board's one need) and one agent asks for a session.
 */
import { GATE_NOW } from "../axe-gallery";
import { allStatuses, type FixtureSet } from "../fixtures";

const T0 = GATE_NOW;
const MIN = 60_000;

export const TASKS_FIXTURE: FixtureSet = {
  ...allStatuses,
  projects: [
    ...allStatuses.projects,
    { id: "proj-4", root: "/Users/dev/docs-site", name: "docs-site", last_activity_ms: T0 - 26 * 3_600_000, active_instance: null, accounts_used: ["Personal"], instance_count: 0, history_sessions: 9, history_last_used_ms: null, repo: null, missing: false },
    { id: "proj-5", root: "/Users/dev/api-gateway", name: "api-gateway", last_activity_ms: T0 - 4 * 86_400_000, active_instance: null, accounts_used: ["Work Max"], instance_count: 0, history_sessions: 3, history_last_used_ms: null, repo: null, missing: false },
  ],
};

type Row = [id: string, pool: string, kind: string, parent: string | null, title: string, status: string, holder: string | null, session: string | null, extra?: Record<string, unknown>];
const ROWS: Row[] = [
  ["aj-e001", "pool-default:proj-2", "epic", null, "Checkout v2", "in_progress", null, null, { items: 4, items_done: 1 }],
  ["aj-s001", "pool-default:proj-2", "story", "aj-e001", "Totals", "in_progress", null, null, { items: 2, items_done: 0 }],
  ["aj-s002", "pool-default:proj-2", "story", "aj-e001", "Copy", "in_review", null, null, { items: 2, items_done: 1 }],
  ["aj-0001", "pool-default:proj-2", "task", "aj-s001", "Round tax per line", "ready", null, null],
  ["aj-0002", "pool-default:proj-2", "task", "aj-s001", "Fix the cart totals", "in_progress", "Builder", "sess-3"],
  ["aj-0003", "pool-default:proj-2", "task", "aj-s002", "Checkout copy pass", "in_review", "Writer", null],
  ["aj-0008", "pool-default:proj-2", "task", "aj-s002", "Declined-card message", "done", "Writer", null],
  ["aj-0004", "pool-default:proj-4", "task", null, "Screenshots for step 3", "ready", null, null],
  ["aj-0009", "pool-default:proj-4", "task", null, "Proofread the install page", "in_review", "Reviewer", null],
  ["aj-e002", "pool-default:proj-5", "epic", null, "Gateway", "in_progress", null, null, { items: 2, items_done: 0 }],
  ["aj-s003", "pool-default:proj-5", "story", "aj-e002", "Auth", "in_progress", null, null, { items: 2, items_done: 0 }],
  ["aj-0005", "pool-default:proj-5", "task", "aj-s003", "Refresh-token retries", "in_progress", "Planner", "sess-2"],
  ["aj-0006", "pool-default:proj-5", "task", "aj-s003", "Rotate signing keys", "blocked", null, null, { stored_status: "ready", blocked_by: ["aj-0005"] }],
  ["aj-0007", "pool-default:proj-1", "task", null, "Split the read model", "ready", null, null, { priority: "high" }],
  ["aj-0010", "pool-default:proj-1", "task", null, "Drop the old cache table", "done", "Builder", null],
];

export const TASKS = ROWS.map(([id, pool, kind, parent, title, status, holder, session, extra], n) => ({
  id,
  pool_id: pool,
  kind,
  parent_id: parent,
  title,
  status,
  stored_status: null,
  priority: "normal",
  holder,
  holder_session_id: session,
  blocked_by: [],
  items: 0,
  items_done: 0,
  written_by: "Planner",
  by_agent: true,
  updated_at_ms: T0 - (n + 2) * 7 * MIN,
  issue_label: null,
  ...extra,
}));

export const TASK_DETAILS = {
  "aj-0003": {
    pool_name: "storefront · all sessions",
    body: "Tighten the checkout's words: the button, the totals line and the error for a declined card.",
    acceptance: "- every string under 40 characters\n- the declined-card error says what to do",
    history: [
      { id: 2, at_ms: T0 - 20 * MIN, who: "Writer", by_agent: true, what: "moved it: In progress → In review" },
      { id: 1, at_ms: T0 - 90 * MIN, who: "Planner", by_agent: true, what: "added it" },
    ],
  },
  "aj-0006": {
    pool_name: "api-gateway · all sessions",
    body: "Rotate the gateway's signing keys once the refresh-token retries are in.",
    history: [{ id: 1, at_ms: T0 - 120 * MIN, who: "Planner", by_agent: true, what: "added it" }],
  },
};

/** One held change (L2: an agent asks to take a task above its pool's
 * level) and one request for a session (L2), both on the board's tasks. */
export const TASK_NEEDS = [
  { id: "need-ask-1", kind: "ask", pool_id: "pool-default:proj-2", pool_name: "storefront · all sessions", task_id: "aj-0003", task_title: "Checkout copy pass", title: "Writer wants to change a task", detail: "Move it back to In progress to add the receipt email", offer_always: false, project_id: "proj-2", at_ms: T0 - 6 * MIN },
  { id: "need-launch-1", kind: "launch", pool_id: "pool-default:proj-1", pool_name: "ai-juggler · all sessions", task_id: "aj-0007", task_title: "Split the read model", title: "Planner asks for a session for a task", detail: "Split the read model", offer_always: false, project_id: "proj-1", at_ms: T0 - 12 * MIN },
];

export const TASKS_SEED = { tasks: TASKS, details: TASK_DETAILS, needs: TASK_NEEDS };
