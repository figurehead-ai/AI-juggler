/**
 * The switch dialog's words that are the UI's own (the backend says
 * what moves and whether keys matter): what a detected secret is, the
 * stages while the switch runs, and the badge. Never a detector id
 * ("sk-key"), never "pack" or "redaction" (D-25, the maintainer's walk
 * of 0.1.8's switch, 2026-10-27).
 */

/** A detected secret's kind, as people say it. */
const SECRET_KINDS: Record<string, string> = {
  "sk-key": "an API key",
  bearer: "a sign-in token",
  "env-value": "a secret in an environment value",
  "private-key": "a private key",
  "zcode-rollout": "a saved sign-in",
};

export function secretWords(kind: string): string {
  return SECRET_KINDS[kind] ?? "something that looks like a password";
}

/** "We found 2: an API key (s•••a91f) and a sign-in token (B•••x2)." */
export function foundWords(items: { kind: string; preview: string }[]): string {
  if (items.length === 0) return "We found no keys or passwords in this conversation.";
  const named = items.slice(0, 3).map((item) => `${secretWords(item.kind)} (${item.preview})`);
  const more = items.length > 3 ? `, and ${items.length - 3} more` : "";
  const list = named.length === 1 ? named[0] : `${named.slice(0, -1).join(", ")} and ${named[named.length - 1]}`;
  return `We found ${items.length}: ${list}${more}.`;
}

/** What runs, in order, while the switch works (plain names); `app`:
 * the desktop app it opens in (0.3.5: Desktop), else a terminal. */
export function stageWords(target: string, app?: string | null): string[] {
  const start = app ? `Opening it in the ${app} app on ${target}` : `Starting it in a terminal on ${target}`;
  return ["Pausing the original", "Copying the conversation", "Checking the copy", start, "Saving a record of the switch"];
}

/** The badge, the same everywhere in the dialog: what the move does, and
 * "Beta" on a switch the user turned on in Settings › Switching (D-127:
 * a tested switch is just what it does; never "proven"). */
export function badgeWords(label: string, validated: boolean | undefined): string {
  return validated ? label : `${label} · Beta`;
}

/** The badge's words as `BadgeTag` takes them: "Same conversation,
 * another app", or "… · Beta". */
export function moveBadge(preflight: { fidelity_words: string; validated?: boolean }): string {
  return badgeWords(preflight.fidelity_words, preflight.validated);
}

/** The user guide's switching page, for "Learn more" (opened by the app,
 * never as a URL the page holds). */
export const GUIDE = {
  keys: "switching#keys-and-passwords-in-this-conversation",
  original: "switching#keep-or-stop-the-original",
  setUp: "switching#things-the-other-account-doesnt-have",
  carried: "switching#what-goes-along",
  room: "switching#an-account-with-little-or-no-room",
  notes: "switching#this-projects-notes",
  move: "switching#move-or-copy-claude-to-claude",
  stays: "switching#artifacts-stay-with-their-account",
} as const;

/** What a switch carried, in words: its fidelity label (deep/09 §H6) and
 * how it went, never the wire code ("F1", "native-resume"; 0.5.5 smoke
 * walk). Free text passes through. */
const FIDELITY_WORDS: Record<string, string> = {
  full: "the whole conversation",
  F0: "handover notes",
  F1: "the full story, fresh start",
  F2: "the same conversation, a check failed",
  F3: "the same conversation",
  F4: "continues exactly",
};
const MECHANISM_WORDS: Record<string, string> = {
  "native-resume": "resumed in place",
  transplant: "copied as is",
  replay: "retold from the start",
  pack: "as a handover",
  copy: "by copy",
};
export function fidelityWords(fidelity: string): string {
  return FIDELITY_WORDS[fidelity] ?? fidelity;
}

function feedMechanismWords(mechanism: string): string {
  return MECHANISM_WORDS[mechanism] ?? `by ${mechanism}`;
}

/** The facts line's switch parts: what it carried, then how. */
export function switchFacts(fidelity: string | null | undefined, mechanism: string | null | undefined): string[] {
  return [...(fidelity ? [`carried: ${fidelityWords(fidelity)}`] : []), ...(mechanism ? [feedMechanismWords(mechanism)] : [])];
}
