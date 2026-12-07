/**
 * AJ-E1537, AJ-E2106 — the actions of sessions: one AI Juggler runs, an
 * ended one (History), and one another app started (a conversation).
 * Groups and ranks follow the approved menu: getting there (Go to it,
 * Open its page, Show its project), working on it, stopping last.
 */
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ActionHost } from "./action-host";
import type { ActionSpec } from "./action-types";
import { continueWhy, resumeRefusalWords } from "./resume-refusal";
import { processRunning } from "./session-process";
import { cantSwitchYet } from "./switch-not-yet";

/** A session whose process still runs (one that ended at its limit has
 * nothing to stop: the terminal's own rule, lib/session-process). */
export const isLive = (row: InstanceInfo): boolean => processRunning(row);

export const has = (fn: unknown): boolean => typeof fn === "function";
const notSnoozed = (row: InstanceInfo, h: ActionHost) => has(h.snoozeSession) && !h.isSnoozed?.(row);

export const HISTORY: ActionSpec<"history">[] = [
  { id: "open", label: "Open its page", icon: "page", group: "go", rank: 10, shortcut: "row-open", applies: (_, h) => has(h.openHistory), run: (row, h) => h.openHistory!(row) },
  {
    id: "continue",
    label: "Switch account…",
    icon: "carry-over",
    group: "work",
    rank: 10,
    applies: (_, h) => has(h.continueHistory),
    blocked: (row) => (row.conversation_id ? null : "It has no conversation to carry over"),
    run: (row, h) => h.continueHistory!(row),
  },
  { id: "replay", label: "Replay", icon: "replay", group: "work", rank: 20, applies: (_, h) => has(h.replay), run: (row, h) => h.replay!(row) },
  {
    id: "archive",
    label: (row, h) => (h.isArchived?.(row) ? "Unarchive" : "Archive"),
    icon: "archive",
    group: "work",
    rank: 30,
    applies: (_, h) => has(h.archive) && has(h.unarchive),
    run: (row, h) => (h.isArchived?.(row) ? h.unarchive!(row) : h.archive!(row)),
  },
  { id: "delete", label: "Delete…", icon: "delete", group: "stop", rank: 10, applies: (_, h) => has(h.deleteHistory), run: (row, h) => h.deleteHistory!(row) },
];

const HISTORY_SPECS = HISTORY as unknown as ActionSpec<"session">[];

export const SESSION: ActionSpec<"session">[] = [
  // Getting there. D-37: the app's own window, or its terminal here.
  // D-178: an ended session keeps it in place, greyed with why.
  {
    id: "focus",
    label: "Go to it",
    icon: "go-to",
    group: "go",
    rank: 10,
    shortcut: "row-go-to",
    applies: (_, h) => has(h.focusSession),
    blocked: (row) => (isLive(row) ? null : "It has ended, so it isn't open anywhere"),
    run: (row, h) => h.focusSession!(row),
  },
  { id: "open", label: "Open its page", icon: "page", group: "go", rank: 20, shortcut: "row-open", applies: (_, h) => has(h.openSession), run: (row, h) => h.openSession!(row) },
  {
    id: "reveal-project",
    label: "Show its project",
    icon: "project",
    group: "go",
    rank: 30,
    applies: (_, h) => has(h.revealSessionProject),
    blocked: (row) => (row.project_id !== null ? null : "It isn't in a project"),
    run: (row, h) => h.revealSessionProject!(row),
  },
  // Working on it. D-05's switch, named "Switch account…" (D-62).
  {
    id: "continue",
    label: "Switch account…",
    icon: "carry-over",
    group: "work",
    rank: 10,
    shortcut: "handover",
    applies: (_, h) => has(h.continueSession),
    blocked: cantSwitchYet,
    run: (row, h) => h.continueSession!(row),
  },
  { id: "rename", label: "Rename…", icon: "rename", group: "work", rank: 30, applies: (_, h) => has(h.renameSession), run: (row, h) => h.renameSession!(row) },
  // AJ-E3816 (ADR-0036 §2.6): the Watches form with this session picked.
  {
    id: "watch",
    label: "Watch…",
    icon: "watch",
    group: "work",
    rank: 32,
    applies: (_, h) => has(h.watchSession),
    blocked: (row) => (isLive(row) ? null : "It has ended, so there's nothing left to watch"),
    run: (row, h) => h.watchSession!(row),
  },
  // AJ-E1702: its pool (the pool sheet; with no pool of yours yet, it makes one).
  { id: "pool", label: "Move to pool…", icon: "pool", group: "work", rank: 35, applies: (_, h) => has(h.moveSessionToPool), run: (row, h) => h.moveSessionToPool!(row) },
  // Shows instead of the snoozes, where they would be.
  {
    id: "unsnooze",
    label: "Unsnooze / unmute",
    icon: "wake",
    group: "work",
    rank: 39,
    applies: (row, h) => has(h.unsnoozeSession) && h.isSnoozed?.(row) === true,
    run: (row, h) => h.unsnoozeSession!(row),
  },
  { id: "snooze-60", label: "Snooze for an hour", icon: "snooze", group: "work", rank: 40, applies: notSnoozed, run: (row, h) => h.snoozeSession!(row, 60 * 60_000) },
  {
    id: "snooze-15",
    label: "For 15 minutes",
    icon: "snooze",
    group: "work",
    rank: 41,
    submenu: "snooze",
    applies: notSnoozed,
    run: (row, h) => h.snoozeSession!(row, 15 * 60_000),
  },
  {
    id: "snooze-reset",
    label: "Until the limit resets",
    icon: "snooze",
    group: "work",
    rank: 42,
    submenu: "snooze",
    applies: notSnoozed,
    blocked: (row) => (row.quota?.resets_at_ms != null ? null : "No known reset time for this quota window"),
    run: (row, h) => h.snoozeSession!(row, null),
  },
  {
    id: "mute",
    label: "Mute this session",
    icon: "mute",
    group: "work",
    rank: 43,
    submenu: "snooze",
    applies: (row, h) => has(h.muteSession) && !h.isSnoozed?.(row),
    run: (row, h) => h.muteSession!(row),
  },
  {
    id: "copy-resume",
    label: "Copy the resume command",
    icon: "copy",
    group: "work",
    rank: 50,
    applies: (_, h) => has(h.copyResumeCommand),
    // rc21: no command its tool won't open (the backend's one check).
    blocked: (row) => (row.conversation_id ? resumeRefusalWords(row.resume_refusal) : "It has no conversation to resume yet"),
    run: (row, h) => h.copyResumeCommand!(row),
  },
  {
    id: "pin",
    label: (row) => (row.pinned ? "Unpin" : "Pin to top"),
    icon: "pin",
    group: "work",
    rank: 60,
    applies: (_, h) => has(h.pinSession),
    run: (row, h) => h.pinSession!(row),
  },
  // AJ-E2908: an ended session's page has History's Replay and Archive
  // (the same specs, never a copy), and its conversation's id.
  // AJ-E2910 R4: a live session keeps Archive in its menu, greyed with
  // why, so the e key doing nothing on it is explained where the user looks.
  ...(["replay", "archive"] as const).map((id): ActionSpec<"session"> => {
    const spec = HISTORY_SPECS.find((entry) => entry.id === id)!;
    if (id === "archive") {
      return { ...spec, rank: 80, blocked: (row) => (isLive(row) ? "It's still running: stop it first, then archive it" : null) };
    }
    // D-178: a running one keeps Replay in place, greyed with why.
    return { ...spec, rank: 70, blocked: (row) => (isLive(row) ? "It's still running: Replay plays a session back once it has ended" : null) };
  }),
  {
    id: "copy-id",
    label: "Copy the conversation's id",
    icon: "copy",
    group: "work",
    rank: 55,
    applies: (_, h) => has(h.copyConversationId),
    blocked: (row) => (row.conversation_id ? null : "It has no conversation yet"),
    run: (row, h) => h.copyConversationId!(row),
  },
  // Stopping. D-08: only a live session can be stopped; D-178: an ended
  // one keeps Stop in place, greyed with why.
  {
    id: "stop",
    label: "Stop this session",
    icon: "stop",
    group: "stop",
    rank: 10,
    shortcut: "stop",
    applies: (_, h) => has(h.stopSession),
    blocked: (row) => (isLive(row) ? null : "It has already ended"),
    run: (row, h) => h.stopSession!(row),
  },
];



// D-08: a conversation-index session is read-only; it can be carried in
// ("Continue as CLI"), never stopped or tidied from here.
export const CONVERSATION: ActionSpec<"conversation">[] = [
  // AJ-E2102: getting there first, while it's open somewhere.
  {
    id: "go-to",
    label: "Go to it",
    icon: "go-to",
    group: "go",
    rank: 10,
    shortcut: "row-go-to",
    applies: (_, h) => has(h.goToConversation),
    blocked: (c) => (c.live ? null : "It isn't open in its app now"),
    run: (c, h) => h.goToConversation!(c),
  },
  { id: "open", label: "Open its page", icon: "page", group: "go", rank: 20, shortcut: "row-open", applies: (_, h) => has(h.openConversation), run: (c, h) => h.openConversation!(c) },
  {
    id: "reveal-project",
    label: "Show its project",
    icon: "project",
    group: "go",
    rank: 30,
    applies: (_, h) => has(h.openProjectById),
    blocked: (c) => (c.project_id !== null ? null : "It isn't in a project"),
    run: (c, h) => h.openProjectById!(c.project_id!),
  },
  // F8 (the 0.2 walk): the switch, as on AI Juggler's own sessions (D-05's
  // name), with ⌘⇧H; it continues as a new session here, the original
  // left open in its app.
  {
    id: "continue-elsewhere",
    label: "Switch account…",
    icon: "carry-over",
    group: "work",
    rank: 10,
    shortcut: "handover",
    applies: (_, h) => has(h.continueConversationElsewhere),
    run: (c, h) => h.continueConversationElsewhere!(c),
  },
  {
    id: "continue",
    label: "Continue as CLI",
    icon: "carry-in",
    group: "work",
    rank: 15,
    applies: (_, h) => has(h.continueConversation),
    blocked: (c) => continueWhy(c),
    run: (c, h) => h.continueConversation!(c),
  },
  {
    id: "copy-resume",
    label: "Copy the resume command",
    icon: "copy",
    group: "work",
    rank: 50,
    applies: (_, h) => has(h.copyConversationResume),
    blocked: (c) => resumeRefusalWords(c.resume_refusal),
    run: (c, h) => h.copyConversationResume!(c),
  },
  // 0.4.1 (main's ruling): archived in AI Juggler only, as its own ended
  // sessions are; the app still lists it (its records are never written).
  {
    id: "archive",
    label: (c) => (c.archived_here ? "Unarchive" : "Archive"),
    icon: "archive",
    group: "work",
    rank: 55,
    applies: (_, h) => has(h.archiveConversation),
    blocked: (c) => (c.live && !c.archived_here ? "It's open in its app: archive it once it has ended" : null),
    run: (c, h) => h.archiveConversation!(c, !c.archived_here),
  },
  // AJ-E1502, D-47: pinned in AI Juggler's rail, as its own sessions are
  // (AI Juggler's record; the app's files are never written).
  {
    id: "pin",
    label: (c, h) => (h.isConversationPinned?.(c) ? "Unpin" : "Pin to top"),
    icon: "pin",
    group: "work",
    rank: 60,
    applies: (_, h) => has(h.pinConversation),
    run: (c, h) => h.pinConversation!(c),
  },
];
