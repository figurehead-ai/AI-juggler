/**
 * ADR-0040 §7 (AJ-E3836 step 17) — the chips in Bot's question box:
 * "Ask Bot" on a post, or `＠` in the box, adds one (once each, at most
 * five); × removes it. The record travels by kind and id; its words are
 * never pasted into the question. Split from bot-store.ts (its size).
 */
import { REFS_MAX, refKey, scopeRef, type BotRef } from "./bot-refs";
import { botState, patchBot } from "./bot-store";

/** One more chip, the box focused. */
export function attachRef(ref: BotRef): void {
  const state = botState();
  if (state.refs.some((one) => refKey(one) === refKey(ref)) || state.refs.length >= REFS_MAX) return;
  patchBot({ refs: [...state.refs, ref], focusKey: state.focusKey + 1 });
}

/** × on a chip; a door's scope goes with its own chip. */
export function removeRef(ref: BotRef): void {
  const state = botState();
  const refs = state.refs.filter((one) => refKey(one) !== refKey(ref));
  const scope = state.scope && refKey(scopeRef(state.scope)) === refKey(ref) ? null : state.scope;
  patchBot({ refs, scope, focusKey: state.focusKey + 1 });
}
