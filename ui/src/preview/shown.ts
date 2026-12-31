/**
 * 0.5.11: the design preview's stand-in for the backend's one rules
 * (`sessions::shown`, `sessions::need`): each row with the `unlisted`,
 * `open` and `need` the backend serves. Nothing here decides: the facts
 * are looked up in the tables the Rust rules are held to (`shown-table`,
 * `need-table`), with the preview's own
 * Settings applied where the backend applies its own: an app's sessions
 * turned off (`show_sessions_from.<app>`), a project forgotten, a
 * session archived or parked.
 */
import { previewAppSetting } from "../lib/ipc/settings";
import { showSessionsKey } from "../lib/desktop-apps";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { servedConversationUnlisted, servedOpen, servedSessionUnlisted } from "./shown-table";
import { needOf, servedNeed } from "./need-table";

/** Whether the preview's Settings turned an app's sessions off. */
const turnedOff = (appId: string): boolean => previewAppSetting(showSessionsKey(appId)) === "0";

/** The preview's stored sessions as the backend serves them (`projects`:
 * the preview's, for which are forgotten). */
export function servedSessions(rows: InstanceInfo[], projects: readonly ProjectInfo[]): InstanceInfo[] {
  const forgotten = new Set(projects.filter((project) => project.forgotten === true).map((project) => project.id));
  return rows.map((row) => {
    const { unlisted: _was, need: _had, ...rest } = row;
    const unlisted = servedSessionUnlisted(row, forgotten);
    return { ...rest, open: servedOpen(row), ...(unlisted ? { unlisted } : {}), ...needOf(servedNeed(row)) };
  });
}

/** The preview's conversation-index sessions as the backend serves them. */
export function servedConversations(rows: ConversationInfo[]): ConversationInfo[] {
  return rows.map((row) => {
    const { unlisted: _was, need: _had, ...rest } = row;
    const unlisted = servedConversationUnlisted(row, turnedOff);
    return { ...rest, open: servedOpen(row), ...(unlisted ? { unlisted } : {}), ...needOf(servedNeed(row)) };
  });
}
