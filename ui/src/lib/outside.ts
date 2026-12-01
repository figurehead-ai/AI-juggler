/**
 * What reaches the window from outside it: the system-wide "Go to a
 * session" hotkey (AJ-E414; its stored binding read once) and a clicked
 * notification (AJ-E1510), which opens its session or This Mac.
 */
import { useEffect, useRef } from "react";
import { appSettingGet, onGoToHotkey } from "./ipc/settings";
import { onNotificationClick, type OpenRequest } from "./ipc/notifications";
import { openOnTab } from "../pages/registry";

/** Fired with the new binding ("" = none) when Settings changes it. */
export const GO_TO_HOTKEY_EVENT = "aij:go-to-hotkey";

export function useOutsideRequests(on: { hotkey: (binding: string) => void; goTo: () => void; open: (request: OpenRequest) => void }): void {
  const latest = useRef(on);
  latest.current = on;
  useEffect(() => {
    void appSettingGet("go_to_hotkey").then((stored) => {
      if (stored !== null) latest.current.hotkey(stored);
    });
    // AJ-E2110: Settings › Desktop apps chose (or cleared) the key.
    const changed = (event: Event) => latest.current.hotkey((event as CustomEvent<string>).detail ?? "");
    window.addEventListener(GO_TO_HOTKEY_EVENT, changed);
    const stopGoTo = onGoToHotkey(() => latest.current.goTo());
    const stopClicks = onNotificationClick((request) => latest.current.open(request));
    return () => {
      window.removeEventListener(GO_TO_HOTKEY_EVENT, changed);
      stopGoTo();
      stopClicks();
    };
  }, []);
}

/** Where an outside request leads: the main window's ways in. */
export interface OpenRoutes {
  remote: (machineId: string, sessionId: string | null) => void;
  session: (id: string) => void;
  /** AJ-E3405: a notification's click on a session: its quick reply
   * while it waits on the user, else its page. */
  reply?: (id: string) => void;
  centre: () => void;
  /** AJ-E3712: Home's feed (several calm items told as one notification). */
  home: () => void;
  page: (id: "thismac" | "usage") => void;
  app: (id: string) => void;
  /** An Account's own page (its usage and room). */
  account: (id: string) => void;
  /** AJ-E3510: the Tasks screen with an App's tasks (the Floor's whiteboard). */
  tasks: (appId: string) => void;
  conversation: (accountId: string, id: string) => void;
  pool: (id: string) => void;
  /** AJ-E3519: a Settings pane (the Floor's View menu opens `the-floor`). */
  settings: (section: string) => void;
}

/** Opens what `open` asks for: a notification's session or page, or (AJ-E3510)
 * a door on the Floor: an App, another app's session, a session's subagents
 * (its session), an Account (its page, with its usage), an App's tasks,
 * This Mac. */
export function routeOpen(open: OpenRequest, to: OpenRoutes): void {
  if (open.machine_id) return to.remote(open.machine_id, open.session_id);
  if (open.session_id) return open.page === "reply" && to.reply ? to.reply(open.session_id) : to.session(open.session_id);
  const id = open.id ?? "";
  switch (open.page) {
    case "notifications":
      return to.centre();
    case "home":
      return to.home();
    case "app":
      return to.app(id);
    case "conversation":
    case "subagents": {
      if (id.startsWith("s:")) return to.session(id.slice(2));
      const bare = id.startsWith("c:") ? id.slice(2) : id;
      const slash = bare.indexOf("/");
      return slash > 0 ? to.conversation(bare.slice(0, slash), bare.slice(slash + 1)) : to.page("thismac");
    }
    case "usage":
      if (!id) return to.page("usage");
      // rc32: an Account's door opens its Overview, never the tab some
      // other page of an Account was left on (Settings)
      openOnTab("subscription", "overview");
      return to.account(id);
    case "tasks":
      return to.tasks(id);
    case "pool":
      return to.pool(id);
    case "settings":
      return to.settings(id);
    default:
      return to.page("thismac");
  }
}
