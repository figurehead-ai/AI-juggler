/**
 * The one table the backend's need rule (`sessions::need`) is held to
 * (`lib/fixtures/session-needs.json`, the Rust test
 * `the_windows_table_is_this_rule`), looked up by a row's facts: the
 * `need` the backend serves for it. For the design preview's stand-in
 * backend (`preview/shown`) and test data only; the window reads the
 * served value and never works it out.
 */
import table from "../lib/fixtures/session-needs.json" with { type: "json" };
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

type Facts = Record<string, string | boolean | null>;

/** `need` as the backend sends it: left out when there's none. */
export const needOf = (need: string | undefined): { need?: string } => (need ? { need } : {});

/** The need of the first case in `list` whose facts all hold. */
function first(list: readonly Record<string, unknown>[], facts: Facts): string | undefined {
  const found = list.find((c) => Object.entries(c).every(([key, value]) => key === "need" || facts[key] === value));
  const need = found?.need;
  return typeof need === "string" ? need : undefined;
}

/** A status that is an attention word itself, as the table's facts read it. */
const NEED_STATUSES = new Set(["waiting_user", "stuck", "quota_blocked", "failed"]);
/** The attention rules of a session that ended at its limit. */
const CLOSED_RULES = new Set(["quota_exit", "limit_reset"]);

type SessionRow = Partial<Pick<InstanceInfo, "status" | "needs_attention" | "attention" | "runtime" | "parked" | "last_activity_ms" | "started_at_ms">>;
type ConversationRow = Partial<Pick<ConversationInfo, "live" | "session_id" | "state" | "paused" | "last_activity_ms" | "viewed_ms">> & { live: boolean };

/** The `need` the backend serves for a row (undefined: none). `seenMs`:
 * AI Juggler's seen mark on it, when the test or the preview holds one;
 * a conversation is never stuck here (a test names that need itself). */
export function servedNeed(row: SessionRow | ConversationRow, seenMs: number | null = null, now: number = Date.now()): string | undefined {
  return "live" in row ? conversationNeed(row, seenMs, now) : sessionNeed(row, seenMs);
}

/** A session in another app's row, looked up. */
function conversationNeed(row: ConversationRow, seenMs: number | null, now: number): string | undefined {
  const reset = row.paused?.resets_at_ms ?? null;
  const paused = !row.paused ? "none" : reset !== null && reset <= now ? "passed" : "ahead";
  const since = paused === "passed" ? (reset ?? 0) : (row.last_activity_ms ?? 0);
  const looked = Math.max(seenMs ?? 0, row.viewed_ms ?? 0);
  return first(table.conversations, {
    live: row.live,
    run: row.session_id != null,
    state: row.state ?? null,
    stuck: false,
    paused,
    looked: since <= 0 || looked >= since,
  });
}

/** A session in AI Juggler's terminal's row, looked up. */
function sessionNeed(row: SessionRow, seenMs: number | null): string | undefined {
  const status = row.status ?? "";
  const exact = row.runtime?.state ?? null;
  return first(table.sessions, {
    attention: row.needs_attention ?? (NEED_STATUSES.has(status) ? status : null),
    closed: CLOSED_RULES.has(row.attention?.rule ?? ""),
    calm: exact !== null && exact !== "asks_you" && exact !== "ended",
    parked: row.parked != null,
    looked: seenMs !== null && seenMs >= (row.attention?.since_ms ?? row.last_activity_ms ?? row.started_at_ms ?? 0),
    // A stand-in has no crash restarter: a test names that need itself.
    restarting: false,
  });
}
