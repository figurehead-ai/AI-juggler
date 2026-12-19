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

/** The `open` the backend serves for a row. A stored session: its
 * status, whether it is parked, whether its tool says it ended. A
 * conversation-index session: live, and headless. */
export function servedOpen(row: Pick<InstanceInfo, "status" | "parked" | "runtime"> | Pick<ConversationInfo, "live" | "background">): boolean {
  if ("live" in row) return table.open.conversations.find((c) => c.live === row.live && c.background === row.background)?.open ?? false;
  const parked = row.parked != null;
  const ended = row.runtime?.state === "ended";
  return table.open.sessions.find((c) => c.status === row.status && c.parked === parked && c.ended === ended)?.open ?? false;
}

/** Why the backend doesn't list a stored session (undefined: it does):
 * archived, or its project (by id) among the `forgotten`. */
export function servedSessionUnlisted(row: Pick<InstanceInfo, "lifecycle" | "project_id">, forgotten: ReadonlySet<string>): string | undefined {
  const archived = row.lifecycle === "archived";
  const projectForgotten = row.project_id != null && forgotten.has(row.project_id);
  return said(table.unlisted.sessions.find((c) => c.archived === archived && c.project_forgotten === projectForgotten)?.unlisted);
}

/** Why the backend doesn't list a conversation-index session (undefined:
 * it does): the app it is open in (its first place) is among the
 * `turnedOff`. */
export function servedConversationUnlisted(row: Pick<ConversationInfo, "places">, turnedOff: (appId: string) => boolean): string | undefined {
  const appId = (row.places ?? [])[0]?.app_id;
  const off = appId != null && turnedOff(appId);
  return said(table.unlisted.conversations.find((c) => c.app_turned_off === off)?.unlisted);
}
