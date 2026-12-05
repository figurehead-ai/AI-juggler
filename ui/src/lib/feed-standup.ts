/**
 * AJ-E3705 Part B (0.5.3 P0) — an app session's turns told the way a
 * developer says it at a stand-up, from the turn's facts (`facts.turn`,
 * read from its own transcript) and nothing else. The approved mock:
 * `AIJuggler-design-refs/story-feed-standup/`.
 *
 * - **Every clause is a fact code read, or the agent's own words.**
 * - **The lead** is the reply's first sentence made third person ("I
 *   rewrote the parser…" → "rewrote the parser…"), only when it reports a
 *   thing done: it starts with a past-tense verb, is under 90 characters
 *   and isn't a question. Otherwise the facts lead ("changed 4 files").
 * - **No title said twice:** when the lead holds every significant word
 *   of the session's title, the post starts with the verb and the title's
 *   chip moves to the post's meta line; otherwise "<chip>: <lead>".
 * - **The status at the end is code's:** Finished · Stopped halfway · Hit
 *   an error · Needs your call · (0.5.5 J18) "Stopped: hit its weekly
 *   limit (resets …)", its tool's own record, never "Finished".
 * - **One session's turns** are one post with a thread while each turn
 *   follows the last within 2 h (`lib/feed-rollup`; 0.5.5 J2 amends this
 *   part's one post a period: a clock boundary no longer splits a
 *   session); many sessions of one App, the rollup.
 * - **The fallback**, for a conversation whose transcript isn't read
 *   (Last messages off, the file gone): how long it was busy and when,
 *   honestly, and to open it.
 *
 * Pure: the tests hold every template to the banned phrases
 * (`feed-standup.test.ts`).
 */
import { clock } from "./time-words";
import { shippedClause } from "./feed-shipped";
import { limitName, limitStopSentence, limitStopWords } from "./limit-stop-words";
import type { StoryPart } from "./feed-story";
import type { FeedItemInfo } from "./ipc/feed";

type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;

const words = (text: string): StoryPart => ({ text });
const subject = (text: string): StoryPart => ({ text, chip: "subject" });

/** The lead's longest (the mock's rule). */
const LEAD_MAX = 90;

/** Past-tense verbs that don't end in "-ed" (a reply's usual ones). */
const IRREGULAR = new Set([
  "made", "wrote", "rewrote", "built", "rebuilt", "ran", "reran", "found", "put", "set", "kept", "left", "read", "took",
  "gave", "got", "did", "redid", "undid", "split", "cut", "sent", "spent", "brought", "caught", "chose", "dug", "drew",
  "fed", "felt", "fought", "held", "hid", "led", "lent", "lost", "meant", "met", "paid", "quit", "rode", "said", "saw",
  "shed", "shot", "shut", "sought", "sold", "spun", "stood", "stuck", "struck", "swapped", "swept", "taught", "told",
  "thought", "threw", "tore", "understood", "upheld", "went", "won", "wound", "withdrew", "began", "became",
]);

/** Words a title's match passes over. */
const STOP = new Set([
  "a", "an", "the", "and", "or", "of", "to", "in", "on", "for", "with", "it", "its", "my", "your", "this", "that", "is",
  "be", "so", "at", "by", "from", "into", "as", "up", "out", "new", "fix", "add",
]);

/** "-eed" words that are past only in these. */
const EED_PAST = new Set(["agreed", "freed", "guaranteed", "decreed", "refereed"]);

function isPast(word: string): boolean {
  const low = word.toLowerCase();
  if (IRREGULAR.has(low)) return true;
  if (low.endsWith("eed")) return EED_PAST.has(low);
  return low.length > 3 && low.endsWith("ed");
}

/** A sentence without its end mark. */
function bare(text: string): string {
  return text.trim().replace(/[.!…]+$/u, "").trim();
}

/** The agent's words quoted as a sentence: “Done.”; words cut short keep
 * their "…" (0.5.5 J18: a cut never reads as a whole sentence). */
function quote(text: string): string {
  const said = text.trim();
  return said.endsWith("…") ? `“${said}”` : `“${bare(said)}.”`;
}

function upperFirst(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** The reply's first sentence made third person, when it reports a thing
 * done ("I rewrote the date parser." → "rewrote the date parser"); `null`
 * otherwise (a question, a plan, too long, no past-tense verb first). */
export function doneLead(said: string | null | undefined): string | null {
  if (!said) return null;
  const text = said.trim();
  if (text.endsWith("?") || text.length >= LEAD_MAX) return null;
  // "I rewrote", "I've added", "We have moved", "Added": the subject goes.
  const match = /^(?:(?:I|We)(?:\s+(?:have|just|also|then))*\s+|(?:I|We)['’]ve\s+(?:(?:just|also)\s+)?)?([A-Za-z]+)\b(.*)$/u.exec(bare(text));
  if (!match) return null;
  const [, verb, rest] = match;
  if (!verb || !isPast(verb)) return null;
  // The agent's own words, said of it: "my" is "its".
  return `${verb.toLowerCase()}${rest ?? ""}`.replace(/\bmy\b/gu, "its").replace(/\bI['’]m\b/gu, "it's").replace(/\bI\b/gu, "it");
}

/** The title's words that matter (no stop words, at least two letters). */
function significant(title: string): string[] {
  return title
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word.length > 1 && !STOP.has(word));
}

/** Whether `lead` says every significant word of `title` (a plural
 * counts: "test" in "tests"). */
export function coversTitle(lead: string, title: string): boolean {
  const said = new Set(lead.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean));
  const wanted = significant(title);
  return wanted.length > 0 && wanted.every((word) => said.has(word) || said.has(`${word}s`) || said.has(word.replace(/s$/u, "")));
}

/** How a turn ended, by code (never the model): Stopped at a limit, Needs
 * your call, Hit an error, Stopped halfway, Finished. */
export type Status = "limit" | "asks" | "error" | "halfway" | "finished";

export function statusOf(item: Pick<FeedItemInfo, "kind" | "facts">): Status {
  const turn = item.facts.turn;
  // J18: its tool stopped it at a limit: never "Finished".
  if (turn?.limit) return "limit";
  if (turn?.question) return "asks";
  if (item.kind === "failed" || item.kind === "crashed" || turn?.failed_command || turn?.tests === "failed") return "error";
  if (turn?.not_done || turn?.undone) return "halfway";
  return "finished";
}

/** The status, as the post's last sentence. */
function statusWords(item: Pick<FeedItemInfo, "kind" | "facts">, now: number = Date.now()): string {
  const turn = item.facts.turn;
  switch (statusOf(item)) {
    case "limit":
      return turn?.limit ? limitStopSentence(turn.limit, now) : "";
    case "asks":
      return `Needs your call: “${turn?.question ?? ""}”`;
    case "error":
      if (turn?.failed_command) return `Hit an error: \`${turn.failed_command}\` failed.`;
      if (turn?.tests === "failed") return "Hit an error: its tests fail.";
      return `Hit an error and stopped${item.facts.detail ? ` (${item.facts.detail})` : ""}.`;
    case "halfway":
      return turn?.not_done ? `Stopped halfway: “${bare(turn.not_done)}.”` : "Stopped halfway: it put its change back.";
    default:
      return "Finished; nothing waits on you.";
  }
}

function plural(count: number, one: string, many = `${one}s`): string {
  return `${count} ${count === 1 ? one : many}`;
}

/** The tests, as the facts say: a run's result first, the count in the
 * agent's own words. */
function testsClause(turn: Turn): string | null {
  const count = turn.tests_count ?? null;
  switch (turn.tests) {
    case "passed":
      return count ? `all ${plural(count, "test")} pass` : "the tests pass";
    case "failed":
      return "the tests fail";
    case "not_run":
      return "the tests weren't run";
    default:
      return null;
  }
}

/** AJ-E3708: the agent's task list, as its tool keeps it ("2 of 3 tasks
 * done", "all 3 tasks done"); none when it keeps none. */
function tasksClause(turn: Turn): string | null {
  const tasks = turn.tasks;
  if (!tasks || tasks.total === 0) return null;
  if (tasks.done === tasks.total && tasks.total > 1) return `all ${plural(tasks.total, "task")} done`;
  return `${tasks.done} of ${plural(tasks.total, "task")} done`;
}

/** What the turn changed, its task list and its tests, as one clause ("4
 * files changed, and all 92 tests pass"); `withFiles` false when the lead
 * said the files. */
function factsClause(item: Pick<FeedItemInfo, "facts">, withFiles = true, withShipped = true): string | null {
  const turn = item.facts.turn;
  const files = item.facts.changes?.files ?? 0;
  const parts: string[] = [];
  // AJ-E3706: what it shipped, from its own commands, first.
  const shipped = withShipped ? shippedClause(turn?.shipped) : null;
  if (shipped) parts.push(shipped);
  if (withFiles && files > 0) parts.push(`${plural(files, "file")} changed`);
  if (withFiles && files === 0 && turn && turn.commands > 0 && !turn.failed_command && !turn.shipped) parts.push(`ran ${plural(turn.commands, "command")}, changed no files`);
  const tasks = turn ? tasksClause(turn) : null;
  if (tasks) parts.push(tasks);
  const tests = turn ? testsClause(turn) : null;
  if (tests) parts.push(tests);
  if (parts.length > 2) return `${parts.slice(0, -1).join(", ")}, and ${parts[parts.length - 1]}`;
  return parts.length > 0 ? parts.join(", and ") : null;
}

/** The facts lead when the reply's words don't lead: what changed, else
 * the reply quoted, else that the turn ended. */
function factsLead(item: Pick<FeedItemInfo, "facts">): { clause: string; files: boolean; shipped?: boolean } {
  const files = item.facts.changes?.files ?? 0;
  const turn = item.facts.turn;
  if (files > 0) return { clause: `changed ${plural(files, "file")}`, files: true };
  const said = turn?.said ? quote(turn.said) : null;
  if (said && !turn?.question) return { clause: `replied ${said}`, files: false };
  // AJ-E3706: what it shipped leads when nothing else does.
  const shipped = shippedClause(turn?.shipped);
  if (shipped) return { clause: shipped, files: false, shipped: true };
  return { clause: ENDED, files: false };
}

/** The facts lead's last resort. */
const ENDED = "ended a turn";

/** A turn's post: its story, and the title when it moves to the meta
 * line (the lead said it). */
export interface Told {
  /** The lead's parts (the AI summary's line replaces these only). */
  lead: StoryPart[];
  /** The facts and the status, after the lead. */
  rest: StoryPart[];
  /** The title, shown on the meta line as its chip (the lead said it). */
  meta: string | null;
}

/** J18: the turn's tool stopped it at a limit and nothing else leads (no
 * file changed, no reply, nothing shipped): the stop is its whole story. */
export function limitOnly(item: Pick<FeedItemInfo, "kind" | "facts">): boolean {
  return statusOf(item) === "limit" && doneLead(item.facts.turn?.said) === null && factsLead(item).clause === ENDED;
}

/** J18: a limit-only turn's lead ("stopped: hit its weekly limit (…)"). */
function stopClause(item: Pick<FeedItemInfo, "facts">, now: number): string {
  const limit = item.facts.turn?.limit;
  return limit ? `stopped: ${limitStopWords(limit, now)}` : ENDED;
}

/** One turn's post (AJ-E3705 Part B). */
export function turnStory(item: FeedItemInfo, now: number = Date.now()): Told {
  if (limitOnly(item)) {
    // J18: "<chip> stopped: hit its weekly limit (resets Thu 11:00 AM)."
    const clause = factsClause(item);
    return { lead: [subject(item.subject), words(` ${stopClause(item, now)}.`)], rest: clause ? [words(` ${upperFirst(clause)}.`)] : [], meta: null };
  }
  const said = doneLead(item.facts.turn?.said);
  const facts = said ? { clause: said, files: false } : factsLead(item);
  const covered = said !== null && item.subject !== "" && coversTitle(said, item.subject);
  const quoted = facts.clause.endsWith("”") && !("shipped" in facts && facts.shipped);
  const lead: StoryPart[] = covered ? [words(`${upperFirst(facts.clause)}.`)] : [subject(item.subject), words(`: ${facts.clause}${quoted ? "" : "."}`)];
  const clause = factsClause(item, !facts.files, !("shipped" in facts && facts.shipped));
  const rest = [words(`${clause ? ` ${upperFirst(clause)}.` : ""} ${statusWords(item, now)}`)];
  return { lead, rest, meta: covered ? item.subject : null };
}

/** A turn as a follow-up line under its session's post ("↳ 9:12 ·
 * Changed 6 files; the tests fail."). */
export function turnLine(item: FeedItemInfo, newest = false, now: number = Date.now()): StoryPart[] {
  const turn = item.facts.turn;
  // J18: a turn stopped at a limit, with nothing else to say: the stop.
  if (turn?.limit && limitOnly(item)) return [words(limitStopSentence(turn.limit, now))];
  // 0.5.3 H15: the thread's newest turn's question is its lead's status
  // ("Needs your call: …"); its own line says only that it stopped to ask.
  if (turn?.question) return [words(newest ? "Stopped to ask you." : `Asked you: “${turn.question}”`)];
  const said = doneLead(turn?.said);
  const head = said ?? factsLead(item);
  const text = typeof head === "string" ? head : head.clause;
  const clause = factsClause(item, typeof head === "string" || !head.files, typeof head === "string" || !head.shipped);
  const status = statusOf(item);
  const tail = status === "error" || status === "limit" ? ` ${statusWords(item, now)}` : status === "halfway" ? " Stopped halfway." : "";
  const end = text.endsWith("”") && (typeof head === "string" || !head.shipped) ? "" : ".";
  return [words(`${upperFirst(text)}${clause ? `; ${clause}` : ""}${clause ? "." : end}${tail}`)];
}

// ---- periods ---------------------------------------------------------------

const DAY_MS = 86_400_000;

function dayStart(ms: number): number {
  const day = new Date(ms);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/** The part of the day: overnight (0–5), morning, afternoon (12–17),
 * evening. */
function partOf(ms: number): "overnight" | "morning" | "afternoon" | "evening" {
  const hour = new Date(ms).getHours();
  return hour < 5 ? "overnight" : hour < 12 ? "morning" : hour < 17 ? "afternoon" : "evening";
}

/** A period's key: its day and its part. */
export function periodOf(ms: number): string {
  return `${dayStart(ms)}:${partOf(ms)}`;
}

/** A period in words: "this morning", "yesterday afternoon", "on Mon
 * evening", "on 3 Nov overnight". */
export function periodWords(ms: number, now: number = Date.now()): string {
  const part = partOf(ms);
  const day = dayStart(ms);
  const today = dayStart(now);
  if (day === today) return part === "overnight" ? "overnight" : part === "evening" ? "this evening" : `this ${part}`;
  if (day === today - DAY_MS) return part === "overnight" ? "overnight yesterday" : `yesterday ${part}`;
  const when = day > today - 7 * DAY_MS ? new Date(ms).toLocaleDateString([], { weekday: "short" }) : new Date(ms).toLocaleDateString([], { month: "short", day: "numeric" });
  return part === "overnight" ? `overnight on ${when}` : `on ${when} ${part}`;
}

/** A thread's post: "This morning, 3 turns on <chip>: <the first turn's
 * lead>. <the newest turn's status>". */
export function threadStory(post: FeedItemInfo, follow: readonly FeedItemInfo[], now: number = Date.now()): Told {
  const newest = follow[follow.length - 1] ?? post;
  const said = doneLead(post.facts.turn?.said);
  const first = limitOnly(post) ? stopClause(post, now) : (said ?? factsLead(post).clause);
  const lead = [words(`${upperFirst(periodWords(post.at_ms, now))}, ${follow.length + 1} turns on `), subject(post.subject), words(`: ${first}${first.endsWith("”") ? "" : "."}`)];
  // J18: the newest turn's status, unless the lead said it word for word.
  const status = statusWords(newest, now);
  const again = status.toLowerCase() === `${first}.`.toLowerCase();
  return { lead, rest: again ? [] : [words(` ${status}`)], meta: null };
}

// ---- the fallback ----------------------------------------------------------

/** "25 minutes", "1 hour 10 minutes", "3 hours". */
function longDuration(ms: number): string {
  const minutes = Math.max(1, Math.round(ms / 60_000));
  if (minutes < 60) return plural(minutes, "minute");
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return rest === 0 ? plural(hours, "hour") : `${plural(hours, "hour")} ${plural(rest, "minute")}`;
}

/** What the fallback ends on. */
const OPEN_TO_SEE = "Open it to see what changed.";

/** The honest fallback for a conversation whose transcript isn't read:
 * "<title> was busy for 25 minutes this morning. Open it to see what
 * changed."; when it began in an earlier period, when it was last busy
 * ("…was busy until 9:40 this morning."). Never "worked on". */
export function fallbackStory(item: FeedItemInfo, now: number = Date.now()): StoryPart[] {
  const duration = item.facts.duration_ms ?? null;
  const period = periodWords(item.at_ms, now);
  const within = duration !== null && duration >= 60_000 && periodOf(item.at_ms - duration) === periodOf(item.at_ms);
  // 0.5.3 H19: "was busy overnight, until 1:53 AM", not "until 1:53 AM overnight".
  const until = period.startsWith("overnight") ? `${period}, until ${clock(item.at_ms)}` : `until ${clock(item.at_ms)} ${period}`;
  const busy = within ? `was busy for ${longDuration(duration)} ${period}` : `was busy ${until}`;
  return [subject(item.subject || "A conversation"), words(` ${busy}. ${OPEN_TO_SEE}`)];
}

// ---- the rollup ------------------------------------------------------------

/** A session's state in a rollup's sentence, by code. */
function rolledState(item: FeedItemInfo): string {
  switch (statusOf(item)) {
    case "limit":
      return ` hit its ${item.facts.turn?.limit ? limitName(item.facts.turn.limit) : "usage limit"}`;
    case "asks":
      return " asks you";
    case "error":
      return " hit an error and stopped";
    case "halfway":
      return " stopped halfway";
    default:
      return item.facts.turn?.tests === "passed" ? " finished with its tests passing" : " finished";
  }
}

/** The approved rollup (many sessions of one App in its window):
 * "work-max had 3 sessions this morning: <chip> finished with its tests
 * passing, <chip> asks you, and <chip> hit an error and stopped." Up to
 * three named, then how many more. `open` opens each one's own thing. */
/** How many sessions a stand-up rollup's sentence names; the rest are
 * listed under it (0.5.3 H14: never named twice). */
export const ROLLUP_NAMED = 3;

export function rollupStory(who: string, heads: readonly FeedItemInfo[], now: number = Date.now()): StoryPart[] {
  // 0.5.5 J2: it counts and names sessions, so each conversation once (its
  // newest state), never one session's turns as two sessions.
  const seen = new Set<string>();
  const items = heads.filter((item) => {
    const own = item.coalesce ?? item.id;
    if (seen.has(own)) return false;
    seen.add(own);
    return true;
  });
  const shown = items.slice(0, ROLLUP_NAMED);
  const parts: StoryPart[] = [words(`${who} had ${plural(items.length, "session")} ${periodWords(items[0]!.at_ms, now)}: `)];
  shown.forEach((item, at) => {
    if (at > 0) parts.push(words(at === shown.length - 1 && items.length === shown.length ? ", and " : ", "));
    parts.push({ text: item.subject, chip: "subject", open: item });
    parts.push(words(rolledState(item)));
  });
  const more = items.length - shown.length;
  parts.push(words(more > 0 ? `, and ${plural(more, "more session")}.` : "."));
  return parts;
}

/** Whether an item is an app session's turn told from its facts. */
export function isTurnPost(item: Pick<FeedItemInfo, "kind" | "facts">): boolean {
  return item.kind === "finished" && item.facts.turn !== null && item.facts.turn !== undefined;
}
