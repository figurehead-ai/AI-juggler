/**
 * AJ-E1537 — one action registry, three triggers. The ⋯ button, a
 * right-click and Shift+F10 open the same items in the same order (the
 * native menu gets that list too); destructive items come last in their
 * own group; a disabled item says why and never runs; each type's menu
 * is pinned here; the menu is a role=menu that gives focus back.
 *
 * AJ-E2106 — every action has an icon, a group and a rank; menus show at
 * most three groups (getting there, working on it, stopping) with
 * stopping last in red; one level of submenus; never possible → left
 * out, not possible now → greyed with the reason.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { JSX } from "react";
import {
  ACTION_ICON_NAMES,
  GROUP_ORDER,
  ITEM_KINDS,
  actionSpecs,
  menuEntries,
  resolveActions,
  type ActionHost,
  type ItemKind,
  type ItemOf,
} from "../lib/actions";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { PoolInfo } from "../types/generated/PoolInfo";
import type { SubscriptionInfo } from "../types/generated/SubscriptionInfo";
import { PREVIEW_TOOLS } from "../preview/tools";
import { scopeOf } from "../lib/ipc/pools";
import { ACTION_ICONS } from "./ActionIcon";
import { ActionHostProvider, useItemMenu } from "./ItemMenu";
import { menuEdge } from "./RowMenu";

describe("a menu keeps a corner at the pointer", () => {
  it("opens after the point when it fits, else ends at it, else as far in as the window allows", () => {
    expect(menuEdge(100, 300, 800)).toBe(100);
    // Opened low (the rail's row at 563 px, a 347 px menu, 800 px tall):
    // above the pointer, its bottom at it, not pushed against the edge.
    expect(menuEdge(563, 347, 800)).toBe(216);
    expect(menuEdge(300, 700, 800)).toBe(96);
  });
});

afterEach(cleanup);

const session = (overrides: Partial<InstanceInfo> = {}): InstanceInfo =>
  ({
    id: "s1",
    provider: "claude-code",
    account_id: "a1",
    account_label: "Work Max",
    status: "running",
    kind: "terminal",
    git_branch: "main",
    cwd: "/w/alpha",
    project_id: "p1",
    conversation_id: "c-1",
    quota: null,
    ...overrides,
  }) as InstanceInfo;
const project: ProjectInfo = { id: "p1", root: "/w/alpha", name: "alpha", missing: false } as ProjectInfo;
const account: AccountInfo = { id: "a1", label: "Work Max", is_default: false } as AccountInfo;
const subscription: SubscriptionInfo = {
  key: "k1",
  account_id: "acct-1",
  display_name: "Acme",
  tool: "claude-code",
  state: "signed_in",
  email: null,
  organisation: "Acme",
  reason: null,
  profiles: [],
  plan: null,
  renewal_date: null,
  fee_usd: null,
  differs: [],
  choices: [],
};
const tree = { session_id: null, place: "desktop" } as ItemOf["this-mac"];
const conversation = { id: "c9", account_id: "a1", project_id: "p1", live: false } as ItemOf["conversation"];

/** A host where every capability is there (spies), so every applicable
 * action shows. */
function fullHost(): Required<ActionHost> {
  const host: Record<string, unknown> = {};
  for (const name of [
    "openSession", "focusSession", "continueSession", "renameSession", "pinSession", "copyResumeCommand", "revealSessionProject", "stopSession",
    "snoozeSession", "muteSession", "unsnoozeSession", "openProject", "newSessionIn", "openProjectIn", "copyProjectPath", "renameProject", "pinProject",
    "relocateProject", "forgetProject", "setProjectAccount", "openAccount", "startSessionOn", "signIn", "editLaunchSettings", "renameAccount",
    "toggleDefaultAccount", "removeAccount", "openSubscription", "renameSubscription", "openTool", "copyUpdateCommand", "toolAccounts", "openHistory", "replay", "continueHistory", "archive",
    "unarchive", "deleteHistory", "openSessionById", "moveSessionToPool", "watchSession", "openPool", "renamePool", "deletePool",
  ]) {
    host[name] = vi.fn();
  }
  host.isSnoozed = () => false;
  host.isArchived = () => false;
  host.editorName = () => "Zed";
  host.startBlockedWhy = () => null;
  return host as Required<ActionHost>;
}

/** Every capability, the ones the list above leaves out too. */
function everyHost(): ActionHost {
  return {
    ...fullHost(),
    markProject: vi.fn(),
    syncProject: vi.fn(),
    copyAccountSettings: vi.fn(),
    openProjectById: vi.fn(),
    openConversation: vi.fn(),
    continueConversation: vi.fn(),
    copyConversationResume: vi.fn(),
  };
}

const labels = <K extends ItemKind>(kind: K, item: ItemOf[K], host: ActionHost = fullHost()) =>
  resolveActions(kind, item, host).map((action) => (action.reason ? `${action.label} (${action.reason})` : action.label));

function poolSample(id: string, kind: string, projectId: string | null): PoolInfo {
  return { id, name: id, kind, project_id: projectId, access: { level: "work_together", actions: [], hop_limit: 5, delivery_stopped: false }, rules: [], spans_macs: false, scopes: 1, members: 2, listed: true, ...scopeOf(kind, projectId) };
}

const SAMPLES: { [K in ItemKind]: ItemOf[K][] } = {
  session: [session(), session({ status: "finished", conversation_id: null }), session({ kind: "desktop", pinned: true } as Partial<InstanceInfo>)],
  project: [project, { ...project, missing: true }],
  account: [account, { ...account, is_default: true }],
  tool: PREVIEW_TOOLS,
  history: [session({ status: "finished" })],
  "this-mac": [tree, { ...tree, session_id: "s1" }],
  conversation: [conversation, { ...conversation, live: true }],
  pool: [poolSample("checkout", "user", null), poolSample("p1-default", "default", "p1")],
  subscription: [subscription],
};

describe("AJ-E2106 every action has an icon, a group and a rank", () => {
  it("in the registry, for every type", () => {
    for (const kind of ITEM_KINDS) {
      for (const spec of actionSpecs(kind)) {
        const where = `${kind}/${spec.id}`;
        expect(GROUP_ORDER, where).toContain(spec.group);
        expect(Number.isFinite(spec.rank), where).toBe(true);
        expect(spec.icon, where).toBeTruthy();
        if (typeof spec.icon === "string") expect(ACTION_ICON_NAMES, where).toContain(spec.icon);
      }
    }
  });

  it("each icon name is drawn, and drawn once", () => {
    expect(Object.keys(ACTION_ICONS).sort()).toEqual([...ACTION_ICON_NAMES].sort());
  });

  it("no two actions of a type share a rank in a group", () => {
    for (const kind of ITEM_KINDS) {
      for (const group of GROUP_ORDER) {
        const ranks = actionSpecs(kind).filter((spec) => spec.group === group).map((spec) => spec.rank);
        expect(new Set(ranks).size, `${kind}/${group}`).toBe(ranks.length);
      }
    }
  });

  it("the same action looks the same everywhere: one label, one icon", () => {
    const seen = new Map<string, string>();
    for (const kind of ITEM_KINDS) {
      for (const item of SAMPLES[kind] as ItemOf[typeof kind][]) {
        for (const action of resolveActions(kind, item as never, everyHost())) {
          const before = seen.get(action.label);
          expect(before ?? action.icon, `${kind}: ${action.label}`).toBe(action.icon);
          expect(ACTION_ICONS[action.icon], action.icon).toBeTruthy();
          seen.set(action.label, action.icon);
        }
      }
    }
  });

  it("a menu has at most three groups, in order, stopping last and in red", () => {
    for (const kind of ITEM_KINDS) {
      for (const item of SAMPLES[kind] as ItemOf[typeof kind][]) {
        const actions = resolveActions(kind, item as never, everyHost());
        const groups = [...new Set(actions.map((action) => action.group))];
        expect(groups.length).toBeLessThanOrEqual(3);
        expect(groups).toEqual(GROUP_ORDER.filter((group) => groups.includes(group)));
        for (const action of actions) expect(action.destructive, action.label).toBe(action.group === "stop");
        // Most used first within each group.
        for (const group of groups) {
          const ranks = actions.filter((action) => action.group === group).map((action) => action.rank);
          expect(ranks).toEqual([...ranks].sort((a, b) => a - b));
        }
      }
    }
  });

  it("submenus are one level, and stay within their group", () => {
    const entries = menuEntries(resolveActions("session", session(), fullHost()));
    const sub = entries.filter((entry) => entry.kind === "submenu");
    expect(sub).toHaveLength(1);
    expect(sub[0]).toMatchObject({ label: "Snooze or mute", group: "work" });
    if (sub[0]!.kind === "submenu") expect(sub[0]!.actions.map((action) => action.label)).toEqual(["For 15 minutes", "Until the limit resets", "Mute this session"]);
  });
});

describe("AJ-E1537 the registry: each type's menu", () => {
  it("a live session: getting there, working on it, stopping", () => {
    expect(labels("session", session())).toEqual([
      "Go to it", "Open its page", "Show its project",
      "Switch account…", "Rename…", "Watch…", "Move to pool…", "Snooze for an hour",
      "For 15 minutes", "Until the limit resets (No known reset time for this quota window)", "Mute this session",
      "Copy the resume command", "Pin to top",
      // D-178: Replay stays in place while it runs, greyed with why.
      "Replay (It's still running: Replay plays a session back once it has ended)",
      // AJ-E2910 R4: Archive stays in the menu while it runs, greyed with why.
      "Archive (It's still running: stop it first, then archive it)",
      "Stop this session",
    ]);
  });

  it("a snoozed session offers to wake it, where the snoozes were", () => {
    const host = { ...fullHost(), isSnoozed: () => true };
    const shown = labels("session", session(), host);
    expect(shown).toContain("Unsnooze / unmute");
    expect(shown.some((label) => label.startsWith("Snooze") || label === "Mute this session")).toBe(false);
  });

  it("hide or grey: an ended session with no conversation", () => {
    const ended = labels("session", session({ status: "finished", kind: "desktop", conversation_id: null }));
    // Not possible right now: greyed, with the reason.
    expect(ended).toContain("Switch account… (It has no conversation to carry over yet)");
    expect(ended).toContain("Copy the resume command (It has no conversation to resume yet)");
    // D-178: nothing leaves its place once it ended; greyed with why.
    expect(ended).toContain("Stop this session (It has already ended)");
    expect(ended).toContain("Go to it (It has ended, so it isn't open anywhere)");
  });

  it("D-08: a conversation-index session has no Stop at all", () => {
    expect(labels("conversation", conversation, everyHost())).toEqual([
      "Open its page", "Show its project", "Continue as CLI", "Copy the resume command",
    ]);
    expect(labels("conversation", { ...conversation, live: true }, everyHost())).toContain(
      "Continue as CLI (It's open in another session now: close it there first, then continue here)",
    );
  });

  it("a project, and a moved one", () => {
    expect(labels("project", project)).toEqual([
      "Open its page", "Open in Zed", "Show in Finder", "New session here", "Relocate… (Its folder is where AI Juggler last saw it)", "Copy path", "Rename…", "Pin to top", "Set its app…", "Forget…",
    ]);
    expect(labels("project", { ...project, missing: true })).toContain("Relocate…");
    expect(labels("project", { ...project, missing: true })).toContain("New session here (Its folder isn't there any more)");
    // D-178: Relocate stays in place, greyed with why, while the folder is there.
    expect(labels("project", project)).not.toContain("Relocate…");
  });

  it("an account, a tool, a history entry and This Mac's rows", () => {
    expect(labels("account", account)).toEqual([
      "Open its page", "Start a session", "Sign in…", "Edit launch settings", "Rename app…", "Make the default", "Remove…",
    ]);
    // An Account (a subscription) renames itself, said so (the 0.4.1 persona walk).
    expect(labels("subscription", subscription)).toEqual(["Open its page", "Rename account…"]);
    // D-178: in place before its sign-in could be read, greyed with why.
    const unread = "Its sign-in couldn't be read yet: signing in again fixes it";
    expect(labels("subscription", { ...subscription, account_id: null })).toEqual([`Open its page (${unread})`, `Rename account… (${unread})`]);
    const tool = PREVIEW_TOOLS.find((spec) => spec.install_command !== null)!;
    expect(labels("tool", tool)).toEqual(["Open its page", "Its apps", "Copy update command"]);
    expect(labels("history", session({ status: "finished" }))).toEqual([
      "Open its page", "Switch account…", "Replay", "Archive", "Delete…",
    ]);
    expect(labels("this-mac", { ...tree, session_id: "s1" })).toEqual(["Open the session's page"]);
    // D-08: an observed tool says it can't be stopped here, and offers nothing.
    expect(labels("this-mac", tree)).toEqual(["Can't be stopped from here (Close it in its app)"]);
  });

  it("destructive actions come last, in their own group, for every type", () => {
    for (const kind of ITEM_KINDS) {
      const specs = actionSpecs(kind);
      const order = GROUP_ORDER.flatMap((group) => specs.filter((spec) => spec.group === group).map((spec) => spec.group));
      const firstStop = order.indexOf("stop");
      if (firstStop >= 0) expect(order.slice(firstStop).every((group) => group === "stop"), kind).toBe(true);
    }
  });

  it("an action whose capability isn't there doesn't show", () => {
    expect(labels("session", session(), { openSession: vi.fn() })).toEqual(["Open its page"]);
  });

  it("a disabled action never runs", () => {
    const host = fullHost();
    const blocked = resolveActions("session", session({ conversation_id: null }), host).find((action) => action.id === "copy-resume")!;
    expect(blocked.reason).toBeTruthy();
    void blocked.run();
    expect(host.copyResumeCommand).not.toHaveBeenCalled();
  });
});

function Row({ host }: { host: ActionHost }): JSX.Element {
  return (
    <ActionHostProvider host={host}>
      <Item />
    </ActionHostProvider>
  );
}
function Item(): JSX.Element {
  const menu = useItemMenu("session", session(), "main");
  return (
    <div data-testid="row" tabIndex={0} {...menu.triggerProps}>
      main
      {menu.button({ label: "Session actions for main" })}
      {menu.element}
    </div>
  );
}

const topMenu = () => screen.getByRole("menu", { name: "Actions for main" });
const shown = () =>
  [...topMenu().querySelectorAll('[role="menuitem"]')]
    .filter((item) => item.closest('[role="menu"]') === topMenu())
    .map((item) => item.querySelector("[data-label]")?.textContent);
const focusedLabel = () => document.activeElement?.querySelector("[data-label]")?.textContent;

describe("AJ-E1537 three triggers, one menu", () => {
  it("⋯, right-click and Shift+F10 show the same items in the same order", () => {
    render(<Row host={fullHost()} />);
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    const fromButton = shown();
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.contextMenu(screen.getByTestId("row"));
    const fromRightClick = shown();
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.keyDown(screen.getByTestId("row"), { key: "F10", shiftKey: true });
    const fromKeys = shown();
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.keyDown(screen.getByTestId("row"), { key: "ContextMenu" });
    expect(shown()).toEqual(fromKeys);
    expect(fromButton).toEqual(fromRightClick);
    expect(fromButton).toEqual(fromKeys);
    expect(fromButton).toEqual(
      menuEntries(resolveActions("session", session(), fullHost())).map((entry) => (entry.kind === "action" ? entry.action.label : entry.label)),
    );
  });

  it("AJ-E2106: a right-click opens the in-app menu at the pointer, never the system's", async () => {
    const made = vi.fn();
    vi.doMock("@tauri-apps/api/menu", () => ({ Menu: { new: made }, MenuItem: { new: made }, PredefinedMenuItem: { new: made }, Submenu: { new: made } }));
    // As in the app: a live backend is there.
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = { invoke: vi.fn() };
    try {
      render(<Row host={fullHost()} />);
      fireEvent.contextMenu(screen.getByTestId("row"), { button: 2, clientX: 120, clientY: 90 });
      const menu = topMenu();
      expect(menu.style.left).toBe("120px");
      expect(menu.style.top).toBe("90px");
      // Icons, red stopping and the greyed reasons: the in-app menu's.
      expect(menu.querySelectorAll("svg[data-icon]").length).toBe(shown().length);
      expect(screen.getByRole("menuitem", { name: "Stop this session" }).className).toContain("text-danger");
      await Promise.resolve();
      expect(made).not.toHaveBeenCalled();
    } finally {
      delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
      vi.doUnmock("@tauri-apps/api/menu");
    }
  });

  it("stays inside the window, and a keyboard contextmenu opens under the row", () => {
    render(<Row host={fullHost()} />);
    const row = screen.getByTestId("row");
    fireEvent.contextMenu(row, { button: 2, clientX: window.innerWidth + 50, clientY: window.innerHeight + 50 });
    const menu = topMenu();
    expect(parseFloat(menu.style.left)).toBeLessThanOrEqual(window.innerWidth - 4);
    expect(parseFloat(menu.style.top)).toBeLessThanOrEqual(window.innerHeight - 4);
    fireEvent.keyDown(window, { key: "Escape" });
    row.getBoundingClientRect = () => ({ left: 30, bottom: 60, top: 40, right: 200, width: 170, height: 20, x: 30, y: 40, toJSON: () => ({}) });
    // The menu key in a WebView sends a contextmenu with no pointer.
    fireEvent.contextMenu(row, { button: 0, clientX: 0, clientY: 0 });
    expect(topMenu().style.left).toBe("38px");
    expect(topMenu().style.top).toBe("64px");
  });

  it("is a role=menu that takes focus and gives it back on Escape", () => {
    render(<Row host={fullHost()} />);
    const button = screen.getByRole("button", { name: "Session actions for main" });
    button.focus();
    fireEvent.click(button);
    expect(topMenu()).toBeTruthy();
    expect(focusedLabel()).toBe("Go to it");
    fireEvent.keyDown(window, { key: "ArrowDown" });
    expect(focusedLabel()).toBe("Open its page");
    fireEvent.keyDown(window, { key: "End" });
    expect(focusedLabel()).toBe("Stop this session");
    fireEvent.keyDown(window, { key: "Home" });
    expect(focusedLabel()).toBe("Go to it");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.activeElement).toBe(button);
  });

  it("every line has its icon, hidden from assistive tech", () => {
    render(<Row host={fullHost()} />);
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    for (const item of topMenu().querySelectorAll('[role="menuitem"]')) {
      const icon = item.querySelector("svg[data-icon]");
      expect(icon, item.textContent ?? "").toBeTruthy();
      expect(icon!.getAttribute("aria-hidden")).toBe("true");
    }
    expect(screen.getByRole("menuitem", { name: "Go to it" }).querySelector("svg")!.getAttribute("data-icon")).toBe("go-to");
  });

  it("Stop is last, after a separator, in red, with its shortcut", () => {
    render(<Row host={fullHost()} />);
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    const stop = screen.getByRole("menuitem", { name: "Stop this session" });
    expect(stop.previousElementSibling?.getAttribute("role")).toBe("separator");
    expect(stop.className).toContain("text-danger");
    expect(stop.textContent).toContain("⌘.");
    expect(shown().at(-1)).toBe("Stop this session");
    expect(topMenu().querySelectorAll('[role="separator"]')).toHaveLength(2);
  });

  it("a submenu opens with →, closes with ←, and its greyed line says why", () => {
    const host = fullHost();
    render(<Row host={host} />);
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    const trigger = screen.getByRole("menuitem", { name: "Snooze or mute" });
    expect(trigger.getAttribute("aria-haspopup")).toBe("menu");
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    trigger.focus();
    fireEvent.keyDown(window, { key: "ArrowRight" });
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
    const sub = screen.getByRole("menu", { name: "Snooze or mute" });
    expect(focusedLabel()).toBe("For 15 minutes");
    // Arrows stay in the submenu, past its greyed line.
    fireEvent.keyDown(window, { key: "ArrowDown" });
    expect(focusedLabel()).toBe("Mute this session");
    const until = screen.getByRole("menuitem", { name: "Until the limit resets" }) as HTMLButtonElement;
    expect(sub.contains(until)).toBe(true);
    expect(until.disabled).toBe(true);
    expect(until.title).toBe("No known reset time for this quota window");
    expect(document.getElementById(until.getAttribute("aria-describedby")!)?.textContent).toBe("No known reset time for this quota window");
    fireEvent.click(until);
    expect(host.snoozeSession).not.toHaveBeenCalled();
    fireEvent.keyDown(window, { key: "ArrowLeft" });
    expect(document.activeElement).toBe(trigger);
    expect(screen.queryByRole("menu", { name: "Snooze or mute" })).toBeNull();
    // Escape in the main menu still closes the whole menu.
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("choosing an item runs it and closes the menu", () => {
    const host = fullHost();
    render(<Row host={host} />);
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Rename…" }));
    expect(host.renameSession).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("menu")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Session actions for main" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Snooze or mute" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Mute this session" }));
    expect(host.muteSession).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("menu")).toBeNull();
  });
});

// Kept for the app's menu bar (a right-click opens the in-app menu).
describe("AJ-E1537 the native menu builder", () => {
  it("gets the same items, groups, submenu, keys and reasons as the in-app one", async () => {
    const made: { text?: string; enabled?: boolean; item?: string; accelerator?: string; items?: unknown[] }[] = [];
    vi.doMock("@tauri-apps/api/menu", () => ({
      MenuItem: { new: async (options: { text: string; enabled: boolean }) => (made.push(options), options) },
      PredefinedMenuItem: { new: async (options: { item: string }) => (made.push(options), options) },
      Submenu: { new: async (options: { text: string; items: unknown[] }) => (made.push(options), options) },
      Menu: { new: async () => ({ popup: async () => {} }) },
    }));
    vi.doMock("@tauri-apps/api/dpi", () => ({ LogicalPosition: class {} }));
    const { popupNativeMenu, accelerator } = await import("../lib/native-menu");
    const actions = resolveActions("session", session(), fullHost());
    await popupNativeMenu("main", actions, { x: 1, y: 2 });
    const lines = made.filter((entry) => entry.text && !entry.items && !entry.text.startsWith("   ") && entry.text !== "main").map((entry) => entry.text);
    expect(lines).toEqual(actions.map((action) => action.label));
    expect(made.filter((entry) => entry.item === "Separator")).toHaveLength(3); // heading, working on it, stopping
    const submenu = made.find((entry) => entry.text === "Snooze or mute")!;
    expect((submenu.items as { text: string }[]).map((item) => item.text)).toEqual([
      "For 15 minutes", "Until the limit resets", "   No known reset time for this quota window", "Mute this session",
    ]);
    expect(made.find((entry) => entry.text === "Until the limit resets")?.enabled).toBe(false);
    expect(made.find((entry) => entry.text === "Stop this session")?.accelerator).toBe("CmdOrCtrl+.");
    expect(made.find((entry) => entry.text === "Switch account…")?.accelerator).toBe("CmdOrCtrl+Shift+H");
    expect(accelerator("Enter")).toBeUndefined();
    // A row's keys, as the menus, ⌘K and the ? sheet show them: Go to it
    // ⌘↩, Open its page ↩ (the maintainer's review of 0.1.4).
    expect(made.find((entry) => entry.text === "Go to it")?.accelerator).toBe("CmdOrCtrl+Enter");
    const keys = Object.fromEntries(actions.map((action) => [action.label, action.shortcut]));
    expect([keys["Go to it"], keys["Open its page"]]).toEqual(["⌘↩", "↩"]);
    const talk = resolveActions("conversation", { id: "c", live: true } as never, { goToConversation: () => {}, openConversation: () => {} });
    expect(talk.slice(0, 2).map((action) => [action.label, action.shortcut])).toEqual([["Go to it", "⌘↩"], ["Open its page", "↩"]]);
    vi.doUnmock("@tauri-apps/api/menu");
    vi.doUnmock("@tauri-apps/api/dpi");
  });
});
