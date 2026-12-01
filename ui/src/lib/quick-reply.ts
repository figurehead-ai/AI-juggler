/**
 * AJ-E3405 — the quick-reply sheet's request, by the session's id: from
 * a Needs you item's own primary (Home's pinned zone) or a clicked
 * notification for a session waiting on the user. The sheet
 * (`QuickReplySheet`) holds the session page's reply area: AJ-E3403's
 * composer when its caps have a route, AJ-E3404's choice when not. One
 * composer, one answer path.
 *
 * An open ask (a permission, a question with choices) keeps its AskCard,
 * answered in place (AJ-E2307): the sheet is for free replies only.
 */
import { useSyncExternalStore } from "react";
import { runtimeAsks, type AskInfo } from "./ipc/runtime";
import { sessionItem, type RailItem } from "./rail-items";
import { askExcerpt } from "./waiting";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

/** The session a sheet is for, by its id. */
export type QuickReplyTarget =
  | { kind: "session"; id: string; title: string; asks: string | null }
  | { kind: "conversation"; accountId: string; id: string; title: string; asks: string | null };

let open: QuickReplyTarget | null = null;
const listeners = new Set<() => void>();

/** Opens the sheet for `target` (null closes it). */
export function openQuickReply(target: QuickReplyTarget | null): void {
  open = target;
  for (const listener of listeners) listener();
}

export function useQuickReply(): QuickReplyTarget | null {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    () => open,
  );
}

/** Whether `item` takes a quick reply: it waits on the user (it asks, or
 * its turn is done for review) with no open ask the AskCard answers. A
 * paired Mac's session is never one (its click opens it there). */
export function wantsQuickReply(item: Pick<RailItem, "need" | "session">, asks: readonly Pick<AskInfo, "session_id">[]): boolean {
  if (item.need !== "asks" && item.need !== "review") return false;
  const id = item.session?.id;
  return id === undefined || !asks.some((ask) => ask.session_id === id);
}

/** The sheet's request for `item` (its session, or another app's). */
export function quickReplyOf(item: Pick<RailItem, "session" | "conversation" | "title">, asks: string | null): QuickReplyTarget | null {
  if (item.session) return { kind: "session", id: item.session.id, title: item.title, asks };
  if (item.conversation) return { kind: "conversation", accountId: item.conversation.account_id, id: item.conversation.id, title: item.title, asks };
  return null;
}

/** The asks an AskCard answers in place: ones with choices or parts. */
function cardAsks<T extends Pick<AskInfo, "options" | "parts">>(asks: readonly T[]): T[] {
  return asks.filter((ask) => ask.options.length > 0 || ask.parts.length > 0);
}

/** A clicked notification for session `id` (AJ-E1510's routing): the
 * sheet's request when it waits on the user with no open ask, else null
 * (its page opens, as before). The open asks are read on the click. */
export async function notificationReply(id: string, sessions: readonly InstanceInfo[]): Promise<QuickReplyTarget | null> {
  const row = sessions.find((one) => one.id === id);
  if (!row) return null;
  const item = sessionItem(row, () => null, false);
  const asks = await runtimeAsks().then(cardAsks, () => []);
  return wantsQuickReply(item, asks) ? quickReplyOf(item, askExcerpt(row)) : null;
}
