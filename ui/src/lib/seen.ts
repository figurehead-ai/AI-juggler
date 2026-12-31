/**
 * AJ-E2107 — the seen mark AI Juggler keeps: when the user last opened or
 * went to each session another app runs, so "Done, review it" clears once
 * they've looked. Kept in AI Juggler's own settings (one small record),
 * never in the app's files. The backend trims it to the newest marks,
 * never one that still holds a need back (`sessions::need::trim_marks`):
 * so the window adds each mark to what's stored, and lets none go itself.
 */
import { useEffect, useSyncExternalStore } from "react";
import { appSettingGet, appSettingSet } from "./ipc/settings";

const KEY = "conversation_seen";
/** The needs a look ends (`sessions::need`): a failure, room again,
 * finished work to review. */
const LOOK_ENDS: ReadonlySet<string> = new Set(["failed", "resume", "review"]);

let marks: Record<string, number> = {};
let loaded = false;
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of listeners) listener();
}

/** A stored record, checked: `{key: epoch ms}` only. */
export function parseSeen(raw: string | null): Record<string, number> {
  if (!raw) return {};
  try {
    const value = JSON.parse(raw) as unknown;
    if (typeof value !== "object" || value === null || Array.isArray(value)) return {};
    const out: Record<string, number> = {};
    for (const [key, at] of Object.entries(value as Record<string, unknown>)) {
      if (typeof at === "number" && Number.isFinite(at) && key.length < 400) out[key] = at;
    }
    return out;
  } catch {
    return {};
  }
}

function load(): void {
  if (loaded) return;
  loaded = true;
  void appSettingGet(KEY).then(
    (raw) => {
      marks = { ...parseSeen(raw), ...marks };
      emit();
    },
    () => undefined,
  );
}

/** The marks: `c:<account>/<conversation>` → when it was last looked at. */
export function useSeen(): Record<string, number> {
  load();
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => marks,
    () => marks,
  );
}

/** The user opened or went to it now. */
export function markSeen(accountId: string, conversationId: string, at = Date.now()): void {
  markKey(`c:${accountId}/${conversationId}`, at);
}

/** The user opened one of AI Juggler's sessions now: what ends its
 * "Room again" or "Stopped with an error" in Needs you (`sessions::need`). */
export function markSessionSeen(sessionId: string, at = Date.now()): void {
  markKey(`s:${sessionId}`, at);
}

/** The marks' writes, one after another, so none is lost to another. */
let writing: Promise<void> = Promise.resolve();

function markKey(mark: string, at: number): void {
  load();
  marks = { ...marks, [mark]: at };
  emit();
  // Added to what's stored now: a mark the backend let go stays gone.
  writing = writing
    .then(async () => {
      const stored = parseSeen(await appSettingGet(KEY));
      await appSettingSet(KEY, JSON.stringify({ ...stored, [mark]: Math.max(at, stored[mark] ?? 0) }));
    })
    .catch(() => undefined);
}

/** The window is in front: shown, and focused. */
function inFront(): boolean {
  return document.visibilityState === "visible" && document.hasFocus();
}

/** A session's page open in front is looking at it. When the session's
 * need turns into one a look ends (it fails, gets room again, finishes
 * work) while its page is open in front, or the window comes to front on
 * that page, it is marked seen then, as opening it does. `key`: the
 * page's session (`s:<id>`, `c:<account>/<id>`); null when none is open.
 * `since`: when its need began (its last activity, its reset, its
 * failure), so a second finish between two reads is looked at too. */
export function useLookingAt(key: string | null, need: string | null | undefined, since: number | null | undefined): void {
  const ends = key !== null && need != null && LOOK_ENDS.has(need);
  useEffect(() => {
    if (!ends || key === null) return undefined;
    // Never before the need began: a look in front is a look since it.
    const look = (): void => {
      if (inFront()) markKey(key, Math.max(Date.now(), since ?? 0));
    };
    look();
    window.addEventListener("focus", look);
    document.addEventListener("visibilitychange", look);
    return () => {
      window.removeEventListener("focus", look);
      document.removeEventListener("visibilitychange", look);
    };
  }, [key, ends, since]);
}

/** Tests: start empty. */
export function resetSeen(): void {
  marks = {};
  loaded = false;
  writing = Promise.resolve();
  emit();
}
