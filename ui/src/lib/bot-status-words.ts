/**
 * 0.5.5 J23 — the words of an answer's one status line (row 2): its
 * headline ("✓ checked · 16 records · 5 steps · 21 s"; D-172: no AI mark), the lines
 * inside it, and a run's finished steps. Code's words from the turn's own
 * fields and the run's step lines (ADR-0040 §10), never model text.
 */
import { THIS_MACHINE_IN_TEXT } from "./machine-words";
import { lookedWords } from "./bot-words";
import { secondsWords } from "./bot-engine-words";
import type { BotStepLineInfo } from "../types/generated/BotStepLineInfo";
import type { BotTurnInfo } from "../types/generated/BotTurnInfo";

const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

/** Whether a model wrote the answer's words (written or Bot's own): its
 * model line shows inside the status line. */
export function byAi(turn: BotTurnInfo): boolean {
  return turn.outcome === "general" || (turn.outcome === "answered" && turn.written !== null);
}

/** Whether the answer's words passed the check against the records. */
export function checked(turn: BotTurnInfo): boolean {
  return turn.outcome === "answered" && turn.written !== null;
}

/** The records an answer was checked against: a run's distinct records,
 * else the records it rests on. */
export function checkedCount(turn: BotTurnInfo): number {
  return turn.looked.reach === "run" ? (turn.looked.records ?? turn.rows.length) : turn.rows.length;
}

/** The distinct records a written answer cites. */
export function citedCount(turn: BotTurnInfo): number {
  return new Set(turn.written?.parts.flatMap((part) => part.cites) ?? []).size;
}

/** "Looked at" without its time: "every account", "shop". */
function lookedShort(turn: BotTurnInfo, now: number): string {
  const words = lookedWords(turn.looked, turn.at_ms, now);
  const cut = words.lastIndexOf(" · ");
  return cut > 0 ? words.slice(0, cut) : words;
}

/** The headline's parts after "checked": what it rested on, then how
 * long it took. */
export function headlineParts(turn: BotTurnInfo, now: number): string[] {
  const parts: string[] = [];
  if (turn.looked.reach === "run") {
    parts.push(plural(checkedCount(turn), "record"));
    const steps = turn.looked.steps ?? 0;
    if (steps > 0) parts.push(plural(steps, "step"));
  } else {
    parts.push(`looked at ${lookedShort(turn, now)}`);
  }
  if (turn.details) parts.push(secondsWords(turn.details.ms));
  return parts;
}

export const STATUS = {
  checked: "checked",
  /** The expander's name before its headline, for screen readers. */
  about: "About this answer:",
  checkedAgainst: (n: number) => `Checked against ${plural(n, "record")}`,
  checkedRest: (cites: number) => `every name and number; it cites ${cites}`,
  cites: "Records it cites",
  steps: (n: number) => plural(n, "step"),
  stepsLabel: "What Bot did",
  moreSteps: "Show more steps",
  stepsLoading: "Reading the steps…",
  // The working line (the live step list while Bot works).
  working: "Working",
  done: (n: number) => `${n} done`,
  waiting: "Waiting",
  workingLabel: "What Bot is doing",
  // Row 3.
  actions: "What you can do",
  open: (name: string) => `Open ${name}`,
  openAsk: (name: string) => `Open ${name} and ask its agent`,
} as const;

/** "9 s", "2 min": the working line's elapsed time. */
export function elapsedWords(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  return s >= 60 ? `${Math.floor(s / 60)} min` : `${s} s`;
}

const KIND_PLURAL: Record<string, string> = {
  session: "sessions",
  task: "tasks",
  account: "accounts",
  project: "projects",
  pool: "pools",
  app: "Apps",
  feed_item: "posts",
  records: "records",
};

const WINDOW_WORDS: Record<string, string> = {
  last_hour: " from the last hour",
  today: " from today",
  yesterday: " from yesterday",
  last_week: " from the last week",
};

const quoted = (text: string | undefined) => (text ? `“${text}”` : "");

type Args = readonly (string | undefined)[];
const searchedIn = (kind: string | undefined) => KIND_PLURAL[kind ?? ""] ?? "records";

/** Each step key's words from its arguments. */
/** What Bot read about itself, by `about_bot`'s topic. */
const ABOUT_BOT: Record<string, string> = {
  memory: "what Bot remembers",
  reports: "how Bot’s reports work",
  privacy: "what Bot reads, keeps and sends",
  model: "which model Bot runs on",
  all: "what Bot keeps and how it works",
};

/** 0.5.8: the kind registry's keys (`ai::kinds`) where its own word
 * isn't the one the app says. */
const LISTED_WORDS: Record<string, string> = {
  apps: "Apps",
  macs: "paired computers",
  signins: "sign-ins",
  caps: "monthly caps",
  prs: "pull requests",
};

/** 0.5.8: what each status or settings section (`ready::STATUS`,
 * `ready::SETTINGS`) is, as "What Bot looked at" says it. */
const STATUS_WORDS: Record<string, string> = {
  status_floor: "what’s on the Floor",
  status_cleanup: "what there is to clean up",
  status_notification_centre: "the notifications and alerts",
  status_backups: "the move backups",
  settings_ai: "the AI settings",
  settings_notifications: "the notification settings",
};

const STEP_WORDS: Record<string, (args: Args) => string> = {
  searched: ([query, kind]) => (query ? `Searched for ${quoted(query)} in ${searchedIn(kind)}` : `Looked through the ${searchedIn(kind)}`),
  read_record: ([name]) => `Read ${quoted(name)}`,
  read_post: ([name]) => `Read the post ${quoted(name)}`,
  read_history: ([window]) => `Read the feed${WINDOW_WORDS[window ?? ""] ?? ""}`,
  // ADR-0042 §4.2: a report's reads.
  read_window: ([window]) => `Read what changed${WINDOW_WORDS[window ?? ""] ?? ""}`,
  read_report_prefs: () => "Read how you want reports",
  read_settings: ([area]) => (area && area !== "all" ? `Read your ${area === "ai" ? "AI" : area} settings` : "Read your settings"),
  read_guide: ([query]) => (query ? `Looked up ${quoted(query)} in the guide` : "Looked it up in the guide"),
  read_pool_messages: ([name]) => `Read the messages in ${quoted(name)}`,
  read_turns: ([name]) => `Read the turns of ${quoted(name)}`,
  listed_tasks: ([text]) => (text ? `Listed the tasks matching ${quoted(text)}` : "Listed the tasks"),
  listed_pools: () => "Listed the pools",
  read_clock: () => "Checked the time",
  read_machine: () => `Read how ${THIS_MACHINE_IN_TEXT} is doing`,
  read_usage: () => "Read the accounts’ usage",
  // 0.5.7: what the user pays and spends, for a period.
  read_spend: ([period]) => (period ? `Read what you spent ${period}` : "Read what you spent"),
  read_world: ([query]) => `Looked up what connects to ${quoted(query)}`,
  // 0.5.6: a smart context section seeded, and why (the coordinator's (d)).
  seeded_needs: ([why]) => (why ? `Brought in what needs you (${why})` : "Brought in what needs you"),
  // 0.5.7: answer-ready facts, seeded like every section.
  seeded_room: ([why]) => (why ? `Brought in the accounts’ room (${why})` : "Brought in the accounts’ room"),
  seeded_load: ([why]) =>
    why ? `Brought in how ${THIS_MACHINE_IN_TEXT} is doing (${why})` : `Brought in how ${THIS_MACHINE_IN_TEXT} is doing`,
  // P7: what the user pays and spends, read by code.
  seeded_spend: ([why]) => (why ? `Brought in what you pay and spend (${why})` : "Brought in what you pay and spend"),
  seeded_shipped: ([why]) => (why ? `Brought in what shipped (${why})` : "Brought in what shipped"),
  // 0.5.8: every record of the kind asked about, by name, read by code.
  seeded_listing: ([kind]) => `Brought in every one of your ${LISTED_WORDS[kind ?? ""] ?? kind ?? "records"}`,
  // 0.5.8: AI Juggler's own state, a screen's status or a settings area.
  seeded_status: ([key]) => `Brought in ${STATUS_WORDS[key ?? ""] ?? "AI Juggler’s own state"}`,
  // 0.5.7 (P3): the actions the question touches, from the app's menus.
  // D-186 v3: the reasoning questions answered before the draft.
  seeded_vetted: ([why]) => (why ? `Checked what came in (${why})` : "Checked what came in"),
  seeded_abilities: ([why]) => (why ? `Brought in where you do it (${why})` : "Brought in where you do it"),
  read_memory: ([query]) => `Read what Bot remembers about ${quoted(query)}`,
  // 0.5.7: what Bot read about itself, or the smart context brought in.
  read_about_bot: ([topic]) => `Read ${ABOUT_BOT[topic ?? ""] ?? ABOUT_BOT.all}`,
  seeded_about: ([topic]) => `Brought in ${ABOUT_BOT[topic ?? ""] ?? ABOUT_BOT.all}`,
  // 0.5.10: linked records the context couldn't read now, left out and said so.
  seeded_skipped: ([n, ...names]) => {
    const count = Number(n ?? "0");
    const what = count === 1 ? "1 linked record" : `${count} linked records`;
    return names.length > 0 ? `Left out ${what} it couldn’t read now (${names.join(", ")})` : `Left out ${what} it couldn’t read now`;
  },
  counted: ([of]) => `Counted the ${(of ?? "records").replaceAll("_", " ")}`,
  drafted_watch: ([name]) => `Drafted a watch for ${quoted(name)}`,
  drafted_reminder: ([name]) => `Drafted a reminder for ${quoted(name)}`,
  drafted_memory: () => "Drafted something to remember",
  remembered: ([text]) => `Kept ${quoted(text)} in mind`,
  forgot: ([text]) => `Forgot ${quoted(text)}`,
  // 0.5.11: a forget asks first, on a card.
  asked_forget: (texts) => (texts.length === 1 ? `Asked before forgetting ${quoted(texts[0])}` : `Asked which of ${texts.length} memories to forget`),
  kept_memory: () => "Kept the memory, as asked",
  drafted_report_prefs: ([label]) => (label ? `Drafted a report setting: ${quoted(label)}` : "Drafted a report setting"),
  drafted_setup: ([title]) => (title ? `Offered a setup step: ${quoted(title)}` : "Changed how setup goes"),
  asked_helper: ([task]) => `Looked into ${quoted(task)} on its own`,
  noted: () => "Noted something",
  // 0.5.10 (the 60 s bar): a draft sent back, written again.
  redrafting: () => "Checking the answer and writing it again",
};

/** One finished step's line, from its key and arguments (ADR-0040 §10:
 * "Searched for “api” in sessions · 3 found"). */
export function stepWords(step: BotStepLineInfo): string {
  const said = STEP_WORDS[step.key]?.(step.args) ?? "Read your records";
  return step.count !== null && step.kind === "tool" ? `${said} · ${step.count} found` : said;
}

/** The steps the list shows: what read or delegated (the count "N steps"
 * counts the same), never the model's own thinking or its answer. */
export function shownStep(step: BotStepLineInfo): boolean {
  return step.kind === "tool" || step.kind === "sub" || step.kind === "note";
}
