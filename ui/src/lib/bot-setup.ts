/**
 * AJ-E3871 (`docs/design/bot-onboarding.md`) — setting AI Juggler up with
 * Bot, as the window holds it: the walk read once and kept for every view
 * (Bot's start screen, a step's card, the line under Bot's newest
 * answer), its words, and the ways in.
 *
 * Bot leads each step in a turn of its own (a question through its loop,
 * so the model reads the user's intent and the walk's place): the ways in
 * ask in the user's own name ("Set up AI Juggler with me", "Continue
 * setup", "Next setup step"), words the user could have typed, and say
 * which way in was clicked (AJ-E3888: code takes that step, Bot words
 * it). A card's click opens the app's own flow; only then is its step
 * done.
 */
import { useSyncExternalStore } from "react";
import { ask, openBot, type SetupWay } from "./bot-store";
import { botSetupAgain, botSetupGet, botSetupMark, botSetupOffered, botSetupSkip, type BotSetupInfo } from "./ipc/bot-setup";

export type { BotSetupInfo };

/** The walk's words. */
export const SETUP_WORDS = {
  /** What the ways in ask, in the user's own words. */
  start: "Set up AI Juggler with me",
  resume: "Continue setup",
  next: "Next setup step",
  /** The offer, once, on Bot's start screen. */
  offerEyebrow: "Getting started",
  offerTitle: "Want me to set AI Juggler up with you?",
  offerLead: "I'll ask what you use, then go through adding your apps, permissions, keeping work running, pools and reports, one step at a time. Each step is a card you click; skip anything.",
  offerStart: "Set up with Bot",
  offerLater: "Not now",
  /** The quiet entry on Bot's start screen once the offer was made. */
  entryStart: "Set up with Bot",
  entryResume: "Continue setup",
  entryLine: (done: number, of: number) => `${done} of ${of} steps done`,
  /** A step's card. */
  eyebrow: (n: number, of: number) => (n === 0 ? "Setup · First" : `Setup · ${n} of ${of}`),
  skipThis: "Skip this",
  skipAll: "Skip setup",
  nextStep: "Next step",
  doneLine: "Done.",
  skippedLine: "Skipped.",
  allSkipped: "Setup skipped. Continue setup on Bot's start screen picks it up any time.",
  guide: "Read more in the guide",
  /** The line under Bot's newest answer while the walk is under way. */
  footLabel: (n: number, of: number) => (n === 0 ? "Setting up" : `Setting up · ${n} of ${of}`),
  /** Settings' quiet way back in. */
  again: "Set up again",
  againHelp: "Go through setting AI Juggler up with Bot again, from the first step.",
} as const;

/** One topic's card: what clicking does, and its buttons (none: there is
 * nothing to click, the step is said). */
export interface SetupTopicWords {
  does: string;
  primary?: string;
  secondary?: string;
}

export const SETUP_TOPICS: Record<string, SetupTopicWords> = {
  name: { does: "Type what I should call you in the box below. I'll remember it, and you can change or forget it in What Bot remembers." },
  apps: { does: "Tell me below which AI apps you use. I'll say which ones I already see; nothing is added." },
  add: { does: "Opens Find my apps, with the apps found on this computer. Nothing is added until you choose.", primary: "Find my apps…" },
  permissions: { does: "Opens setup's Permissions step: each one shows the dialog your computer will show and what to click, before it asks. All are optional.", primary: "Open Permissions…" },
  keep_running: { does: "Switches that take effect at once; change them later in Settings.", primary: "Show the switches" },
  pools: { does: "Opens New pool. Nothing starts until you finish it there.", primary: "Set up a pool…" },
  reports: { does: "Opens the settings; nothing changes until you change it there.", primary: "Report settings", secondary: "Notification settings" },
  tasks: { does: "Nothing to set: your agents write and run tasks, and Tasks in the header shows them." },
  tour: { does: "Points at each screen and says what it's for, about a minute. Esc ends it.", primary: "Take the tour" },
};

let info: BotSetupInfo | null = null;
const listeners = new Set<() => void>();

function put(next: BotSetupInfo): BotSetupInfo {
  info = next;
  for (const listener of listeners) listener();
  return next;
}

/** The walk, for a view (null until read). */
export function useBotSetup(): BotSetupInfo | null {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    () => info,
    () => info,
  );
}

/** Reads the walk again (a turn may have moved it). */
export async function readSetup(): Promise<BotSetupInfo | null> {
  try {
    return put(await botSetupGet());
  } catch {
    return info;
  }
}

/** Back to nothing read (tests). */
export function resetSetup(): void {
  info = null;
  for (const listener of listeners) listener();
}

/** Bot takes its turn on `words`, then the walk is read again. The way
 * in goes with them (AJ-E3888): code takes that step in the walk's fixed
 * order, Bot words it; what the user types is still Bot's to read. */
async function turn(words: string, way: SetupWay): Promise<void> {
  openBot();
  await ask(words, undefined, way);
  await readSetup();
}

/** Set up with Bot (the offer, the start screen's entry). */
export function startSetup(): Promise<void> {
  return turn(SETUP_WORDS.start, "start");
}

/** Continue setup: Bot picks it up at its next step. */
export function resumeSetup(): Promise<void> {
  return turn(SETUP_WORDS.resume, "resume");
}

/** Next step, once a card's step is done. */
export function nextSetupStep(): Promise<void> {
  return turn(SETUP_WORDS.next, "next");
}

/** The offer was shown (kept, so it is offered once either way). */
export async function setupOffered(): Promise<void> {
  try {
    put(await botSetupOffered());
  } catch {
    // Read again next time; nothing is offered twice in this window.
  }
}

/** A card's button opened its flow: the step is done. */
export async function setupDone(topic: string): Promise<void> {
  put(await botSetupMark(topic, "done"));
}

/** Skip this: the step skipped, and Bot goes on to the next. */
export async function skipSetupStep(topic: string): Promise<void> {
  put(await botSetupMark(topic, "skip"));
  await turn(SETUP_WORDS.next, "next");
}

/** Skip setup: the whole walk; Bot never offers it again by itself. */
export async function skipSetup(): Promise<void> {
  put(await botSetupSkip());
}

/** Set up again (Settings): the walk forgotten, then Bot starts it. */
export async function setUpAgain(): Promise<void> {
  put(await botSetupAgain());
  await turn(SETUP_WORDS.start, "start");
}
