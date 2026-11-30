/**
 * D-117 (AJ-E3607, Accounts and Apps, calm): the Accounts screen's, an
 * Account page's and an App page's reference world, shared by the
 * attention budget (`attention-budget.spec.ts` (xiii)) and the review
 * page's captures (`calm-captures.spec.ts`). Generic names only.
 *
 * Four Accounts on the places desktop (the Claude app's Work Max and
 * Personal profiles, Terminal, ChatGPT), plus a CLI App on Side project
 * with nothing open. Two days:
 * - **busy**: Work Max healthy (62 % left) with sessions on it; Codex at
 *   8 % with its session working (L2: amber, once); Personal out while
 *   its sessions are open (L3: red); Side project out with nothing on it
 *   (L1: a fact, its reset said).
 * - **quiet**: Work Max healthy, Codex in between (40 %), Personal low
 *   (20 %, more than 10 %: a note), Side project out with nothing on it.
 */
import { GATE_NOW } from "../axe-gallery";
import { knownPlacesPreview, placesConversations } from "../../../src/preview/places";

export const ACCOUNTS_T0 = GATE_NOW;
const H = 3_600_000;
const MIN = 60_000;

const account = (id: string, provider: string, label: string, plan: string | null) => ({ id, provider, label, plan, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false });

const ACCOUNTS = [
  account("claude-work", "claude-code", "Work Max", "max-20x"),
  account("claude-personal", "claude-code", "Personal", "pro"),
  account("codex", "codex", "Codex", "pro"),
  account("claude-side", "claude-code", "Side project", null),
];

const PROJECTS = [
  { id: "proj-ai-juggler", root: "/Users/you/Dev/ai-juggler", name: "ai-juggler", last_activity_ms: ACCOUNTS_T0, active_instance: null, accounts_used: [], instance_count: 1, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false },
  { id: "proj-payments", root: "/Users/you/Dev/payments-api", name: "payments-api", last_activity_ms: ACCOUNTS_T0, active_instance: null, accounts_used: [], instance_count: 0, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false },
];

/** The places desktop, plus Side project's two ended sessions. */
function conversations() {
  const rows = placesConversations(ACCOUNTS_T0);
  const ended = (id: string, title: string, hours: number) => ({ ...rows[0]!, id, title, account_id: "claude-side", account_label: "Side project", live: false, places: [], pid: null, state: null, viewed_ms: null, last_activity_ms: ACCOUNTS_T0 - hours * H });
  return [...rows, ended("side-1", "Sketch the landing page", 20), ended("side-2", "Try the new chart library", 50)];
}

const window = (used: number, resetsInMin: number) => ({
  state: used >= 100 ? "exhausted" : "tracking",
  percentage: used,
  badge: "measured",
  stale_note_ms: null,
  resets_at_ms: ACCOUNTS_T0 + resetsInMin * MIN,
  reset_basis: "measured",
  measured_at_ms: ACCOUNTS_T0 - 6 * MIN,
  burned_tokens: 0,
  source: "desktop_app",
  source_words: "the Claude app",
  burned_credits: null,
  headroom_tokens: null,
});

const display = (id: string, five: ReturnType<typeof window>, weekly: ReturnType<typeof window>) => ({
  account: id,
  five_hour: five,
  five_hour_omitted_reason: null,
  weekly,
  weekly_omitted_reason: null,
  model_weeks: [],
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: { state: "wont-exhaust", tte_min: null, range_min: null, range_max: null, badge: "measured" },
  unavailable_reason: null,
  credits: null,
});

export type AccountsDay = "busy" | "quiet";

/** Each Account's two windows on `day`. */
export function accountsQuota(day: AccountsDay) {
  const busy = day === "busy";
  return [
    display("claude-work", window(38, 40), window(45, 3 * 24 * 60)),
    display("codex", busy ? window(92, 95) : window(55, 95), window(60, 4 * 24 * 60)),
    display("claude-personal", busy ? window(100, 2 * 60 + 15) : window(80, 2 * 60 + 15), window(71, 5 * 24 * 60)),
    display("claude-side", window(100, 3 * 60 + 30), window(64, 2 * 24 * 60)),
  ];
}

/** The world's seams for `openCalm`. */
export function accountsSeams(day: AccountsDay): Record<string, unknown> {
  return {
    __AIJ_FIXTURE__: { accounts: ACCOUNTS, projects: PROJECTS, sessions: [], conversations: conversations() },
    __AIJ_PLACES__: knownPlacesPreview(ACCOUNTS_T0),
    __AIJ_QUOTA_DISPLAY__: accountsQuota(day),
  };
}

/** Each Account's level on `day` (D-117's quota rule): what the cards'
 * `data-level` must say, by the Account's folder. */
export const ACCOUNT_LEVELS: Record<AccountsDay, Record<string, number>> = {
  busy: { "claude-work": 0, codex: 2, "claude-personal": 3, "claude-side": 1 },
  quiet: { "claude-work": 0, codex: 0, "claude-personal": 1, "claude-side": 1 },
};
