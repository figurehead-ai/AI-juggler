/**
 * AJ-E805 R3 (idle CPU, 0.5.3): a change of the conversation index reads
 * the projects alone; the sessions' change reads every list. It read all
 * five lists on each index change: about 49 reads a minute with ten
 * sessions at work (the probe of the 0.5.3 build), nearly all with the
 * answer shown already.
 */
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

const { seen, count } = vi.hoisted(() => {
  const heard = { calls: [] as string[], conversations: [] as ((change: string) => void)[], sessions: [] as (() => void)[] };
  const counted = (name: string) => () => {
    heard.calls.push(name);
    return Promise.resolve([]);
  };
  return { seen: heard, count: counted };
});
vi.mock("../lib/ipc/project-folders", async (original) => ({ ...(await original<object>()), projectsList: count("projects"), projectsBackfill: () => Promise.resolve() }));
vi.mock("../lib/ipc/instances", async (original) => ({
  ...(await original<object>()),
  instancesList: count("instances"),
  onSessionsUpdated: (handler: () => void) => {
    seen.sessions.push(handler);
    return () => undefined;
  },
}));
vi.mock("../lib/ipc/accounts", async (original) => ({ ...(await original<object>()), accountsList: count("accounts") }));
vi.mock("../lib/ipc/launch", async (original) => ({ ...(await original<object>()), launchRecipesList: count("setups") }));
vi.mock("../lib/ipc/switchBack", async (original) => ({ ...(await original<object>()), switchBackSuggestions: count("switch-backs") }));
vi.mock("../lib/ipc/conversations", async (original) => ({
  ...(await original<object>()),
  onConversationsChanged: (handler: (change: string) => void) => {
    seen.conversations.push(handler);
    return () => undefined;
  },
}));

import { useAppData } from "./use-app-data";

afterEach(cleanup);

it("an index change reads the projects alone; a sessions change reads every list", async () => {
  const { result } = renderHook(() => useAppData({ kind: "none" }, () => {}));
  await waitFor(() => expect(result.current.loaded).toBe(true));
  await act(async () => new Promise((done) => setTimeout(done, 1100)));
  seen.calls.length = 0;
  await act(async () => {
    seen.conversations.forEach((handler) => handler("index"));
    await new Promise((done) => setTimeout(done, 50));
  });
  expect(seen.calls).toEqual(["projects"]);
  // What's open moving ("live") reads nothing here.
  seen.calls.length = 0;
  await act(async () => new Promise((done) => setTimeout(done, 1100)));
  await act(async () => {
    seen.conversations.forEach((handler) => handler("live"));
    await new Promise((done) => setTimeout(done, 50));
  });
  expect(seen.calls).toEqual([]);
  await act(async () => {
    seen.sessions.forEach((handler) => handler());
    await new Promise((done) => setTimeout(done, 50));
  });
  expect([...seen.calls].sort()).toEqual(["accounts", "instances", "projects", "setups", "switch-backs"]);
});
