/**
 * D-136 — where Bot's links go, by id (actions target by id): a row opens
 * its record's page; "Go to it" brings a session forward in its app. The
 * shell provides these (App.tsx); a test or the gallery may not.
 */
import { createContext, useContext } from "react";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { BotShortcut } from "../../types/generated/BotShortcut";
import type { PlaceTarget } from "../../lib/bot-places";

export interface BotNav {
  /** The record's page. */
  openRow: (row: BotRowInfo) => void;
  /** A live session brought forward in its app (`null`: not live). */
  goTo: ((row: BotRowInfo) => void) | null;
  /** The screen a shortcut names. */
  openShortcut: (shortcut: BotShortcut) => void;
  /** Settings › AI (or one of its panes). */
  openSettings: (pane?: "ai-models" | "ai") => void;
  /** AJ-E3872 R4: a place an answer names, by its id (a Settings pane or
   * section, a guide page or section). */
  openPlace: (target: PlaceTarget) => void;
}

const NONE: BotNav = {
  openRow: () => undefined,
  goTo: null,
  openShortcut: () => undefined,
  openSettings: () => undefined,
  openPlace: () => undefined,
};

export const BotNavContext = createContext<BotNav>(NONE);

/**
 * AJ-E3874 (the dead Open chip): whether `row` has a page to open. An
 * Account's page is keyed by its Account (`account_key`), not by the
 * folder its row is; one signed in to no Account AI Juggler knows has
 * none. A task opens its pool's board; a feed post and a gone record
 * open nothing. Nothing offers Open for a row that can't.
 */
export function opens(row: BotRowInfo): boolean {
  if (row.gone) return false;
  if (row.kind === "account") return Boolean(row.account_key);
  if (row.kind === "task") return Boolean(row.pool_id);
  return row.kind !== "feed_item";
}

export function useBotNav(): BotNav {
  return useContext(BotNavContext);
}
