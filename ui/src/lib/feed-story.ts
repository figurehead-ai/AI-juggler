/**
 * AJ-E3713 R2, R4 — Home's feed as posts that tell the story: who the
 * post is by (an App, by its own icon and name, or AI Juggler for what it
 * did and saw), a 1–3 sentence story from the stored facts with the
 * things it names as chips, what it can show beside the words (a switch's
 * before → after, the agent's own reply, the room an Account has left,
 * the files and lines a session's turns changed),
 * and its follow-ups as a thread ("↳ 2 min later · finished").
 *
 * Every story is a template over facts (a): it says only what a journal
 * kept, never "Resolved: …" or a log line. D-149's feed-line job may
 * supply the story instead once its verdict passes (AJ-E3831, "pick,
 * don't write"): `setStorySource` is that seam; whatever it gives back
 * must be parts of the same shape, and without it (no AI) the template's
 * story still shows.
 */
import { appName, cliAppWord, desktopAppWord, profileWords, type ProfileSource } from "./app-name";
import { toolSpec } from "./tools";
import { clock } from "./time-words";
import { durationWords } from "./feed-words";
import { fidelityWords } from "./switch-words";
import { endFactsWords, gapSentence } from "./feed-gap-words";
import { fallbackStory, isTurnPost, turnLine, turnStory } from "./feed-standup";
import { commitsStory, noteOf, prStory } from "./feed-shipped";
import type { FeedItemInfo } from "./ipc/feed";
import { namedChange, reportWords } from "./feed-kind-words";

/** A story in parts: a `chip` names a thing (it opens it: the item's
 * own, or its pool); `strong` is a measured number. */
export interface StoryPart {
  text: string;
  chip?: "subject" | "pool";
  strong?: boolean;
  /** A chip that opens another item's thing than the post's (a rollup
   * names each session it holds). */
  open?: FeedItemInfo;
}

const words = (text: string): StoryPart => ({ text });
const subject = (text: string): StoryPart => ({ text, chip: "subject" });
const pool = (text: string): StoryPart => ({ text, chip: "pool" });
const num = (text: string): StoryPart => ({ text, strong: true });

/** A post's author: an App (its own icon), or AI Juggler (its mark). */
export interface PostAuthor {
  kind: "app" | "juggler";
  /** The App's word ("Claude app", "Codex CLI"), or "AI Juggler". */
  name: string;
  /** The App's profile or folder ("work-max"), after the name. */
  place: string | null;
}

/** An App's word, from its tool, as every list names it. */
function appWord(provider: string, desktop: boolean): string {
  if (!desktop) return cliAppWord(provider);
  const app = toolSpec(provider).desktop_app;
  return app ? desktopAppWord(app, provider) : cliAppWord(provider);
}

/** Who a post is by: a session's App, else AI Juggler, which tells what
 * the pools, the Accounts and This Mac did (the mock's own posts). */
export function postAuthor(item: Pick<FeedItemInfo, "author" | "kind">, known?: readonly ProfileSource[] | null): PostAuthor {
  const { author } = item;
  // H16: the profile in the rail's words ("Work Max"), never its folder's id.
  if (author.kind === "app" && author.provider) return { kind: "app", name: appWord(author.provider, author.desktop), place: profileWords(author.app, author.folder_label, known) };
  return { kind: "juggler", name: "AI Juggler", place: null };
}

/** An App named in a sentence ("Claude Code CLI · Work Max"). */
function appWords(provider: string | null, label: string | null): string {
  if (!provider) return label ?? "another app";
  return appName(cliAppWord(provider), label);
}

/** Who did it, as the story starts: the App's word, or the agent. */
function actor(item: FeedItemInfo): string {
  const { author } = item;
  if (author.kind === "agent") return author.name ?? "An agent";
  if (author.kind === "app" && author.provider) return appWord(author.provider, author.desktop);
  if (author.kind === "you") return "You";
  return "AI Juggler";
}

function windowWords(window: string | null): string {
  return window ? `its ${window} window` : "its usage window";
}

function after(ms: number | null): string {
  return ms ? ` after ${durationWords(ms)}` : "";
}

/** "in web-app" when the item names its project. */
function inProject(item: FeedItemInfo): string {
  return item.facts.project ? ` in ${item.facts.project}` : "";
}

const ANSWERED: Record<string, string> = {
  asks: " — it's moving again.",
  stuck: " got going again.",
  limit: " has room again and carries on.",
  signin: " is signed in again and carries on.",
};

/** A need settled, told as what came of it ("You answered X — it's
 * moving again"), never "Resolved: …". */
function settled(item: FeedItemInfo): StoryPart[] {
  const need = item.facts.need ?? "";
  if (!item.subject) return [words(`Something that needed you is settled${item.facts.line ? `: ${item.facts.line}` : ""}.`)];
  if (need === "asks") return [words("You answered "), subject(item.subject), words(ANSWERED.asks!)];
  return [subject(item.subject), words(ANSWERED[need] ?? " no longer needs you.")];
}

/** What a switch took along, by its fidelity label (deep/09 §H6); the
 * label's code ("F1") is never shown (0.5.5 smoke walk). */
const CARRIED: Record<string, string> = {
  full: " It took the whole conversation along.",
  F0: " It took handover notes along.",
  F1: " It took the full story along, as a fresh start.",
  F2: " It took the same conversation along; a check on it failed.",
  F3: " It took the same conversation along.",
  F4: " It carries on exactly where it was.",
};

/** A switch: the conversation is copied, so it never says "moved" (the
 * 0.5.0 walk, F9); a switch back takes the original back. */
function switched(item: FeedItemInfo): StoryPart[] {
  const { facts } = item;
  const to = appWords(facts.to_provider, facts.to_label);
  if (item.kind === "switch_failed") return [words("AI Juggler couldn't copy "), subject(item.subject), words(` to ${to}${facts.detail ? ` (${facts.detail})` : ""}. The original is untouched.`)];
  if (facts.mechanism === "native-resume") return [subject(item.subject), words(` is back in ${to}.`)];
  const carried = facts.fidelity ? CARRIED[facts.fidelity] ?? ` It carried: ${fidelityWords(facts.fidelity)}.` : "";
  // AJ-E3704 G2: how long it took, only when its finish was measured.
  const took = facts.duration_ms !== null ? ` in ${durationWords(facts.duration_ms)}` : "";
  return [subject(item.subject), words(` carries on in ${to}: AI Juggler copied it over from ${appWords(facts.from_provider, facts.from_label)}${took}.${carried}`)];
}

function usage(item: FeedItemInfo): StoryPart[] {
  const { facts } = item;
  const who = item.author.name || item.subject || "An Account";
  const resets = facts.resets_at_ms ? ` It resets at ${clock(facts.resets_at_ms)}` : "";
  const sessions = facts.sessions ? `${resets ? ", and" : " Right now"} ${facts.sessions} ${facts.sessions === 1 ? "session uses" : "sessions use"} it` : "";
  const tail = resets || sessions ? `${resets}${sessions}.` : "";
  switch (item.kind) {
    case "quota":
      return facts.meter === null
        ? [words(`${who} is running low on ${windowWords(facts.window)}.${tail}`)]
        : [words(`${who} has `), num(`${facts.meter}%`), words(` of ${windowWords(facts.window)} left.${tail}`)];
    case "credits":
      return [words(`${who} used ${windowWords(facts.window)}; credits carry on${facts.credits ? ` (${facts.credits})` : ""}.`)];
    case "reset":
      return [words(`${who} has room again: ${windowWords(facts.window)} reset.${facts.sessions ? ` ${facts.sessions} ${facts.sessions === 1 ? "session" : "sessions"} can switch back.` : ""}`)];
    case "runway":
      return runway(item, who);
    default:
      return [words(facts.line ?? `${who} changed.`)];
  }
}

/** AJ-E3704 G3 (W4, W5): a runway crossing, when the room dropped: its
 * measured share (or "about" for an estimate), or out of room. When it
 * resets is the room bar's, beside it, never said again on each line. */
function runway(item: FeedItemInfo, who: string): StoryPart[] {
  return [words(`${who} `), ...(gapSentence(item) ?? [])];
}

/** AJ-E3704 G6 (W10): a day's usage, in one quiet line. */
function usageDay(item: FeedItemInfo): StoryPart[] {
  return gapSentence(item) ?? [];
}

/** AJ-E3704 G7 (S12): what an ending left, after its story. */
function withEnd(item: FeedItemInfo, parts: StoryPart[]): StoryPart[] {
  const end = endFactsWords(item.facts);
  return end ? [...parts, words(` ${end}`)] : parts;
}

const MESSAGE: Record<string, string> = {
  handoff: " handed work over in ",
  question: " asked a question in ",
  status: " said where things stand in ",
  review_request: " asked for a review in ",
};

/** A pool's work, told from the pool ("In the X pool, Planner …"). */
function pooled(item: FeedItemInfo): StoryPart[] {
  const { facts } = item;
  const lead = facts.pool ? [words("In the "), pool(facts.pool), words(" pool, ")] : [];
  const who = item.author.kind === "agent" ? (item.author.name ?? "an agent") : null;
  const lower = (parts: StoryPart[]) => (lead.length > 0 && parts[0] && !parts[0].chip ? [{ ...parts[0], text: parts[0].text.charAt(0).toLowerCase() + parts[0].text.slice(1) }, ...parts.slice(1)] : parts);
  switch (item.kind) {
    case "message":
      return [...lead, words(`${who ?? "an agent"}${MESSAGE[facts.change ?? ""] ?? " wrote in "}`), subject(item.subject), words(".")];
    case "task_done":
      return [...lead, ...lower(who ? [words(`${who} finished the task `), subject(item.subject), words(".")] : [words("the task "), subject(item.subject), words(" is done.")])];
    case "task_review":
      return [...lead, ...lower([words("the task "), subject(item.subject), words(` is waiting for your review${who ? ` from ${who}` : ""}.`)])];
    default:
      return [...lead, ...lower([words("the task "), subject(item.subject), words(` is blocked${facts.change ? ` (${facts.change})` : ""}.`)])];
  }
}

/** A session's endings and marks, told from their facts. */
const SESSION_STORIES: Record<string, (item: FeedItemInfo, who: string) => StoryPart[]> = {
  // AJ-E3705 Part B: an app session's turn, told from its facts as at a
  // stand-up (`lib/feed-standup`); a session's ending, as before.
  finished: (item, who) => isTurnPost(item) ? standup(item) : withEnd(item, [words(`${who} finished `), subject(item.subject), words(`${inProject(item)}${item.facts.duration_ms ? ` in ${durationWords(item.facts.duration_ms)}` : ""}.`)]),
  failed: (item, who) => withEnd(item, [words(`${who} hit an error on `), subject(item.subject), words(` and stopped${item.facts.detail ? ` (${item.facts.detail})` : ""}${after(item.facts.duration_ms)}.`)]),
  crashed: (item, who) => withEnd(item, [subject(item.subject), words(` crashed in ${who}${item.facts.detail ? ` (${item.facts.detail})` : ""}${after(item.facts.duration_ms)}.`)]),
  ended: (item) => withEnd(item, [subject(item.subject), words(` ended when AI Juggler quit${after(item.facts.duration_ms)}.`)]),
  restarted: (item) => [words("AI Juggler restarted "), subject(item.subject), words(` after it crashed${item.facts.attempt && item.facts.tries ? ` (try ${item.facts.attempt} of ${item.facts.tries})` : ""}.`)],
  stopped: (item) => withEnd(item, [words("You stopped "), subject(item.subject), words(`${after(item.facts.duration_ms)}.`)]),
  reviewed: (item) => [words("You looked over "), subject(item.subject), words(" and marked it reviewed.")],
  archived: (item) => [words("You archived "), subject(item.subject), words(".")],
  // The honest fallback: how long it was busy and when, never "worked on".
  worked: (item) => fallbackStory(item),
};

/** A turn's stand-up story whole (its lead, its facts and status). */
function standup(item: FeedItemInfo): StoryPart[] {
  const told = turnStory(item);
  return [...told.lead, ...told.rest];
}

/** Every other kind's story, by kind. */
const STORIES: Record<string, (item: FeedItemInfo) => StoryPart[]> = {
  answered: settled,
  switch: switched,
  switch_failed: switched,
  quota: usage,
  credits: usage,
  reset: usage,
  renewal: usage,
  runway: usage,
  usage_day: usageDay,
  message: pooled,
  task_done: pooled,
  task_review: pooled,
  task_blocked: pooled,
  // AJ-E3706: a folder's commits at a session's end (a pull request's
  // card is told in `templateStory`, with its later states).
  commits: commitsStory,
  watch: (item) => (item.facts.told && item.subject ? [subject(item.subject), words(` ${item.facts.told} — your watch.`)] : [words(`${item.facts.line ?? "A watch you set was met"} — your watch.`)]),
};

/** The template's story of one item (R4: no AI, still a story); `later`
 * is its card's follow-ups (a pull request's later states). */
export function templateStory(item: FeedItemInfo, later: readonly FeedItemInfo[] = []): StoryPart[] {
  const session = SESSION_STORIES[item.kind];
  if (session) return session(item, actor(item));
  if (item.kind === "pr") return prStory(item, actor(item), later);
  const other = STORIES[item.kind];
  // AI Juggler's own notices (This Mac, keep alive, an update, an app
  // found): the line it wrote from the same facts.
  if (item.kind === "bot_report") return [words(`${reportWords(item)}.`)];
  return other ? other(item) : [words(item.facts.line ?? `${namedChange(item)}.`)];
}

/** D-149's feed-line job (AJ-E3831): a story for an item, once its
 * verdict passes; `null` keeps the template's. */
export type StorySource = (item: FeedItemInfo) => StoryPart[] | null;

let source: StorySource | null = null;

/** Sets (or clears) the story source; AJ-E3831 calls it when its feed
 * job's verdict passes, and with `null` when it doesn't. */
export function setStorySource(next: StorySource | null): void {
  source = next;
}

/** A post's story: the job's when it gives one that names the same
 * thing, else the template's (told with its card's follow-ups, `later`). */
export function story(item: FeedItemInfo, later: readonly FeedItemInfo[] = []): StoryPart[] {
  const picked = source?.(item) ?? null;
  // A picked story must still name the item's thing (stories from facts
  // only, the usability answer's watch-for): one that doesn't is dropped.
  if (picked && picked.length > 0 && (!item.subject || picked.some((part) => part.chip === "subject" && part.text === item.subject))) return picked;
  return templateStory(item, later);
}

/** A story as one string (an accessible name, a test). */
export function storyText(parts: readonly StoryPart[]): string {
  return parts.map((part) => part.text).join("");
}

/** What a post shows beside its words, from its facts only. */
export type Attachment =
  | { kind: "switch"; from: { label: string; provider: string | null }; to: { label: string; provider: string | null } }
  | { kind: "quote"; text: string; who: string }
  | { kind: "usage"; left: number; window: string | null; resetsAt: number | null }
  | Changes;

/** AJ-E3713 R6a: the diff stat: the files the turns changed (each once)
 * and, when every call said, the lines added and removed. From each
 * turn's own edit and write calls (`facts.changes`), never git. */
export interface Changes {
  kind: "changes";
  files: number;
  /** Their names, first changed first (the hover's list). */
  names: string[];
  /** `null`: a call didn't say (files only). */
  added: number | null;
  removed: number | null;
}

/** The diff stat of `items` (a post and its follow-ups, or a rollup's
 * things): each turn once (two items can tell one turn), files once by
 * name when every turn listed them all, lines summed only when every turn
 * counted them (a sum that leaves a change out would claim less). */
export function changesOf(items: readonly FeedItemInfo[]): Changes | null {
  const turns = new Map<string, NonNullable<FeedItemInfo["facts"]["changes"]>>();
  for (const item of items) {
    const changes = item.facts.changes;
    if (changes && changes.files > 0 && !turns.has(changes.turn)) turns.set(changes.turn, changes);
  }
  const all = [...turns.values()];
  if (all.length === 0) return null;
  const listed = all.every((one) => one.names.length === one.files);
  const names = [...new Set(all.flatMap((one) => one.names))];
  const counted = all.every((one) => one.added !== null && one.removed !== null);
  const sum = (pick: (one: (typeof all)[number]) => number | null) => all.reduce((total, one) => total + (pick(one) ?? 0), 0);
  return {
    kind: "changes",
    files: listed ? names.length : sum((one) => one.files),
    names,
    added: counted ? sum((one) => one.added) : null,
    removed: counted ? sum((one) => one.removed) : null,
  };
}

/** A post's attachment, when its facts carry one; `follow` are its
 * thread's follow-ups (their turns count in its diff stat). */
export function attachmentOf(item: FeedItemInfo, follow: readonly FeedItemInfo[] = []): Attachment | null {
  const { facts } = item;
  if ((item.kind === "switch" || item.kind === "switch_failed") && facts.from_provider && facts.to_provider) {
    return { kind: "switch", from: { label: appWords(facts.from_provider, facts.from_label), provider: facts.from_provider }, to: { label: appWords(facts.to_provider, facts.to_label), provider: facts.to_provider } };
  }
  if (facts.quote) return { kind: "quote", text: facts.quote, who: item.kind === "message" ? `${item.author.name ?? "The agent"}'s words` : `${actor(item)}'s last reply` };
  // AJ-E3706 (G5): a task's closing note, its agent's own words.
  const note = noteOf(item);
  if (note) return note;
  const changes = changesOf([item, ...follow]);
  if (changes) return changes;
  if ((item.kind === "quota" || item.kind === "credits" || item.kind === "runway") && facts.meter !== null) return { kind: "usage", left: facts.meter, window: facts.window, resetsAt: facts.resets_at_ms };
  return null;
}

/** AJ-E3708 R2: a turn post's excerpt of the agent's own words (its
 * opening, a caveat it states, git's line), quoted beside the story as the
 * mock's "last reply", unless the story already quotes those very words
 * (an answer's "replied “…”", a question's "Needs your call: “…”"), or
 * the turn stopped at a limit (its story says the stop). */
export function excerptOf(item: FeedItemInfo, parts: readonly StoryPart[]): Attachment | null {
  // 0.5.5 J18: a turn its tool stopped at a limit has no last reply: the
  // story says the stop, never words said on the way as the turn's answer.
  if (item.facts.turn?.limit) return null;
  const text = item.facts.turn?.excerpt?.trim();
  if (!text) return null;
  const told = storyText(parts);
  if (!text.includes("\n") && told.includes(text.replace(/[.!?…]+$/u, ""))) return null;
  return { kind: "quote", text, who: `${actor(item)}'s last reply` };
}

/** A follow-up's lead: "↳ 2 min later", from the post's own time. */
export function laterWords(at: number, from: number): string {
  const gap = Math.max(0, at - from);
  if (gap < 60_000) return "↳ moments later";
  return `↳ ${durationWords(gap)} later`;
}

/** A follow-up's words: what came next for the same thing, short. */
export function followUp(item: FeedItemInfo, newest = false): StoryPart[] {
  const { facts } = item;
  switch (item.kind) {
    case "finished":
      if (isTurnPost(item)) return turnLine(item, newest);
      return [subject(item.subject), words(` finished${facts.duration_ms ? ` in ${durationWords(facts.duration_ms)}` : ""}.`)];
    case "failed":
      return [subject(item.subject), words(` stopped with an error${facts.detail ? ` (${facts.detail})` : ""}.`)];
    case "crashed":
      return [subject(item.subject), words(" crashed.")];
    case "restarted":
      return [words(`AI Juggler restarted it${facts.attempt && facts.tries ? ` (try ${facts.attempt} of ${facts.tries})` : ""}.`)];
    case "reviewed":
      return [words("You marked it reviewed.")];
    case "archived":
      return [words("You archived it.")];
    case "stopped":
      return [words("You stopped it.")];
    default:
      return templateStory(item);
  }
}
