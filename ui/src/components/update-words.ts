/**
 * Settings › About & updates' words (moved out of UpdatesCard.tsx for its
 * size budget, AJ-E3619 rank 22): the channels and what each means, the
 * editions' notes, a failure's headline, and the notes' split.
 */
import type { ControlIcon } from "./controls";
import { IconShield } from "./icons";
import { IconFlask } from "./icons-settings";
import type { UpdateChannel } from "../lib/ipc/updates";

/** D-20: the channels AI Juggler chooses between; each says what it
 * means for you. Nightly builds are their own app, AI Juggler Nightly
 * (D-23), so they are never offered here. The backend's `channels`
 * decides which of these this edition shows. */
export const CHANNELS: { id: UpdateChannel; title: string; consequence: string; icon: ControlIcon }[] = [
  // AJ-E3619 rank 22 (D-126 batch 4): "Recommended" is the card's tag.
  { id: "stable", title: "Stable", consequence: "The steadiest releases, for everyday work.", icon: IconShield },
  {
    id: "beta",
    title: "Beta",
    icon: IconFlask,
    consequence: "Newer features a little earlier, a little less settled than Stable.",
  },
];

/** D-23: what the Nightly and Dev editions are, in a sentence. */
export const EDITION_NOTE: Record<string, string> = {
  nightly:
    "AI Juggler Nightly is built from the newest code every night and updates from the nightly channel. " +
    "It has its own data, separate from AI Juggler, so keep everyday work there.",
  dev:
    "AI Juggler Dev is built from source on this computer: it doesn't update itself and never checks. " +
    "It has its own data, separate from AI Juggler.",
};

/** A failure's headline, by kind (the sentence under it says why). */
export const FAILED_TITLE: Record<string, string> = {
  network: "The download didn't finish",
  feed: "Couldn't read the update",
  signature: "Not installed: the download failed its safety check",
  wrong_version: "Not installed: the download failed its safety check",
  install: "Couldn't install",
  not_restored: "The update didn't finish",
  disk: "Couldn't make the backup",
};

/** AJ-E3619 rank 22 (D-126 batch 4): the notes' first paragraph (the
 * release's one-line summary, said in view) and the rest (behind the
 * fold). */
export function splitNotes(notes: string): { summary: string | null; rest: string } {
  const trimmed = notes.trim();
  const first = trimmed.split(/\n\s*\n/)[0] ?? "";
  if (first === "" || /^\s*(#|[-*] )/.test(first)) return { summary: null, rest: trimmed };
  return { summary: first.replace(/\s+/g, " "), rest: trimmed.slice(first.length).trim() };
}
