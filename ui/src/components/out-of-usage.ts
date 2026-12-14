/**
 * 0.5.10 (the maintainer: an App out of usage is seen at a glance in the
 * left navigation) — while an App's Account is out of usage, its rail
 * row's words (its name and app word, not its icon) and its session
 * rows' words take red's quiet step for words, `--color-out-of-usage`
 * (names, titles) and `--color-out-of-usage-muted` (the words beside
 * them): muted, never the danger word. What it reads is the one Out mark
 * every App wears (`roomMarkOfApp`, the Account's readings, adapter
 * neutral): Desktop and CLI Apps of every provider alike, however their
 * sessions were started. The words stay ("Paused: out of usage, resets
 * …", the Out mark's title in the row's name), so colour is never the
 * only cue (PAT-COLOR-5). Selected and hovered rows keep their fill and
 * weight; the tint is AA on both (styles.css, out-of-usage-contrast.test).
 *
 * Usability reasoning (PAT-USE):
 * 1. Who: someone with several Apps and Accounts open beside their work,
 *    glancing at the rail; red reads as "out" everywhere here (PAT-COLOR).
 * 2. A newcomer sees reddish words on one App and its sessions; the Out
 *    mark beside the App's name and the rows' "Paused: out of usage"
 *    say why, with no new term.
 * 3. Value: which Apps can't take work now, without reading or hovering
 *    each Out mark; nowhere else in the rail says it for the sessions.
 * 4. With room, unmeasured, or low: no tint (low is amber's job, its own
 *    mark); nothing appears or disappears, only the words' colour.
 * 5. System prompts: none.
 * 6. Surprise: a red that read as an error; so it is a muted tint, not
 *    the danger word, and the selected row keeps its fill and weight.
 */
import { useCallback } from "react";
import { READINGS_EVERY_MS, useQuotaDisplays } from "../lib/kept-reads";
import { useSubscriptions } from "../lib/subscriptions";
import { roomMarkOfApp } from "../lib/room-mark";
import type { Line } from "../lib/rail-lines";
import type { RailGroup } from "../lib/rail-places";
import type { KnownPlaceInfo } from "../types/generated/KnownPlaceInfo";

/** A name or title of an App out of usage. */
export const OUT_NAME = "text-out-of-usage";
/** The words beside it (the app word, the state word). */
export const OUT_WORDS = "text-out-of-usage-muted";

/** Whether a row's Out mark says its Account is out of usage (low isn't). */
export function isOut(mark: { kind: string } | null | undefined): boolean {
  return mark?.kind === "out";
}

/** A row's two word colours: its name's and the words beside it, tinted
 * when `out`, else its own (`name`, `words`). */
export function wordTones(out: boolean, name: string, words = "text-muted"): { name: string; words: string } {
  return out ? { name: OUT_NAME, words: OUT_WORDS } : { name, words };
}

/** The room an Open now header marks: its Account's folder (none in the
 * Pool lens), and by App a desktop App's own (AJ-E3210). */
export function groupRoom(lens: string, group: RailGroup, known: KnownPlaceInfo | null): { roomOf: string | null | undefined; roomApp: string | null } {
  return { roomOf: lens === "pool" ? null : (group.accountId ?? group.items[0]?.accountId), roomApp: lens === "place" ? (known?.id ?? null) : null };
}

/** Whether the App `appId` (or folder `folder`) is out of usage now, from
 * the shared reads every Out mark uses. */
export function useOutOfUsage(): (appId: string | null | undefined, folder: string | null | undefined) => boolean {
  const { displays } = useQuotaDisplays();
  const accounts = useSubscriptions(0, true, READINGS_EVERY_MS);
  return useCallback((appId, folder) => roomMarkOfApp(appId, folder, accounts, displays, [])?.kind === "out", [accounts, displays]);
}

/** The keys of the Apps in `lines` that are out of usage: Open now's
 * headers (by `room`, as each header reads its mark) and Inactive apps
 * (as their rows read theirs). Their rows and past ones take the tint. */
export function useOutApps(lines: readonly Line[], room: (group: RailGroup) => ReturnType<typeof groupRoom>): ReadonlySet<string> {
  const out = useOutOfUsage();
  const keys = new Set<string>();
  for (const line of lines) {
    if (line.kind === "header" && out(room(line.group).roomApp, room(line.group).roomOf)) keys.add(line.group.key);
    if (line.kind === "idle" && out(line.app.kind === "desktop" ? line.app.placeId : null, line.app.folder)) keys.add(line.app.key);
  }
  return keys;
}
