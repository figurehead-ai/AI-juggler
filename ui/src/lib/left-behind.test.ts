/**
 * 0.5.5 J25: why processes were left behind, in words: each reason's
 * sentence and suggestion, a paused session's sentence (when its account
 * ran out, when it can go on), and its state wherever it shows ("Paused:
 * out of usage, resets …", never "Ended"), the rail's included.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { leftSuggestion, leftWhyLabel, leftWhySentence, pausedSentence, pausedWord } from "./left-behind";
import { conversationItem, needWord } from "./rail-items";
import type { ConversationInfo } from "./ipc/conversations";
import { stateWord } from "../components/OutsideConversations";
import { served } from "../test/fixtures";

// Wed 2 Dec 2026, 9:00 AM local.
const NOW = new Date(2026, 11, 2, 9, 0).getTime();
const RAN_OUT_TODAY = new Date(2026, 11, 2, 7, 41).getTime();
const RAN_OUT_SAT = new Date(2026, 10, 28, 19, 41).getTime();
const FRIDAY_RESET = new Date(2026, 11, 4, 7, 0).getTime();

describe("why processes were left behind", () => {
  it("says each reason, and suggests by it", () => {
    expect(leftWhySentence("ended", null)).toBe("The session finished; these weren't stopped.");
    expect(leftWhySentence("orphaned", null)).toBe("Their parent is gone; nothing will use them.");
    expect(leftWhySentence("stopped", null)).toBe("You stopped the session; these weren't stopped with it.");
    expect(leftWhySentence("crashed", null)).toBe("The session crashed or ended on an error; these weren't stopped with it.");
    expect(leftWhyLabel("paused")).toBe("Paused, out of usage");
    expect(leftWhyLabel("orphaned")).toBe("Orphaned");
    expect(leftSuggestion("paused")).toBe("keep");
    expect(leftSuggestion("orphaned")).toBe("clean_up");
    expect(leftSuggestion("stopped")).toBe("clean_up");
    expect(leftSuggestion("crashed")).toBe("clean_up");
    expect(leftSuggestion("ended")).toBeNull();
    // Nothing known: nothing said.
    expect(leftWhyLabel(null)).toBeNull();
    expect(leftWhySentence("something-new", null)).toBeNull();
  });

  it("says when a paused session's account ran out and when it can go on", () => {
    expect(pausedSentence({ at_ms: RAN_OUT_TODAY, window: "weekly", resets_at_ms: FRIDAY_RESET }, NOW)).toBe(
      "Its account ran out at 7:41 AM; the work stopped mid-task and can continue after the reset (Fri 7:00 AM). Keep these if you'll continue it.",
    );
    expect(pausedSentence({ at_ms: RAN_OUT_SAT, window: "weekly", resets_at_ms: FRIDAY_RESET }, NOW)).toMatch(/^Its account ran out Sat 7:41 PM; /);
    expect(pausedSentence({ at_ms: RAN_OUT_SAT, window: null, resets_at_ms: RAN_OUT_TODAY }, NOW)).toContain("can continue now: its limit has reset.");
    expect(pausedSentence({ at_ms: null, window: null, resets_at_ms: null }, NOW)).toBe(
      "Its account ran out of usage; the work stopped mid-task and can continue after the reset. Keep these if you'll continue it.",
    );
    expect(leftWhySentence("paused", { at_ms: RAN_OUT_TODAY, window: "weekly", resets_at_ms: FRIDAY_RESET }, NOW)).toContain("(Fri 7:00 AM)");
  });

  it("says a paused state with its reset, by the one reset rule", () => {
    expect(pausedWord({ resets_at_ms: FRIDAY_RESET }, NOW)).toBe("Paused: out of usage, resets Fri 7:00 AM");
    expect(pausedWord({ resets_at_ms: RAN_OUT_TODAY }, NOW)).toBe("Paused: out of usage, reset since");
    expect(pausedWord({ resets_at_ms: null }, NOW)).toBe("Paused: out of usage");
  });
});

function conversation(over: Partial<ConversationInfo>): ConversationInfo {
  return served({
    id: "conv-1",
    tool: "claude-code",
    account_id: "acct-work",
    account_label: "Work",
    project_id: null,
    cwd: "/x/shop",
    title: "Shop checkout",
    git_branch: null,
    started_in: null,
    app: null,
    started_from: null,
    started_ms: RAN_OUT_SAT - 3_600_000,
    last_activity_ms: RAN_OUT_SAT,
    tokens: null,
    live: false,
    session_id: null,
    places: [],
    pid: null,
    state: null,
    probably: false,
    viewed_ms: null,
    background: false,
    inactive: false,
    subtask_count: null,
    ...over,
  });
}

describe("the rail's state of a conversation stopped at its limit", () => {
  const paused = { at_ms: RAN_OUT_SAT, window: "weekly", resets_at_ms: FRIDAY_RESET };
  // The rail reads the clock itself: pin it before FRIDAY_RESET, so the
  // reset is still ahead whatever today's date is.
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(NOW);
  });
  afterEach(() => {
    vi.useRealTimers();
  });
  it("closed, it reads Paused with its reset, never Ended", () => {
    const item = conversationItem(conversation({ paused }), () => null, null);
    expect(item.state).toBe("ended");
    expect(needWord(item)).toMatch(/^Paused: out of usage, resets /);
    expect(needWord(item)).not.toBe("Ended");
    expect(item.need).toBeNull();
    // Its page's head reads the same words.
    expect(stateWord(conversation({ paused }))).toMatch(/^Paused: out of usage, resets /);
  });

  it("open and quiet, it reads Paused, not Done or Idle", () => {
    const item = conversationItem(conversation({ paused, live: true, state: "done_review" }), () => null, null);
    expect(item.state).toBe("idle");
    expect(needWord(item)).toMatch(/^Paused: out of usage/);
  });

  it("at work again, the old stop says nothing", () => {
    const item = conversationItem(conversation({ paused, live: true, state: "working" }), () => null, null);
    expect(needWord(item)).toBe("Working");
  });

  it("without a stop, a closed one still reads Ended", () => {
    expect(needWord(conversationItem(conversation({}), () => null, null))).toBe("Ended");
  });
});
