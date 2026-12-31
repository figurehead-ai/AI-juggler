/**
 * One place works out a session's need, for every session alike: a
 * session in another app's row reads the need its backend row carries
 * (stuck, at its limit, room again), in the words a session in AI
 * Juggler's terminal has; one closed during a turn says so on its ended
 * row; room again stays said on the row once the need has gone.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { conversationItem, needWord, sessionItem } from "./rail-items";
import type { ConversationInfo } from "./ipc/conversations";
import { instance, served } from "../test/fixtures";

// Wed 2 Dec 2026, 9:00 AM local.
const NOW = new Date(2026, 11, 2, 9, 0).getTime();
const RESETS_AHEAD = new Date(2026, 11, 2, 11, 40).getTime();
const RESET_SINCE = new Date(2026, 11, 2, 8, 30).getTime();

/** What a test names of a row: its facts, and its `need` (null: none). */
type Over = Partial<Omit<ConversationInfo, "need">> & { need?: string | null };

/** A session in another app, with the backend row's `need` and `ended_how`. */
function conversation({ need, ...over }: Over): ConversationInfo {
  const row: ConversationInfo = served({
    id: "conv-1",
    tool: "claude-code",
    account_id: "acct-work",
    account_label: "Work Max",
    project_id: null,
    cwd: "/x/harbour",
    title: "Fee table",
    git_branch: null,
    started_in: null,
    app: null,
    started_from: null,
    started_ms: NOW - 3_600_000,
    last_activity_ms: NOW - 600_000,
    tokens: null,
    live: true,
    session_id: null,
    places: [],
    pid: null,
    state: "idle",
    probably: false,
    viewed_ms: null,
    background: false,
    inactive: false,
    subtask_count: null,
    ...over,
  });
  // The test's own need stands (null: none); else the rule's.
  if (need === null) delete row.need;
  else if (need !== undefined) row.need = need;
  return row;
}

const item = (over: Over) => conversationItem(conversation(over), () => null, null);

describe("a session in another app reads the need its row carries", () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(NOW);
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("stuck: Probably stuck, a need", () => {
    const row = item({ state: "working", need: "stuck" });
    expect(row.need).toBe("stuck");
    expect(row.probably).toBe(true);
    expect(needWord(row)).toBe("Probably stuck");
  });

  it("at its limit: Limit reached, as in AI Juggler's terminal", () => {
    const paused = { at_ms: NOW - 1_200_000, window: "five_hour", resets_at_ms: RESETS_AHEAD };
    const row = item({ need: "limit", paused });
    expect(row.need).toBe("limit");
    const inTerminal = sessionItem(instance({ status: "quota_blocked", needs_attention: "quota_blocked" }), () => null, false);
    expect(needWord(row)).toBe(needWord(inTerminal));
    expect(needWord(row)).toBe("Limit reached");
  });

  it("past its reset: Room again, and still said once looked at", () => {
    const paused = { at_ms: NOW - 3 * 3_600_000, window: "five_hour", resets_at_ms: RESET_SINCE };
    const row = item({ need: "resume", paused });
    expect(row.need).toBe("resume");
    expect(needWord(row)).toBe("Room again");
    // Looked at since: no need, the row still says it.
    const looked = item({ need: null, paused });
    expect(looked.need).toBeNull();
    expect(needWord(looked)).toBe("Room again");
  });

  it("closed during a turn: its ended row says so, and it needs nothing", () => {
    const row = item({ live: false, state: null, ended_how: "closed_mid_turn" });
    expect(row.state).toBe("ended");
    expect(row.need).toBeNull();
    expect(needWord(row)).toBe("Closed during a turn");
    // Closed between turns: just Ended.
    expect(needWord(item({ live: false, state: null }))).toBe("Ended");
  });
});
