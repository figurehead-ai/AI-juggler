/**
 * 0.5.11: the one table the backend's rule (`sessions::shown`) is held to
 * (`lib/fixtures/sessions-shown.json`, the Rust test
 * `the_windows_table_is_this_rule`), looked up by a row's facts: the
 * `open` and `unlisted` the backend serves for it. For the design
 * preview's stand-in backend (`preview/shown`) and test data only; the
 * window reads the served values and never works them out. Plain data,
 * no imports with effects (the Playwright fixtures read it in Node).
 */
import table from "../lib/fixtures/sessions-shown.json";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

/** Each reason the backend says a row isn't listed, by the table's key. */
const REASONS = new Map<string, string>(Object.entries(table.reasons));
const said = (key: string | null | undefined): string | undefined => (key ? REASONS.get(key) : undefined);

/** The table's one case for `facts`. A row whose facts it doesn't hold
 * is a fault (a status the backend has no word for, a fixture missing a
 * field it always sends): it throws, so a test fails, and never drops
 * out of the rail quietly. */
function only<T extends object>(cases: readonly T[], facts: Partial<T>): T {
  const found = cases.filter((c) => Object.entries(facts).every(([key, value]) => Reflect.get(c, key) === value));
  if (found.length !== 1) throw new Error(`sessions-shown.json holds ${found.length} cases for ${JSON.stringify(facts)}, not one`);
  return found[0]!;
}

/** A conversation's headless flag as the backend sends it: always there
 * (`ConversationInfo::background`); a row saved before it existed (the
 * replica's) wasn't one. */
const headless = (row: Pick<ConversationInfo, "background">): boolean => Object.hasOwn(row, "background") && row.background;

/** The `open` the backend serves for a row. A stored session: its
 * status, whether it is parked, whether its tool says it ended. A
 * conversation-index session: live, and headless. */
export function servedOpen(row: Pick<InstanceInfo, "status" | "parked" | "runtime"> & Partial<Pick<InstanceInfo, "attention">> | Pick<ConversationInfo, "live" | "background">): boolean {
  if ("live" in row) return only(table.open.conversations, { live: row.live, background: headless(row) }).open;
  // Ended at its limit (before its reset or after) is ended too: closed.
  const closed = row.status === "quota_blocked" && (row.attention?.rule === "quota_exit" || row.attention?.rule === "limit_reset");
  return only(table.open.sessions, { status: row.status, parked: row.parked != null, ended: row.runtime?.state === "ended" || closed }).open;
}

/** Why the backend doesn't list a stored session (undefined: it does):
 * archived, or its project (by id) among the `forgotten`. */
export function servedSessionUnlisted(row: Pick<InstanceInfo, "lifecycle" | "project_id">, forgotten: ReadonlySet<string>): string | undefined {
  const projectForgotten = row.project_id != null && forgotten.has(row.project_id);
  return said(only(table.unlisted.sessions, { archived: row.lifecycle === "archived", project_forgotten: projectForgotten }).unlisted);
}

/** Why the backend doesn't list a conversation-index session (undefined:
 * it does): the app it is open in (its first place) is among the
 * `turnedOff`. */
export function servedConversationUnlisted(row: Pick<ConversationInfo, "places">, turnedOff: (appId: string) => boolean): string | undefined {
  const appId = (row.places ?? [])[0]?.app_id;
  return said(only(table.unlisted.conversations, { app_turned_off: appId != null && turnedOff(appId) }).unlisted);
}
