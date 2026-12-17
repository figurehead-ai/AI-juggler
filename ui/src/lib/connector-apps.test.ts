/**
 * AJ-E3015 (D-198): the connector is offered by what an App's tool can
 * take for its kind, never by who opened a session: a Claude Code CLI App
 * is offered it as a Claude app profile is; a CLI App whose tool has no
 * connector isn't.
 */
import { describe, expect, it } from "vitest";

import { MOCK_ACCOUNTS } from "../preview/fixtures";
import type { AppModel } from "./apps";
import { CONNECTOR, CONNECTOR_GUIDE, connectorAppsOf, takesConnector } from "./connector";

function app(id: string, kind: "cli" | "desktop", folder: string, connector?: boolean): AppModel {
  return {
    id,
    kind,
    tool: "claude-code",
    appId: null,
    app: kind === "cli" ? "Claude Code" : "Claude app",
    profile: folder,
    name: id,
    defaultName: id,
    named: false,
    railKey: id,
    folder: { ...MOCK_ACCOUNTS[0]!, id: folder },
    accountId: null,
    place: null,
    slot: 0,
    ...(connector === undefined ? {} : { connector }),
  };
}

describe("the Apps the connector is offered to", () => {
  it("offers it to a CLI App whose tool takes it, as to a desktop one", () => {
    const terminal = app("cli:term", "cli", "term", true);
    const gemini = app("cli:gem", "cli", "gem", false);
    const profile = app("app:claude-app:/p/work", "desktop", "work", true);
    expect(takesConnector(terminal)).toBe(true);
    expect(takesConnector(gemini)).toBe(false);
    const apps = [terminal, gemini, profile];
    expect(connectorAppsOf(["app:cli:term", "app:cli:gem", "app:app:claude-app:/p/work"], apps).map((one) => one.id)).toEqual(["cli:term", "app:claude-app:/p/work"]);
    // A terminal session named on its own brings in its CLI App.
    expect(connectorAppsOf(["conversation:term/c-1"], apps).map((one) => one.id)).toEqual(["cli:term"]);
  });

  it("prefers the desktop profile where it and its folder's CLI App share a folder", () => {
    const profile = app("app:claude-app:/p/work", "desktop", "work", true);
    const sameFolder = app("cli:work", "cli", "work", true);
    expect(connectorAppsOf(["conversation:work/c-2"], [sameFolder, profile]).map((one) => one.id)).toEqual(["app:claude-app:/p/work"]);
  });

  it("keeps the old default until the stored row is read", () => {
    expect(takesConnector(app("app:x", "desktop", "x"))).toBe(true);
    expect(takesConnector(app("cli:x", "cli", "x"))).toBe(false);
  });

  it("links one guide section for every kind of App", () => {
    expect(CONNECTOR_GUIDE.endsWith("#apps-in-a-pool")).toBe(true);
    expect(CONNECTOR.docs).toBe("How apps join a pool");
  });
});
