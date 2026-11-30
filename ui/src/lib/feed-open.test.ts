/**
 * AJ-E3702 R11: every feed item opens its thing, no dead end: a session's
 * page, another app's conversation, a pool (its task or its thread), an
 * Account, This Mac, a project (a switch's: it has no page of its own). Each kind the read model sends is listed
 * here with the door it opens; an item with none says so (false), so the
 * post offers no Open that does nothing. The ↗ to an App is the rail
 * row's (`railRowOf`) while the session is open there; AJ-E3713 R3's
 * gesture bar has Open go to the thing itself.
 */
import { describe, expect, it, vi } from "vitest";
import { openFeedItem, railRowOf, type FeedDoors } from "./feed-open";
import { feedItem } from "../preview/feed";
import type { FeedItemInfo } from "./ipc/feed";
import { conversationItem, sessionItem } from "./rail-items";
import { instance } from "../test/fixtures";
import { placesConversations } from "../preview/places";

function doors(): FeedDoors & { calls: string[] } {
  const calls: string[] = [];
  return {
    calls,
    onOpenSession: (id) => calls.push(`session:${id}`),
    onOpenThisMac: () => calls.push("this-mac"),
    onOpenUsage: () => calls.push("usage"),
    host: {
      openConversationById: (account, id) => calls.push(`conversation:${account}/${id}`),
      openPool: (id) => calls.push(`pool:${id}`),
      openAccountById: (id) => calls.push(`account:${id}`),
      openProjectById: (id) => calls.push(`project:${id}`),
    },
  };
}

const item = (kind: string, category: string, target: Partial<FeedItemInfo["target"]>) => feedItem({ id: `${kind}:1`, at_ms: 1, kind, category, target });

describe("AJ-E3702 R11 — each kind opens its thing", () => {
  it.each([
    ["a session's turn", item("finished", "finished", { session_id: "s1", project_id: "p1" }), "session:s1"],
    ["a crash", item("failed", "failed", { session_id: "s2" }), "session:s2"],
    ["an answered need", item("answered", "sessions", { session_id: "s3" }), "session:s3"],
    ["another app's conversation", item("worked", "sessions", { conversation_id: "c1", account_id: "work", project_id: "p1" }), "conversation:work/c1"],
    // A switch has no page of its own: the read model sends its project.
    ["a switch", item("switch", "switches", { project_id: "p2" }), "project:p2"],
    ["a failed switch", item("switch_failed", "switches", { project_id: "p2" }), "project:p2"],
    ["a task", item("task_done", "tasks", { task_id: "t1", pool_id: "pool-a" }), "pool:pool-a"],
    ["a pool thread's note", item("message", "pools", { thread_id: "th1", pool_id: "pool-b" }), "pool:pool-b"],
    ["an Account's room", item("quota", "switches", { account_id: "work" }), "account:work"],
    ["an Account's credits", item("credits", "switches", { account_id: "work" }), "account:work"],
    ["a reset", item("reset", "switches", { account_id: "side" }), "account:side"],
    ["a renewal", item("renewal", "switches", { account_id: "side" }), "account:side"],
    ["This Mac", item("this_mac", "this_mac", { page: "this_mac" }), "this-mac"],
    // AJ-E3704 W10: a day's usage opens Usage, even when it names an Account.
    ["a day's usage", item("usage_day", "switches", { account_id: "work" }), "usage"],
    ["a project's own news", item("update", "all", { project_id: "p9" }), "project:p9"],
  ])("%s", (_name, one, door) => {
    const to = doors();
    expect(openFeedItem(one, to)).toBe(true);
    expect(to.calls).toEqual([door]);
  });

  it("a session wins over its project, and an Account's kinds open the Account, not its conversation's project", () => {
    const to = doors();
    openFeedItem(item("finished", "finished", { session_id: "s1", project_id: "p1", account_id: "work" }), to);
    openFeedItem(item("quota", "switches", { account_id: "work", project_id: "p1" }), to);
    expect(to.calls).toEqual(["session:s1", "account:work"]);
  });

  it("says when there is nothing to open, so no Open does nothing", () => {
    const to = doors();
    expect(openFeedItem(item("update", "all", {}), to)).toBe(false);
    // A door the window doesn't have is no door.
    expect(openFeedItem(item("task_done", "tasks", { pool_id: "pool-a" }), { host: {}, onOpenSession: vi.fn() })).toBe(false);
    expect(to.calls).toEqual([]);
  });
});

describe("the ↗: the rail's row while the session is open in its App", () => {
  it("finds the live row of the item's session or conversation, never an ended one", () => {
    const none = () => null;
    const live = sessionItem(instance({ id: "s1", status: "running" }), none, false);
    const ended = sessionItem(instance({ id: "s2", status: "finished" }), none, false);
    const open = placesConversations(Date.now()).find((one) => one.live);
    if (!open) throw new Error("the places fixture has an open conversation");
    const chat = conversationItem({ ...open, id: "c1" }, none, null);
    expect(live.live).toBe(true);
    expect(ended.live).toBe(false);
    expect(chat.live).toBe(true);
    const rows = [live, chat, ended];
    expect(railRowOf(item("finished", "finished", { session_id: "s1" }), rows)).toBe(live);
    expect(railRowOf(item("finished", "finished", { session_id: "s2" }), rows)).toBeNull();
    expect(railRowOf(item("worked", "sessions", { conversation_id: "c1", account_id: "w" }), rows)).toBe(chat);
    expect(railRowOf(item("quota", "switches", { account_id: "w" }), rows)).toBeNull();
  });
});
