/**
 * D-118 (AJ-E3701 R2) — Home's right column, "Your apps": one compact
 * round-2 row per App (an app in a profile, D-62), not tiles. Since 0.5.8
 * (the maintainer's ruling: every App is on an Account, so its room is
 * shown with it) it is the column's one card: each row carries its
 * Account's runway under its status line (`HomeAppRunway`), and the
 * "Runway by account" card is gone. Each row:
 * the App's own icon (D-38) in its tone (muted at rest, in full colour
 * while it needs you, hovered or focused: D-117), its name (its page),
 * the profile's dot and name, "n open", the needs mark when it has needs
 * (L2/L3 counted, the mark's dot in its level's colour; the loud copy is
 * the pinned need's), and a ghost Open (the app forward) or Start (it
 * starts it); under them its Account's runway (the thin bar and one line,
 * or why there's none). Running first, the most recently used first; then a muted
 * "Not running" group (0.3.4, D-64: every remembered App, so one that
 * quits is one click from starting again). Past 8, "Show all".
 *
 * Every App is here, as the rail's Open now and Inactive apps have them:
 * a CLI App with sessions in AI Juggler's own terminal runs (its sessions
 * are open, so it's no less running for being here; its Open is its page),
 * and a CLI App with nothing open is under "Not running" with Start (New
 * session on it; D-100: the Apps list's CLI Apps). Leaving them out left a user whose sessions all
 * run in AI Juggler with no Your apps at all.
 */
import { useId, useState, type JSX } from "react";
import { AppIcon } from "./AppIcon";
import { HomeSection } from "./HomeSection";
import { SidePanelToggle } from "./SidePanelToggle";
import { bringForward, NoApps, start, Strip } from "./HomeAppsParts";
import { AppRunway, appRunway, type AppRunwayReads, type AppRunwayView } from "./HomeAppRunway";
import { appTone, brokenOf, brokenParts, counted, highest, itemLevel, type AttentionLevel } from "../lib/attention";
import { toneTip } from "../lib/app-folder";
import type { KnownPlaceInfo } from "../lib/ipc/places";
import { placeFor, placeShortWords, placeWords, useKnownPlaces } from "../lib/places";
import { useClock } from "../lib/clock";
import { groupItems, type RailGroup } from "../lib/rail-places";
import { appFolderOf, knownAppWord, ownersOf } from "../lib/rail-apps";
import { appIdOfRailKey, openApp, useCliApps, type AppModel } from "../lib/apps";
import { appName, desktopProfile } from "../lib/app-name";
import type { RailItem } from "../lib/rail-items";
import { sessionsWords } from "../lib/session-count-words";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { useBackendNeeds } from "../lib/needs-you";
import { HOME_APPS_PLACE, keptShape, useKeepShape } from "../lib/needs-place";

/** Rows shown before "Show all". */
export const ROWS_SHOWN = 8;

/** The Apps with something open, AI Juggler's own terminal included
 * (its CLI App runs), each session under the App the rail puts it under
 * (ADR-0032: `ownersOf`, from the remembered places), the most recently
 * used first. */
export function appPlaces(items: RailItem[], known: readonly KnownPlaceInfo[] = []): RailGroup[] {
  const { theirs } = ownersOf(known);
  const groups = groupItems(
    items.filter((item) => item.live).map(theirs),
    "place",
  );
  const last = (group: RailGroup) => Math.max(...group.items.map((item) => item.lastMs));
  return groups.sort((a, b) => last(b) - last(a));
}

const GHOST = "btn-ghost shrink-0 rounded-md px-2.5 py-1 text-meta font-medium outline-none focus-visible:ring-1 focus-visible:ring-accent/60 disabled:cursor-not-allowed disabled:opacity-50";

/** A row's runway (`HomeAppRunway`) and the id of its line. */
interface RowRoom {
  view: AppRunwayView;
  id: string;
}

/** The id a row's name and action are described by: its runway's line,
 * once there is one to say. */
function describedBy(room: RowRoom | undefined): string | undefined {
  return room && room.view.kind !== "pending" ? room.id : undefined;
}

/** A row's runway, read for App `appId` on folder `folder`, its line named `id`. */
function roomOf(reads: AppRunwayReads | undefined, appId: string | null, folder: string | null, id: string): RowRoom | undefined {
  return reads ? { view: appRunway(appId, folder, reads), id } : undefined;
}

/** The row's title (0.5.8, the coordinator's eye check): the App and its
 * profile, "Claude Code CLI · Work Max", as the feed rows name them; the
 * row's one dot is its Account's, on the account line below. Each part
 * wraps whole and `.meta-line` draws the "·", so in a narrow column the
 * profile drops to its own line with no separator left at a line's end. */
function TitleWords({ app, profile }: { app: string; profile: string | null }): JSX.Element {
  if (!profile) return <>{app}</>;
  return (
    <span className="block overflow-hidden">
      <span className="meta-line">
        <span>
          {app}
          {/* Read aloud with a pause: the "·" is drawn, not spoken. */}
          <span className="sr-only">, </span>
        </span>
        <span className="whitespace-nowrap font-normal text-ink-2" data-testid="home-app-profile">
          {profile}
        </span>
      </span>
    </span>
  );
}

/** One row (D-118 R2, the approved mock): the App's name on the first
 * line; its profile (dot and name), what's open and kept alive (0.3.3) on
 * the second, wrapping as words do so nothing is cut at 320 px; the needs
 * mark (its level's dot and "n needs you") at the first line's end; the
 * ghost action on the right. Calm (D-117): muted words and the one needs mark, whose
 * loud copy is the pinned need's. The second line's tooltip says it all. */
function Row({ id, icon, app, profile, line, long, kept = false, needs, level, broken, action, room, testId, place, lit, needsKnown }: {
  id: string | null;
  icon: JSX.Element;
  app: string;
  profile: string | null;
  /** The profile's colour slot (unused since 0.5.8: one dot per row, its Account's). */
  slot?: string | number;
  line: string;
  /** The line in full, for its tooltip, when `line` is a short form. */
  long?: string;
  kept?: boolean;
  needs: number;
  level: AttentionLevel;
  broken: readonly string[];
  /** The ghost action, described by the runway's line (`room.id`) so
   * focus says the room too. */
  action: JSX.Element | null;
  /** Its Account's runway and its line's id; `undefined` where none is drawn. */
  room?: RowRoom;
  testId: string;
  place: string;
  lit: boolean;
  /** AJ-E1551: an open App's row, whose need mark comes with the needs:
   * until they're known it keeps last time's height (a mark that wraps
   * makes it taller), so the rows under it hold still. */
  needsKnown?: boolean;
}): JSX.Element {
  const rowPlace = `aij.home.open-row:${place}`;
  const box = useKeepShape<HTMLLIElement>(rowPlace, needsKnown === true, 1);
  const held = needsKnown === false ? keptShape(rowPlace) : null;
  const name = appName(app, profile);
  const described = describedBy(room);
  const needWords = `${needs} ${needs === 1 ? "needs" : "need"} you`;
  const full = [profile, long ?? line, kept ? "kept alive" : null, needs > 0 ? needWords : null].filter(Boolean).join(" · ");
  return (
    <li ref={box} style={held && held.height > 0 ? { minHeight: held.height } : undefined} className={"tone-host flex min-w-0 gap-3 rounded-lg px-2 py-1.5 hover:bg-surface-2 " + (room ? "items-start" : "items-center")} data-testid={testId} data-place={place} data-level={level} data-lit={lit || undefined}>
      {icon}
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="flex min-w-0 flex-wrap items-center gap-x-2">
          {id === null ? (
            <span className="min-w-0 break-words text-body font-semibold text-ink">
              <TitleWords app={app} profile={profile} />
            </span>
          ) : (
            <button type="button" onClick={() => openApp(id)} title={`Open ${name}'s page`} aria-describedby={described} className="min-w-0 break-words rounded text-left text-body font-semibold text-ink outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="home-app-page">
              <TitleWords app={app} profile={profile} />
              <span className="sr-only">, {name}'s page</span>
            </button>
          )}
          {needs > 0 && <span className="sr-only">, </span>}
        </span>
        {/* H12: its parts (the profile, the count, kept alive) wrap as
            wholes, and the "·" between two parts is drawn by `.meta-line`,
            which clips the one a wrapped part would start its line with:
            a separator never ends a line, nor starts one. */}
        <span className="block min-w-0 overflow-hidden text-label text-muted">
          <span className="meta-line" title={full}>
            {needs > 0 && (
              // D-117: a mark, not a pill: the words in ink-2 by the level's
              // dot. 0.5.9 (the coordinator's eye check of 0.5.8): it opens the
              // row's one status line ("✕ 2 need you · 4 sessions · 2
              // working"), left-aligned, instead of floating right on a line
              // of its own under a long name.
              <span className="inline-flex items-center gap-1.5 whitespace-nowrap font-medium text-ink-2" data-testid="home-app-needs" data-level={level} title="Pinned under Needs you now">
                <span aria-hidden="true" className="level-mark" data-level={level === 3 ? 3 : 2} />
                {needWords}
                {broken.length > 0 && <span className="sr-only">, {brokenParts(broken)}</span>}
              </span>
            )}
            <span className="whitespace-nowrap" data-testid="home-app-line">{line}</span>
            {kept && (
              <span className="whitespace-nowrap" data-testid="home-app-kept-mark" title="Kept alive: AI Juggler starts it again if it stops">kept alive</span>
            )}
          </span>
        </span>
        {room && <AppRunway view={room.view} id={room.id} />}
      </span>
      {action}
    </li>
  );
}

function OpenRow({ group, appId, folder, kept, needsKnown, reads }: { group: RailGroup; appId: string | null; folder: string | null; kept: boolean; needsKnown: boolean; reads?: AppRunwayReads }): JSX.Element {
  const place = group.place!;
  // D-117: L2 and L3 counted; its mark takes the highest.
  const loud = group.items.filter((item) => counted(itemLevel(item)));
  const level = highest(loud.map(itemLevel));
  const name = appName(place.app, place.profile);
  const room = roomOf(reads, appId, folder, useId());
  const described = describedBy(room);
  return (
    <Row
      id={appId}
      icon={<AppIcon appId={place.appId} appPid={place.appPid} name={place.app} size={20} className={appTone(level >= 2)} tip={toneTip()} />}
      app={place.app}
      // H12: the profile always named; a desktop app's unnamed one is its default.
      profile={place.profile ?? (place.appPid !== null ? "Default" : null)}
      slot={place.key}
      // H12: what the count counts, in the rail's words, never "open" (its
      // needs are the row's own mark).
      line={sessionsWords(group.items)}
      kept={kept}
      needs={loud.length}
      level={level}
      broken={brokenOf(loud, itemLevel, (item) => item.need)}
      testId="home-app-tile"
      place={place.key}
      lit={level >= 2}
      needsKnown={needsKnown}
      room={room}
      action={
        place.appPid !== null ? (
          <button type="button" className={GHOST} aria-label={`Go to ${name}`} aria-describedby={described} onClick={() => bringForward(place.appPid, name)}>Go to</button>
        ) : appId !== null ? (
          // In AI Juggler's own terminal there's nothing to bring forward:
          // Go to is its page, where its sessions are.
          <button type="button" className={GHOST} aria-label={`Go to ${name}'s page`} aria-describedby={described} title={`Go to ${name}'s page`} onClick={() => openApp(appId)} data-testid="home-app-open-page">Go to</button>
        ) : null
      }
    />
  );
}

/** A CLI App with nothing open (D-100): its page by its name; Start opens
 * New session on it (a CLI App runs in a session), as the rail's idle CLI
 * App does: by its own folder, which is how the sheet knows an App
 * (AJ-E2314 L6: the stored Account it sent matched none, and the sheet
 * opened on another App). */
function CliRow({ app, reads }: { app: AppModel; reads?: AppRunwayReads }): JSX.Element {
  const name = appName(app.app, app.profile);
  const room = roomOf(reads, app.id, app.folder?.id ?? (app.id.startsWith("cli:") ? app.id.slice("cli:".length) : null), useId());
  const described = describedBy(room);
  return (
    <Row
      id={app.id}
      icon={<AppIcon appId={app.appId} appPid={null} name={app.app} size={20} className={appTone(false)} tip={toneTip()} />}
      app={app.app}
      profile={app.profile}
      slot={app.slot}
      line="No sessions"
      needs={0}
      level={0}
      broken={[]}
      testId="home-app-cli"
      place={app.railKey}
      lit={false}
      room={room}
      action={
        <button type="button" className={GHOST} aria-label={`Start a new session in ${name}`} aria-describedby={described} title={`New session in ${name}`} onClick={() => window.dispatchEvent(new CustomEvent("aij:new-session", { detail: { accountId: app.folder?.id ?? app.accountId } }))}>
          Start
        </button>
      }
    />
  );
}

function KeptRow({ place, reads }: { place: KnownPlaceInfo; reads?: AppRunwayReads }): JSX.Element {
  const running = place.app_pid !== null;
  // SK48-6: "last open 11 min ago" moves with every row's clock, the app's
  // one (it read the system's at each draw, beside rows still at 7 min).
  const now = useClock();
  const app = knownAppWord(place);
  const profile = desktopProfile(place.instance, place.profile);
  const name = appName(app, profile);
  const verb = running ? "Go to" : "Start";
  const room = roomOf(reads, place.id, place.account_id, useId());
  const described = describedBy(room);
  // Its state in the words every place line uses (lib/places); a closed
  // one under "Not running" says only when it was seen (the full words
  // in its tooltip and name).
  // H12: a running App with no session says so ("Running · no sessions").
  const line = running ? placeWords(place, now).replace(/^Running/, "Running · no sessions") : placeShortWords(place, now);
  return (
    <Row
      id={place.id}
      icon={<AppIcon appId={place.app_id} appPid={null} name={app} size={20} className={appTone(false)} tip={toneTip(place.folder)} />}
      app={app}
      profile={profile}
      slot={place.colour_slot ?? place.id}
      line={line}
      long={placeWords(place, now)}
      needs={0}
      level={0}
      broken={[]}
      testId={running ? "home-app-kept" : "home-app-closed"}
      place={place.id}
      lit={false}
      room={room}
      action={
        <button type="button" className={GHOST} onClick={() => start(place, name)} disabled={!running && place.cannot_start !== null} title={running ? undefined : (place.cannot_start ?? undefined)} aria-label={`${verb} ${name}`} aria-describedby={described}>
          {verb}
        </button>
      }
    />
  );
}

const NO_ACCOUNTS: readonly AccountInfo[] = [];

/** What the rows' runway reads, but the folders (`accounts`, the card's own). */
type HomeAppsRunway = Omit<AppRunwayReads, "accounts">;

export function HomeApps({ items, accounts = NO_ACCOUNTS, strip = false, runway }: {
  items: RailItem[];
  accounts?: readonly AccountInfo[];
  strip?: boolean | "column";
  /** Each row's Account runway (Home's column); none on the icon strips. */
  runway?: HomeAppsRunway;
}): JSX.Element | null {
  const [all, setAll] = useState(false);
  const known = useKnownPlaces();
  const cliApps = useCliApps(accounts);
  const places = appPlaces(items, known ?? []);
  const shownPids = new Set(places.map((group) => group.place?.appPid ?? null));
  // Remembered with no open row: running ones (nothing open yet) with the
  // running; down ones under "Not running", kept alive first, then the
  // most recently seen.
  const kept = (known ?? [])
    .filter((place) => place.app_pid === null || !shownPids.has(place.app_pid))
    .sort((a, b) => Number(b.keep_alive) - Number(a.keep_alive) || Number(a.found) - Number(b.found) || b.seen_ms - a.seen_ms);
  const runningKept = kept.filter((place) => place.app_pid !== null);
  const down = kept.filter((place) => place.app_pid === null);
  // The CLI Apps with nothing open, after the desktop ones (their Start
  // first), in the folders' order.
  const openKeys = new Set(places.map((group) => group.key));
  const idleCli = cliApps.filter((app) => !openKeys.has(app.railKey));
  const total = places.length + kept.length + idleCli.length;
  // AJ-E1551: the rows' need marks arrive with the needs, and a mark that
  // wraps makes a row taller; until they're known the card keeps the
  // height it had last time, so what's below it never jumps.
  const needsKnown = useBackendNeeds().known;
  const box = useKeepShape<HTMLDivElement>(HOME_APPS_PLACE, needsKnown, total);
  const held = needsKnown ? null : keptShape(HOME_APPS_PLACE);
  if (total === 0) return strip || !runway ? null : <NoApps reading={known === null} />;
  const folderOf = (group: RailGroup) => appFolderOf(group, placeFor(known, group.place?.appPid ?? null));
  const pageOf = (group: RailGroup) => (group.place ? appIdOfRailKey(group.place.key, folderOf(group), known) : null);
  // AJ-E2114: Home's right column folded, its edge keeps the icons upright.
  if (strip === "column") return <Strip places={places} runningKept={runningKept} down={down} cli={idleCli} pageOf={pageOf} column />;
  if (strip) {
    return (
      <HomeSection id="home-apps" label="Your apps" count={total} lead={<SidePanelToggle />} className="min-w-0">
        <Strip places={places} runningKept={runningKept} down={down} cli={idleCli} pageOf={pageOf} />
      </HomeSection>
    );
  }
  const cut = !all && total > ROWS_SHOWN + 1;
  const room = cut ? ROWS_SHOWN : total;
  const running = [...places.map((group) => ({ group })), ...runningKept.map((place) => ({ place }))].slice(0, room);
  const closed = [...down.map((place) => ({ place })), ...idleCli.map((app) => ({ app }))].slice(0, Math.max(0, room - running.length));
  const reads: AppRunwayReads | undefined = runway ? { ...runway, accounts } : undefined;
  return (
    <HomeSection id="home-apps" label="Your apps" count={total} lead={<SidePanelToggle />} className="min-w-0">
      <div ref={box} data-testid="home-apps" className="flex flex-col gap-1 rounded-xl bg-surface p-2" style={held && held.height > 0 ? { minHeight: held.height } : undefined}>
        <ul className="flex flex-col">
          {running.map((row) =>
            "group" in row ? (
              <OpenRow key={row.group.key} group={row.group} appId={pageOf(row.group)} folder={folderOf(row.group)} kept={placeFor(known, row.group.place?.appPid ?? null)?.keep_alive === true} needsKnown={needsKnown} reads={reads} />
            ) : (
              <KeptRow key={row.place.id} place={row.place} reads={reads} />
            ),
          )}
        </ul>
        {closed.length > 0 && (
          <>
            <p className="px-2 pt-1 text-label text-muted" data-testid="home-apps-down">Not running</p>
            <ul className="flex flex-col">
              {closed.map((row) =>
                "app" in row ? <CliRow key={row.app.id} app={row.app} reads={reads} /> : <KeptRow key={row.place.id} place={row.place} reads={reads} />,
              )}
            </ul>
          </>
        )}
        {total > ROWS_SHOWN + 1 && (
          <button type="button" aria-expanded={all} onClick={() => setAll((open) => !open)} data-testid="home-apps-more" className="self-start rounded px-2 py-1 text-label text-ink-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">
            {all ? "Show fewer" : `Show all ${total}`}
          </button>
        )}
      </div>
    </HomeSection>
  );
}
