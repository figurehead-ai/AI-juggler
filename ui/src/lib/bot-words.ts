/**
 * D-136 — every sentence Bot shows, written by code from the records'
 * own states and names, never from model text (ADR-0034 §6.6). English
 * for the window; the lead follows the question's language (English and
 * German in 0.5).
 *
 * **The lead's rule** (the maintainer's note on round 1): one clause per
 * state, each with its own count, counts in bold, "and" before the last.
 * Never one word for several states: "1 session asks you, 1 looks stuck,
 * and 1 task is blocked", never "3 are waiting on you".
 */
import { agoWords, clock, dayWords, minutes } from "./time-words";
import { cliAppName } from "./app-name";
import type { BotLang } from "../types/generated/BotLang";
import type { BotLooked } from "../types/generated/BotLooked";
import type { BotRowInfo } from "../types/generated/BotRowInfo";
import type { BotScope } from "../types/generated/BotScope";
import type { BotShortcut } from "../types/generated/BotShortcut";
import type { BotState } from "../types/generated/BotState";
import type { BotTally } from "../types/generated/BotTally";
import type { BotUnknown } from "../types/generated/BotUnknown";

/** A piece of a sentence; `strong` is shown bold. */
export interface Piece {
  text: string;
  strong?: boolean;
}

type Kind = BotRowInfo["kind"];

/** The order clauses and rows come in: what needs you first. */
const ORDER: BotState[] = ["asks_you", "stuck", "limit", "failed", "blocked", "in_review", "working", "idle", "parked", "background", "finished", "done", "ended", "ready", "todo", "cancelled"];

const NOUN: Record<BotLang, Record<Kind, [string, string]>> = {
  en: { session: ["session", "sessions"], task: ["task", "tasks"], account: ["account", "accounts"], memory: ["memory", "memories"], feed_item: ["post", "posts"], pool: ["pool", "pools"], app: ["App", "Apps"], project: ["project", "projects"] },
  de: { session: ["Sitzung", "Sitzungen"], task: ["Aufgabe", "Aufgaben"], account: ["Konto", "Konten"], memory: ["Erinnerung", "Erinnerungen"], feed_item: ["Beitrag", "Beiträge"], pool: ["Pool", "Pools"], app: ["App", "Apps"], project: ["Projekt", "Projekte"] },
};

/** Each state's verb phrase, one and many. */
const VERB_EN: Record<BotState, [string, string]> = {
  asks_you: ["asks you", "ask you"],
  stuck: ["looks stuck", "look stuck"],
  limit: ["reached its limit", "reached their limit"],
  failed: ["stopped with an error", "stopped with an error"],
  blocked: ["is blocked", "are blocked"],
  in_review: ["waits for review", "wait for review"],
  working: ["is working", "are working"],
  // 0.5.2 G45: open, between turns (the rail's Idle).
  idle: ["is idle", "are idle"],
  // 0.5.11: waits for its limit's reset; not open.
  parked: ["is parked until its limit resets", "are parked until their limit resets"],
  // 0.5.11: a live headless run: not open, and never ended while it runs.
  background: ["is running in the background", "are running in the background"],
  finished: ["finished", "finished"],
  ended: ["ended", "ended"],
  done: ["is done", "are done"],
  ready: ["is ready", "are ready"],
  todo: ["isn’t ready yet", "aren’t ready yet"],
  cancelled: ["was dropped", "were dropped"],
};
const VERB_DE: Record<BotState, [string, string]> = {
  asks_you: ["fragt dich", "fragen dich"],
  stuck: ["hängt fest", "hängen fest"],
  limit: ["ist am Limit", "sind am Limit"],
  failed: ["ist mit einem Fehler beendet", "sind mit einem Fehler beendet"],
  blocked: ["ist blockiert", "sind blockiert"],
  in_review: ["wartet auf Prüfung", "warten auf Prüfung"],
  working: ["arbeitet", "arbeiten"],
  idle: ["ist inaktiv", "sind inaktiv"],
  parked: ["ist bis zum Reset geparkt", "sind bis zum Reset geparkt"],
  background: ["läuft im Hintergrund", "laufen im Hintergrund"],
  finished: ["ist fertig", "sind fertig"],
  ended: ["wurde beendet", "wurden beendet"],
  done: ["ist erledigt", "sind erledigt"],
  ready: ["ist bereit", "sind bereit"],
  todo: ["ist noch nicht bereit", "sind noch nicht bereit"],
  cancelled: ["wurde verworfen", "wurden verworfen"],
};
/** A task that is working is "in progress". */
const TASK_WORKING: Record<BotLang, [string, string]> = { en: ["is in progress", "are in progress"], de: ["ist in Arbeit", "sind in Arbeit"] };

const FOUND: Record<BotLang, string> = { en: "Here’s what I found", de: "Das habe ich gefunden" };
const ABOUT: Record<BotLang, string> = { en: "about", de: "zu" };
const AND: Record<BotLang, string> = { en: "and", de: "und" };
const NOTHING: Record<BotLang, string> = { en: "I found nothing that matches right now.", de: "Dazu habe ich gerade nichts gefunden." };

/** The state a row's lead counts: how it stood when asked. */
function leadState(row: BotRowInfo): BotState | null {
  return row.then_state ?? row.state;
}

/** The lead sentence, by code: one clause per state. It counts every
 * match (`tallies`, kept with the turn) when it has them, so its numbers
 * agree with "and n more" (the 0.5 walk's F-04); a turn kept before them
 * counts its rows. */
export function lead(rows: readonly BotRowInfo[], lang: BotLang, about?: BotScope | null, tallies?: readonly BotTally[]): Piece[] {
  if (rows.length === 0) return [{ text: NOTHING[lang] }];
  const groups = new Map<string, { kind: Kind; state: BotState | null; n: number }>();
  const add = (kind: Kind, state: BotState | null, n: number) => {
    const key = `${kind}:${state ?? "-"}`;
    const group = groups.get(key) ?? { kind, state, n: 0 };
    group.n += n;
    groups.set(key, group);
  };
  if (tallies && tallies.length > 0) for (const t of tallies) add(t.kind, t.state, t.n);
  else for (const row of rows) add(row.kind, leadState(row), 1);
  const rank = (state: BotState | null) => (state === null ? ORDER.length : ORDER.indexOf(state));
  const kindRank = (kind: Kind) => ["session", "task", "account", "memory"].indexOf(kind);
  const ordered = [...groups.values()].sort((a, b) => rank(a.state) - rank(b.state) || kindRank(a.kind) - kindRank(b.kind));
  const named = new Set<Kind>();
  const clauses: Piece[][] = ordered.map((group) => {
    const many = group.n === 1 ? 0 : 1;
    const noun = NOUN[lang][group.kind][many];
    const count = named.has(group.kind) ? `${group.n}` : `${group.n} ${noun}`;
    named.add(group.kind);
    if (group.state === null) return [{ text: count, strong: true }];
    const verb = group.kind === "task" && group.state === "working" ? TASK_WORKING[lang][many] : (lang === "de" ? VERB_DE : VERB_EN)[group.state][many];
    return [{ text: count, strong: true }, { text: ` ${verb}` }];
  });
  const head: Piece[] = about ? [{ text: `${FOUND[lang]} ${ABOUT[lang]} ` }, { text: `“${about.name}”`, strong: true }, { text: ": " }] : [{ text: `${FOUND[lang]}: ` }];
  const out: Piece[] = [...head];
  clauses.forEach((clause, i) => {
    if (i > 0) {
      const last = i === clauses.length - 1;
      const comma = clauses.length > 2 && lang === "en" ? "," : "";
      out.push({ text: last ? `${comma} ${AND[lang]} ` : ", " });
    }
    out.push(...clause);
  });
  out.push({ text: "." });
  return out;
}

/** The lead as plain words (tests, the screen reader's announcement). */
export function leadText(pieces: readonly Piece[]): string {
  return pieces.map((p) => p.text).join("");
}

/** A row's state in the status column. */
export const STATE_WORDS: Record<BotState, string> = {
  asks_you: "Asks you",
  stuck: "Looks stuck",
  limit: "Limit reached",
  failed: "Stopped with an error",
  blocked: "Blocked",
  in_review: "Waits for review",
  working: "Working",
  idle: "Idle",
  parked: "Parked",
  background: "In the background",
  finished: "Finished",
  ended: "Ended",
  done: "Done",
  ready: "Ready",
  todo: "Not ready yet",
  cancelled: "Dropped",
};

/** The level a state's words are drawn at (D-117: amber only for what needs you). */
export function stateLevel(state: BotState | null): 0 | 1 | 2 {
  return state === "asks_you" || state === "stuck" || state === "limit" ? 2 : state === "failed" ? 1 : 0;
}

/** The second line under a row's state: how long, or when. */
export function stateSub(row: BotRowInfo, now: number): string {
  if (row.kind === "account") return row.resets_at_ms ? `resets ${resetDay(row.resets_at_ms, now)}` : "";
  if (row.kind === "memory") return row.at_ms && !row.noticed ? `you said, ${agoWords(row.at_ms, now)}` : "";
  const at = row.at_ms ?? 0;
  switch (row.state) {
    case "asks_you":
      return at ? `waiting ${minutes(at, now)}` : "";
    case "stuck":
      return at ? `no output ${minutes(at, now)}` : "";
    case "working":
      return at ? minutes(at, now) : "";
    case "blocked":
      return row.blocked_by ? `waiting on ${row.blocked_by} ${row.blocked_by === 1 ? "task" : "tasks"}` : at ? whenShort(at, now) : "";
    default:
      return at ? whenShort(at, now) : "";
  }
}

/** "14:32", "yesterday 16:20", or the day. */
function whenShort(ms: number, now: number): string {
  const day = dayWords(ms, now);
  if (day === "Today") return clock(ms);
  if (day === "Yesterday") return `yesterday ${clock(ms)}`;
  return day;
}

function resetDay(ms: number, now: number): string {
  const day = dayWords(ms, now);
  if (day === "Today") return clock(ms);
  if (day === "Yesterday") return clock(ms);
  return new Date(ms).toLocaleDateString([], { weekday: "short" });
}

/** "Session · Agent app one · shop", "Task · Release pool · builder-2". */
export function rowPlace(row: BotRowInfo): string {
  if (row.kind === "session") {
    const app = row.desktop ? (row.app_label ?? "Desktop app") : cliAppName(row.provider ?? "", row.app_label);
    return ["Session", app, row.project].filter(Boolean).join(" · ");
  }
  if (row.kind === "task") return ["Task", row.pool, row.holder].filter(Boolean).join(" · ");
  // AJ-E3832 G9: something the user told Bot, in their own words.
  // 0.5.11 (item 7): a habit Bot noticed, never the user's own note.
  if (row.kind === "memory") return row.noticed ? "What Bot remembers · Bot noticed" : row.about ? `What Bot remembers · your name for ${row.about}` : "What Bot remembers · your note";
  // 0.5.5 J22: a pool, an App or a project a count named: its kind.
  if (row.kind === "pool") return "Pool";
  if (row.kind === "app") return "App";
  if (row.kind === "project") return "Project";
  // AJ-E3875: an Account signed in through several apps or profiles names them.
  const through = row.folder_names && row.folder_names.length > 1 ? `through ${row.folder_names.join(", ")}` : null;
  return ["Account", row.window === "weekly" ? "this week" : row.window === "five_hour" ? "5-hour window" : null, through].filter(Boolean).join(" · ");
}

/** What a row's link opens, for its label ("Open web’s page"). */
export function rowLabel(row: BotRowInfo, now: number): string {
  const state = row.state ? STATE_WORDS[row.state] : row.used_percent !== null ? `${row.used_percent} % used` : "";
  const gone = row.gone ? "No longer here" : "";
  const shown = `${row.name_hidden ? "A record with a hidden name" : row.title || "A record"} ${rowPlace(row)}`;
  return [shown, gone || state, stateSub(row, now)].filter(Boolean).join(", ");
}

/** 0.5.5 J16, J21: what a count counted ("every account"), by its kind. */
const COUNTED: Record<string, string> = {
  accounts: "every account",
  sessions: "every session",
  tasks: "every task",
  records: "every session and task",
  apps: "every App",
  projects: "every project",
  pools: "every pool",
  watches: "every watch",
  reminders: "every reminder",
  moves: "every move",
  processes: "every process",
  macs: "every paired computer",
};

/** "as of 10:42", or "as of yesterday 10:42" on another day. */
function asOf(atMs: number, now: number): string {
  const day = dayWords(atMs, now);
  if (day === "Today") return `as of ${clock(atMs)}`;
  return `as of ${day === "Yesterday" ? "yesterday" : day} ${clock(atMs)}`;
}

/** The words after "Looked at ·". */
export function lookedWords(looked: BotLooked, atMs: number, now: number): string {
  // 0.5.5 J16: a count says what it counted and as of when, never an age.
  if (looked.reach === "counted") {
    const what = looked.scope ? scopeWords(looked.scope, true) : (COUNTED[looked.counted ?? ""] ?? "every record");
    return `${what} · ${asOf(atMs, now)}`;
  }
  const when = now - atMs < 90_000 ? "just now" : agoWords(atMs, now);
  const scope = looked.scope;
  const memory = looked.memories > 0 ? `, and ${looked.memories === 1 ? "1 memory" : `${looked.memories} memories`}` : "";
  let what: string;
  switch (looked.reach) {
    case "scope":
    case "subject":
      what = scope ? scopeWords(scope, looked.reach === "scope") : "every session, task and pool";
      break;
    case "accounts":
      what = "every account";
      break;
    case "searched":
      return "sessions, tasks, pools and usage";
    case "run": {
      // ADR-0040 §10: the loop's own reads, counted by code.
      const records = looked.records ?? 0;
      const steps = looked.steps ?? 0;
      what = `${records === 1 ? "1 record" : `${records} records`} in ${steps === 1 ? "1 step" : `${steps} steps`}`;
      break;
    }
    default:
      what = "every session, task and pool";
  }
  return `${what}${memory} · ${when}`;
}

/** "api only", "every session in Agent app one", "shop", "the session api". */
function scopeWords(scope: BotScope, chip: boolean): string {
  switch (scope.kind) {
    case "session":
      return chip ? `${scope.name} only` : `the session ${scope.name}`;
    case "app":
      return `every session in ${scope.name}`;
    case "project":
      return scope.name;
    case "pool":
      return `every task in ${scope.name}`;
    case "account":
      return `${scope.name}’s usage`;
    default:
      return scope.name;
  }
}

/** "I don't know" (the bold part first, then why). */
export function unknownWords(unknown: BotUnknown): { strong: string; rest: string } {
  switch (unknown) {
    case "nothing_found":
      return { strong: "I don’t know:", rest: " I couldn’t find anything about that in AI Juggler." };
    case "test_durations":
      return { strong: "I don’t know.", rest: " AI Juggler doesn’t record how long tests take." };
    case "test_results":
      return { strong: "I don’t know.", rest: " AI Juggler doesn’t record a session’s test results." };
    case "costs":
      return { strong: "I don’t know.", rest: " I don’t see costs; Usage shows them." };
    case "authors":
      return { strong: "I don’t know.", rest: " AI Juggler doesn’t record who wrote what." };
    default:
      return { strong: "I don’t know.", rest: "" };
  }
}

/** 0.5.7: never a refusal box. A turn kept as "unverified" before
 * 0.5.7 says what Bot found, as a question's loop now ends. */
export function foundLead(lang: BotLang, any: boolean): string {
  return any ? `${FOUND[lang]}:` : NOTHING[lang];
}

/** What the nearest record is, under "I don't know". */
export function nearestWords(unknown: BotUnknown, row: BotRowInfo): { lead: string; name: string; tail: string } {
  const what: Record<BotUnknown, string> = {
    nothing_found: "",
    test_durations: "its test times",
    test_results: "its test results",
    costs: "its costs",
    authors: "who wrote it",
    unverified: "",
  };
  return { lead: "The nearest record is about the ", name: `${row.kind} “${row.title}”`, tail: `, not ${what[unknown]}:` };
}

/** A shortcut to the screen that already answers it (no AI needed). */
export const SHORTCUTS: Record<BotShortcut, { title: string; where: string }> = {
  needs_me: { title: "What needs me", where: "Needs you, in the rail" },
  finished_today: { title: "What finished today", where: "Home, filtered to Finished" },
  // 0.5.8: the title stays (Search looks it up: each Account's usage);
  // on Home the room shows under each app on the Your apps card.
  runway: { title: "Room left per account", where: "Your apps, on Home" },
  running: { title: "What’s running", where: "Open now" },
  usage: { title: "Usage", where: "Every account’s usage and costs" },
  memory: { title: "What Bot remembers", where: "See, edit or forget it in Memory" },
  // 0.5.9 (must 66, the maintainer's complaint: an answer on how often
  // reports come must say the times can be changed): the link says how.
  how_reports: { title: "How Bot reports", where: "Its times and settings in Memory; tell Bot to change them" },
};

export { HELP, OUT_OF_SCOPE, WORDS } from "./bot-ui-words";
export { CLEAR_AND_BACKUPS, FORGET_AND_BACKUPS } from "./bot-backup-words";

/** The day a divider names: "Today", "Yesterday", or the date. */
export function dayDivider(ms: number, now: number): string {
  return dayWords(ms, now);
}

/** The day key two turns share when they're on the same local day. */
export function dayKey(ms: number): string {
  const d = new Date(ms);
  return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
}
