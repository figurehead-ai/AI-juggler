/**
 * rc22 (A3): a session's App, one order for the backend and the window,
 * so its chip leads to the App that counts it. `fixtures/session-apps.json`
 * holds the cases; the backend's `places::app_of` runs the same file
 * (`crates/juggler-app/src/features/places/tests.rs`). D-159 (AJ-E2113):
 * AI Juggler's own sessions are filed in the backend (`places::session_app`,
 * served as `InstanceInfo.app`); the window reads that answer on the rail,
 * the App page, Search (⌘K) and the session's chip, and files each once.
 */
import { describe, expect, it } from "vitest";

import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { KnownPlaceInfo } from "../types/generated/KnownPlaceInfo";
import type { ConversationInfo, PlaceInfo } from "./ipc/conversations";
import { appIdOfRailKey } from "./apps";
import { appByConversation, appByFolder, appKeyOf, idleSessionsByApp, knownKey, ownersOf } from "./rail-apps";
import { appItems } from "./app-items";
import { conversationItem, sessionItem } from "./rail-items";
import { placeLine } from "../components/palette/RowView";
import { setToolsForTests } from "./tools";
import { PREVIEW_TOOLS } from "../preview/tools";
import { appIdOfSession } from "../pages/session/AccountMenu";
import { fromConversation, fromInstance } from "../pages/session/model";
import cases from "./fixtures/session-apps.json";

setToolsForTests(PREVIEW_TOOLS);

const places: KnownPlaceInfo[] = cases.places.map((place) => ({
  id: place.id,
  app_id: "claude-app",
  app: "Claude",
  instance: place.instance,
  profile: place.instance,
  label: `Claude · ${place.instance}`,
  app_pid: null,
  lost: false,
  keep_alive: false,
  paused: null,
  account_id: place.folder,
  seen_ms: place.seen_ms,
  cannot_start: null,
  recent: place.recent,
  found: false,
}));

const byConversation = appByConversation(places);
const byFolder = appByFolder(places);
/** A rail key as the App id the backend names. */
const appOfKey = (key: string, folder: string) => appIdOfRailKey(key, folder, places);

type OwnCase = (typeof cases.own)[number] & { conversation?: string; ended?: boolean };

/** AI Juggler's session `c` as the backend serves it (`withApp`: with the
 * App `places::session_app` filed it under, `InstanceInfo.app`). */
function own(c: OwnCase, withApp = true): InstanceInfo {
  return {
    open: c.ended === false,
    id: c.id, launch_recipe_id: "r", provider: "claude-code", account_id: c.folder, account_label: c.folder, model: null, launch_model: null,
    running_model: null, model_source: "launch", status: c.ended === false ? "running" : "finished", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
    subtask_count: null, git_branch: null, git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: 1, last_activity_ms: 1,
    machine_id: "this-mac", cwd: "/w", kind: c.kind, adopted: false, project_id: null, conversation_id: c.conversation ?? null, isolation_label: null, app_id: c.launched_in,
    ...(withApp ? { app: c.app } : {}),
  };
}
const OWN: OwnCase[] = cases.own;

const PLACE: Record<string, PlaceInfo> = {
  unnamed: { app: "", shown: "", app_id: null, profile: null, instance: null, pid: 7, kind: null, app_pid: null, label: "" },
  terminal: { app: "Terminal", shown: "Terminal", app_id: null, profile: null, instance: null, pid: 7, kind: "terminal", app_pid: 6, label: "Terminal" },
};

function other(c: (typeof cases.other)[number]): ConversationInfo {
  return {
    open: c.live,
    id: c.id, tool: "claude-code", account_id: c.folder, account_label: c.folder, project_id: null, cwd: "/w", title: "Talk", git_branch: null,
    started_ms: 1, last_activity_ms: 1, tokens: null, live: c.live, session_id: null, places: c.place ? [PLACE[c.place]!] : [], pid: null, state: null,
    probably: false, viewed_ms: null, background: false, inactive: false, subtask_count: null, started_in: c.started_in,
  };
}

describe("a session's App is the backend's (places::app_of), on the rail and on its chip", () => {
  it.each(OWN)("AI Juggler's $id ($kind on $folder, launched in $launched_in, conversation $conversation, ended $ended) → $app", (c) => {
    const row = own(c);
    expect(appOfKey(appKeyOf(sessionItem(row, () => null, false), byConversation, byFolder), c.folder)).toBe(c.app);
    expect(appIdOfSession(fromInstance(row), places)).toBe(c.app);
  });

  // A row without the backend's answer (a preview's): the structural
  // rule still gives the cases that have no conversation to file by.
  it.each(OWN.filter((c) => c.conversation === undefined))("without the backend's answer, AI Juggler's $id → $app", (c) => {
    const row = own(c, false);
    expect(appOfKey(appKeyOf(sessionItem(row, () => null, false), byConversation, byFolder), c.folder)).toBe(c.app);
    expect(appIdOfSession(fromInstance(row), places)).toBe(c.app);
  });

  it.each(cases.other)("another app's $id (on $folder, live $live, $place, started in $started_in) → $app", (c) => {
    const row = other(c);
    expect(appOfKey(appKeyOf(conversationItem(row, () => null, null), byConversation, byFolder), c.folder)).toBe(c.app);
    expect(appIdOfSession(fromConversation(row), places)).toBe(c.app);
  });
});

describe("D-159 (AJ-E2113): each session is filed once, under the App whose own list shows it", () => {
  const sessions = OWN.map((c) => sessionItem(own(c), () => null, false));
  const others = cases.other.map((c) => conversationItem(other(c), () => null, null));
  const items = [...sessions, ...others];
  const work = knownKey(places.find((place) => place.id === "app:claude-app:/p/Work")!);

  it("R3: nothing appears twice: every ended item is in exactly one App's list", () => {
    const idle = idleSessionsByApp(items, byConversation, byFolder);
    const seen = new Map<string, string[]>();
    for (const [key, list] of idle) for (const item of list) seen.set(item.key, [...(seen.get(item.key) ?? []), key]);
    for (const item of items.filter((one) => !one.live)) expect(seen.get(item.key), item.key).toHaveLength(1);
  });

  it("R2: the rail and the App page put an ended terminal run of a profile's conversation under the profile", () => {
    const idle = idleSessionsByApp(items, byConversation, byFolder);
    expect(idle.get(work)?.map((item) => item.key)).toContain("s:s-w-res-ended");
    expect(appItems(items, work, byConversation, byFolder).map((item) => item.key)).toContain("s:s-w-res-ended");
    const cliWork = appKeyOf(sessionItem(own(OWN.find((c) => c.id === "s-w-term-ended")!), () => null, false), byConversation, byFolder);
    expect(appItems(items, cliWork, byConversation, byFolder).map((item) => item.key)).not.toContain("s:s-w-res-ended");
  });

  it("R1: a running one is where it runs (its CLI App), never the profile", () => {
    const running = sessions.find((item) => item.key === "s:s-w-res-running")!;
    expect(appItems(items, work, byConversation, byFolder)).not.toContain(running);
    expect(ownersOf(places).theirs(running).place.key).toBe(running.place.key);
  });

  it("R3: Search (⌘K) names the App the rail files it under", () => {
    const row = own(OWN.find((c) => c.id === "s-w-res-ended")!);
    expect(placeLine({ where: "local", row, id: row.id, desktop: false, ranges: [] }, places)).toBe("Claude app · Work");
    const running = own(OWN.find((c) => c.id === "s-w-res-running")!);
    expect(placeLine({ where: "local", row: running, id: running.id, desktop: false, ranges: [] }, places)).toMatch(/^Claude Code CLI · work/);
  });
});
