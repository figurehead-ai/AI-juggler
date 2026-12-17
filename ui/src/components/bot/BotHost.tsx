/**
 * D-136 — where Bot lives in the window: the docked panel beside the
 * page while it is open, loaded on first use (lazy-load-everywhere), and
 * its links' targets, by id, from the shell.
 */
import { useMemo, type JSX, type ReactNode } from "react";
import { lazyNamed } from "../../lib/lazy";
import { expandBot, useBot } from "../../lib/bot-store";
import { focusMemory } from "../../lib/bot-memory-focus";
import { openApp } from "../../lib/apps";
import { useActionHost } from "../ItemMenu";
import { BotNavContext, type BotNav } from "./bot-nav";
import { trustOpen } from "../../lib/ipc/trust";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";

const BotDockLazy = lazyNamed(() => import("./BotDock"), "BotDock");

export function BotNavProvider({
  sessions,
  openSession,
  openPool,
  openAccount,
  openHome,
  openUsage,
  children,
}: {
  sessions: readonly InstanceInfo[];
  openSession: (id: string) => void;
  openPool: (id: string) => void;
  openAccount: (id: string) => void;
  openHome: () => void;
  openUsage: () => void;
  children: ReactNode;
}): JSX.Element {
  const host = useActionHost();
  const nav = useMemo<BotNav>(
    () => ({
      openRow: (row) => {
        if (row.kind === "session") openSession(row.id);
        else if (row.kind === "task" && row.pool_id) openPool(row.pool_id);
        // 0.5.5 J21: a pool counted by "how many pools" opens its board.
        else if (row.kind === "pool") openPool(row.id);
        // AJ-E3874: an Account's page by its Account's key, never its
        // folder's id (that opened an empty page).
        else if (row.kind === "account") {
          if (row.account_key) openAccount(row.account_key);
        }
        // 0.5.5 J22: an App opens its page; a project its page.
        else if (row.kind === "app") openApp(row.id);
        else if (row.kind === "project") host.openProjectById?.(row.id);
        else if (row.kind === "memory") {
          // AJ-E3832 G9: a memory's chip opens What Bot remembers on it.
          focusMemory(row.memory_key ?? null);
          expandBot();
          window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0);
        }
      },
      goTo: host.focusSession
        ? (row) => {
            const session = sessions.find((s) => s.id === row.id);
            if (session) void host.focusSession?.(session);
          }
        : null,
      openShortcut: (shortcut) => {
        if (shortcut === "usage") return openUsage();
        // 0.5.6: Bot's memory screen (How Bot reports sits at its top).
        if (shortcut === "memory" || shortcut === "how_reports") {
          window.dispatchEvent(new Event("aij:bot-memories"));
          return;
        }
        openHome();
      },
      openSettings: () => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "ai-models" } })),
      // AJ-E3872 R4: a place an answer names, by its id, through the app's
      // own routes: Settings' links (a pane's id or a section's anchor),
      // the guide route (a page's id and anchor, opened in the browser).
      openPlace: (target) => {
        if (target.kind === "settings") window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: target.section } }));
        else void trustOpen({ kind: "guide", id: target.id });
      },
    }),
    [host, sessions, openSession, openPool, openAccount, openHome, openUsage],
  );
  return <BotNavContext.Provider value={nav}>{children}</BotNavContext.Provider>;
}

/** The docked panel, once Bot is open. */
export function BotDockHost(): JSX.Element | null {
  const bot = useBot();
  return bot.mode === "panel" ? <BotDockLazy /> : null;
}
