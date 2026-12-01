/**
 * AJ-E3602 R5 (D-117's budget, rule 5; ISA-18.2's flood handling) — past
 * five open needs that count (L2 and L3), Needs you groups the ones that
 * wait (L2) by kind under a head each ("4 ask you", "2 probably stuck",
 * "1 limit reached"), most first. What broke (L3) is never grouped away:
 * it stays on top, one row each. Home's title says the same, short: "7
 * need you: 1 stopped with an error, 4 ask, 2 probably stuck".
 *
 * One rule for the rail's two lists and Home's title, so they never
 * disagree on what a flood is or how its groups read.
 */
import { MACHINE_WORD } from "./machine-words";
import { ASKS_PROBABLY, asksWord, brokenParts, brokenWord, stuckWord, type AttentionLevel } from "./attention";

/** More open needs than this is a flood. */
export const FLOOD_PAST = 5;

/** H37: an ask's words (`asksWord`), the head's and the title's ("4 ask you", "4 ask"). */
function asksWords(probably: boolean): { one: string; many: string; shortOne: string; shortMany: string } {
  const [one, many] = [asksWord(probably).toLowerCase(), asksWord(probably, true).toLowerCase()];
  return { one, many, shortOne: one.replace(/ you$/, ""), shortMany: many.replace(/ you$/, "") };
}

/** H37: the kind the flood groups a need under: an inferred ask apart. */
export function floodKind(kind: string, probably: boolean): string {
  return kind === "asks" && probably ? ASKS_PROBABLY : kind;
}

/** A kind's words: the head's ("1 asks you", "4 ask you") and the
 * title's ("1 asks", "4 ask"). */
const KINDS: Record<string, { one: string; many: string; shortOne: string; shortMany: string }> = {
  asks: asksWords(false),
  [ASKS_PROBABLY]: asksWords(true), // H37: an inferred ask, as the rail and a project say it
  // H36: the rail's and a project's words (a session's stuck is the supervisor's guess).
  stuck: { one: stuckWord(true).toLowerCase(), many: stuckWord(true).toLowerCase(), shortOne: stuckWord(true).toLowerCase(), shortMany: stuckWord(true).toLowerCase() },
  limit: { one: "limit reached", many: "limits reached", shortOne: "limit", shortMany: "limits" },
  resume: { one: "has room again", many: "have room again", shortOne: "room again", shortMany: "room again" },
  cut_off: { one: "cut off", many: "cut off", shortOne: "cut off", shortMany: "cut off" },
  signin: { one: "needs a sign-in", many: "need a sign-in", shortOne: "sign-in", shortMany: "sign-ins" },
  cap: { one: "cap reached", many: "caps reached", shortOne: "cap", shortMany: "caps" },
  message: { one: "message from an agent", many: "messages from agents", shortOne: "message", shortMany: "messages" },
  task: { one: "task waits on you", many: "tasks wait on you", shortOne: "task", shortMany: "tasks" },
  quota: { one: "almost out of room", many: "almost out of room", shortOne: "low on room", shortMany: "low on room" },
  room: { one: `${MACHINE_WORD} under pressure`, many: `${MACHINE_WORD} under pressure`, shortOne: `${MACHINE_WORD} under pressure`, shortMany: `${MACHINE_WORD} under pressure` },
  heavy: { one: `working the ${MACHINE_WORD} hard`, many: `working the ${MACHINE_WORD} hard`, shortOne: `working the ${MACHINE_WORD} hard`, shortMany: `working the ${MACHINE_WORD} hard` },
};
const OTHER = { one: "needs you", many: "need you", shortOne: "other", shortMany: "others" };

/** One kind's group: its head's words, the title's, and its things. */
interface FloodGroup<T> {
  kind: string;
  /** The head: "4 ask you". */
  words: string;
  /** The title's part: "4 ask". */
  short: string;
  items: T[];
}

/** A flood: what broke (L3, never grouped), then the groups, most first. */
export interface Flood<T> {
  broken: T[];
  groups: FloodGroup<T>[];
}

/** A group's head words for `n` of `kind`. */
export function groupWords(kind: string, n: number): { words: string; short: string } {
  const k = KINDS[kind] ?? OTHER;
  return { words: `${n} ${n === 1 ? k.one : k.many}`, short: `${n} ${n === 1 ? k.shortOne : k.shortMany}` };
}

/** The flood among `things` (each by its level and kind), or `null`
 * when there are 5 or fewer that count. `total`: the count when it holds
 * needs not in `things` (a sign-in shown in its own entry). */
export function floodOf<T>(things: readonly T[], levelOf: (thing: T) => AttentionLevel, kindOf: (thing: T) => string, total?: number): Flood<T> | null {
  const loud = things.filter((thing) => levelOf(thing) >= 2);
  if ((total ?? loud.length) <= FLOOD_PAST) return null;
  const broken = loud.filter((thing) => levelOf(thing) === 3);
  const byKind = new Map<string, T[]>();
  for (const thing of loud) {
    if (levelOf(thing) === 3) continue;
    const kind = kindOf(thing);
    byKind.set(kind, [...(byKind.get(kind) ?? []), thing]);
  }
  // Most first; a tie keeps the order the list had (the one waiting longest).
  const groups = [...byKind]
    .map(([kind, items], at) => ({ kind, items, at, ...groupWords(kind, items.length) }))
    .sort((a, b) => b.items.length - a.items.length || a.at - b.at)
    .map(({ kind, items, words, short }) => ({ kind, items, words, short }));
  return { broken, groups };
}

/** The title's parts for a flood: what broke first ("1 stopped with an
 * error"), then each group short ("4 ask, 2 probably stuck"). */
export function floodParts<T>(flood: Flood<T>, kindOf: (thing: T) => string): string {
  const broken = brokenParts(flood.broken.map((thing) => brokenWord(kindOf(thing))));
  return [broken, ...flood.groups.map((group) => group.short)].filter(Boolean).join(", ");
}
