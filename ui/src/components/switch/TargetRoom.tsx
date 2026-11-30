/**
 * The target's room in the switch dialog (the 0.2 walk, F1: an account
 * with 0% left read "Ready to switch … Nothing needs you"). Read from the
 * one runway (`runwayOf` on its account, as Home's Runway), never a second
 * reading: every step says how much room it has; out of room or low says
 * until when and what a switch there does, explained, and the last button
 * reads "Switch anyway".
 */
import type { JSX } from "react";
import { lowRoomWords, outOfRoomConsequence, outOfRoomWords, roomKind } from "../../lib/room";
import { creditsConsequence, usingCreditsWords } from "../../lib/credits";
import { NOT_SIGNED_IN, roomOfApp, type TargetRoom } from "../../lib/room-targets";
import { canStart } from "../../lib/new-session-choice";
import { GUIDE } from "../../lib/switch-words";
import { useSubscriptions } from "../../lib/subscriptions";
import { useProfiles, useRunways } from "../../pages/session/data";
import { Explain } from "./Explain";
import { Alert } from "../Alert";
import { IconGaugeLow } from "../icons";
import { Fact } from "../FactPanel";

/** The target account's room, once the preflight names it. AJ-E3210:
 * `appId`, the desktop App a session runs in: its own Account's room (a
 * terminal run is its folder's CLI App's). */
export function useTargetRoom(accountId: string | undefined, desktop = false, appId: string | null | undefined = null): TargetRoom | null {
  const accounts = useSubscriptions();
  const displays = useRunways();
  const folders = useProfiles();
  if (!accountId) return null;
  // 0.4.1 (the rc12 walk: "Room on f…@…: 78% left" for an App New session
  // calls not signed in): New session's rule, and no account's details.
  // Continuing in Desktop, the signed-in app profile's room is the one.
  if (!desktop && !canStart(folders, accountId)) return { left: null, kind: "blocked", words: NOT_SIGNED_IN, resets: null, resetsAtMs: null, credits: null, account: null };
  const room = roomOfApp(desktop ? appId : null, accountId, accounts, displays);
  return { ...room, kind: roomKind(room.left, true, room.credits !== null) };
}

/** A switch there walks into a limit: the last button says so. */
export function risky(room: TargetRoom | null): boolean {
  return room?.kind === "out" || room?.kind === "low";
}

/** The room, said as a fact ("Account F: 98% left this week · Week
 * resets Thu 08:00"): where it's fine, it's one row of the summary panel. */
function roomWords(room: TargetRoom, target: string): string {
  const who = room.account ?? target;
  if (room.kind === "credits" && room.credits) return `${who}: ${usingCreditsWords(room.credits)}. ${creditsConsequence(room.resetsAtMs)}`;
  return `${who}: ${room.left === null ? room.words : `${room.words}${room.resets ? ` · ${room.resets}` : ""}`}`;
}

/** The room as a fact row, where nothing about it needs the user. */
export function RoomFact({ room, target }: { room: TargetRoom | null; target: string }): JSX.Element | null {
  if (room === null || risky(room) || room.kind === "blocked") return null;
  return (
    <Fact icon={IconGaugeLow} label="Room" testId="switch-room">
      <span data-room={room.kind}>{roomWords(room, target)}</span>
    </Fact>
  );
}

/** What about the room needs a look, as an Alert (ALR-1): out of room or
 * low is needs-you, explained, since the work stops there at the limit;
 * not signed in, a fact. Nothing when the room is fine (`RoomFact`). */
export function RoomNote({ room, target }: { room: TargetRoom | null; target: string }): JSX.Element | null {
  if (room === null) return null;
  // D-62: the room is the Account's, so it's said by its name; a folder
  // no Account lists, by the target's own.
  if (room.kind === "blocked") {
    return (
      <Alert level="info" live={null} testId="switch-room" data-room="blocked">
        {target}: {NOT_SIGNED_IN}
      </Alert>
    );
  }
  if (!risky(room)) return null;
  const who = room.account ?? target;
  const out = room.kind === "out";
  return (
    <Alert
      level="needs-you"
      live={null}
      testId="switch-room"
      data-room={room.kind}
      title={out ? `${who}: ${outOfRoomWords(room.resetsAtMs)}` : lowRoomWords(who, room.left ?? 0)}
      below={
        <Explain
          guide={GUIDE.room}
          testId="switch-room-explain"
          tips={[
            "Each account has its own limits: a 5-hour window and a week. When one runs out, that account answers nothing more until it resets.",
            `Example: switching to ${target} while it's out of room starts the conversation there, but the first message stops at the limit and waits for the reset.`,
            "To keep working now, Cancel and pick the app marked Suggested: it has the most room.",
          ]}
        />
      }
    >
      {out ? outOfRoomConsequence(who, room.resetsAtMs) : `${room.resets ? `${room.resets}. ` : ""}You can still switch; it stops there if it reaches the limit.`}
    </Alert>
  );
}
