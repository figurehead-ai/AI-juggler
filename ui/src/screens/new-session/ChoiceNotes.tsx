/**
 * AJ-E3207 — New session's notes under the stated choice: why it's the
 * App (`reasonOf`); only what's true now and changes the decision (out of
 * room or low, with the App that has room offered, never taken; not
 * signed in; a tight verdict; this Mac short of memory); and F-rc3f-1's,
 * what a folder change did to the App (`Told`).
 */
import type { JSX, ReactNode } from "react";
import { Button } from "../../components/primitives";
import { Alert } from "../../components/Alert";
import { IconInfo } from "../../components/icons-actions";
import { MachineAdviceLine } from "../../components/MachineAdvice";
import { SuggestedMark } from "../../components/SwitchTargetRows";
import { lowRoomWords, outOfRoomWords } from "../../lib/room";
import { creditsConsequence } from "../../lib/credits";
import { roomMarkOf } from "../../lib/room-mark";
import { appWhyWords, folderOwnWords, passedOverWords, skippedWords, type AppChoice } from "../../lib/new-session-choice";
import type { LaunchRecipeInfo } from "../../types/generated/LaunchRecipeInfo";
import type { NewSessionData } from "./useNewSessionData";

export const LINK = "rounded font-medium text-accent-hi underline-offset-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** D-96 E: room picked over the App it would have opened on, as its
 * Account stands now ("Work is almost out (5% left)"); `null` once that
 * one has room again (the why is then the most room's). */
export function reasonOf(app: AppChoice, data: NewSessionData, now: number, after: string | null | undefined): string | null {
  // The rc27 walk: the App history pointed to can't start; this one can.
  if (app.passedOver) return passedOverWords(data.appNameOf(app.passedOver));
  const skipped = app.skipped;
  if (!skipped) return appWhyWords(app.why, after);
  return roomGoneWords(skipped, data, now) ?? appWhyWords(app.why, after);
}

/** An App's Account out of room or almost, as it stands now ("Work is out
 * of room until 8:12 PM", "Work is almost out (5% left)"); `null` once it
 * has room. */
function roomGoneWords(recipe: LaunchRecipeInfo, data: NewSessionData, now: number): string | null {
  const id = recipe.account_id;
  // An estimate says "about", as its Low/Out mark does.
  const about = roomMarkOf(data.displayOf(id), data.sessionsOf(id), now)?.about ?? false;
  return skippedWords(data.accountNameOf(id) ?? data.appNameOf(recipe), data.roomOf(id), now, about);
}

/** "App changed to … (was …): why. Undo": a change of App the person
 * didn't make here directly, or one that took a warning away. */
function ChangedAlert({ appName, was, why, onUndo, testId, undoTestId }: { appName: string; was: string; why: string | null; onUndo: () => void; testId: string; undoTestId: string }): JSX.Element {
  return (
    <Alert level="info" live={null} className="my-1" title={`App changed to ${appName}`} testId={testId}>
      {/* An App's name stays whole on its line ("Work / Max" read as two). */}
      (was <span className="whitespace-nowrap">{was}</span>){why ? `: ${why}` : ""}.{" "}
      <button type="button" onClick={onUndo} aria-label={`Undo: back to ${was}`} className={LINK} data-testid={undoTestId}>
        Undo
      </button>
    </Alert>
  );
}

/** F-rc3f-1: what a folder change did to the App, on the card under it,
 * in the one Alert's `info` level (a fact, its action at its end): a
 * suggestion that moved ("App changed to Claude Code CLI · Lab (was
 * Claude Code CLI · aij-test): the only account used here. Undo"), or the
 * person's pick kept where the folder's own is another ("Kept …, as you
 * chose. Claude Code CLI · Lab is the only account used in team. Use
 * …"). The region is always there and polite: once the person acts, the
 * App and its Account are said when they change, and these as they come. */
export function Told({
  app,
  change,
  ask,
  acted,
  place,
  data,
  now,
  after,
  onApp,
}: {
  app: AppChoice | null;
  change: LaunchRecipeInfo | null;
  ask: AppChoice | null;
  acted: boolean;
  /** The folder's name, as said. */
  place: string | null;
  data: NewSessionData;
  now: number;
  after: string | null | undefined;
  onApp: (folderId: string) => void;
}): JSX.Element {
  const appName = app ? data.appNameOf(app.recipe) : null;
  const account = app && app.kind !== "blocked" ? data.accountNameOf(app.recipe.account_id) : null;
  const why = app && change ? reasonOf(app, data, now, after) : null;
  const own = ask && place && appName ? folderOwnWords(ask.why, place, data.appNameOf(ask.recipe)) : null;
  return (
    // Never hidden while empty: a region the page shows only once it has
    // words isn't heard when they come.
    <output aria-live="polite" data-testid="new-session-told" className="flex flex-col">
      {acted && appName && (
        <span className="sr-only" data-testid="new-session-heard">
          {account ? `Starts on ${appName}, account ${account}.` : `Starts on ${appName}.`}
        </span>
      )}
      {appName && change && <ChangedAlert appName={appName} was={data.appNameOf(change)} why={why} onUndo={() => onApp(change.account_id)} testId="launch-app-changed" undoTestId="launch-app-undo" />}
      {appName && ask && own && (
        <Alert level="info" live={null} className="my-1" title={`Kept ${appName}, as you chose.`} testId="launch-app-kept">
          {own}.{" "}
          <button type="button" onClick={() => onApp(ask.recipe.account_id)} className={LINK} data-testid="launch-use-folder-own">
            Use {data.appNameOf(ask.recipe)}
          </button>
        </Alert>
      )}
    </output>
  );
}

export function Notes({
  app,
  appName,
  left = null,
  offerSuggested = false,
  data,
  now,
  onApp,
  onSignIn,
  sessionName,
}: {
  app: AppChoice;
  appName: string;
  /** AJ-E2312 item 5: the App the person moved off while it warned
   * (`useAppPick`): in the warning's place, what changed and why, with
   * Undo, so the space it held still says something and nothing under it
   * moves up. */
  left?: AppChoice | null;
  /** SK-6: the App offered is the one New session suggests (the shown one
   * can't run now). */
  offerSuggested?: boolean;
  data: NewSessionData;
  now: number;
  onApp: (folderId: string) => void;
  onSignIn: (folderId: string, appName: string) => void;
  sessionName: (id: string) => string | null;
}): JSX.Element | null {
  const id = app.recipe.account_id;
  const room = data.roomOf(id);
  const verdict = app.kind === "room" || app.kind === "unknown" ? data.verdictOf(id) : undefined;
  const advice = data.adviceOf(app.recipe.id);
  const offer = app.roomier ? (
    <>
      <OfferButton other={data.appNameOf(app.roomier)} left={data.roomOf(app.roomier.account_id).left} onUse={() => onApp(app.roomier!.account_id)} />
      {offerSuggested && <SuggestedMark className="ml-1.5 align-baseline" />}
    </>
  ) : null;
  const lines: JSX.Element[] = [];
  if (left) {
    const was = data.appNameOf(left.recipe);
    const why = left.kind === "blocked" ? passedOverWords(was) : roomGoneWords(left.recipe, data, now);
    lines.push(<ChangedAlert key="left" appName={appName} was={was} why={why} onUndo={() => onApp(left.recipe.account_id)} testId="launch-app-left" undoTestId="launch-app-left-undo" />);
  }
  if (app.kind === "out")
    lines.push(
      <Note key="out" testId="launch-out-of-room" tone="warning">
        {data.accountNameOf(id) ?? "Its account"} is {lowerFirst(outOfRoomWords(room.resetsAtMs, now))}: a session there would stop at its limit at once. {offer}
      </Note>,
    );
  if (app.kind === "low" && room.left !== null)
    lines.push(
      <Note key="low" testId="launch-low" tone="note">
        {lowRoomWords(appName, room.left)} {offer}
      </Note>,
    );
  if (app.kind === "blocked")
    lines.push(
      <Note key="signin" testId="launch-signed-out" tone="warning">
        {appName} isn&apos;t signed in.{" "}
        <Button size="sm" variant="secondary" className="ml-1" onClick={() => onSignIn(id, appName)} data-testid="sign-in-first">
          Sign in first
        </Button>{" "}
        {offer}
      </Note>,
    );
  if (app.kind === "credits")
    lines.push(
      <Note key="credits" testId="launch-credits">
        {creditsConsequence(room.resetsAtMs, now)}
      </Note>,
    );
  if (verdict === "tight") lines.push(<Note key="tight" testId="launch-verdict">Tight — this session may use most of the room left</Note>);
  if (verdict === "no") lines.push(<Note key="no" testId="launch-verdict">Probably not enough room left — you can still start</Note>);
  if (advice && advice.verdict !== "ok")
    lines.push(
      <div key="mac" className="mt-2">
        <MachineAdviceLine advice={advice} nameOf={sessionName} />
      </div>,
    );
  return lines.length > 0 ? <div className="mt-2 pt-1">{lines}</div> : null;
}

/** A line under the choice. `warning` (L2: the launch would stop, out of
 * room or not signed in): the amber ▲ beside ink words. `note` (L1: low
 * room nothing depends on yet, AJ-E3614): the quiet info glyph beside
 * ink-2 words. `plain`: ink-2 words. */
function Note({ children, testId, tone = "plain" }: { children: ReactNode; testId: string; tone?: "plain" | "note" | "warning" }): JSX.Element {
  return (
    <p className={"mt-1.5 text-xs " + (tone === "warning" ? "text-ink" : "text-ink-2")} data-testid={testId} data-tone={tone === "plain" ? undefined : tone} data-level={tone === "note" ? 1 : tone === "warning" ? 2 : undefined}>
      {tone === "warning" && (
        <span aria-hidden="true" className="mr-1.5 text-warning">
          ▲
        </span>
      )}
      {tone === "note" && <IconInfo aria-hidden="true" width={12} height={12} className="mr-1.5 inline align-[-1px] text-muted" />}
      {children}
    </p>
  );
}

function lowerFirst(words: string): string {
  return words.charAt(0).toLowerCase() + words.slice(1);
}

/** "Use Claude Code · Personal (80% left)": the App with room, offered;
 * "(its room isn't measured)" when that's all that's known. */
function OfferButton({ other, left, onUse }: { other: string; left: number | null; onUse: () => void }): JSX.Element {
  return (
    <button type="button" onClick={onUse} className={LINK} data-testid="launch-use-roomier">
      Use {other}
      {left !== null ? ` (${left}% left)` : " (its room isn't measured)"}
    </button>
  );
}
