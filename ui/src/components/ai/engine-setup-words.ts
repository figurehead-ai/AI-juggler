/**
 * AJ-E3823 — every word the engine-setup guide shows ("Set up Bot", the
 * Meet Bot step, the top of Settings › AI › Models). Plain words for a
 * newcomer who knows nothing: "the small AI that writes Bot's answers",
 * never a bare "model"; each AI named, what it costs, where it lives and
 * what to click. Machine and system names come from the one seam
 * (`machine-words.ts`), so each OS sets them once.
 */
import { MACHINE_WORD, SYSTEM_MODEL, SYSTEM_NAME, THIS_MACHINE, THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";
import { gb } from "../../screens/settings/ai/models-words";
import type { AppleSetup } from "./engine-setup-view";

/** Apple's model, by its one name (`machine-words.ts`). */
const APPLE_NAME = SYSTEM_MODEL;

export const SETUP = {
  eyebrow: "Bot",
  title: "Set up Bot",
  lead: `Bot is your AI assistant for everything AI Juggler sees. It needs a small AI that writes its answers, here on ${THIS_MACHINE_IN_TEXT}.`,
  checking: `Checking what ${THIS_MACHINE_IN_TEXT} can do…`,
  checkFailed: `Couldn't check what ${THIS_MACHINE_IN_TEXT} can do.`,
  choose: `Choose the AI that runs on ${THIS_MACHINE_IN_TEXT}`,
  recommended: "Recommended",
  inUse: "In use",
  checkAgain: "Check again",
  checkingAgain: "Checking…",
  skip: "Skip for now",
  /** In the setup wizard: the step's skip, as on its other steps. */
  skipStep: "Skip this step",
  skipLine: "Bot stays set up for later: its icon opens this guide.",
};

/** The recommendation line above the two choices. */
export const RECOMMEND = {
  ready: `Recommended: ${APPLE_NAME}. It’s ready, with nothing to download.`,
  off: "Recommended: Turn on Apple Intelligence (free, nothing to download).",
  preparing: `Recommended: ${APPLE_NAME}. ${SYSTEM_NAME} is still downloading it, so there’s nothing for you to download.`,
  download: (name: string) => `Recommended: ${name}. ${APPLE_NAME} can’t run on ${THIS_MACHINE_IN_TEXT}.`,
  // 0.5.8: said both before the first check (its card's button is Check
  // this Mac) and after a check that failed (Check again).
  unknown: (name: string | null) =>
    `AI Juggler doesn’t know yet whether ${APPLE_NAME} runs here, so nothing is recommended. Check it on its card first${name ? `; ${name} is the other choice` : ""}.`,
};

/** Apple's card: its state in plain words, and what to do. */
export const APPLE = {
  name: APPLE_NAME,
  sub: `Made by Apple, part of ${SYSTEM_NAME}`,
  points: [`Private: runs on ${THIS_MACHINE_IN_TEXT}`, "Fast", "Needs Apple Intelligence on"],
  state: {
    ready: "Ready",
    off: "Apple Intelligence is turned off",
    preparing: `${SYSTEM_NAME} is still downloading it`,
    cant_run: `${THIS_MACHINE} can’t run it`,
    unchecked: "Couldn’t check",
    no_answer: "Couldn’t check: no answer",
    blocked: `AI Juggler’s helper was blocked by ${SYSTEM_NAME}`,
  } satisfies Record<AppleSetup, string>,
  adopt: `Use ${APPLE_NAME}`,
  adoptLine: `Bot’s answers are written on ${THIS_MACHINE_IN_TEXT}, with nothing to download.`,
  open: "Open Apple Intelligence settings",
  steps: [
    "Click Open Apple Intelligence settings.",
    "Turn on Apple Intelligence.",
    `Wait while ${SYSTEM_NAME} gets it ready, then come back and click Check again.`,
  ],
  stepsLabel: "How to turn it on",
  preparingLine: `It’s ready by itself once ${SYSTEM_NAME} has finished. Keep your ${MACHINE_WORD} on power and online, then check again.`,
  cantRunLine: `It needs Apple Intelligence, which ${THIS_MACHINE_IN_TEXT}’s chip or ${SYSTEM_NAME} version doesn’t offer.`,
  notSetUp: "Not checked yet",
  setUp: `Check ${THIS_MACHINE_IN_TEXT}`,
  // 0.5.8: the helper's first start brings no system dialog (os_prompts
  // `dialog_follows`).
  setUpLine: `AI Juggler starts a small helper, part of AI Juggler, to see whether ${THIS_MACHINE_IN_TEXT} can run it. AI Juggler explains first; ${SYSTEM_NAME} asks nothing the first time.`,
  uncheckedLine: `AI Juggler couldn’t tell whether ${THIS_MACHINE_IN_TEXT} can run it. Check again; if it keeps happening, install AI Juggler again.`,
  noAnswerLine: `AI Juggler’s helper for it didn’t answer. If ${SYSTEM_NAME} is showing a message about AI Juggler, answer it, then check again.`,
  blockedLine: `${SYSTEM_NAME} stopped AI Juggler’s helper before it could check. If ${SYSTEM_NAME} asked about AI Juggler, allow it, then check again. If it keeps happening, install AI Juggler again.`,
};

/** The downloadable AI's card. */
export const DOWNLOADED = {
  sub: (maker: string | null, size: number) => `A small AI${maker ? ` from ${maker}` : ""}, ${gb(size)}, runs only on ${THIS_MACHINE_IN_TEXT}`,
  points: ["Works without Apple Intelligence", `Private: nothing you ask leaves ${THIS_MACHINE_IN_TEXT}`, "Remove it any time"],
  notHere: (free: number) => `Not downloaded yet · ${gb(free)} free on ${THIS_MACHINE_IN_TEXT}`,
  /** H43: while it downloads (the progress below says how far). */
  downloading: (free: number) => `Downloading · ${gb(free)} free on ${THIS_MACHINE_IN_TEXT}`,
  here: `Downloaded, on ${THIS_MACHINE_IN_TEXT}`,
  // 0.5.8: the feed, turn reviews and Bot reports run on any ready model
  // too (router), so the line says so; "model" stays unsaid here.
  downloadLine: "Downloads once. When it’s ready, Bot’s answers and every other job it can do use it; switch any off in Settings › AI.",
  adopt: (name: string) => `Use ${name}`,
  adoptLine: `It’s already on ${THIS_MACHINE_IN_TEXT}: nothing more to download.`,
  short: (size: number, needed: number, free: number) =>
    `Needs ${gb(needed)} free first: its ${gb(size)} plus 10 GB kept for your work. ${THIS_MACHINE} has ${gb(free)} free.`,
  openStorage: "Open Storage settings",
};

/** Where its files are published, by host. */
const HOSTS: Record<string, string> = { "huggingface.co": "Hugging Face" };

/** The place a download comes from, read from its licence's address
 * (`https://<host>/<publisher>/…`, the list's own data, never a name in
 * code): `null` when it can't be told. `maker` stays null until the list
 * carries a maker's own name. */
export function originOf(licenceUrl: string | null): { maker: string | null; host: string | null } {
  if (!licenceUrl) return { maker: null, host: null };
  try {
    const url = new URL(licenceUrl);
    // 0.5.8: the path's first part is a publisher's handle ("google",
    // "ibm-granite"), not a maker's name, so no maker is said.
    return { maker: null, host: HOSTS[url.hostname] ?? url.hostname };
  } catch {
    return { maker: null, host: null };
  }
}

/** The "What is this?" disclosure. */
export const WHAT = {
  summary: "What is this?",
  what: `Bot’s answers are written by a small AI (a language model) that runs on ${THIS_MACHINE_IN_TEXT}. It reads what Bot finds in your apps and sessions and writes a short answer that links to each item.`,
  kept: (name: string | null, size: number | null) =>
    `${APPLE_NAME} is part of ${SYSTEM_NAME}.${name && size ? ` ${name} is one ${gb(size)} file in AI Juggler’s own folder on ${THIS_MACHINE_IN_TEXT}.` : ""}`,
  from: (name: string | null, maker: string | null, host: string | null) =>
    `Apple’s comes with ${SYSTEM_NAME}.${name ? ` ${name} is ${maker ? `made by ${maker} and ` : ""}downloaded${host ? ` from ${host}` : ""}: the exact file AI Juggler lists, checked before it’s used.` : ""}`,
  private: `Nothing you ask leaves ${THIS_MACHINE_IN_TEXT}: neither AI sends your questions anywhere.`,
  remove: (name: string | null) =>
    `${name ? `Remove ${name} any time in Settings › AI › Models. ` : ""}${APPLE_NAME} goes when you turn Apple Intelligence off.`,
};

/** No AI can run here: one line on what it needs. */
export const NO_AI = {
  title: "Bot can’t run here yet",
  not_apple_silicon: `Bot’s AI needs a ${MACHINE_WORD} with Apple silicon.`,
  not_enough_memory: (memory: string) => `Bot’s AI needs more memory than ${THIS_MACHINE_IN_TEXT}’s ${memory}.`,
  other: `No AI that writes Bot’s answers fits ${THIS_MACHINE_IN_TEXT} yet.`,
};

/** 0.5.4 B9: the announced first check (Home's one-time card and the
 * wizard's Meet Bot step), in the coordinator's words. */
export const FIRST_CHECK = {
  title: `Use ${APPLE_NAME}`,
  line: `AI Juggler can use ${APPLE_NAME}, part of ${SYSTEM_NAME}, for summaries and Bot. ${SYSTEM_NAME} may ask once.`,
  how: `To check, AI Juggler starts a small helper inside itself. Nothing is downloaded and nothing you ask leaves ${THIS_MACHINE_IN_TEXT}.`,
  turnOn: "Turn on",
  notNow: "Not now",
  notNowLine: "Settings › AI can check any time.",
  checking: `Checking ${THIS_MACHINE_IN_TEXT}…`,
  result: {
    ready: `Turned on: summaries and Bot use ${APPLE_NAME}.`,
    off: `Apple Intelligence is turned off on ${THIS_MACHINE_IN_TEXT}. Turn it on in System Settings, and AI Juggler uses it from then on.`,
    preparing: `${SYSTEM_NAME} is still downloading ${APPLE_NAME}. AI Juggler uses it once it’s ready; nothing for you to do.`,
    cant_run: `${THIS_MACHINE} can’t run ${APPLE_NAME}. Bot can use a small AI you download instead.`,
    unchecked: APPLE.uncheckedLine,
    no_answer: APPLE.noAnswerLine,
    blocked: APPLE.blockedLine,
  } satisfies Record<AppleSetup, string>,
  download: (name: string, size: string) => `See ${name} (${size}) in Settings › AI`,
  settings: "Open Settings › AI",
  done: "Done",
};
