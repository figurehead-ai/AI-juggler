/**
 * ADR-0040 §6 and §10 (AJ-E3836 step 19) — Bot's background jobs in the
 * conversation, on the three rows (J23):
 *
 * - **The offer** (row 3 of an answer whose run ran out of room on long
 *   work, `card: background_job`): "Keep working on it in the
 *   background?", with Start and No thanks. Start runs `bot_job_start`
 *   for that turn: the job's goal is the user's own question.
 * - **A running job** in that row: its question, "Step 8 · 13 min ·
 *   12 records", the step now (code's words, never tool names), the steps
 *   done under a fold, "Paused while this Mac is busy" when lane 4 waits,
 *   and Stop (`bot_job_stop`, by id). One inset card (surface-2, no rim),
 *   no status hue. When it ends, its result is a turn of its own in the
 *   topic, on the same three rows; the calm notification is the
 *   backend's (a bell entry; a system one only when AI Juggler is behind).
 * - **"1 job running"** in Bot's header only while one runs; it lists
 *   them, each taking you to its question.
 *
 * The approved mock: `AIJuggler-design-refs/bot-harness-054/` (9 to 13).
 */
import { useState, type JSX } from "react";
import { LogoTile } from "../ToolLogo";
import { showToast } from "../Toast";
import { FoldChevron } from "../controls";
import { IconClock } from "../icons-menu";
import { IconStop } from "../icons-actions";
import { IconCheck } from "../icons-controls";
import { errorText } from "../../lib/bridge";
import { useNowWhile } from "../../lib/ai-broker";
import { MACHINE_WORD } from "../../lib/machine-words";
import { elapsedWords, shownStep, stepWords } from "../../lib/bot-status-words";
import { jobStarted, useHarness } from "../../lib/bot-harness";
import { botJobStart, botJobStop, type BotJobInfo } from "../../lib/ipc/bot-jobs";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

export const JOB = {
  offerLead: "This needs longer than one answer.",
  offerAsk: "Keep working on it in the background?",
  offerDetail: "It runs at low priority, may take 30 minutes or more, and tells you when it’s done. You can close Bot or ask something else meanwhile.",
  start: "Start",
  noThanks: "No thanks",
  declined: "Not started.",
  startFailed: "The background job couldn’t start.",
  stop: "Stop",
  stopFailed: "The background job couldn’t be stopped.",
  progress: (step: number, ms: number, records: number) => `Step ${step} · ${elapsedWords(ms)} · ${records} ${records === 1 ? "record" : "records"}`,
  paused: `Paused while your ${MACHINE_WORD} is busy`,
  queued: "Starting…",
  thinking: "Thinking…",
  done: (n: number) => `${n} ${n === 1 ? "step" : "steps"} done`,
  keepsGoing: `Keeps going if you close Bot or ask something else. It runs at low priority and waits while your ${MACHINE_WORD} is busy.`,
  running: (n: number) => `${n} ${n === 1 ? "job" : "jobs"} running`,
  runningLabel: "Bot’s background jobs",
} as const;

const QUIET_BUTTON = "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-lg bg-control px-2.5 text-meta font-medium text-ink outline-none hover:bg-control-hi focus-visible:ring-2 focus-visible:ring-accent/60";
const FILL_BUTTON = "inline-flex h-8 items-center gap-1.5 rounded-lg bg-accent-fill px-3 text-meta font-medium text-white outline-none hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 disabled:opacity-60";
const PLAIN_BUTTON = "inline-flex h-8 items-center rounded-lg px-3 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60";

/** A running job: one inset card. */
export function BotJobCard({ job }: { job: BotJobInfo }): JSX.Element {
  const harness = useHarness();
  const [open, setOpen] = useState(false);
  const [stopping, setStopping] = useState(false);
  const now = useNowWhile(true, 1000);
  const steps = (harness.steps[job.id] ?? []).filter(shownStep);
  const last = steps.at(-1);
  const now_words = job.state === "paused" ? JOB.paused : job.state === "queued" ? JOB.queued : last ? stepWords(last) : JOB.thinking;
  const stop = () => {
    setStopping(true);
    void botJobStop(job.id).catch((error: unknown) => {
      setStopping(false);
      showToast({ message: JOB.stopFailed, detail: errorText(error), tone: "error" });
    });
  };
  return (
    <section className="flex flex-col gap-2.5 rounded-[14px] bg-surface-2 px-3.5 py-3 [[data-theme=dark]_&]:bg-surface-3" aria-label={`Background job: ${job.goal}`} data-testid="bot-job" data-state={job.state}>
      <div className="flex items-start gap-2.5">
        <LogoTile icon={IconClock} size={24} on={job.state === "running"} />
        <div className="flex min-w-0 grow flex-col gap-0.5">
          <span className="truncate text-body font-semibold text-ink" title={job.goal}>
            {job.goal}
          </span>
          <span className="text-meta text-muted tabular-nums">{JOB.progress(Math.max(1, job.steps), now - job.started_ms, job.records)}</span>
        </div>
        <button type="button" className={QUIET_BUTTON} disabled={stopping} aria-label={`${JOB.stop}: ${job.goal}`} onClick={stop} data-testid="bot-job-stop">
          <IconStop width={13} height={13} aria-hidden="true" />
          {JOB.stop}
        </button>
      </div>
      <p className="flex items-center gap-2 text-body text-ink-2" data-testid="bot-job-now">
        <span aria-hidden="true" className={"size-1.5 shrink-0 rounded-full " + (job.state === "running" ? "dot-live bg-live" : "bg-muted")} />
        <output className="min-w-0">{now_words}</output>
      </p>
      {steps.length > 1 && (
        <div className="flex flex-col gap-1">
          <button type="button" className="inline-flex items-center gap-1 self-start rounded-md text-meta text-muted outline-none hover:text-ink-2 focus-visible:ring-2 focus-visible:ring-accent/60" aria-expanded={open} onClick={() => setOpen((o) => !o)} data-testid="bot-job-steps-toggle">
            <FoldChevron open={open} />
            {JOB.done(steps.length - 1)}
          </button>
          {open && (
            <ol className="flex flex-col gap-1 pl-5 text-meta text-ink-2" data-testid="bot-job-steps">
              {steps.slice(0, -1).map((step) => (
                <li key={step.seq} className="grid grid-cols-[14px_minmax(0,1fr)] items-start gap-x-2">
                  <IconCheck width={12} height={12} strokeWidth={2.25} aria-hidden="true" className="mt-[3px] text-muted" />
                  <span>{stepWords(step)}</span>
                </li>
              ))}
            </ol>
          )}
        </div>
      )}
      <span className="text-label text-faint">{JOB.keepsGoing}</span>
    </section>
  );
}

/** Row 3 of an answer that offers a background job: the offer while it
 * is the newest answer, the job once started. */
export function BotJobRow({ turn, latest }: { turn: BotTurnInfo; latest: boolean }): JSX.Element | null {
  const harness = useHarness();
  const [declined, setDeclined] = useState(false);
  const [starting, setStarting] = useState(false);
  const job = harness.jobs.find((one) => one.turn === turn.id);
  if (job) return <BotJobCard job={job} />;
  if (!latest || declined) return declined ? <p className="text-meta text-muted">{JOB.declined}</p> : null;
  const start = () => {
    setStarting(true);
    void botJobStart(turn.id).then(
      (id) => jobStarted({ id, turn: turn.id, conversation_id: "", goal: turn.question, state: "queued", started_ms: Date.now(), steps: 0, steps_max: 0, records: 0 }),
      (error: unknown) => {
        setStarting(false);
        showToast({ message: JOB.startFailed, detail: errorText(error), tone: "error" });
      },
    );
  };
  return (
    <div className="flex flex-col gap-2.5 rounded-[14px] bg-surface-2 px-3.5 py-3 [[data-theme=dark]_&]:bg-surface-3" data-testid="bot-job-offer">
      <div className="flex items-start gap-2.5">
        <LogoTile icon={IconClock} size={24} />
        <div className="flex min-w-0 flex-col gap-0.5">
          <span className="text-body font-semibold text-ink">{JOB.offerAsk}</span>
          <span className="text-meta text-muted">{JOB.offerDetail}</span>
        </div>
      </div>
      <div className="flex items-center gap-1.5 pl-[34px]">
        <button type="button" className={FILL_BUTTON} disabled={starting} onClick={start} data-testid="bot-job-start">
          {JOB.start}
        </button>
        <button type="button" className={PLAIN_BUTTON} disabled={starting} onClick={() => setDeclined(true)} data-testid="bot-job-decline">
          {JOB.noThanks}
        </button>
      </div>
    </div>
  );
}

/** "1 job running" in Bot's header, only while one runs: a menu of them,
 * each taking you to its question in the conversation. */
export function BotJobsChip(): JSX.Element | null {
  const { jobs } = useHarness();
  const [open, setOpen] = useState(false);
  const now = useNowWhile(open, 1000);
  if (jobs.length === 0) return null;
  const go = (job: BotJobInfo) => {
    setOpen(false);
    document.querySelector<HTMLElement>(`[data-turn="${CSS.escape(job.turn)}"]`)?.scrollIntoView({ block: "center" });
  };
  return (
    <span className="relative mr-1">
      <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-full px-2 text-meta font-medium text-ink-2 inset-ring-1 inset-ring-hairline outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen((o) => !o)} data-testid="bot-jobs-running">
        <span aria-hidden="true" className="dot-live size-1.5 rounded-full bg-live" />
        {JOB.running(jobs.length)}
      </button>
      {open && (
        <div role="menu" aria-label={JOB.runningLabel} className="absolute top-[calc(100%+4px)] right-0 z-30 flex w-64 flex-col gap-0.5 rounded-xl border border-hairline bg-overlay p-1.5 shadow-popover" data-testid="bot-jobs-menu">
          {jobs.map((job) => (
            <button key={job.id} type="button" role="menuitem" className="flex flex-col rounded-lg px-2 py-1.5 text-left outline-none hover:bg-hover focus-visible:bg-hover" onClick={() => go(job)}>
              <span className="truncate text-meta text-ink">{job.goal}</span>
              <span className="text-label text-muted">{job.state === "paused" ? JOB.paused : JOB.progress(Math.max(1, job.steps), now - job.started_ms, job.records)}</span>
            </button>
          ))}
        </div>
      )}
    </span>
  );
}
