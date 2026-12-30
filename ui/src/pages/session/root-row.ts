/**
 * The session a tree hangs from, its state as its own page's header says
 * it: the tab's root row and the Overview's.
 */
import { IconStateRunning, IconStateStopped, IconStateWaiting } from "../../components/icons";
import type { RootRow } from "../subagents/tree-rows";
import type { SessionModel } from "./model";

export function rootOf(state: SessionModel["state"], live: boolean): RootRow {
  const { words, working, asks } = state;
  if (working) return { works: true, look: { word: words, mark: "text-live", text: "text-live", icon: IconStateRunning, hint: "The main agent is working now." } };
  if (asks) return { works: false, look: { word: words, mark: "text-warning", text: "text-ink-2", icon: IconStateWaiting, hint: "The main agent waits for you." } };
  return { works: false, look: { word: words, mark: "text-muted", text: "text-muted", icon: IconStateStopped, hint: live ? "The main agent isn't working on a turn now." : "The session isn't running now." } };
}
