/**
 * AJ-E3812 — every sentence Settings › AI › Models and AI › Jobs show:
 * no internal word, the consequence beside each action (serious choices
 * explained), figures as the list states them. The screens hold no words
 * of their own; the plain-words lint reads this file.
 */
import type { DownloadFailure } from "../../../types/generated/DownloadFailure";
import type { DownloadWait } from "../../../types/generated/DownloadWait";
import type { ModelJob } from "../../../types/generated/ModelJob";
import type { ModelSpeed } from "../../../types/generated/ModelSpeed";
import type { ModelVerdict } from "../../../types/generated/ModelVerdict";
import type { StartRefusal } from "../../../types/generated/StartRefusal";
import type { AiJobWhy } from "../../../types/generated/AiJobWhy";
import { MACHINE_WORD, SYSTEM_NAME, THIS_MACHINE, THIS_MACHINE_IN_TEXT } from "../../../lib/machine-words";

const GB = 1_000_000_000;

/** Bytes in GB as Finder counts them: one decimal under 100 GB. */
export function gb(bytes: number): string {
  const value = bytes / GB;
  if (value >= 100) return `${Math.round(value)} GB`;
  const shown = Math.round(value * 10) / 10;
  return `${shown === Math.trunc(shown) ? shown.toFixed(0) : shown.toFixed(1)} GB`;
}

/** A Mac's memory as Apple sells it (18 GB, not 19.3). */
export function memoryWords(bytes: number | null, wholeGb: number): string {
  return `${bytes ? Math.round(bytes / 2 ** 30) : wholeGb} GB`;
}

/** A chip generation in words. */
export function chipWords(appleSilicon: boolean, chip: number | null): string {
  if (!appleSilicon) return "Intel";
  return chip ? `M${chip}` : "Apple silicon";
}

export const JOB_NAMES: Record<ModelJob | "report", string> = {
  review: "Turn reviews",
  // AJ-E1548 #6: the one name Bot and Settings both use.
  chat: "Bot’s AI",
  attention: "Attention hints",
  feed: "AI summaries in the feed",
  digest: "Digest",
  watches: "Watches",
  // ADR-0042 §3: Bot reports ride the digest's verdict, on Bot's loop.
  report: "Bot reports",
};

/** D-157 (amended): every job is on by default, so `beta` is "Works",
 * its note saying how often it was wrong; Beta is never said. D-168: no
 * verdict says whether it was tested; a job with no verdict is "Not yet". */
export const VERDICT_WORDS: Record<ModelVerdict, string> = {
  ships: "Works well",
  beta: "Works",
  not_yet: "Not yet",
  not_tested: "Not yet",
};

export const SPEED_WORDS: Record<ModelSpeed, string> = { quick: "Quick", moderate: "Moderate", slow: "Slow" };

/** A list of names in a sentence: "A", "A and B", "A, B and C". */
export function listWords(names: readonly string[]): string {
  if (names.length <= 1) return names[0] ?? "";
  return `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;
}

export const PAGE = {
  crumb: "AI",
  title: "Models",
  // AJ-E1548 #7: only what ships; D-157: the jobs on by default too.
  lead: `The AI that writes Bot's answers, the feed's summaries, turn reviews and the digest. It runs on ${THIS_MACHINE_IN_TEXT}; nothing you write is sent anywhere.`,
  whatFiguresMean: "What the figures mean",
  thisMac: THIS_MACHINE,
  free: (bytes: number) => `${gb(bytes)} free`,
  offline: "Offline",
  loading: `Reading ${THIS_MACHINE_IN_TEXT}…`,
};

/** H42: the one action that sets up Bot's AI helper and checks what this
 * Mac can run (the engine-setup guide's Apple card says the same). */
const CHECK_THIS_MAC = `Check ${THIS_MACHINE_IN_TEXT}`;

export const RECOMMENDED = {
  title: `Recommended for ${THIS_MACHINE_IN_TEXT}`,
  help: `One pick, from ${THIS_MACHINE_IN_TEXT}'s chip, memory and free disk`,
  builtIn: `Built into ${SYSTEM_NAME}`,
  reasonBuiltIn: `Apple Intelligence is on, so it's already part of ${THIS_MACHINE_IN_TEXT}: no download, no disk.`,
  reasonInstalled: `It's on ${THIS_MACHINE_IN_TEXT} already and fits it: nothing more to download.`,
  reasonSmallest: (memory: string) => `The smallest model that fits ${THIS_MACHINE_IN_TEXT}'s ${memory} of memory.`,
  reasonMost: (memory: string) => `It does the most jobs, and it fits ${THIS_MACHINE_IN_TEXT}'s ${memory} of memory.`,
  fitTitle: `Why it fits ${THIS_MACHINE_IN_TEXT}`,
  needsTitle: "What it needs",
  notYet: (count: number) => `${count} not yet`,
  adopt: "Use it",
  adoptLine: (jobs: string) => `Turns ${jobs} back on, on this model. Off again any time below.`,
  /** D-157: what the download starts, each job named. */
  downloadLine: (runs: string) => (runs ? `Stays on ${THIS_MACHINE_IN_TEXT}. Then ${runs} ${runs.includes(" and ") ? "run" : "runs"} on it; each off again any time below.` : `Stays on ${THIS_MACHINE_IN_TEXT}.`),
  inUse: "In use",
  inUseLine: "Automatic sends every job it passes here.",
  /** H42: downloaded, but no helper starts until this Mac is checked
   * (AJ-E1547's gate), so nothing runs on it yet. */
  check: CHECK_THIS_MAC,
  checkLine: `Downloaded and ready: its jobs start once AI Juggler checks ${THIS_MACHINE_IN_TEXT}. ${SYSTEM_NAME} may ask about its helper once; AI Juggler tells you first.`,
  /** H42: checked, but the engine didn't answer. */
  checkAgain: "Check again",
  checking: "Checking…",
  unreadLine: "Downloaded, but AI Juggler couldn’t read whether it runs. Check again to ask once more.",
  /** H42: downloaded and nothing runs on it, for a reason each job says. */
  here: "Downloaded",
  hereLine: "Not running yet: each job below says why.",
  tipAppleLead: `${THIS_MACHINE} can also run`,
  tipAppleTitle: "Apple's on-device model",
  tipAppleRest: ", with no download. Turn on Apple Intelligence in System Settings and it becomes the pick.",
  openSystemSettings: "Open System Settings",
};

export const NOTHING = {
  title: "Nothing to recommend",
  notAppleSilicon: `The listed models need a ${MACHINE_WORD} with Apple silicon. Every job keeps its plain version.`,
  notEnoughMemory: (memory: string) => `The listed models need more memory than ${THIS_MACHINE_IN_TEXT}'s ${memory}. Every job keeps its plain version.`,
  nothingListed: `No listed model fits ${THIS_MACHINE_IN_TEXT} yet. Every job keeps its plain version.`,
  offline: "Nothing to recommend while the list of models can't be read. Every job keeps its plain version.",
};

export const FIT = {
  appleAi: "Apple Intelligence",
  on: "On",
  memory: "Memory",
  needsMemory: (mac: string, needed: number) => `${mac} · needs ${needed} GB`,
  download: "Download",
  noDownload: `None: already on ${THIS_MACHINE_IN_TEXT}`,
  chip: "Chip",
  needsChip: (mac: string, needed: number) => `${mac} · needs M${needed} or later`,
  freeDisk: "Free disk",
  needsDisk: (free: number, needed: number) => `${gb(free)} · needs ${gb(needed)}`,
  installed: "Installed",
  installedOn: (size: number, day: string) => `${gb(size)}, ${day}`,
};

export const FACTS = {
  download: "Download",
  none: "None",
  builtIn: `built into ${SYSTEM_NAME}`,
  oneTime: "one time",
  memory: "Memory",
  shared: "Shared",
  withMacos: `with ${SYSTEM_NAME}`,
  memoryFloor: (min: number) => `${min} GB`,
  /** The list's figure is the smallest Mac we list it for, not a measurement. */
  memoryFloorNote: `${MACHINE_WORD} or more`,
  speed: "Speed",
  /** D-168: a real limit, not where it was measured. */
  speedNote: `varies by ${MACHINE_WORD}`,
};

export const DOWNLOAD = {
  /** AJ-E3823: a download always names what it downloads. */
  button: (name: string, bytes: number) => `Download ${name} · ${gb(bytes)}`,
  downloading: "Downloading",
  done: (done: number, size: number) => `${gb(done)} of ${gb(size)}`,
  left: (minutes: number) => (minutes <= 1 ? "about 1 min left" : `about ${minutes} min left`),
  checking: "Checking the file",
  cancel: "Cancel",
  progressLabel: (name: string) => `Downloading ${name}`,
  how: "Checked before it's used. Pauses by itself in Low Power Mode or on a metered network; Cancel leaves nothing behind.",
  readyOnceRoom: "Ready once there's room. Nothing has been downloaded.",
};

export const WAITS: Record<DownloadWait["kind"], (wait: DownloadWait) => string> = {
  low_power: () => "Paused: Low Power Mode is on. It goes on by itself once it's off.",
  metered: () => "Paused: this network is metered. It goes on by itself on another network.",
  disk_short: (wait) => (wait.kind === "disk_short" ? `Paused: ${THIS_MACHINE_IN_TEXT} has ${gb(wait.free)} free and it needs ${gb(wait.needed)}. Free ${gb(wait.needed - wait.free)} and it goes on.` : ""),
  disk_unknown: () => "Paused: the free disk can't be read. It goes on once it can.",
};

export const FAILURES: Record<DownloadFailure, string> = {
  not_the_tested_file: "Download stopped: the file wasn't the one AI Juggler lists, so it was deleted.",
  wrong_size: "Download stopped: the file wasn't the size AI Juggler lists.",
  redirected: "Download stopped: the file came from somewhere we don't download from.",
  disk_full: "Download stopped: the disk filled up.",
  network: "Download stopped: the network kept failing.",
  disk: "Download stopped: the file couldn't be saved.",
};

export const FAILED_AFTER = "Nothing was kept. Download again when you're ready.";

export const DISK = {
  title: "Not enough free disk yet.",
  body: (size: number, needed: number, free: number) =>
    `A download needs its ${gb(size)} plus 10 GB kept free for your work: ${gb(needed)}. ${THIS_MACHINE} has ${gb(free)} free, so free up ${gb(needed - free)} and it's ready.`,
  openStorage: "Open Storage settings",
  checkAgain: "Check again",
  cardNeeds: (needed: number) => `Needs ${gb(needed)} free first`,
};

/** Why a Download click didn't start, when it isn't the disk or the
 * approval (each of those has its own card). */
export const REFUSALS: Partial<Record<StartRefusal, string>> = {
  not_offered: "This model isn't offered any more.",
  nothing_to_fetch: `Apple's model is part of ${SYSTEM_NAME}: nothing to download.`,
  already_installed: `It's on ${THIS_MACHINE_IN_TEXT} already.`,
  busy: "Another download is running. Cancel it or let it finish first.",
  disk_unknown: "The free disk can't be read, so nothing was downloaded.",
};

export const OTHERS = {
  title: "Other models",
  help: "Each does at least one job. Downloading one doesn't change Automatic.",
  helpFits: `Each fits ${THIS_MACHINE_IN_TEXT}. Smallest first.`,
  helpDisk: "They need more free disk too.",
  stays: `Stays on ${THIS_MACHINE_IN_TEXT}`,
  notYet: (jobs: string) => `Not yet: ${jobs}`,
  licence: (name: string) => `${name}, its licence`,
  smallest: "Smallest",
  fastest: "Fastest",
  installed: "Installed",
  unreadTitle: "Can't read the list of models",
  unreadOffline: "You're offline, so only Apple's built-in model shows. Installed models keep working, and the full list comes back when you're online.",
  unreadLater: "Only Apple's built-in model shows until AI Juggler reads the list; it checks once a day. Installed models keep working.",
  unreadNoBuiltIn: "No model shows until AI Juggler reads the list; it checks once a day. Installed models keep working.",
};

export const INSTALLED = {
  title: "Installed",
  helpNone: "Nothing downloaded yet",
  helpCount: (count: number) => `${count} downloaded`,
  helpOffline: "works offline",
  helpWithBuiltIn: "plus the built-in one",
  use: "AI models use",
  onThisMac: `on ${THIS_MACHINE_IN_TEXT}`,
  legendNone: "A model you download shows here with its size and Remove. Clear cache never removes it.",
  legendOne: "One downloaded model covers every job it passes. Clear cache never removes it.",
  legendOffline: (name: string) => `${name} keeps working offline. Clear cache never removes it.`,
  neverCleared: "Clear cache never removes these.",
  noModelsTitle: "No models yet",
  noModelsLine: "Every job keeps its plain version until you download one.",
  noDisk: "No disk",
  builtIn: `Built into ${SYSTEM_NAME}`,
  readyToUse: "ready to use",
  usedBy: (jobs: string) => `used by ${jobs}`,
  usedByNothing: "used by nothing now",
  downloaded: (day: string) => `Downloaded ${day}`,
  withdrawn: "We no longer list this model. It keeps working until you remove it.",
  remove: "Remove",
  keep: "Keep it",
  removeSized: (bytes: number) => `Remove · ${gb(bytes)}`,
  confirmTitle: (name: string) => `Remove ${name}?`,
  confirmFrees: (bytes: number) => `Frees ${gb(bytes)}.`,
  confirmBack: (jobs: string, model: string | null) => `${jobs} ${jobs.includes(" and ") ? "go" : "goes"} back to Automatic${model ? ` (${model})` : ""}.`,
  confirmHides: "Jobs only it could do go back to their plain version.",
  confirmAgain: "You can download it again from Other models.",
  confirmGone: "You can't download it again: we no longer list it.",
};

export const APPROVAL = {
  title: "Download a second model?",
  sub: (have: string) => `You already have ${have}. Most people need only one.`,
  adds: (jobs: string) => `Covers ${jobs}.`,
  diskTitle: "Disk used by AI models",
  now: "Now",
  after: "After",
  addsBytes: (size: number, freeAfter: number) => `Adds ${gb(size)}. ${THIS_MACHINE} keeps ${gb(freeAfter)} free afterwards.`,
  staysTitle: `Stays on ${THIS_MACHINE_IN_TEXT}.`,
  stays: "It runs here, and nothing you write is sent anywhere. Remove it any time in Installed.",
  whatChanges: "What changes if I add it?",
  changes: "Automatic keeps the recommended model. Pick this one for a job in Each job uses below, or leave it unused.",
  asked: "Asked for every extra model.",
  notNow: "Not now",
  close: "Close",
};

const NOT_BUILT = "Not built yet";

export const JOBS = {
  title: "Each job uses",
  help: "Automatic follows the recommendation. Pick a model only if you want a different one.",
  /** D-157: the four on by default, said once under the rows. */
  legend: `Every job runs by default wherever a model can. What they write is tagged AI, with This is wrong beside it to mark a line that's wrong; your marks stay on ${THIS_MACHINE_IN_TEXT}. Switch any job off here.`,
  automatic: "Automatic",
  automaticHint: (model: string | null) => (model ? `Uses the recommended model: ${model}` : "Uses the recommended model"),
  pickerLabel: (job: string) => `Model for ${job}`,
  pickerHeading: (job: string) => `Installed and passed for ${job}`,
  /** AJ-E3826 (D-149): each row's one line, its state and why. */
  on: "On",
  offLine: "Off",
  /** Attention hints: code, never a model. */
  attention: "Built from the facts, so it needs no model",
  onShips: (model: string) => `with ${model}`,
  /** D-157: a job on by default, on the user's own pick. */
  onPickedPlain: (model: string) => `your pick: ${model}`,
  /** D-157: a job on by default that the user switched off. */
  switchedOff: "You switched it off",
  gettingReady: (model: string) => `getting ${model} ready`,
  needsModel: "Needs a model: download one above",
  /** H42: Bot's AI helper isn't set up, so no engine has been asked yet:
   * the job waits on that one step, it isn't unreadable. */
  waiting: "Waiting",
  waitsForCheck: `Starts once AI Juggler checks ${THIS_MACHINE_IN_TEXT}: click ${CHECK_THIS_MAC} above`,
  /** A job switched off by AI Juggler's own update (the remote file). */
  paused: "Paused for now by an AI Juggler update",
  /** A job this version doesn't have yet (its flag off by default). */
  notBuilt: NOT_BUILT,
  why: {
    not_built: NOT_BUILT,
    turned_off: "Apple Intelligence is off",
    getting_ready: "The model is getting ready",
    helper_missing: "Part of AI Juggler is missing: reinstall it",
    unhealthy: "It failed three times in the last hour",
    not_this_system: `${THIS_MACHINE} can’t run its model`,
    not_this_computer: `${THIS_MACHINE} can’t run its model`,
    /** The helper is set up but the engine didn't answer (H42: while
     * it isn't set up, `waitsForCheck` says so instead). */
    unknown: "Its state couldn’t be read",
  } as Partial<Record<AiJobWhy, string>>,
  pickHint: (verdict: string, note: string | null) => (note ? `${verdict} · ${note}` : verdict),
  pickGone: "no longer listed",
  switchLabel: (job: string) => job,
  /** AJ-E3820 R5: a job that covers only some tools (the turn review and
   * the feed's summaries: turns whose end AI Juggler sees); AJ-E3705 Part
   * A: in their apps as well as in the terminal. */
  covers: (tools: string) => `For ${tools}, in the terminal or their app, when AI Juggler sees the turn end`,
  /** AJ-E3830 (0.5.2): Watches uses Bot's AI; its switch is Bot's card,
   * on by default (D-157). */
  watchesNeedBot: "Uses Bot’s AI: turn it on above",
  /** 0.5.2 G72: the switch's state, said (it read the same on and off). */
  watchesCardLine: "with Bot’s own card",
  watchesCard: "Off: Bot opens the Watches form for you to check. Switch it on and, when Bot understands every part of a request, it asks you to confirm in its own card instead",
  watchesCardOn: "On by default: when Bot understands every part of a request, it asks you to confirm in its own card instead of the form. Nothing is saved until you click",
};

/** AJ-E3826 — Bot's AI: which model writes Bot's answers, whether it
 * runs, and today's use (the started engine's status, AJ-E3825). */
export const BOT_AI = {
  title: "Bot’s AI",
  help: "Which AI writes Bot’s answers, and whether it’s running",
  label: "Bot’s AI",
  automatic: "Automatic",
  automaticHint: (model: string | null) => (model ? `Follows the recommendation: ${model}` : "Follows the recommendation"),
  running: "Running",
  answering: "Answering…",
  starting: "Starting…",
  idle: "Idle",
  idleHow: "starts when you ask Bot",
  answered: (ago: string) => `answered ${ago}`,
  notRunning: "Not running",
  off: "Off",
  offHow: "turn on Bot’s AI under Each job uses",
  today: "Today",
  noAnswers: "no answers yet",
  answers: (n: number) => (n === 1 ? "1 answer" : `${n} answers`),
  tokensIn: (count: string) => `${count} tokens in`,
  tokensOut: (count: string) => `${count} out`,
  /** AJ-E3819 R2: Bot's memory has one place, Bot's own page. */
  memories: "What Bot remembers",
  memoriesWhere: "see, edit or forget it in Bot",
};

