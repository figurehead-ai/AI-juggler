/**
 * D-136 — find in Bot's conversation: the matches (by the backend, over
 * every turn kept on this Mac, never only the ones loaded), the newest
 * current, ↑ ↓ between them. 0.5.5 J20: reaching a match reads the pages
 * between it and the turns kept, the ones furthest from it let go as it
 * goes (`bot-kept.ts`). Split from bot-store.ts (its size).
 */
import { botFind } from "./ipc/bot";
import { botState, loadEarlier, loadLater, patchBot, setAnchor } from "./bot-store";

/** Find in the conversation: the matches, the newest current. */
export async function findWords(words: string): Promise<void> {
  if (!words.trim()) {
    patchBot({ find: { words, matches: [], stamps: [], at: 0 } });
    return;
  }
  const found = await botFind(words);
  patchBot({ find: { words, matches: found.map((f) => f.id), stamps: found.map((f) => f.at_ms), at: Math.max(0, found.length - 1) } });
  await reachMatch();
}

/** Reads the pages between the kept turns and the current match until
 * it is kept (J20: the pages furthest from it let go as it goes, never
 * every page read). */
async function reachMatch(): Promise<void> {
  const find = botState().find;
  const id = find?.matches[find.at];
  const at = find?.stamps[find.at];
  if (!id || at === undefined) return;
  for (let guard = 0; guard < 200 && !botState().turns.some((t) => t.id === id); guard += 1) {
    const before = botState().turns;
    // The furthest from the match go: no reader, so each read keeps its own side.
    setAnchor(null);
    if (botState().gap.length > 0 && at >= (botState().gap[0]?.first.atMs ?? Number.POSITIVE_INFINITY)) await loadLater();
    else if (botState().more) await loadEarlier();
    else return;
    if (botState().turns === before) return;
  }
}

/** ↑ ↓ between matches. */
export async function stepMatch(by: 1 | -1): Promise<void> {
  const find = botState().find;
  if (!find || find.matches.length === 0) return;
  const at = (find.at + by + find.matches.length) % find.matches.length;
  patchBot({ find: { ...find, at } });
  await reachMatch();
}

export function openFind(): void {
  patchBot({ find: botState().find ?? { words: "", matches: [], stamps: [], at: 0 } });
}

export function closeFind(): void {
  patchBot({ find: null });
}
