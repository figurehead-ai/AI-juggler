/**
 * 0.5.11: one rule in Rust (`sessions::shown`), used by every screen and
 * by Bot. Whether a session is open, and whether the rail lists it, are
 * served on each row (`open`, `unlisted`); the window reads them and
 * works neither out itself.
 */
import { describe, expect, it } from "vitest";
import { splitHidden } from "./shown-apps";
import { conversationItem, openNow, sessionItem } from "./rail-items";
import type { ConversationInfo, PlaceInfo } from "./ipc/conversations";
import { instance, served } from "../test/fixtures";

const OFF = "its app's sessions are turned off in Settings";
const TERMINAL: PlaceInfo = { app: "Terminal", shown: "Terminal", app_id: "terminal", profile: null, instance: null, pid: 7, kind: "terminal", app_pid: 6, label: "Terminal" };
const CLAUDE: PlaceInfo = { app: "Claude", shown: "Claude app", app_id: "claude-app", profile: "Work", instance: "Work", pid: 8, kind: "desktop", app_pid: 9, label: "Claude app · Work" };

function talk(id: string, place: PlaceInfo, over: Partial<ConversationInfo> = {}): ConversationInfo {
  return served({
    id, tool: "claude-code", account_id: "a1", account_label: "Work", project_id: null, cwd: "/w", title: id, git_branch: null,
    started_ms: 1, last_activity_ms: 1, tokens: null, live: true, session_id: null, places: [place], pid: 7, state: "idle",
    probably: false, viewed_ms: null, background: false, inactive: false, subtask_count: null, ...over,
  });
}

describe("splitHidden reads the served unlisted", () => {
  it("hides what the backend doesn't list, and counts the open ones each app hides", () => {
    const rows = [
      talk("shown", CLAUDE),
      talk("off-open", TERMINAL, { unlisted: OFF }),
      talk("off-headless", TERMINAL, { unlisted: OFF, background: true }),
      talk("off-closed", TERMINAL, { unlisted: OFF, live: false }),
    ];
    const { shown, hidden } = splitHidden(rows);
    expect(shown.map((c) => c.id)).toEqual(["shown"]);
    expect(hidden).toEqual([{ app: "Terminal", count: 1 }]);
  });

  it("an app's rows the backend lists stay, whatever app they are in", () => {
    const rows = [talk("t", TERMINAL), talk("c", CLAUDE)];
    expect(splitHidden(rows)).toEqual({ shown: rows, hidden: [] });
  });
});

describe("open is what the backend serves", () => {
  const none = () => null;
  it("a row the backend says is open is open, whatever else it says; one it says isn't, isn't", () => {
    expect(openNow(sessionItem(instance({ status: "running" }), none, false))).toBe(true);
    expect(openNow(sessionItem(instance({ status: "quota_blocked", parked: "measured", open: false }), none, false))).toBe(false);
    expect(openNow(sessionItem(instance({ status: "running", open: false }), none, false))).toBe(false);
    expect(openNow(sessionItem(instance({ status: "finished", open: true }), none, false))).toBe(true);
    expect(openNow(conversationItem(talk("live-but-closed", TERMINAL, { open: false }), none, null))).toBe(false);
    expect(openNow(conversationItem(talk("served-open", TERMINAL, { live: false, open: true }), none, null))).toBe(true);
  });

  it("the test rows' own open comes from the backend's one table (sessions-shown.json)", () => {
    expect(instance({ status: "quota_blocked", parked: "measured" }).open).toBe(false);
    expect(instance({ status: "finished" }).open).toBe(false);
    expect(instance({ status: "running", runtime: { kind: "terminal", label: null, beta: false, state: "ended", asks: [], can_steer: false, fell_back: null, error: null, limits: [], cut_off: null } }).open).toBe(false);
    expect(talk("bg", TERMINAL, { background: true }).open).toBe(false);
    expect(talk("closed", TERMINAL, { live: false }).open).toBe(false);
  });
});
