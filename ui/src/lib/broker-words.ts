/**
 * AJ-E3835 (ADR-0041 §7) — the AI broker's lines in words: what the
 * model is doing ("Answering a Bot question", "Writing a feed summary"), what waits
 * ("Waiting: 2 feed summaries, a Bot report"), why background work waits
 * ("Background work waits while this Mac is busy"), and Bot's own
 * waiting line ("Waiting for the feed summary to finish"), and the
 * model's run state as one job says it (`runStateFor`). Plain job
 * names only: never a lane, an engine's or a model's internal name; the
 * machine's word from `machine-words`.
 */
import type { AiBrokerInfo } from "./ipc/ai-broker";
import type { AiEngineState } from "../types/generated/AiEngineState";
import type { AiJob } from "../types/generated/AiJob";
import type { PauseWhy } from "../types/generated/PauseWhy";
import { MACHINE_WORD } from "./machine-words";

/** What the model is doing for each job. */
const DOING: Record<AiJob, string> = {
  chat: "Answering a Bot question",
  feed: "Writing a feed summary",
  review: "Reviewing a turn",
  // 0.5.8: the digest job writes Bot reports (Settings calls it that).
  digest: "Writing a Bot report",
  watches: "Drafting a watch for Bot",
  report: "Writing a Bot report",
};

/** Each job waiting, one and several. */
const WAITING: Record<AiJob, { one: string; many: (n: number) => string }> = {
  chat: { one: "a Bot question", many: (n) => `${n} Bot questions` },
  feed: { one: "a feed summary", many: (n) => `${n} feed summaries` },
  review: { one: "a turn review", many: (n) => `${n} turn reviews` },
  digest: { one: "a Bot report", many: (n) => `${n} Bot reports` },
  watches: { one: "a watch draft", many: (n) => `${n} watch drafts` },
  report: { one: "a Bot report", many: (n) => `${n} Bot reports` },
};

/** Each job as the thing Bot waits for. */
const THE: Record<AiJob, string> = {
  chat: "another question",
  feed: "the feed summary",
  review: "the turn review",
  digest: "the digest",
  watches: "the watch draft",
  report: "the Bot report",
};

/** Why background work waits. */
const PAUSED: Record<PauseWhy, string> = {
  low_power: "Background work waits while Low Power Mode or the low-battery warning is on",
  battery: "Background work waits while the battery is low",
  too_hot: `Background work waits while this ${MACHINE_WORD} cools down`,
  memory: `Background work waits while this ${MACHINE_WORD} is short of memory`,
  busy_mac: `Background work waits while this ${MACHINE_WORD} is busy`,
};

/** How long Bot's question waits before its header says so. */
export const BOT_WAIT_SHOWN_MS = 1_000;

/** "Answering a Bot question", "Starting the model · Writing a feed summary"; none when
 * nothing runs. */
export function doingLine(broker: AiBrokerInfo): string | null {
  const run = broker.running;
  if (!run) return null;
  return run.starting ? `Starting the model · ${DOING[run.job]}` : DOING[run.job];
}

/** "Waiting: 2 feed summaries, a Bot report", in the order they will run,
 * with "and N more" past the listed ones; none when nothing waits. */
export function waitingLine(broker: AiBrokerInfo): string | null {
  if (broker.waiting_total === 0) return null;
  const counts = new Map<AiJob, number>();
  for (const wait of broker.waiting) counts.set(wait.job, (counts.get(wait.job) ?? 0) + 1);
  const parts = [...counts].map(([job, n]) => (n === 1 ? WAITING[job].one : WAITING[job].many(n)));
  const more = broker.waiting_total - broker.waiting.length;
  if (more > 0) parts.push(`and ${more} more`);
  return `Waiting: ${parts.join(", ")}`;
}

/** Why background work waits, once per reason; none when it runs. */
export function pausedLines(broker: AiBrokerInfo): string[] {
  return broker.paused.map((why) => PAUSED[why]);
}

/** Bot's header while its own question waits more than a second behind
 * other work: "Waiting for the feed summary to finish"; none otherwise. */
export function botWaitingLine(broker: AiBrokerInfo, asking: boolean, now: number): string | null {
  if (!asking) return null;
  const mine = broker.waiting.find((wait) => wait.job === "chat");
  if (!mine || now - mine.since_ms <= BOT_WAIT_SHOWN_MS) return null;
  const run = broker.running;
  if (!run || run.job === "chat") return null;
  return `Waiting for ${THE[run.job]} to finish`;
}

/** The engine's run state as `job` says it. The engine is "answering"
 * while it writes for any job, so the Models card read "Answering…" over
 * "Writing a feed summary" (the 0.5.4 critique): the run state is the
 * engine's, not the job's. Only the job on the model says "answering";
 * any other reads "running". Without a broker reading, the engine's word
 * stands. */
export function runStateFor(state: AiEngineState, broker: AiBrokerInfo, job: AiJob): AiEngineState {
  if (state !== "answering") return state;
  const run = broker.running;
  return run && run.job !== job ? "running" : state;
}
