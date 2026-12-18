/**
 * Your apps' parts (split from `HomeApps` in 0.5.8, whose rows now carry
 * each App's runway): the strip of App icons (AJ-E3701 R4; AJ-E2114:
 * upright on Home's folded right column's edge), the card while the Apps
 * are read and when there are none, and the two ways a row or an icon
 * brings its App forward or starts it.
 */
import type { JSX } from "react";
import { AppIcon } from "./AppIcon";
import { HomeSection } from "./HomeSection";
import { SidePanelToggle } from "./SidePanelToggle";
import { Bar } from "./Placeholder";
import { openAccounts } from "../lib/accounts-filter";
import { showToast } from "./Toast";
import { appTone, counted, highest, itemLevel } from "../lib/attention";
import { toneTip } from "../lib/app-folder";
import { showGoTo } from "../lib/go-to";
import { conversationsBringForward } from "../lib/ipc/conversations";
import { placesOpen, type KnownPlaceInfo } from "../lib/ipc/places";
import type { RailGroup } from "../lib/rail-places";
import { knownAppWord } from "../lib/rail-apps";
import { openApp, type AppModel } from "../lib/apps";
import { appName, desktopProfile } from "../lib/app-name";

/** Brings the desktop app `pid` forward (Go to). */
export function bringForward(pid: number | null | undefined, name: string): void {
  if (pid === null || pid === undefined) return;
  showToast({ id: "go-to", message: `Bringing ${name} forward…` });
  conversationsBringForward(pid).then(showGoTo, () => showToast({ id: "go-to", message: `Couldn't bring ${name} forward` }));
}

/** Starts a remembered App, or brings it forward when it runs. */
export function start(place: KnownPlaceInfo, name: string): void {
  const running = place.app_pid !== null;
  showToast({ id: "go-to", message: running ? `Bringing ${name} forward…` : `Starting ${name}…` });
  placesOpen(place.id).then(showGoTo, () => showToast({ id: "go-to", message: running ? `Couldn't bring ${name} forward` : `Couldn't start ${name}` }));
}

/** A strip of App icons (AJ-E3701 R4; since AJ-E2114, upright on Home's
 * folded right column's edge), each its App forward
 * (or started), its needs a dot on its corner, its name in its own. In
 * the list's order: what runs first, then, after a divider, what isn't
 * running; every icon in full colour (PAT-COLOR-4: state is the order and
 * the words, "Start …", never a faded icon). Until 2026-11-28 the strip
 * drew every remembered App at 70 %, a running one with nothing open
 * among the closed. */
export function Strip({ places, runningKept, down, cli, pageOf, column = false }: { places: RailGroup[]; runningKept: KnownPlaceInfo[]; down: KnownPlaceInfo[]; cli: AppModel[]; pageOf: (group: RailGroup) => string | null; column?: boolean }): JSX.Element {
  const cell = "tone-host relative flex size-9 shrink-0 items-center justify-center rounded-lg bg-surface outline-none hover:bg-surface-2 focus-visible:ring-1 focus-visible:ring-accent/60";
  // As the list's rows: running (with sessions, then with none open yet),
  // then what isn't running (down desktop Apps, then idle CLI Apps).
  const kept = [...runningKept.map((place) => ({ place, running: true })), ...down.map((place) => ({ place, running: false }))];
  const downKeys = [...down.map((place) => `p:${place.id}`), ...cli.map((app) => `c:${app.id}`)];
  const firstDown = places.length + runningKept.length > 0 ? (downKeys[0] ?? null) : null;
  // The not-running group's start, only after something that runs.
  const divider = (key: string) => (key === firstDown ? (column ? "mt-1 border-t border-divider pt-3" : "ml-1 border-l border-divider pl-3") : undefined);
  return (
    <ul aria-label={column ? "Your apps" : undefined} className={column ? "flex min-h-0 flex-col items-center gap-2 overflow-y-auto" : "flex gap-2 overflow-x-auto pb-1"} data-testid="home-apps-strip">
      {places.map((group) => {
        const place = group.place!;
        const name = appName(place.app, place.profile);
        const level = highest(group.items.filter((item) => counted(itemLevel(item))).map(itemLevel));
        // In AI Juggler's own terminal there's nothing to bring forward: its page.
        const page = place.appPid === null ? pageOf(group) : null;
        const go = () => (page !== null ? openApp(page) : bringForward(place.appPid, name));
        return (
          <li key={group.key}>
            <button type="button" className={cell} aria-label={`Go to ${name}${page !== null ? "'s page" : ""}${level >= 2 ? ", needs you" : ""}`} title={name} onClick={go} data-testid="home-app-tile" data-place={place.key} data-level={level}>
              <AppIcon appId={place.appId} appPid={place.appPid} name={place.app} size={24} className={appTone(level >= 2)} tip={toneTip()} />
              {level >= 2 && <span aria-hidden="true" className="level-mark absolute right-0.5 top-0.5" data-level={level} />}
            </button>
          </li>
        );
      })}
      {kept.map(({ place, running }) => {
        const name = appName(knownAppWord(place), desktopProfile(place.instance, place.profile));
        return (
          <li key={place.id} className={divider(`p:${place.id}`)} data-group={running ? undefined : "not-running"}>
            <button type="button" className={cell} aria-label={`${place.app_pid !== null ? "Go to" : "Start"} ${name}`} title={name} onClick={() => start(place, name)} disabled={place.app_pid === null && place.cannot_start !== null} data-testid={place.app_pid !== null ? "home-app-kept" : "home-app-closed"}>
              <AppIcon appId={place.app_id} appPid={null} name={knownAppWord(place)} size={24} className={appTone(false)} tip={toneTip(place.folder)} />
            </button>
          </li>
        );
      })}
      {cli.map((app) => (
        <li key={app.id} className={divider(`c:${app.id}`)} data-group="not-running">
          <button type="button" className={cell} aria-label={`Go to ${app.defaultName}'s page`} title={app.defaultName} onClick={() => openApp(app.id)} data-testid="home-app-cli">
            <AppIcon appId={app.appId} appPid={null} name={app.app} size={24} className={appTone(false)} tip={toneTip()} />
          </button>
        </li>
      ))}
    </ul>
  );
}

/** The card with no App row: while the Apps are read (`reading`), its
 * place in its rows' shape (the first frame holds what lands; nothing
 * moves); read with none, it says so, with the way to add one (Accounts
 * keeps every Account, an App or not). */
export function NoApps({ reading }: { reading: boolean }): JSX.Element {
  return (
    <HomeSection id="home-apps" label="Your apps" lead={<SidePanelToggle />} className="min-w-0">
      {reading ? (
        <div aria-hidden="true" className="flex flex-col gap-1 rounded-xl bg-surface p-2 motion-safe:animate-pulse" data-testid="home-apps-pending">
          {[0, 1].map((index) => (
            <span key={index} className="flex items-start gap-3 px-2 py-1.5">
              <Bar className="size-5 shrink-0" />
              <span className="flex min-w-0 flex-1 flex-col gap-1.5">
                <Bar className={`h-3 ${index === 0 ? "w-2/5" : "w-1/2"}`} />
                <Bar className="h-2 w-1/3" />
                <Bar className="h-1 w-full rounded-full" />
              </span>
            </span>
          ))}
        </div>
      ) : (
        <p className="rounded-xl bg-surface px-4 py-3 text-label text-muted" data-testid="home-apps-empty">
          No apps yet.{" "}
          <button type="button" onClick={() => openAccounts()} className="rounded font-medium text-ink-2 underline-offset-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">
            Add one on Accounts ›
          </button>
        </p>
      )}
    </HomeSection>
  );
}
