/**
 * D-62 (AJ-E3201) — one name per App, built here and nowhere else.
 *
 * An App is one app in one of its profiles: "Claude app · b-work",
 * "Claude Code · Work Max", "Codex · ~/.codex", "ChatGPT".
 * - A desktop app is named by its app and its instance (the profile it
 *   runs in). Its name on screen is the adapter's (`PlaceInfo.shown`:
 *   "Claude app", so it never reads as the tool Claude Code). Without one
 *   (an older reader, or a session AI Juggler started in the app), the
 *   same rule from the tool's spec: its desktop app gets "app" when the
 *   tool's own name starts with it. Never a branch on a tool's id.
 * - A CLI App is its tool plus its folder. The terminal or editor it runs
 *   in is where its window is, a detail of the session, never its name.
 */
import { hasTerminal, toolSpec } from "./tools";

/** A desktop app's name on screen: the adapter's (`shown`) when given;
 * else "Claude app" for a tool's own desktop app whose name the tool's
 * starts with (`Claude`, Claude Code), else the Dock's. */
export function desktopAppWord(app: string, tool: string | null, shown?: string | null): string {
  if (shown) return shown;
  if (app === "" || tool === null) return app;
  const spec = toolSpec(tool);
  return spec.desktop_app === app && spec.display_name.startsWith(app) ? `${app} app` : app;
}

/** AJ-E3203: a desktop App's profile in words. A profile is named by
 * the config folder its sessions use, as the user names it there
 * ("team-max", from its Code sessions), else by its own folder
 * ("b-team"). The app's default instance, and an app that runs one,
 * have none: "Claude app", "ChatGPT". */
export function desktopProfile(instance: string | null | undefined, folder: string | null | undefined): string | null {
  return instance ? folder || instance : null;
}

/** An App's name in its two parts: its app ("Claude Code") and its
 * profile ("Work Max"), the part that tells one App from another. */
export type AppWords = { app: string; profile: string | null };

/** An App's name: its app, then its profile when it has one. */
export function appName(app: string, profile: string | null | undefined): string {
  return profile ? `${app} · ${profile}` : app;
}

/** An App's short name, as the rail shortens one: its profile, else its
 * app ("Work Max", "ChatGPT"). */
export function appShortName(words: AppWords): string {
  return words.profile ?? words.app;
}

/** An App's short name from its full name ("Claude app · Work Max" →
 * "Work Max", "ChatGPT" → "ChatGPT"): [`appShortName`] for a name that
 * arrives whole (an app word never holds " · "). */
export function appShortOf(name: string): string {
  const at = name.indexOf(" · ");
  return at < 0 ? name : name.slice(at + 3);
}

/** A CLI App: tool `tool` on the folder labelled `folder`. */
/** ADR-0032 (D-100): a CLI App's word says it's the terminal tool
 * ("Claude Code CLI"), so it never reads as the desktop App on the same
 * Account ("Claude app"). */
export function cliAppWord(tool: string): string {
  const name = toolSpec(tool).display_name || tool || "";
  // AJ-E1605 R7: a tool with no terminal (ZCode) is the app it is, never
  // a CLI ("ZCode · GLM Pro").
  if (!hasTerminal(tool)) return name;
  return name === "" || name.endsWith(" CLI") ? name : `${name} CLI`;
}

export function cliAppName(tool: string, folder: string | null | undefined): string {
  return appName(cliAppWord(tool), folder);
}

/** A session's App by its full name, from its row alone: a desktop
 * session's app and profile ("Claude app · Work · Work Max"), else its
 * tool's CLI App on its folder ("Claude Code · Work · work"). The session
 * page names it from its places first (`pages/session/model`). */
export function sessionAppName(row: { kind: string; provider: string; account_label: string }): string {
  const words = sessionAppWords(row);
  return appName(words.app, words.profile);
}

/** A session's App by its row, in its two parts ([`sessionAppName`]). */
export function sessionAppWords(row: { kind: string; provider: string; account_label: string }): AppWords {
  const own = row.kind === "desktop" ? toolSpec(row.provider).desktop_app : null;
  // A desktop session is never a CLI App's, even for a tool with no desktop
  // app of its own on record (the review: "fake-desktop CLI · Fake Desk").
  const app = own ? desktopAppWord(own, row.provider) : row.kind === "desktop" ? toolSpec(row.provider).display_name : cliAppWord(row.provider);
  return { app, profile: row.account_label || null };
}

/** A CLI App's stored id: its folder's row (the backend's `cli_app_id`). */
export function cliAppId(folderId: string): string {
  return `cli:${folderId}`;
}

/** A CLI App's key: its tool and its folder's row. */
export function cliAppKey(tool: string, accountId: string | null, folder: string): string {
  return `cli|${tool}|${accountId ?? folder}`;
}

/** A desktop App's key: its app and its instance. */
export function desktopAppKey(appId: string | null, app: string, instance: string | null | undefined): string {
  return `app|${appId ?? app}|${instance ?? ""}`;
}

/** A desktop session AI Juggler started: keyed by its app and the folder
 * it runs on, the key a remembered profile on that folder is learnt by
 * too (lib/marks, lib/rail-apps), so it wears that App's colour and sits
 * in its group. Without a folder, by the folder's name. */
export function ownDesktopAppKey(appId: string | null, app: string, folderId: string | null, folderLabel: string): string {
  return folderId ? `app|${appId ?? app}|folder:${folderId}` : desktopAppKey(appId, app, folderLabel);
}

/** "in Terminal": where a CLI session's window is, as a row's detail. */
export function hostWords(host: string | null | undefined): string | null {
  return host ? `in ${host}` : null;
}

/** 0.5.3 H16: a post's or a row's profile in the words the rail and Home
 * use ("Work Max", the place's `profile`), never its folder's id
 * ("work-max"). `appKey`: the App's id as the feed carries it
 * (`app:<host>:<the profile's folder>`, its place's id); `fallback`: the label the item came with,
 * shown when no remembered place matches (a CLI App's Account name is
 * already its display name). */
/** What `profileWords` reads of a remembered app or profile. */
export type ProfileSource = { id: string; app_id: string | null; instance: string | null; profile: string | null };

export function profileWords(appKey: string | null | undefined, fallback: string | null | undefined, places: readonly ProfileSource[] | null | undefined): string | null {
  if (appKey?.startsWith("app:") && places) {
    // The App's key is its remembered place's id (`app:<host>:<the
    // profile's folder>`, `entities::desktop_app_id`): matched whole. The
    // SU1 walk's gallery showed "work-max" beside the rail's "Work Max":
    // the first cut compared the key's folder path to the place's short
    // instance name, which never matched a real key.
    const place = places.find((one) => one.id === appKey);
    if (place?.profile) return place.profile;
  }
  return fallback || null;
}

