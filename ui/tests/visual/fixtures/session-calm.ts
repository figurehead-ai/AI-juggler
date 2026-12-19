/**
 * The session pages' reference world, shared by their gallery
 * (`session-pages-gallery.spec.ts`, `subagents-gallery.spec.ts`) and
 * D-117's session-page pass (AJ-E3611: the attention budget's (xiii) and
 * the review page's captures, `calm-captures.spec.ts`). Generic names
 * only; the conversation is the 30-turn `session-chat` fixture.
 *
 * Sessions another app runs: one that asks you (the Claude app), a Codex
 * thread still working, one that ended with no transcript here. AI
 * Juggler's own (`allStatuses`): working with ten subagents (sess-2),
 * asking (sess-3), probably stuck, at its limit, finished, stopped, and
 * stopped with an error (sess-8).
 */
import { allStatuses } from "../fixtures";
import { askingTurns, workingTurns } from "./session-chat";

export const SESSION_T0 = 1_728_800_000_000;
const T0 = SESSION_T0;
const MIN = 60_000;

const conversation = (id: string, extra: Record<string, unknown>) => ({
  open: false,
  id,
  tool: "claude-code",
  account_id: "claude-work",
  account_label: "Work Max",
  project_id: "proj-1",
  cwd: "/Users/you/Dev/web-app",
  title: null,
  git_branch: "main",
  started_ms: T0 - 3_600_000,
  last_activity_ms: T0 - 180_000,
  tokens: { input: 52_000, output: 9_400, cache_read: 210_000, cache_write: 4_100 },
  live: false,
  session_id: null,
  places: [],
  pid: null,
  state: null,
  viewed_ms: null,
  background: false,
  inactive: false,
  ...extra,
});

const member = (id: string) => ({ id, folder: `~/Library/Application Support/ClaudeCodeProfiles/${id}`, plan: null, renewal_date: null, fee_usd: null });
export const account = (key: string, ids: readonly string[], extra: Record<string, unknown> = {}) => ({
  key,
  tool: "claude-code",
  state: "signed_in",
  email: "o…@work.com",
  organisation: null,
  reason: null,
  profiles: ids.map(member),
  plan: "Max",
  renewal_date: null,
  fee_usd: null,
  differs: [],
  ...extra,
});

export const profile = (id: string, label: string, signedIn = true, provider = "claude-code") => ({
  id,
  provider,
  label,
  plan: null,
  login_state: signedIn ? "logged_in" : "logged_out",
  cleanup_opt_in: false,
  renewal_date: null,
  preview_opt_in: false,
  in_place: true,
});

const asking = conversation("asks-1", {
  title: "Fix the flaky checkout test",
  live: true,
  state: "asks_you",
  places: [{ app: "Claude", app_id: "claude-app", profile: "Work Max", instance: "Work", pid: 4242, label: "Claude · Work" }],
  pid: 4242,
  viewed_ms: T0 - 120_000,
});
const working = conversation("work-1", {
  tool: "codex",
  account_id: "codex-main",
  account_label: "Codex",
  cwd: "/Users/you/Dev/shop-api",
  // A long title: one line, an ellipsis, all of it on hover.
  title: "Add pagination to the orders endpoint with page and limit, a default of 50, a maximum of 200, and the total for page counts",
  live: true,
  state: "working",
  places: [{ app: "ChatGPT", app_id: "chatgpt", profile: "Codex", instance: null, pid: 5151, label: "ChatGPT" }],
  pid: 5151,
  last_activity_ms: T0 - 60_000,
  // Not counted yet: Usage says so, and its tab stays.
  tokens: null,
});
const ended = conversation("ended-1", { title: "Move the orders API to v2", account_id: "claude-personal", account_label: "Personal", last_activity_ms: T0 - 5 * 3_600_000 });

/** The running session's conversation (`allStatuses`' sess-2). */
export const RUNNING_CONVERSATION = "822e4125-e07d-4866-9954-ec9295efb079";

export const PAGE_FIXTURE = {
  ...allStatuses,
  // A second profile on Work's account: it shares Work's runway.
  accounts: [...(allStatuses.accounts as unknown[]), profile("claude-work-2", "Work 2"), profile("codex-main", "Codex", true, "codex")],
  conversations: [asking, working, ended],
  subscriptions: [account("work", ["claude-work", "claude-work-2"], { plan: "Max" }), account("me", ["claude-personal"], { email: "o…@me.com", plan: "Pro" })],
  last_messages: {
    "asks-1": { state: "shown", redacted: 1, turns: askingTurns(T0) },
    "work-1": { state: "shown", redacted: 0, layout: "folded", turns: workingTurns(T0) },
    [RUNNING_CONVERSATION]: {
      state: "shown",
      redacted: 0,
      turns: [
        { speaker: "you", text: "Read the model from the new store and keep the old one as a fallback." },
        { speaker: "assistant", text: "Done: the read model comes from the store, and the old path stays behind a flag until the migration lands." },
      ],
    },
  },
};

/** Work's runway on the session's side column. */
export const RUNWAY = (t0: number) => [
  {
    account: "claude-work",
    five_hour: { state: "tracking", percentage: 38, resets_at_ms: t0 + 2 * 3_600_000, burned_tokens: 0, measured_at_ms: t0 - 60_000 },
    weekly: { state: "tracking", percentage: 59, resets_at_ms: t0 + 4 * 86_400_000, burned_tokens: 0, measured_at_ms: t0 - 60_000 },
    renewal: { state: "none", label: "", entered_by_user: false },
    forecast: { state: "none" },
  },
];

const target = (recipe: string, id: string, label: string) => ({
  recipe_id: recipe, provider: "claude-code", account_id: id, account_label: label, badge: "Same tool · Full", validated: true,
  cross_provider: false, drops: [], score: 0.5, filtered_reason: null, top_factors: [], factors: [], confidence: "Computed", tte_min: null, suggested: false,
});
/** AJ-E2108: a profile on another account, and one on the same. */
export const SWITCH_TARGETS = [target("p-2", "claude-personal", "Personal"), target("p-w2", "claude-work-2", "Work 2")];

export const agent = (id: string, extra: Record<string, unknown>) => ({
  id,
  kind: "general-purpose",
  task: null,
  status: "done",
  started_ms: T0 - 40 * MIN,
  ended_ms: T0 - 31 * MIN,
  duration_ms: 9 * MIN,
  parent: null,
  depth: 1,
  background: true,
  has_conversation: true,
  model: "claude-sonnet-4-5",
  ...extra,
});

const FIX = "fix the totals and add tests for rounding";
const SPLIT = "split the checkout page into components";

/** Ten subagents under three messages: three running (one with two of
 * its own, three deep), one failed, one stopped, one unknown. */
export const SUBAGENT_ITEMS = [
  agent("a4", { task: "Write tests for the tail reader, then run them until they pass", status: "running", started_ms: T0 - 6 * MIN, ended_ms: null, duration_ms: 6 * MIN, own_tokens: 288_000, asked: FIX, asked_ms: T0 - 12 * MIN, model: "claude-opus-4-1" }),
  agent("a3", { kind: "frontend-worker", task: "Run the full test suite and report failures", status: "running", started_ms: T0 - 9 * MIN, ended_ms: null, duration_ms: 9 * MIN, own_tokens: 390_000, asked: FIX, asked_ms: T0 - 12 * MIN, model: "claude-opus-4-1", prompt: "Run the whole test suite (unit and integration). For every failure, list the test, the file and line, and the first line of the error. Don't fix anything yet.\n\nGroup the failures by the module they're in, and say which ones look like the same cause.\nIf the suite takes longer than 10 minutes, report what you have.\nKeep the output short.\nUse the project's own scripts.", files: ["src/cart/store.ts", "src/cart/tax.ts", "src/cart/round.ts", "tests/cart.test.ts", "tests/tax.test.ts", "tests/round.test.ts", "tests/fixtures/cart.json"], detail: { tools: { total: 38, reads: 12, searches: 9, commands: 6, edits: 4, other: 7 }, lines: { added: 120, removed: 34 }, files_total: 7, tokens: { input: 21_000, output: 34_000, cache_read: 320_000, cache_write: 15_000, reasoning: 0 }, cost_usd: 0.92, share_pct: 6.1, counted: "in_session", commands: 6, processes: [{ key: "p:61044:1", pid: 61044, name: "npm", command: "npm run dev", rss_bytes: 212_000_000, cpu_pct: 1.2, alive: true }] } }),
  agent("n1", { kind: "Explore", task: "Find where the suite's fixtures are written", parent: "a3", depth: 2, background: false, started_ms: T0 - 8 * MIN, ended_ms: T0 - 7 * MIN, duration_ms: 32_000, own_tokens: 38_000, model: "claude-haiku-4-5", result: "## Found them\n\nThe fixtures are written by `tests/fixtures/build.ts` before each run:\n\n- `cart.json` from the seed\n- `tax.json` from the rates table\n\nNothing else writes there.", files: [] }),
  agent("n2", { kind: "Explore", task: "Read the tax tables", parent: "a3", depth: 2, status: "running", background: true, started_ms: T0 - 2 * MIN, ended_ms: null, duration_ms: 2 * MIN, own_tokens: 22_000, model: "claude-haiku-4-5" }),
  agent("n3", { kind: "Explore", task: "Check the rounding helper's callers", parent: "n2", depth: 3, background: false, started_ms: T0 - MIN, ended_ms: T0 - 0.5 * MIN, duration_ms: 30_000, own_tokens: 9_000, model: "claude-haiku-4-5" }),
  agent("a2", { kind: "code-reviewer", task: "Review how parse errors are reported", status: "failed", started_ms: T0 - 11 * MIN, ended_ms: T0 - 8 * MIN, duration_ms: 3 * MIN, own_tokens: 96_000, asked: FIX, asked_ms: T0 - 12 * MIN, failure: "The diff it was asked to review no longer exists (the branch was rebased)." }),
  agent("b1", { kind: "Plan", task: "Plan the component split", started_ms: T0 - 25 * 60 * MIN, ended_ms: T0 - 24.5 * 60 * MIN, duration_ms: 30 * MIN, own_tokens: 140_000, asked: SPLIT, asked_ms: T0 - 25.1 * 60 * MIN }),
  agent("b2", { task: "Move the summary into its own component", started_ms: T0 - 24 * 60 * MIN, ended_ms: T0 - 23.8 * 60 * MIN, duration_ms: 12 * MIN, own_tokens: 210_000, asked: SPLIT, asked_ms: T0 - 25.1 * 60 * MIN }),
  agent("b3", { task: "Move the totals into their own component", status: "stopped", started_ms: T0 - 24 * 60 * MIN, ended_ms: T0 - 23.9 * 60 * MIN, duration_ms: 6 * MIN, own_tokens: 70_000, asked: SPLIT, asked_ms: T0 - 25.1 * 60 * MIN }),
  agent("a0", { kind: null, task: null, status: "unknown", started_ms: null, ended_ms: null, duration_ms: null, background: null, has_conversation: false, model: null }),
];

/** AJ-E3611: the session pages' world with sess-2's ten subagents in. */
export const SESSION_CALM = {
  ...PAGE_FIXTURE,
  sessions: allStatuses.sessions.map((session) => (session.id === "sess-2" ? { ...session, subtask_count: 3 } : session)),
  subagents: { [RUNNING_CONVERSATION]: { live: true, session_tokens: 2_100_000, items: SUBAGENT_ITEMS } },
};
