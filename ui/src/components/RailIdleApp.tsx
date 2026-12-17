/**
 * D-64 (0.3.4) — an app with nothing open, in the rail's Inactive apps
 * (the maintainer: a Claude app that quit overnight vanished from the
 * rail, with no way to start it). Drawn as Open now draws a place's
 * header (its fold, icon, app, profile), with when it was last active,
 * and its one action on the right: Start a desktop app that isn't
 * running, Bring forward one running with nothing open, New session on a
 * CLI app's folder. Its fold shows its last 3 inactive sessions under it;
 * a right-click (or Shift+F10) opens its menu: the action, Keep alive,
 * Show its last 3.
 */
import { useState, type JSX, type MouseEvent } from "react";
import { MenuItem, MenuLine, RowMenu, menuPoint, type MenuAt } from "./RowMenu";
import { ProfileBadge } from "./ProfileBadge";
import { AppIcon } from "./AppIcon";
import { AppKindBadge } from "./AppKindBadge";
import { appKindWords, shownAppKind } from "../lib/app-kind";
import { FoldButton } from "./rail-groups";
import { IconHistory, IconUpRight } from "./icons-places";
import { IconShield, IconStateRunning } from "./icons";
import { IconPage, IconPlus, IconReplay, IconStop } from "./icons-actions";
import { showToast } from "./Toast";
import { showGoTo } from "../lib/go-to";
import { placesOpen } from "../lib/ipc/places";
import { openApp } from "../lib/apps";
import { agoWords } from "../lib/time-words";
import { cliAppId } from "../lib/app-name";
import { RECENT_INLINE, type IdleApp } from "../lib/rail-apps";
import { askQuit, askRestart } from "./RestartApp";
import { hasLiveBackend } from "../lib/bridge";
import { useRelationCounts } from "../lib/relation-counts";
import { RoomChip, useRoomLive, useRoomMark, type RoomWork } from "./RoomChip";
import { isOut, wordTones } from "./out-of-usage";
import { RailLink } from "./PlaceBoardParts";
import { SELECTED } from "./controls/selected";

/** A running desktop app restarts (after the confirm) from its row too. */
const restartable = (app: IdleApp): boolean => app.kind === "desktop" && app.appPid !== null && app.placeId !== null;

/** What the app's one action is, in words and as an icon. */
export function idleAction(app: IdleApp): { words: string; Icon: typeof IconPlus } {
  if (app.kind === "cli") return { words: "New session", Icon: IconPlus };
  return app.appPid !== null ? { words: "Bring forward", Icon: IconUpRight } : { words: "Start", Icon: IconStateRunning };
}

/** Short enough for the rail's width: "20 min ago" (Inactive apps says
 * it isn't running: design review #48),
 * "Running · 3 h ago · 2 sessions"; a CLI app "20 h ago · 2 sessions".
 * When: its newest session, else when it was last seen running.
 * `count`: all its sessions, as its App page counts them (walk K1: the
 * rail counted the window of sessions it had loaded, 67 of 333); none
 * shown until known. */
export function idleWords(app: IdleApp, now: number, count: number | null = app.sessions.length): string {
  return [
    app.kind === "desktop" && app.appPid !== null ? "Running" : null,
    app.lastMs > 0 ? agoWords(app.lastMs, now) : null,
    count !== null && count > 0 ? `${count} ${count === 1 ? "session" : "sessions"}` : null,
  ]
    .filter(Boolean)
    .join(" · ");
}

/** Walk K1 (AJ-E3306): how many sessions App `page` has, as its App page
 * counts them (the backend's relation counts), not the recent ones the
 * rail has loaded; `null` until read. The design preview counts its own. */
function useAppCount(app: IdleApp, page: string | null): number | null {
  return usePageCount(page, app.sessions.length);
}

function usePageCount(page: string | null, loaded: number): number | null {
  const related = useRelationCounts(page !== null ? "app" : null, page);
  if (!hasLiveBackend()) return loaded;
  return related?.sessions.all ?? null;
}

/** An inactive App's page: a desktop App's own id, a CLI App's by its folder. */
export function idleAppPage(app: IdleApp): string | null {
  return app.kind === "desktop" ? app.placeId : app.accountId ? cliAppId(app.accountId) : null;
}

/** 0.4.3: under an App's last ones, "All N sessions ›" (D-103.2: "Show
 * all N" left persona M7 guessing what it hid): N as its page counts them
 * (walk K1), the read ones until known; a click opens its page's Sessions
 * (D-64: the full list is on the App's page). */
export function RailAllSessions({ page, loaded, onOpen }: { page: string | null; loaded: number; onOpen: (page: string) => void }): JSX.Element | null {
  const count = usePageCount(page, loaded) ?? loaded;
  if (page === null) return null;
  return (
    <RailLink onClick={() => onOpen(page)} testId="rail-all-sessions">
      {`All ${count} ${count === 1 ? "session" : "sessions"} ›`}
    </RailLink>
  );
}

/** 0.5.6: its look as the current App (its page shown): SELECTED on the
 * row and `aria-current` (`mark`), no hover tone over the fill, its app
 * word in ink; else as before. */
function idleLook(current: boolean): { row: string; hover: string; word: string; mark: "true" | undefined } {
  return current ? { row: " " + SELECTED, hover: "", word: "text-ink", mark: "true" } : { row: "", hover: " hover:bg-surface/60", word: "text-ink-2", mark: undefined };
}

export function RailIdleApp({
  app,
  open,
  onToggle,
  now,
  keepAlive = null,
  roomWork,
  current,
}: {
  app: IdleApp;
  /** Its last ones show under it. */
  open: boolean;
  onToggle: () => void;
  now: number;
  /** A desktop app's Keep alive (D-63). */
  keepAlive?: { on: boolean; toggle: () => void } | null;
  /** H35: the sessions working now: its Out mark is red only while work
   * runs on its Account (another App on it), a quiet note with nothing
   * running. Unset: red, as before. */
  roomWork?: RoomWork;
  /** 0.5.6: its App's page is the one shown: SELECTED and `aria-current`,
   * as an Open now App's header. */
  current?: boolean;
}): JSX.Element {
  const [menu, setMenu] = useState<MenuAt | null>(null);
  const look = idleLook(current === true);
  const { words, Icon } = idleAction(app);
  const blocked = app.kind === "desktop" && app.appPid === null ? app.cannotStart : null;
  const act = () => {
    if (app.kind === "cli") {
      window.dispatchEvent(new CustomEvent("aij:new-session", { detail: { accountId: app.accountId } }));
      return;
    }
    if (app.placeId === null) return;
    const running = app.appPid !== null;
    showToast({ id: "go-to", message: running ? `Bringing ${app.name} forward…` : `Starting ${app.name}…` });
    placesOpen(app.placeId).then(
      showGoTo,
      () => showToast({ id: "go-to", message: running ? `Couldn't bring ${app.name} forward` : `Couldn't start ${app.name}` }),
    );
  };
  // D-62: its name opens its App page, as an open App's header does.
  const page = idleAppPage(app);
  // AJ-E3210: a desktop App by its own Account, a CLI App by its folder's.
  const roomApp = app.kind === "desktop" ? app.placeId : null;
  const mark = useRoomMark(app.folder, [], roomApp);
  const live = useRoomLive(app.folder, roomApp, roomWork, mark !== null);
  const out = isOut(mark); // 0.5.10: its Account out of usage: its words in the quiet red tint
  const tone = wordTones(out, look.word);
  const openPage = page !== null ? () => openApp(page) : null;
  const when = idleWords(app, now, useAppCount(app, page));
  const run = (action: () => void) => () => (setMenu(null), action());
  const has = app.sessions.length > 0;
  const lastWords = `Show its last ${Math.min(app.sessions.length, RECENT_INLINE)}`;
  return (
    <div
      onContextMenu={(event: MouseEvent<HTMLDivElement>) => {
        event.preventDefault();
        setMenu(menuPoint(event));
      }}
      onKeyDown={(event) => {
        if (event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) {
          event.preventDefault();
          const box = event.currentTarget.getBoundingClientRect();
          setMenu({ x: box.left + 8, y: box.bottom + 4 });
        }
      }}
      className={"flex min-h-[44px] min-w-0 items-center gap-0.5 rounded-md pr-1" + look.row}
      data-testid="rail-idle-app"
      data-rail-selected={look.mark}
      data-app={app.key}
      data-kind={app.kind}
      data-out-of-usage={String(out)}
    >
      {has ? <FoldButton open={open} label={app.name} onToggle={onToggle} /> : <span aria-hidden="true" className="w-6 shrink-0" />}
      <button
        type="button"
        onClick={openPage ?? (has ? onToggle : act)}
        data-rail-nav
        aria-expanded={openPage === null && has ? open : undefined}
        aria-current={look.mark}
        title={openPage ? `Open ${app.name}'s page` : undefined}
        className={"relative flex min-h-10 min-w-0 flex-1 flex-col justify-center gap-0.5 rounded-md px-1 py-0.5 text-left outline-none focus-visible:ring-1 focus-visible:ring-accent/60" + look.hover}
      >
        <span className="sr-only">{[app.name, appKindWords(shownAppKind(app.kind, app.tool)).name, when, mark?.title].filter(Boolean).join(", ")}</span>
        <span aria-hidden="true" className="flex min-w-0 items-center gap-1">
          <AppIcon appId={app.appId} appPid={app.appPid} name={app.app} size={16} />
          {/* AJ-E1605 R7: a CLI App of a tool with no terminal (ZCode) gets the Desktop mark. */}
          <AppKindBadge kind={app.kind} tool={app.tool} />
          <span className={"ml-0.5 shrink-0 truncate text-label font-semibold " + tone.name} data-testid="rail-idle-name">{app.app}</span>
          {app.profile && (
            <span className={"flex min-w-[4ch] shrink items-center gap-[3px] text-label font-medium " + tone.words}>
              <ProfileBadge app={app.key} name={app.profile} size={6} />
              <span className="truncate">{app.profile}</span>
            </span>
          )}
        </span>
        <span aria-hidden="true" className={"truncate pl-[40px] text-label " + tone.words} data-testid="rail-idle-when">
          {[appKindWords(shownAppKind(app.kind, app.tool)).word, when].filter(Boolean).join(" · ")}
        </span>
      </button>
      {/* 0.4.3: its Account out or low, as an Open now App's header marks it
          (spec 11 rule 6: one mark wherever the App appears). */}
      {mark && (
        // Its words are in the row's name (above); drawn once, as the header's.
        <span aria-hidden="true" className="flex shrink-0">
          <RoomChip mark={mark} iconOnly live={live} testId="rail-idle-room" />
        </span>
      )}
      {/* 0.5.1 F26: its ring sat against its own hairline and read as a
          tinted border; focused, the border is the focus line too. */}
      <button
        type="button"
        onClick={act}
        disabled={blocked !== null}
        aria-label={`${words}: ${app.name}`}
        title={blocked ?? `${words}: ${app.name}`}
        data-testid="rail-idle-action"
        data-action={words}
        className="flex size-6 shrink-0 items-center justify-center rounded-md border border-hairline text-muted outline-none hover:border-accent/40 hover:text-ink focus-visible:border-focus focus-visible:text-ink focus-visible:ring-1 focus-visible:ring-accent/60 disabled:cursor-default disabled:opacity-50"
      >
        <Icon width={12} height={12} />
      </button>
      {menu && (
        <RowMenu heading={app.name} ariaLabel={`Actions for ${app.name}`} at={menu} onClose={() => setMenu(null)} testId="rail-idle-menu">
          {/* 0.5.1 F60 (N8): every line carries its icon, as every menu's;
              the first is its row's own button's. */}
          <MenuItem onClick={run(act)} disabled={blocked !== null} title={blocked ?? undefined} testId="rail-idle-menu-act">
            <MenuLine icon={Icon} label={words} />
          </MenuItem>
          {/* 0.4.1: a running app here restarts from its own row too. */}
          {restartable(app) && (
            <MenuItem onClick={run(() => askRestart({ placeId: app.placeId ?? "", name: app.name, open: 0, working: 0 }))} testId="rail-idle-menu-restart">
              <MenuLine icon={IconReplay} label="Restart…" />
            </MenuItem>
          )}
          {/* 0.5.1 F98: closed and left closed. */}
          {restartable(app) && (
            <MenuItem onClick={run(() => askQuit({ placeId: app.placeId ?? "", name: app.name, open: 0, working: 0, keepAlive: keepAlive?.on }))} testId="rail-idle-menu-quit">
              <MenuLine icon={IconStop} label="Quit…" />
            </MenuItem>
          )}
          {keepAlive && (
            <MenuItem onClick={run(keepAlive.toggle)} checked={keepAlive.on} multi testId="rail-idle-menu-keep">
              <MenuLine icon={IconShield} label="Keep alive" tick={keepAlive.on} />
            </MenuItem>
          )}
          {openPage && (
            <MenuItem onClick={run(openPage)} testId="rail-idle-menu-page">
              <MenuLine icon={IconPage} label="Open its page" />
            </MenuItem>
          )}
          {has && (
            <MenuItem onClick={run(onToggle)} testId="rail-idle-menu-fold">
              <MenuLine icon={IconHistory} label={open ? "Hide its last ones" : lastWords} />
            </MenuItem>
          )}
        </RowMenu>
      )}
    </div>
  );
}
