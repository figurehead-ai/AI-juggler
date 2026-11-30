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
import { Button, Chip } from "../../components/primitives";
import { appSettingGet, appSettingSet, osAccessList, osAccessOpenSettings, osAccessRequest } from "../../lib/ipc/settings";
import { errorText } from "../../lib/bridge";
import type { OsAccessInfo } from "../../types/generated/OsAccessInfo";
import { useConversations } from "../../lib/conversations";
import { appsFound, foundWords, setAppShown, useHiddenApps } from "../../lib/desktop-apps";
import { setShowLastMessages, showLastMessages } from "../../lib/last-messages";
import { accessCard, watchAccess } from "../../lib/osAccess";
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
import { placeWords, useKnownPlaces } from "../../lib/places";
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
import { IconWindow } from "../../components/icons-places";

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
      footer="AI Juggler reads which sessions each app has open from the tools' own files. It never types into them."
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

/** The exact window: Accessibility (and System Events), asked for here. */
function ExactWindowRow(): JSX.Element {
  const [entry, setEntry] = useState<OsAccessInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const load = () => void osAccessList().then((list) => setEntry(list.find((item) => item.id === "focus") ?? null), () => null);
    load();
    return watchAccess(load);
  }, []);
  const card = entry ? accessCard(entry) : null;
  const act = () => {
    if (!entry || !card?.primary) return;
    setError(null);
    const step = card.primary.action === "request" ? osAccessRequest(entry.id) : osAccessOpenSettings(entry.id).then(() => osAccessList());
    void step.then((list) => setEntry(list.find((item) => item.id === "focus") ?? null), (cause) => setError(errorText(cause)));
  };
  return (
    <SettingRow icon={IconWindow}
      title="Bring the exact window to the front"
      // 0.5.1 F23: setup asks for these two on two cards; this row is On
      // when both are, from the same reads.
      description="Needs Accessibility, and Automation of System Events. Without them, Go to it brings the right app forward, and you pick the window."
      testId="desktop-exact-window"
      control={
        entry === null ? (
          <Chip tone="neutral">Not on this computer</Chip>
        ) : card?.state === "allowed" ? (
          <Chip tone="neutral"><span aria-hidden="true" className="text-success">✓</span>On</Chip>
        ) : (
          <Button size="sm" variant="secondary" onClick={act} data-testid="desktop-exact-window-setup">
            {card?.primary?.action === "request" ? "Set up…" : "Open System Settings"}
          </Button>
        )
      }
    >
      {error && (
        <span className="text-xs text-danger" role="alert">
          {error}
        </span>
      )}
    </SettingRow>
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
      description="Needs Automation: macOS asks once per terminal whether AI Juggler may control it. Off, the terminal comes forward and you pick the tab."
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
      title="Open AI Juggler from anywhere"
      description={
        hotkey.binding
          ? "Press it in any app to bring AI Juggler up on Go to."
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
      {place.paused && <RowNote tone="note" testId="desktop-place-paused">Open it to start it and keep it alive again.</RowNote>}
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
          Reads the names of the folders beside a profile that ran{where ? <> (<PathText path={where} />)</> : null}, and nothing inside them. Off forgets the profiles found that way.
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
        footer="Start opens an app that isn't running, in its own profile. Keep alive starts it again whenever it stops (a crash, ⌘Q or Force Quit), behind the app you're in, at most 3 times in 10 minutes. Never while the screen is locked, never on another account; a stop in AI Juggler pauses it until you open it."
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
      footer="Read from the session's transcript on this computer when you open it, and never sent. Only its subagents' prompts and results are kept, in the local cache."
    >
      {on !== null && (
        <SwitchRow icon={IconMessage}
          title="Show a session's last messages"
          description="Its page shows the last few turns, with secrets taken out. Never in the rail, the menu bar or notifications. Claude app chats show their title only."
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
        footer="Go to it always brings the session's app forward. These go further, and only once you turn them on here."
      >
        <ExactWindowRow />
        <TerminalTabsRow />
        <HotkeyRow />
      </PaneSection>
      <LastMessages />
    </Pane>
  );
}
