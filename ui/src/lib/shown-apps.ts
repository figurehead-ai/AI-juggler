/**
 * AJ-E2104/E2105 with AJ-E2110's Settings › Desktop apps: the sessions
 * the rail and Home show are the ones in apps the user didn't turn off.
 * Nothing hidden is silent: each app turned off with something open in it
 * leaves its count ("2 in Cursor hidden · Settings").
 */
import { useMemo } from "react";
import { useConversations } from "./conversations";
import type { ConversationInfo } from "./ipc/conversations";

export interface HiddenApp {
  app: string;
  count: number;
}

/** Splits conversations by the apps turned off: the backend says which
 * one is hidden (`unlisted`, its one rule, `sessions::shown`: the app it
 * is open in, its first place, is off); each app keeps its count of the
 * open ones it hides. */
export function splitHidden(all: ConversationInfo[]): { shown: ConversationInfo[]; hidden: HiddenApp[] } {
  const counts = new Map<string, number>();
  const shown = all.filter((c) => {
    if (!c.unlisted) return true;
    const place = (c.places ?? [])[0];
    const app = place?.app || place?.app_id;
    if (c.open && app) counts.set(app, (counts.get(app) ?? 0) + 1);
    return false;
  });
  return { shown, hidden: [...counts.entries()].map(([app, count]) => ({ app, count })).sort((a, b) => a.app.localeCompare(b.app)) };
}

/** The conversations to show, and what the apps turned off hold. */
export function useShownConversations(): { conversations: ConversationInfo[]; hidden: HiddenApp[] } {
  const { all } = useConversations();
  return useMemo(() => {
    const { shown, hidden } = splitHidden(all);
    return { conversations: shown, hidden };
  }, [all]);
}
