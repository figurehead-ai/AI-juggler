/**
 * AJ-E2110 — Settings › Desktop apps: which apps' open sessions show,
 * how Go to it reaches a session (the exact window with Accessibility,
 * the terminal's tab with Automation, the key that opens AI Juggler from
 * anywhere) and the session page's Last messages. Every permission is
 * offered here and nowhere else: a click on Go to it never raises one.
 * 0.3.3: the apps and profiles AI Juggler has seen, each with Start (or
 * Open, while it runs) and Keep alive. AJ-E3203: finding the profiles
 * that aren't running, asked on an App's page, is turned off here.
 */
import { openApp } from "../../lib/apps";
import { useEffect, useId, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";
import { errorText } from "../../lib/bridge";
import { useConversations } from "../../lib/conversations";
import { appsFound, foundWords, setAppShown, useHiddenApps } from "../../lib/desktop-apps";
import { setShowLastMessages, showLastMessages } from "../../lib/last-messages";
import { AppIcon } from "../../components/AppIcon";
import { MenuItem, RowMenu } from "../../components/RowMenu";
import { IconMessage, IconMore } from "../../components/icons-canvas";
import { IconLocate, IconRemove } from "../../components/icons-actions";
import { showToast } from "../../components/Toast";
import { showGoTo } from "../../lib/go-to";
import { askQuit, askRestart } from "../../components/RestartApp";
import { placesForget, placesKeepAlive, placesOpen, type KnownPlaceInfo } from "../../lib/ipc/places";
import { usePlaceOffers } from "../../components/PlaceOffers";
import { FoundOnThisMac, ForgottenRow, type Forgotten, type Offers } from "./DesktopAppsOffers";
import { ExactWindowRow } from "./ExactWindowRow";
import { placeWords, useKnownPlaces } from "../../lib/places";
import { THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";
import { useFindProfiles } from "../../lib/find-profiles";
import { appName, desktopProfile } from "../../lib/app-name";
import { knownAppWord } from "../../lib/rail-apps";
import { Pane, PaneSection, RowNote, SettingRow, Switch, SwitchRow } from "./parts";
import { RowChip } from "../../components/controls";
import { IconAppWindow } from "./pane-icons"; // AJ-E1558: the empty row's chip
import { GoToKeyControl, GoToKeyError, useGoToKey } from "./KeyCapture";
import { PathText } from "../../components/PathText";
import { MovingSection } from "./MovingSection";
import { MovesSection } from "./MovesSection";
import { IconKeyboard } from "../../components/icons-menu";
import { IconTerminal } from "../../components/icons";

/** AJ-E2102: Go to it may select a session's tab in Terminal or iTerm;
 * off until turned on here. */
export const TERMINAL_TABS_KEY = "go_to_terminal_tabs";

function ShowSessionsFrom(): JSX.Element {
  const { all } = useConversations();
  const found = appsFound(all);
  const hidden = useHiddenApps(found.map((entry) => entry.app.id));
  const [error, setError] = useState<string | null>(null);
  return (
    <PaneSection
      id="show-from"
      title="Show sessions from"
      footer="Off hides that app's sessions from the rail, Home, App pages and Needs you. AI Juggler finds them by reading the tools' own files and never types into them."
    >
      {found.map((entry) => (
        <SwitchRow
          key={entry.app.id}
          title={entry.app.name}
          description={foundWords(entry)}
          // D-38: the app's own icon, as everywhere an app is named.
          icon={<AppIcon appId={entry.app.id} name={entry.app.name} size={24} />}
          checked={!hidden.has(entry.app.id)}
          testId={`desktop-app-${entry.app.id}`}
          onChange={(on) => {
            setError(null);
            void setAppShown(entry.app.id, on).catch((cause) => setError(errorText(cause)));
          }}
        />
      ))}
      {error && (
        <li className="px-4 py-2 text-xs text-danger" role="alert">
          {error}
        </li>
      )}
    </PaneSection>
  );
}

function TerminalTabsRow(): JSX.Element | null {
  const [on, setOn] = useState<boolean | null>(null);
  const [note, setNote] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet(TERMINAL_TABS_KEY).then((value) => setOn(value === "1"), () => setOn(false));
  }, []);
  if (on === null) return null;
  return (
    <SwitchRow icon={IconTerminal}
      title="Select the right terminal tab"
      description="Go to it opens the session's own tab in Terminal or iTerm. macOS asks once per terminal app to let AI Juggler control it. Off, the terminal comes forward and you pick the tab."
      checked={on}
      note={note}
      testId="desktop-terminal-tabs"
      onChange={(next) => {
        setNote(null);
        void appSettingSet(TERMINAL_TABS_KEY, next ? "1" : "").then(
          () => {
            setOn(next);
            setNote(next ? "Go to it selects the session's tab." : "Go to it brings the terminal forward only.");
          },
          (cause) => setNote(errorText(cause)),
        );
      }}
    />
  );
}

/** The key that opens AI Juggler from any app. None until chosen. The
 * control is shared with Settings › Keyboard (AJ-E2905). */
function HotkeyRow(): JSX.Element {
  const hotkey = useGoToKey();
  return (
    <SettingRow icon={IconKeyboard}
      title="Jump to a session from any app"
      description={
        hotkey.binding
          ? "Press it in any app: AI Juggler comes forward with a list of your sessions to jump to."
          : "No key yet: choose one. ⌥Space isn't offered, because ChatGPT uses it."
      }
      testId="desktop-hotkey"
      control={<GoToKeyControl hotkey={hotkey} prefix="desktop-hotkey" />}
    >
      <GoToKeyError hotkey={hotkey} prefix="desktop-hotkey" />
    </SettingRow>
  );
}

/** One app or profile: what it is now, Start (Open while it runs), and
 * Keep alive. */
export function PlaceRow({ place, name: named, linked = true, onForgot }: { place: KnownPlaceInfo; name?: string; linked?: boolean; onForgot?: (name: string) => void }): JSX.Element {
  // D-62: named as its App ("Claude app · Work Max"), or as you named it.
  const name = named ?? appName(knownAppWord(place), desktopProfile(place.instance, place.profile));
  const id = useId();
  const [error, setError] = useState<string | null>(null);
  const running = place.app_pid !== null;
  const [menuAt, setMenuAt] = useState<{ x: number; y: number } | null>(null);
  // Why Forget can't be done now, when it can't.
  const forgetWhy = running ? "Quit it first: while it runs, it's remembered again at once" : place.keep_alive ? "Turn Keep alive off first: it would start it again" : null;
  const open = () => {
    setError(null);
    showToast({ id: "go-to", message: running ? `Bringing ${name} forward…` : `Starting ${name}…` });
    placesOpen(place.id).then(
      showGoTo,
      (cause) => setError(errorText(cause)),
    );
  };
  return (
    <SettingRow
      // Its name opens its App page (E3206: every name a door; the go
      // sitting, finding 4); not on that page's own Settings.
      title={
        linked ? (
          <button type="button" onClick={() => openApp(place.id)} title={`Open ${name}'s page`} className="rounded text-left outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="desktop-place-name">
            {name}
          </button>
        ) : (
          name
        )
      }
      titleId={`${id}-title`}
      description={placeWords(place)}
      icon={<AppIcon appId={place.app_id} appPid={place.app_pid} name={place.app} size={24} />}
      testId={`desktop-place-${place.app_id}${place.instance ? `-${place.instance}` : ""}`}
      control={
        <>
          <Button size="sm" variant="secondary" onClick={open} disabled={!running && place.cannot_start !== null} title={running ? undefined : (place.cannot_start ?? undefined)} aria-label={`${running ? "Open" : "Start"} ${name}`} data-testid="desktop-place-open">
            {running ? "Open" : "Start"}
          </Button>
          <span id={`${id}-keep`} className="ml-1 text-xs font-medium text-muted">
            Keep alive
          </span>
          <Switch
            checked={place.keep_alive}
            disabled={!place.keep_alive && place.cannot_start !== null}
            labelledBy={`${id}-keep ${id}-title`}
            testId="desktop-place-keep"
            onChange={(on) => {
              setError(null);
              void placesKeepAlive(place.id, on).catch((cause) => setError(errorText(cause)));
            }}
          />
          {/* Forget, in its ⋯ (design review #65: a lone Forget broke the
              column). A profile found by its folder comes back while
              finding is on: its folder, or Find profiles, decides. */}
          {/* The rerun: a running app had no ⋯ at all. It's there now,
              its Forget greyed with the reason (a running app is
              remembered again at once). */}
          {!place.found && (
            <>
              <button
                type="button"
                onClick={(event) => {
                  const box = event.currentTarget.getBoundingClientRect();
                  setMenuAt({ x: box.left, y: box.bottom + 4 });
                }}
                aria-label={`More for ${name}`}
                aria-haspopup="menu"
                className="flex size-7 items-center justify-center rounded-md text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
                data-testid="desktop-place-more"
              >
                <IconMore width={16} height={16} />
              </button>
              {menuAt && (
                <RowMenu heading={name} ariaLabel={`${name} actions`} at={menuAt} onClose={() => setMenuAt(null)}>
                  {/* The go sitting: the App page has Restart…; one menu
                      per object everywhere (D-71). */}
                  {running && (
                    <MenuItem onClick={() => (setMenuAt(null), askRestart({ placeId: place.id, name }))} testId="desktop-place-restart">
                      Restart…
                    </MenuItem>
                  )}
                  {running && (
                    <MenuItem onClick={() => (setMenuAt(null), askQuit({ placeId: place.id, name, keepAlive: place.keep_alive }))} testId="desktop-place-quit">
                      Quit…
                    </MenuItem>
                  )}
                  <MenuItem
                    danger
                    disabled={forgetWhy !== null}
                    title={forgetWhy ?? undefined}
                    onClick={() => (setMenuAt(null), void placesForget(place.id).then(() => onForgot?.(name), (cause: unknown) => setError(errorText(cause))))}
                    testId="desktop-place-forget"
                  >
                    <span className="flex flex-col">
                      <span className="flex items-center gap-2">
                        <IconRemove width={15} height={15} aria-hidden="true" />
                        Forget
                      </span>
                      {forgetWhy && <span className="pl-6 text-label font-normal text-muted" data-testid="desktop-place-forget-why">{forgetWhy}</span>}
                    </span>
                  </MenuItem>
                </RowMenu>
              )}
            </>
          )}
        </>
      }
    >
      {place.paused && <RowNote tone="note" testId="desktop-place-paused">{running ? "Press Open to turn Keep alive back on." : "Press Start to start it and turn Keep alive back on."}</RowNote>}
      {place.cannot_start && <RowNote tone="note" testId="desktop-place-cannot-start">{`Can't be started from here: ${place.cannot_start}.`}</RowNote>}
      {error && <RowNote tone="warning">{error}</RowNote>}
    </SettingRow>
  );
}

/** AJ-E3203: finding the profiles that aren't running, by the names of
 * the folders beside one that ran. Shown once there's a folder to read,
 * or it's on. */
function FindProfilesRow(): JSX.Element | null {
  const { info, answer } = useFindProfiles();
  const [note, setNote] = useState<string | null>(null);
  if (info === null || (info.folders.length === 0 && info.answer !== "on")) return null;
  const where = info.folders.map((folder) => folder.folder).join(", ");
  return (
    <SwitchRow icon={IconLocate}
      title="Find profiles that aren't running"
      description={
        <>
          Finds your other profiles of this app by reading only the folder names next to one that ran{where ? <> (<PathText path={where} />)</> : null}. Off removes the profiles found this way, including ones you added that haven't run yet.
        </>
      }
      checked={info.answer === "on"}
      note={note}
      testId="desktop-find-profiles"
      onChange={(next) => {
        setNote(null);
        answer(next).catch((cause) => setNote(errorText(cause)));
      }}
    />
  );
}

/** 0.3.3: the apps and profiles seen running, with Start and Keep alive. */
function YourApps({ offers, held, onForgot, onSettle }: { offers: Offers; held: Forgotten[]; onForgot: (one: Forgotten) => void; onSettle: () => void }): JSX.Element | null {
  const places = useKnownPlaces();
  if (places === null) return null;
  // One added again is a place once more: its held row goes.
  const still = held.filter((one) => !places.some((place) => place.id === one.id));
  const rows: JSX.Element[] = places.map((place, at) => <PlaceRow key={place.id} place={place} onForgot={(name) => onForgot({ id: place.id, name, at })} />);
  for (const one of [...still].sort((a, b) => a.at - b.at)) rows.splice(Math.min(one.at, rows.length), 0, <ForgottenRow key={`forgotten-${one.id}`} one={one} offers={offers} />);
  return (
    <div onMouseLeave={onSettle} className="contents">
      <PaneSection
        id="keep-alive"
        title="Your apps"
        footer="Start opens a closed app in its own profile. Keep alive reopens it in the background whenever it stops (a crash, ⌘Q or Force Quit), in the same profile, up to 3 times in 10 minutes and never while the screen is locked. Quitting or stopping it from AI Juggler pauses Keep alive until you start it again."
      >
        {rows.length === 0 ? (
          <li className="flex items-center gap-3 px-3 py-[9px] text-meta text-muted" data-testid="desktop-places-empty"><RowChip icon={IconAppWindow} />Apps you add show here: an app you import, or one found on this computer that you add.</li>
        ) : (
          rows
        )}
        <FindProfilesRow />
      </PaneSection>
    </div>
  );
}

function LastMessages(): JSX.Element {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void showLastMessages().then(setOn, () => setOn(true));
  }, []);
  return (
    <PaneSection
      id="last-messages"
      title="Last messages"
      footer={`Read from transcripts on ${THIS_MACHINE_IN_TEXT} and never sent anywhere. While on, subagent lists and conversation pictures are cached on ${THIS_MACHINE_IN_TEXT}; off, nothing is read.`}
    >
      {on !== null && (
        <SwitchRow icon={IconMessage}
          title="Show a session's last messages"
          description="A session's page shows its last turns, with secrets removed. Home's feed, Bot and its reports, and search inside a conversation use them too. Off also deletes Bot's runs that read them. Claude app chats show their title only."
          checked={on}
          testId="desktop-last-messages"
          note={error}
          onChange={(next) => {
            setError(null);
            void setShowLastMessages(next).then(() => setOn(next), (cause) => setError(errorText(cause)));
          }}
        />
      )}
    </PaneSection>
  );
}

export function DesktopAppsPane({ anchor }: { anchor?: string }): JSX.Element {
  const offers = usePlaceOffers();
  const [held, setHeld] = useState<Forgotten[]>([]);
  return (
    <Pane id="desktop-apps" title="Desktop apps" anchor={anchor}>
      <ShowSessionsFrom />
      <FoundOnThisMac offers={offers} held={held} />
      <YourApps offers={offers} held={held} onForgot={(one) => setHeld((now) => [...now.filter((was) => was.id !== one.id), one])} onSettle={() => setHeld([])} />
      <MovingSection />
      {/* AJ-E2321: every move, with Undo and Finish by its id. */}
      <MovesSection />
      <PaneSection
        id="go-to"
        title="Going to a session"
        footer="Go to it always brings the session's app forward. Turn these on to reach its exact window or terminal tab too."
      >
        <ExactWindowRow />
        <TerminalTabsRow />
        <HotkeyRow />
      </PaneSection>
      <LastMessages />
    </Pane>
  );
}
