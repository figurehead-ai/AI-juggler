/**
 * AJ-E3505 req. 4: the rail and the Floor read a session the same way.
 * `fixtures/session-states.json` holds the cases; the Floor's Rust
 * (`crates/juggler-floor/src/state.rs`) runs the same file.
 */
import { describe, expect, it } from "vitest";

import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { StillRunningInfo } from "../types/generated/StillRunningInfo";
import type { ConversationInfo } from "./ipc/conversations";
import { conversationItem, needWord, sessionItem } from "./rail-items";
import { fromConversation } from "../pages/session/model";
import cases from "./fixtures/session-states.json";
import { served } from "../test/fixtures";

const NOW = new Date(2026, 10, 4, 12, 0, 0).getTime();

/** What the backend says still runs: a command at work, a server left on, or nothing. */
function still(c: { at_work?: boolean }): StillRunningInfo | null {
  if (c.at_work === undefined) return null;
  return c.at_work
    ? { at_work: true, subagents: 0, commands: 1, servers: 0, short: "1 running", note: "1 command still running", hint: "It finished its reply, and 1 command it started is still running." }
    : { at_work: false, subagents: 0, commands: 0, servers: 1, short: "server on", note: "server running", hint: "It finished its reply. A server it started is still running." };
}

function own(c: (typeof cases.own)[number]): InstanceInfo {
  return {
    id: "s", provider: "claude-code", account_id: "a1", account_label: "Work", kind: "terminal", project_id: null, cwd: "/w/app",
    started_at_ms: NOW - 60_000, last_activity_ms: NOW, status: c.status, needs_attention: c.needs_attention,
    runtime: c.runtime === null ? null : { state: c.runtime }, still_running: still(c),
  } as unknown as InstanceInfo;
}

function other(c: (typeof cases.other)[number]): ConversationInfo {
  return served({
    id: "c", tool: "claude-code", account_id: "a1", account_label: "Work", project_id: null, cwd: "/w/app", title: "Talk", places: [],
    started_ms: NOW - 60_000, last_activity_ms: NOW, live: c.live, state: c.state, probably: c.probably, viewed_ms: c.looked ? NOW + 1 : null,
    background: false, inactive: false, subtask_count: null, still_running: still(c),
  }) as unknown as ConversationInfo;
}

describe("the header says the rail's word (0.5.16)", () => {
  it.each(cases.other)("another app's: live $live, $state, looked $looked → $word", (c) => {
    const row = other(c);
    const item = conversationItem(row, () => null, null);
    expect(fromConversation(row, item).state.words).toBe(needWord(item));
  });

  // The complaint: the user looked at it in AI Juggler (its own seen
  // mark), the rail said Idle and the header "Done, review it".
  it.each([[true, "Working in background"], [false, "Idle"]])("looked at in AI Juggler, at work %s → %s in both", (at_work, word) => {
    const row = { ...other({ ...cases.other[0]!, state: "done_review", at_work }), viewed_ms: null };
    const item = conversationItem(row, () => null, NOW + 1);
    expect(needWord(item)).toBe(word);
    expect(fromConversation(row, item).state.words).toBe(word);
  });
});

describe("one session, one state on the rail and the Floor (AJ-E3505)", () => {
  it.each(cases.own)("AI Juggler's own: $status / $needs_attention / $runtime, snoozed $snoozed → $rail, $word", (c) => {
    const item = sessionItem(own(c), () => null, c.snoozed);
    expect([item.state, needWord(item)]).toEqual([c.rail, c.word]);
  });

  it.each(cases.other)("another app's: live $live, $state, looked $looked → $rail, $word", (c) => {
    const item = conversationItem(other(c), () => null, null);
    expect([item.state, needWord(item)]).toEqual([c.rail, c.word]);
  });
});
