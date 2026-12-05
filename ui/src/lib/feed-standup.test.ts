/**
 * AJ-E3705 Part B (0.5.3 P0) — posts read like a stand-up, never a log
 * line. Over the lab's kind of data (the Claude app's Code-tab sessions:
 * a done report, a thread of turns, an answer, a question, an error, a
 * session stopped halfway, a rollup, the fallback) and every kind the
 * feed has, every template's output is held to the banned phrases:
 * "worked on", "was active", "activity in", "was busy" (but in the
 * fallback's exact form), and a title said with no verb or fact.
 * And the rules the approved mock (`story-feed-standup`) sets: the lead,
 * the title said once (both branches), the code's status, the periods.
 */
import { describe, expect, it } from "vitest";
import { feedItem } from "../preview/feed";
import { followUp, storyText, templateStory, type StoryPart } from "./feed-story";
import { coversTitle, doneLead, fallbackStory, periodOf, periodWords, rollupStory, statusOf, threadStory, turnLine, turnStory } from "./feed-standup";
import { cardsOf, stateOf, threadOf } from "./feed-rollup";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 10, 28, 15, 0).getTime();
const MIN = 60_000;
const MORNING = new Date(2026, 10, 28, 9, 12).getTime();

type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "Make it read ISO week dates", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 0, commands_failed: 0, tests: null, test_runs: 0 };
const APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-lab", folder_label: "work-max", desktop: true, turn_ends: true, app: "app:claude-app:work-max" } as const;

let n = 0;
function post(subject: string, turn: Partial<Turn>, over: Partial<FeedItemInfo> & { files?: number } = {}): FeedItemInfo {
  n += 1;
  const { files, ...rest } = over;
  return feedItem({
    id: `c:acc-lab:${subject}:${n}`, at_ms: NOW - 12 * MIN, kind: "finished", category: "finished", level: 1, coalesce: `c:acc-lab:${subject}`,
    rollup: `v:finished:acc-lab:${subject}:L1`, rollup_window_ms: 2 * 3_600_000, scope: "f:acc-lab", subject, author: APP,
    facts: { project_id: "p-api", cwd: "/lab/repos/api", turn: { ...TURN, ...turn }, changes: files ? { turn: `t${n}`, files, names: [], added: 10, removed: 2 } : null },
    target: { conversation_id: subject, account_id: "acc-lab" },
    ...rest,
  });
}

/** The lab's sessions, as `scripts/qa/lab_turns.py seed-app` writes them. */
function lab(): FeedItemInfo[] {
  return [
    post("Date parser", { said: "I rewrote the date parser so it reads ISO week dates.", tests: "passed", tests_count: 92, commands: 1, test_runs: 1 }, { files: 4 }),
    post("Gallery lazy loading", { said: "I tried lazy loading on the gallery, but 2 of the 48 tests fail now.", tests: "failed", commands: 1, commands_failed: 1, failed_command: "npm test" }, { files: 6, at_ms: MORNING }),
    post("Gallery lazy loading", { said: "I rolled the lazy loading back and kept the alt-text fixes.", tests: "passed", tests_count: 48 }, { files: 5, at_ms: MORNING + 19 * MIN }),
    post("Gallery lazy loading", { said: "Should I try again with a batch of 10 images?", question: "Should I try again with a batch of 10 images?" }, { at_ms: MORNING + 28 * MIN }),
    post("Release steps", { said: "Tag first, then run the Nightly job; Promote moves it to Beta." }),
    post("Migrations", { said: "I couldn't run the migration: the orders table already exists.", not_done: "I couldn't run the migration: the orders table already exists.", failed_command: "npm run migrate", commands: 1, commands_failed: 1 }),
    post("Cart endpoints", { said: "I added the cart endpoints, but the refund one isn't done.", not_done: "I added the cart endpoints, but the refund one isn't done." }, { files: 3 }),
    post("Locale switch", { said: "I reverted the locale change.", undone: true }, { files: 2 }),
    feedItem({ id: "c:acc-lab:Weekly notes", at_ms: NOW - 60 * MIN, kind: "worked", category: "other", coalesce: "c:acc-lab:Weekly notes", subject: "Weekly notes", author: APP, facts: { duration_ms: 25 * MIN, cwd: "/lab/repos/notes" }, target: { conversation_id: "notes", account_id: "acc-lab" } }),
    feedItem({ id: "c:acc-lab:Long run", at_ms: MORNING, kind: "worked", category: "other", coalesce: "c:acc-lab:Long run", subject: "Long run", author: APP, facts: { duration_ms: 20 * 3_600_000 }, target: { conversation_id: "long", account_id: "acc-lab" } }),
  ];
}

/** Every kind the backend writes, with the turn facts on it. */
const KINDS = [
  "finished", "failed", "crashed", "ended", "restarted", "stopped", "reviewed", "archived", "answered", "worked",
  "switch", "switch_failed", "quota", "reset", "renewal", "credits", "this_mac", "app_started", "keep_alive_paused",
  "update", "found", "import", "watch", "task_done", "task_review", "task_blocked", "message",
];

const text = (parts: readonly StoryPart[]) => storyText(parts);

/** The fallback's exact forms, the only "was busy" there is. */
const FALLBACK = /^.+ was busy ((for \d+ (minute|minutes|hour|hours)( \d+ (minute|minutes))? |until \d{1,2}:\d{2}(\s?[AP]M)? )(this|yesterday|overnight|on) ?[^.]*|overnight[^,.]*, until \d{1,2}:\d{2}(\s?[AP]M)?)\. Open it to see what changed\.$/u;

function banned(line: string): string | null {
  if (/\bworked on\b/iu.test(line)) return "worked on";
  if (/\bwas active\b/iu.test(line)) return "was active";
  if (/\bactivity in\b/iu.test(line)) return "activity in";
  if (/\bwas busy\b/iu.test(line) && !FALLBACK.test(line)) return "was busy";
  return null;
}

/** "A title with no verb or fact": the story is only its chip (and
 * punctuation), or the chip and a bare "finished." */
function titleOnly(parts: readonly StoryPart[]): boolean {
  const rest = parts.filter((part) => part.chip !== "subject").map((part) => part.text).join("").replace(/[\s.:·,]/gu, "");
  return rest === "";
}

describe("AJ-E3705 Part B — the banned phrases, over every template's output", () => {
  it("no story, follow-up, thread or rollup on the lab's sessions or any kind says a banned phrase or a bare title", () => {
    const items = lab();
    const every = [...items, ...items.flatMap((item) => KINDS.map((kind) => ({ ...item, id: `${item.id}:${kind}`, kind })))];
    const said: [string, StoryPart[]][] = [];
    for (const item of every) {
      said.push([item.id, templateStory(item)], [item.id, followUp(item)]);
    }
    for (const card of cardsOf(items)) {
      const thing = card.things[0]!;
      const thread = threadOf(thing);
      if (thread.follow.length > 0) {
        const told = threadStory(thread.post, thread.follow, NOW);
        said.push([`thread ${card.key}`, [...told.lead, ...told.rest]]);
      }
    }
    said.push(["rollup", rollupStory("work-max", items.slice(0, 4), NOW)]);
    const found = said.flatMap(([id, parts]) => {
      const why = banned(text(parts)) ?? (titleOnly(parts) ? "a title with no verb or fact" : null);
      return why ? [`${id}: ${why}: ${text(parts)}`] : [];
    });
    expect(found).toEqual([]);
  });

  it("the guard itself catches each banned phrase", () => {
    expect(banned("Claude app worked on Calculator in shop.")).toBe("worked on");
    expect(banned("Calculator was active this morning.")).toBe("was active");
    expect(banned("Some activity in shop.")).toBe("activity in");
    expect(banned("Calculator was busy.")).toBe("was busy");
    expect(banned("Weekly notes was busy for 25 minutes this morning. Open it to see what changed.")).toBeNull();
    expect(titleOnly([{ text: "Calculator", chip: "subject" }, { text: "." }])).toBe(true);
  });
});

describe("AJ-E3705 Part B — the stand-up's rules", () => {
  it("leads with the reply's first sentence, third person, only when it reports a thing done", () => {
    expect(doneLead("I rewrote the date parser so it reads ISO week dates.")).toBe("rewrote the date parser so it reads ISO week dates");
    expect(doneLead("I've added a retry to my client.")).toBe("added a retry to its client");
    expect(doneLead("Added mul to calc.rs.")).toBe("added mul to calc.rs");
    expect(doneLead("Should I try again with a batch of 10 images?")).toBeNull();
    expect(doneLead("Tag first, then run the Nightly job.")).toBeNull();
    expect(doneLead("I need you to pick a port.")).toBeNull();
    expect(doneLead(`I rewrote ${"the long thing ".repeat(8)}.`)).toBeNull();
  });

  it("says the title once: the verb first and the chip on the meta line when the lead holds every word of it", () => {
    const parser = lab()[0]!;
    expect(coversTitle("rewrote the date parser so it reads ISO week dates", "Date parser")).toBe(true);
    const told = turnStory(parser);
    expect(told.meta).toBe("Date parser");
    expect(told.lead.some((part) => part.chip === "subject")).toBe(false);
    expect(text([...told.lead, ...told.rest])).toBe("Rewrote the date parser so it reads ISO week dates. 4 files changed, and all 92 tests pass. Finished; nothing waits on you.");
  });

  it("AJ-E3708: says the agent's task list as its tool keeps it, and nothing when it keeps none", () => {
    const parser = lab()[0]!;
    const counted = { ...parser, facts: { ...parser.facts, turn: { ...parser.facts.turn!, tasks: { done: 2, total: 3 } } } };
    expect(text([...turnStory(counted).lead, ...turnStory(counted).rest])).toBe("Rewrote the date parser so it reads ISO week dates. 4 files changed, 2 of 3 tasks done, and all 92 tests pass. Finished; nothing waits on you.");
    const all = { ...parser, facts: { ...parser.facts, turn: { ...parser.facts.turn!, tasks: { done: 3, total: 3 } } } };
    expect(text(turnStory(all).rest)).toContain("4 files changed, all 3 tasks done, and all 92 tests pass.");
    expect(text(turnStory(parser).rest)).toContain("4 files changed, and all 92 tests pass.");
  });

  it("else names the session as a chip, then the lead: \"<chip>: <lead>\"", () => {
    const cart = lab()[6]!;
    expect(coversTitle("added the cart endpoints, but the refund one isn't done", "Cart endpoints")).toBe(true);
    const locale = lab()[7]!;
    const told = turnStory(locale);
    expect(told.meta).toBeNull();
    expect(told.lead[0]).toEqual({ text: "Locale switch", chip: "subject" });
    expect(text([...told.lead, ...told.rest])).toBe("Locale switch: reverted the locale change. 2 files changed. Stopped halfway: it put its change back.");
    expect(text(templateStory(cart))).toMatch(/^Added the cart endpoints, but the refund one isn't done\. 3 files changed\. Stopped halfway: “I added the cart endpoints, but the refund one isn't done\.”$/u);
  });

  it("lets the facts lead when the words don't report a thing done, and quotes an answer as said", () => {
    const steps = lab()[4]!;
    expect(text(templateStory(steps))).toBe("Release steps: replied “Tag first, then run the Nightly job; Promote moves it to Beta.” Finished; nothing waits on you.");
    const migrations = lab()[5]!;
    expect(statusOf(migrations)).toBe("error");
    expect(text(templateStory(migrations))).toBe("Migrations: replied “I couldn't run the migration: the orders table already exists.” Hit an error: `npm run migrate` failed.");
  });

  it("decides the status by code: a question needs your call, a failed command or test is an error, words that it isn't done stop it halfway", () => {
    const [parser, tried, , asks, , migrations, cart, locale] = lab();
    expect([parser, tried, asks, migrations, cart, locale].map((item) => statusOf(item!))).toEqual(["finished", "error", "asks", "error", "halfway", "halfway"]);
  });

  it("folds one session's turns in a period into one post, its turns a thread", () => {
    const items = lab().sort((x, y) => y.at_ms - x.at_ms);
    const gallery = cardsOf(items).find((card) => card.head.subject === "Gallery lazy loading")!;
    expect(gallery.things).toHaveLength(1);
    const thread = threadOf(gallery.things[0]!);
    expect(thread.follow).toHaveLength(2);
    const told = threadStory(thread.post, thread.follow, NOW);
    expect(text([...told.lead, ...told.rest])).toBe("This morning, 3 turns on Gallery lazy loading: tried lazy loading on the gallery, but 2 of the 48 tests fail now. Needs your call: “Should I try again with a batch of 10 images?”");
    // 0.5.3 H15: the newest turn's question is the lead's status, so its
    // own line doesn't say it again; an older ask keeps its question.
    expect(thread.follow.map((one, at) => text(followUp(one, at === thread.follow.length - 1)))).toEqual([
      "Rolled the lazy loading back and kept the alt-text fixes; 5 files changed, and all 48 tests pass.",
      "Stopped to ask you.",
    ]);
    expect(text(turnLine(thread.follow[1]!))).toBe("Asked you: “Should I try again with a batch of 10 images?”");
    // The afternoon's turn of the same session is a post of its own.
    const tried = items.find((one) => one.facts.turn?.said?.startsWith("I tried"))!;
    const later = { ...tried, id: "c:acc-lab:Gallery:pm", at_ms: NOW - 5 * MIN };
    expect(cardsOf([later, ...items].sort((x, y) => y.at_ms - x.at_ms)).filter((card) => card.head.subject === "Gallery lazy loading")).toHaveLength(2);
    expect(periodOf(later.at_ms)).not.toBe(periodOf(MORNING));
  });

  it("rolls many sessions of one App into the approved rollup, each its own chip and state", () => {
    const [parser, , , asks, , migrations] = lab();
    const parts = rollupStory("work-max", [parser!, asks!, migrations!], NOW);
    expect(text(parts)).toBe("work-max had 3 sessions this afternoon: Date parser finished with its tests passing, Gallery lazy loading asks you, and Migrations hit an error and stopped.");
    expect(parts.filter((part) => part.chip === "subject").map((part) => part.open?.id)).toEqual([parser!.id, asks!.id, migrations!.id]);
  });

  it("says the fallback honestly: how long it was busy and when, or until when, and to open it", () => {
    const [notes, long] = lab().slice(-2);
    expect(text(fallbackStory(notes!, NOW))).toBe("Weekly notes was busy for 25 minutes this afternoon. Open it to see what changed.");
    expect(text(fallbackStory(long!, NOW))).toMatch(/^Long run was busy until 9:12\s?(AM)? this morning\. Open it to see what changed\.$/u);
    expect(periodWords(NOW - 86_400_000, NOW)).toBe("yesterday afternoon");
    // 0.5.3 H19: overnight leads, then until when.
    const night = { ...long!, at_ms: new Date(2026, 10, 28, 1, 53).getTime() };
    expect(text(fallbackStory(night, NOW))).toMatch(/^Long run was busy overnight, until 1:53\s?(AM)?\. Open it to see what changed\.$/u);
    expect(text(fallbackStory({ ...night, at_ms: night.at_ms - 86_400_000 }, NOW))).toMatch(/^Long run was busy overnight yesterday, until 1:53\s?(AM)?\./u);
  });
});

describe("0.5.5 J2 — one conversation is one thread across clock boundaries; a rollup counts sessions", () => {
  const at = (day: number, hour: number, minute: number) => new Date(2026, 10, day, hour, minute).getTime();
  const newestFirst = (items: FeedItemInfo[]) => [...items].sort((x, y) => y.at_ms - x.at_ms);
  const SAME_PROJECT = "v:finished:acc-lab:p-api:L1";

  it("keeps a session's turns one thread across midnight, 05:00, 12:00 and 17:00 while each follows the last within 2 h", () => {
    // 11:00 → 12:30 → … → 17:30 → … → 00:40 → … → 05:50: every gap under 2 h.
    const times = [at(27, 11, 0), at(27, 12, 30), at(27, 14, 20), at(27, 16, 0), at(27, 17, 30), at(27, 19, 20), at(27, 21, 10), at(27, 23, 0), at(28, 0, 40), at(28, 2, 30), at(28, 4, 20), at(28, 5, 50)];
    const turns = times.map((ms, i) => post("Long refactor", { said: `I moved part ${i + 1} of the refactor.` }, { files: 1, at_ms: ms, rollup: SAME_PROJECT }));
    const cards = cardsOf(newestFirst(turns));
    expect(cards).toHaveLength(1);
    expect(cards[0]!.rolled).toBe(false);
    expect(cards[0]!.things).toHaveLength(1);
    expect(threadOf(cards[0]!.things[0]!).follow).toHaveLength(11);
  });

  it("tells LAB1a's turns at 23:59, 00:18 and 00:27 as one post, not \"2 sessions overnight\"", () => {
    const setUp = at(28, 5, 47);
    const turns = [
      post("Gallery lazy loading", { said: "I tried lazy loading on the gallery, but 2 of the 48 tests fail now.", tests: "failed", commands: 1, commands_failed: 1, failed_command: "npm test" }, { files: 6, at_ms: at(27, 23, 59), rollup: SAME_PROJECT }),
      post("Gallery lazy loading", { said: "I rolled the lazy loading back and kept the alt-text fixes.", tests: "passed", tests_count: 48 }, { files: 5, at_ms: at(28, 0, 18), rollup: SAME_PROJECT }),
      post("Gallery lazy loading", { said: "Should I try again with a batch of 10 images?", question: "Should I try again with a batch of 10 images?" }, { at_ms: at(28, 0, 27), rollup: SAME_PROJECT }),
    ];
    const cards = cardsOf(newestFirst(turns));
    expect(cards).toHaveLength(1);
    expect(cards[0]!.rolled).toBe(false);
    const thread = threadOf(cards[0]!.things[0]!);
    const told = threadStory(thread.post, thread.follow, setUp);
    expect(text([...told.lead, ...told.rest])).toBe("Yesterday evening, 3 turns on Gallery lazy loading: tried lazy loading on the gallery, but 2 of the 48 tests fail now. Needs your call: “Should I try again with a batch of 10 images?”");
  });

  it("starts a new post after a gap over 2 h, and never rolls the two posts of one session together", () => {
    const turns = [
      post("Date parser", { said: "I rewrote the date parser." }, { files: 2, at_ms: at(28, 9, 0), rollup: SAME_PROJECT }),
      post("Date parser", { said: "I added week numbers to the date parser." }, { files: 1, at_ms: at(28, 11, 1), rollup: SAME_PROJECT }),
    ];
    const cards = cardsOf(newestFirst(turns));
    expect(cards).toHaveLength(2);
    expect(cards.every((card) => !card.rolled && card.things.length === 1)).toBe(true);
    expect(new Set(cards.map((card) => card.key)).size).toBe(2);
  });

  it("counts distinct sessions: two items of one conversation say 1 session; three conversations, one across midnight, say 3, each named once", () => {
    const first = post("Gallery lazy loading", { said: "I rolled the lazy loading back.", tests: "passed" }, { at_ms: at(28, 0, 18) });
    const second = post("Gallery lazy loading", { said: "Should I try again?", question: "Should I try again?" }, { at_ms: at(28, 0, 27) });
    expect(text(rollupStory("work-max", [second, first], at(28, 5, 47)))).toBe("work-max had 1 session overnight: Gallery lazy loading asks you.");

    const night = [
      post("Gallery lazy loading", { said: "I tried lazy loading.", tests: "failed", failed_command: "npm test" }, { files: 6, at_ms: at(27, 23, 59), rollup: SAME_PROJECT }),
      post("Gallery lazy loading", { said: "Should I try again?", question: "Should I try again?" }, { at_ms: at(28, 0, 27), rollup: SAME_PROJECT }),
      post("Date parser", { said: "I rewrote the date parser.", tests: "passed", tests_count: 92 }, { files: 4, at_ms: at(28, 0, 40), rollup: SAME_PROJECT }),
      post("Migrations", { said: "I couldn't run the migration.", failed_command: "npm run migrate" }, { at_ms: at(28, 1, 5), rollup: SAME_PROJECT }),
    ];
    const cards = cardsOf(newestFirst(night));
    expect(cards).toHaveLength(1);
    expect(cards[0]!.rolled).toBe(true);
    const parts = rollupStory("work-max", cards[0]!.things.map(stateOf), at(28, 5, 47));
    expect(text(parts)).toBe("work-max had 3 sessions overnight: Migrations hit an error and stopped, Date parser finished with its tests passing, and Gallery lazy loading asks you.");
    expect(parts.filter((part) => part.chip === "subject").map((part) => part.text)).toEqual(["Migrations", "Date parser", "Gallery lazy loading"]);
  });
});
