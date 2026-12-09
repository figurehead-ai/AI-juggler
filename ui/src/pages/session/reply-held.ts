/**
 * AJ-E3404 — why AI Juggler can't send to a session (its reply caps have
 * no route), in words, from what the session is and what its App's
 * adapter declares (`reach.track_only`'s `reply` line, data from the
 * adapter's `desktop_apps.json`): never a branch per app.
 *
 * - `desktop`: a desktop app holds it (it runs there, it was started
 *   there, or the backend names that App as its owner). An ended one is
 *   still the app's: the app can open it again.
 * - `terminal`: it runs in a terminal that doesn't take a reply from here.
 * - `ended`: it ended, and nothing here can go on with it (with a session
 *   id, its tool keeps nothing to resume; without, nothing here reaches it).
 */
import type { KnownPlaceInfo } from "../../types/generated/KnownPlaceInfo";
import { heldByDesktopApp, picksInSidebar, type SessionModel } from "./model";

type HeldKind = "desktop" | "terminal" | "ended";

interface Held {
  kind: HeldKind;
  /** One line on why, the app's own when its data has one. */
  why: string;
  /** "What does this mean?": the consequence, an example, the way on. */
  tips: string[];
}

/** The guide's section on it (`docs/guide/sessions-and-the-terminal.md`). */
export const HELD_GUIDE = "sessions-and-the-terminal#when-ai-juggler-cant-send-to-it";

/** What `heldOf` reads of a session. */
type HeldFacts = Pick<SessionModel, "desktop" | "startedIn" | "owner" | "places" | "tool" | "live" | "sessionId">;

/** Why `model` can't be answered here, with `app` the name of the App it
 * is in ("Claude app") and `record` its App's record when known. */
export function heldOf(model: HeldFacts, app: string, record: Pick<KnownPlaceInfo, "reach"> | undefined): Held {
  const continueTip = "Continue here… opens Switch account… with the CLI Apps first: picking one copies the conversation there, where AI Juggler can send your messages. The original stays as it is.";
  if (heldByDesktopApp(model)) {
    const said = record?.reach?.track_only.find((part) => part.part === "reply")?.why;
    // J32: Go to it's hint, said here once (it was a line of its own above).
    const sidebar = picksInSidebar(model.places[0], model.tool) ? " If another session is showing there, pick this one in its sidebar." : "";
    return {
      kind: "desktop",
      why: said ?? `AI Juggler can't send to ${app} yet, so answer it there.`,
      tips: [
        `${app} takes replies only in its own window. AI Juggler never clicks or types in another app for you, so nothing reaches it from here.`,
        `For example: Go to it copies what you typed and brings ${app} forward on this session, and you paste with ⌘V.${sidebar}`,
        continueTip,
      ],
    };
  }
  if (model.live) {
    return {
      kind: "terminal",
      why: "Its terminal doesn't take a reply from here, so answer it there.",
      tips: [
        "AI Juggler types only into a terminal shown in its own window, and only while the tool waits at its prompt, so a key never answers something you didn't read.",
        "For example: Go to it brings its terminal forward on this session, with what you typed copied.",
        continueTip,
      ],
    };
  }
  return {
    kind: "ended",
    // With a session id: its tool keeps nothing to resume (else its route
    // would be Continue here). Without: nothing here can reach it.
    why: model.sessionId ? "It ended, and its tool can't go on with it from here." : "It ended, so nothing here can send to it.",
    tips: [
      model.sessionId
        ? "Its tool has no way to pick this conversation up again from AI Juggler, so a message here would go nowhere."
        : "AI Juggler sends only to a running session that takes a reply from here. This one has stopped.",
      "For example: Continue here… on a Claude Code session that ended in your own terminal picks it up in a CLI App, with its conversation.",
      continueTip,
    ],
  };
}
