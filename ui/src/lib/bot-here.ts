/**
 * 0.5.6 (docs/design/bot-north-star.md §2): where the user is, sent with
 * every question Bot is asked. A screen says what it is, its filter and
 * the records it shows (at most 50, as typed refs); Bot reads it first
 * and says things as that screen shows them. It never limits what Bot
 * reads: the screen is context, not a scope.
 */
import { useEffect } from "react";
import type { BotHere } from "../types/generated/BotHere";
import type { BotRef } from "../types/generated/BotRef";
import type { RefKind } from "../types/generated/RefKind";

/** The most records a screen sends (the backend drops the rest too). */
export const HERE_MAX = 50;

let current: BotHere | null = null;
/** The header screen open now (the shell's), said by name when the
 * screen itself sets no place of its own. */
let screenName: string | null = null;

/** The screen shown now, as Bot is told it: its own place, else the
 * header screen's name (none: Home or a page that set none). */
export function botHere(): BotHere | null {
  if (current !== null) return current;
  return screenName === null ? null : { screen: screenName, filter: null, about: null, visible: [] };
}

/** Sets the screen shown now (tests, and the hook below). */
export function setBotHere(here: BotHere | null): void {
  current = here === null ? null : { ...here, visible: here.visible?.slice(0, HERE_MAX) };
}

/** One record a screen shows, as a typed ref. */
export function hereRef(kind: RefKind, id: string, name: string): BotRef {
  return { kind, id, name, at: 0 };
}

/** A place read back from its key (the hook's dependency). */
function isHere(value: unknown): value is BotHere {
  return typeof value === "object" && value !== null && "screen" in value && "visible" in value;
}

/** A screen's place while it is shown; cleared when it goes, unless
 * another screen has set its own since. */
export function useBotHere(here: BotHere | null): void {
  const key = here === null ? "" : JSON.stringify(here);
  useEffect(() => {
    const read: unknown = key === "" ? null : JSON.parse(key);
    setBotHere(isHere(read) ? read : null);
    const mine = current;
    return () => {
      if (current === mine) setBotHere(null);
    };
  }, [key]);
}

/** The shell's: the header screen open now, by its label (none: no
 * header screen is open). A screen's own place, when it sets one, wins. */
export function useBotScreen(name: string | null): void {
  useEffect(() => {
    screenName = name;
    return () => {
      if (screenName === name) screenName = null;
    };
  }, [name]);
}
