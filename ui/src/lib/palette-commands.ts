/**
 * ⌘K's own actions (deep/11 §4.17; E2106 Req.4): besides the selected
 * item's (the action registry's), the app's — go to a screen, a new
 * session or project, Watch a session… (AJ-E3824), the notifications,
 * the shortcuts, the list, and a search of History for what's typed. The 0.2 walk (F7) found none:
 * typing "switch" found only folders with the word.
 *
 * Pure: App hands in what each one does; the palette filters them by
 * what's typed and draws them with their keys from the shortcut registry.
 */
import { GLOBAL_NAV, type GlobalId } from "./nav";
import { keysOf as registryKeysOf, type ShortcutId } from "./shortcuts";
import { fuzzyMatch, rank } from "./palette-match";

export type PaletteCommandIcon = "home" | "pool" | "tasks" | "screen" | "accounts" | "usage" | "history" | "processes" | "computer" | "settings" | "privacy" | "fleet" | "new" | "project" | "bell" | "keyboard" | "list" | "search";

export interface PaletteCommand {
  id: string;
  label: string;
  icon: PaletteCommandIcon;
  /** Other words it is found by ("switch" finds Accounts). */
  words?: string;
  /** Its key, as the ? sheet shows it. */
  keys?: string;
  /** Shown before any typing (with the selected item's actions). */
  top?: boolean;
  run: () => void;
}

/** What App lets the palette do. */
export interface AppDoings {
  openScreen: (id: GlobalId | "home") => void;
  newSession: () => void;
  newProject: () => void;
  notifications: () => void;
  shortcuts: () => void;
  toggleRail: () => void;
  /** History, searched for these words. */
  searchHistory: (words: string) => void;
  /** Fleet shows (another computer is paired). */
  fleet: boolean;
  /** AJ-E3824: a pool's board, by id (a found task's or pool's). */
  openPool?: (id: string) => void;
  /** AJ-E3824: an account's page, by its folder's id (a usage figure's). */
  openAccount?: (id: string) => void;
  /** AJ-E3824 (D-144): Watches' form, new, to pick a session. */
  watchSession?: () => void;
  /** F19 (0.5.1): Find my apps, the setup's Your apps (every Add's list:
   * running profiles not added, folders not brought in). */
  findApps?: () => void;
  /** 0.5.8 RC: "Read projects on Dev" while projects on another disk
   * wait for their explanation (or the fix after a no). */
  otherDisk?: { label: string; run: () => void };
}

const SCREEN_ICON: Record<GlobalId | "home", PaletteCommandIcon> = {
  home: "home",
  projects: "project",
  pools: "pool",
  tasks: "tasks",
  history: "history",
  accounts: "accounts",
  usage: "usage",
  fleet: "fleet",
  cleanup: "processes",
  settings: "settings",
  thismac: "computer",
  privacy: "privacy",
  floor: "screen",
  bot: "search",
  watches: "bell",
};

const SCREEN_KEY: Partial<Record<GlobalId | "home", ShortcutId>> = { home: "go-home", projects: "go-projects", pools: "go-pools", tasks: "go-tasks", accounts: "go-accounts", usage: "go-usage", history: "go-history", fleet: "go-fleet", settings: "settings", cleanup: "processes" };

const SCREEN_WORDS: Partial<Record<GlobalId | "home", string>> = {
  home: "needs you inbox start",
  projects: "folders repos work",
  pools: "agents teams members together",
  tasks: "work board plan epics stories review ready",
  accounts: "apps subscriptions limits switch sign in",
  usage: "tokens cost limits charts",
  history: "ended past sessions transcripts search",
  cleanup: "processes stop kill leftovers cleanup",
  thismac: "memory processor computer machine",
  settings: "preferences options",
  privacy: "data what is read sent",
  floor: "office desks screen reader accessible floor list",
};

/** D-144: the command Bot's no-AI panel had, now Search's. */
const WATCH_A_SESSION = "Watch a session…";

/** The keys a shortcut reads as on the ? sheet. */
export function keysOf(id: ShortcutId | undefined): string | undefined {
  // AJ-E2905: the key in force (the user may have changed it).
  return id ? registryKeysOf(id)[0] : undefined;
}

/** Every one of App's actions for ⌘K, in the order the palette lists them. */
export function appCommands(app: AppDoings): PaletteCommand[] {
  const screens: (GlobalId | "home")[] = ["home", ...GLOBAL_NAV.map((entry) => entry.id).filter((id) => id !== "fleet" || app.fleet)];
  return [
    { id: "new-session", label: "New session…", icon: "new", words: "start launch run", keys: keysOf("new-session"), top: true, run: app.newSession },
    { id: "new-project", label: "New project…", icon: "project", words: "folder add", keys: keysOf("new-project"), run: app.newProject },
    ...screens.map((id): PaletteCommand => ({
      id: `go:${id}`,
      label: `Go to ${id === "home" ? "Home" : GLOBAL_NAV.find((entry) => entry.id === id)!.label}`,
      icon: SCREEN_ICON[id],
      words: SCREEN_WORDS[id],
      keys: keysOf(SCREEN_KEY[id]),
      run: () => app.openScreen(id),
    })),
    ...(app.watchSession ? [{ id: "watch-session", label: WATCH_A_SESSION, icon: "bell" as const, words: "watch tell me when finishes asks notify alert", run: app.watchSession }] : []),
    ...(app.otherDisk ? [{ id: "read-other-disk", label: app.otherDisk.label, icon: "privacy" as const, words: "disk external drive network volume read allow projects branch changes icon permission files", run: app.otherDisk.run }] : []),
    ...(app.findApps ? [{ id: "find-apps", label: "Find my apps…", icon: "accounts" as const, words: "add app apps profile desktop import bring in again", run: app.findApps }] : []),
    { id: "notifications", label: "Notifications", icon: "bell", words: "needs you alerts bell", keys: keysOf("notifications"), run: app.notifications },
    { id: "shortcuts", label: "Keyboard shortcuts", icon: "keyboard", words: "keys help", keys: keysOf("help"), run: app.shortcuts },
    { id: "toggle-rail", label: "Show or hide the list", icon: "list", words: "rail sidebar icons fold", keys: keysOf("toggle-rail"), run: app.toggleRail },
  ];
}

/** Does every word typed match the command's label or its other words
 * (loosely, AJ-E2901: "nw ses" finds New session…)? */
export function commandMatches(command: PaletteCommand, needle: string): boolean {
  return fuzzyMatch(needle, command.label, [command.words ?? ""]) !== null;
}

/** The commands for what's typed: the top ones before any typing, the
 * matching ones after, and always a search of History for the words. */
export function commandsFor(all: PaletteCommand[], needle: string, app: Pick<AppDoings, "searchHistory">): PaletteCommand[] {
  const words = needle.trim();
  if (!words) return all.filter((command) => command.top);
  return [
    ...rank(all, words, (command) => ({ title: command.label, other: [command.words ?? ""] })).map(({ item }) => item),
    { id: "search-history", label: `Search History for “${words}”`, icon: "search", run: () => app.searchHistory(words) },
  ];
}
