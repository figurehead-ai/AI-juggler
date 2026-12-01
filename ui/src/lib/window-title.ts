/**
 * AJ-E2803 R4: the window says where you are, "AI Juggler · Projects", as
 * the header's lit tab does: the same screen name, in the window's title
 * (the Dock, ⌘`, Mission Control) and the page's.
 *
 * AJ-E3602 R1 (deep/11 §1.1, "one queue, one badge": the rail, the tray
 * and the title agree): while something needs you, the title ends with
 * the one count, "AI Juggler · Home — 3 need you", the bell's number.
 */
import { useEffect } from "react";
import { liveBackend } from "./ipc/transport";

/** The window's title for `screen` (none: the app's name alone), with
 * the one count of what needs you when there is any. */
export function windowTitle(screen: string, needs = 0): string {
  const name = screen.trim();
  const base = name ? `AI Juggler · ${name}` : "AI Juggler";
  return needs > 0 ? `${base} — ${needs} ${needs === 1 ? "needs" : "need"} you` : base;
}

/** Keeps the window's title on `screen` and the count `needs`. */
export function useWindowTitle(screen: string, needs = 0): void {
  useEffect(() => {
    const title = windowTitle(screen, needs);
    document.title = title;
    if (!liveBackend) return;
    void import("@tauri-apps/api/window")
      .then(({ getCurrentWindow }) => getCurrentWindow().setTitle(title))
      .catch(() => {
        // The page's title stays right; the window's keeps its last.
      });
  }, [screen, needs]);
}
